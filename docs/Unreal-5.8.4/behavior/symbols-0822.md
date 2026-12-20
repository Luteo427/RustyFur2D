# Записи 821001–822000

[По модулям](README.md) · [Предыдущий том](symbols-0821.md) · [Следующий том](symbols-0823.md)

<a id="sym-821001"></a>

## MeshDetails::Release

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails.cpp, строка 42 · function

```
void MeshDetails::Release()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-821002"></a>

## MeshDetails::CalculateTri

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails.h, строка 27 · prototype

```
UE_API void MeshDetails::CalculateTri(size_t ti)
```

[Разбор связанной реализации](symbols-0821.md#sym-820996)

<a id="sym-821003"></a>

## MeshDetails::CalculateVertex

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails.h, строка 28 · prototype

```
UE_API void MeshDetails::CalculateVertex(size_t vi)
```

[Разбор связанной реализации](symbols-0821.md#sym-820997)

<a id="sym-821004"></a>

## MeshDetails::MeshDetails

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails.h, строка 31 · prototype

```
UE_API MeshDetails::MeshDetails(MeshInfo * mesh)
```

[Разбор связанной реализации](symbols-0821.md#sym-820994)

<a id="sym-821005"></a>

## MeshDetails::~MeshDetails

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails.h, строка 32 · prototype

```
UE_API MeshDetails::~MeshDetails()
```

[Разбор связанной реализации](symbols-0821.md#sym-820995)

<a id="sym-821006"></a>

## MeshDetails::Calculate

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails.h, строка 34 · prototype

```
UE_API MeshDetailsPAsync MeshDetails::Calculate()
```

[Разбор связанной реализации](symbols-0821.md#sym-820998)

<a id="sym-821007"></a>

## MeshDetails::Finalise

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails.h, строка 35 · prototype

```
UE_API MeshDetailsPAsync MeshDetails::Finalise()
```

[Разбор связанной реализации](symbols-0821.md#sym-820999)

<a id="sym-821008"></a>

## MeshDetails::RenderDebug

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails.h, строка 36 · prototype

```
UE_API void MeshDetails::RenderDebug()
```

[Разбор связанной реализации](symbols-0821.md#sym-821000)

<a id="sym-821009"></a>

## MeshDetails::Release

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails.h, строка 37 · prototype

```
UE_API void MeshDetails::Release()
```

[Разбор связанной реализации](symbols-0822.md#sym-821001)

<a id="sym-821010"></a>

## MeshDetails_Edges::Edge::Edge

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Edges.cpp, строка 10 · function

```
MeshDetails_Edges::Edge::Edge(int32 i_v0,int32 i_v1,int32 ti)
```

Границы Ctags · строки 10–18

```
12 Записывает в this->i_v0 значение i_v0
13 Записывает в this->i_v1 значение i_v1
14 Записывает в this->ti значение ti
16 Если (numCongruent < MeshDetails_Edges::s_maxCongruent)
17   Записывает в triangles[numCongruent++] значение ti
```

<a id="sym-821011"></a>

## MeshDetails_Edges::MeshDetails_Edges

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Edges.cpp, строка 21 · function

```
MeshDetails_Edges::MeshDetails_Edges(MeshInfo * mesh)
```

AST · строки 21–23

```
21 Инициализирует — : MeshDetails(mesh)
22 Пустое тело функции.
```

<a id="sym-821012"></a>

## MeshDetails_Edges::~MeshDetails_Edges

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Edges.cpp, строка 25 · function

```
MeshDetails_Edges::~MeshDetails_Edges()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-821013"></a>

## MeshDetails_Edges::Release

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Edges.cpp, строка 29 · function

```
void MeshDetails_Edges::Release()
```

AST · строки 29–38

```
31 Вызывает _edges.clear()
32 Вызывает _vertexEdges.clear()
33 Вызывает _disconnected.clear()
34 Вызывает _vertexTriangles.clear()
36 Операция — delete[] _congruent
37 Записывает в _congruent значение nullptr
```

<a id="sym-821014"></a>

## MeshDetails_Edges::CalculateTri

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Edges.cpp, строка 40 · function

```
void MeshDetails_Edges::CalculateTri(size_t ti)
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-821015"></a>

## MeshDetails_Edges::Calculate

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Edges.cpp, строка 44 · function

```
MeshDetailsPAsync MeshDetails_Edges::Calculate()
```

Возвращает результат cti::make_ready_continuable с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает cti::make_ready_continuable(this)
```

<a id="sym-821016"></a>

## MeshDetails_Edges::Edge::Edge

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Edges.h, строка 26 · prototype

```
MeshDetails_Edges::Edge::Edge(int32 i_v0,int32 i_v1,int32 ti)
```

[Разбор связанной реализации](symbols-0822.md#sym-821010)

<a id="sym-821017"></a>

## MeshDetails_Edges::CalculateTri

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Edges.h, строка 47 · prototype

```
UE_API void MeshDetails_Edges::CalculateTri(size_t ti)
```

[Разбор связанной реализации](symbols-0822.md#sym-821014)

<a id="sym-821018"></a>

## MeshDetails_Edges::MeshDetails_Edges

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Edges.h, строка 50 · prototype

```
UE_API MeshDetails_Edges::MeshDetails_Edges(MeshInfo * mesh)
```

[Разбор связанной реализации](symbols-0822.md#sym-821011)

<a id="sym-821019"></a>

## MeshDetails_Edges::~MeshDetails_Edges

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Edges.h, строка 51 · prototype

```
UE_API MeshDetails_Edges::~MeshDetails_Edges()
```

[Разбор связанной реализации](symbols-0822.md#sym-821012)

<a id="sym-821020"></a>

## MeshDetails_Edges::Calculate

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Edges.h, строка 53 · prototype

```
UE_API MeshDetailsPAsync MeshDetails_Edges::Calculate()
```

[Разбор связанной реализации](symbols-0822.md#sym-821015)

<a id="sym-821021"></a>

## MeshDetails_Edges::Release

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Edges.h, строка 54 · prototype

```
UE_API void MeshDetails_Edges::Release()
```

[Разбор связанной реализации](symbols-0822.md#sym-821013)

<a id="sym-821022"></a>

## MeshDetails_Spatial::ONode::ONode

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.cpp, строка 13 · function

```
MeshDetails_Spatial::ONode::ONode(int parentNodeId)
```

Границы Ctags · строки 13–25

```
15 Записывает в Level значение 0
16 Записывает в ChildIndex значение 0
17 Записывает в LevelIndex значение 0
18 Записывает в ParentNodeId значение parentNodeId
19 Записывает в NodeId значение 0
20 Записывает в TriStart значение 0
21 Записывает в TriCount значение 0
22 Записывает в HasChildren значение 0
24 Вызывает memset(Children, 0, sizeof(Children))
```

<a id="sym-821023"></a>

## MeshDetails_Spatial::Node::RenderDebug

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.cpp, строка 28 · function

```
void MeshDetails_Spatial::Node::RenderDebug() const
```

Границы Ctags · строки 28–63

```
30 Объявляет — auto clr = FColor::Red;
31 Объявляет — auto clrId = _level % ONode::s_maxChildren;
33 Выбор ветви — switch (_childIndex)
35   Ветка 0
35     Записывает в clr значение FColor::Red
35     Выходит из ближайшего цикла или switch — break;
36   Ветка 1
36     Записывает в clr значение FColor::Green
36     Выходит из ближайшего цикла или switch — break;
37   Ветка 2
37     Записывает в clr значение FColor::Blue
37     Выходит из ближайшего цикла или switch — break;
38   Ветка 3
38     Записывает в clr значение FColor::Yellow
38     Выходит из ближайшего цикла или switch — break;
39   Ветка 4
39     Записывает в clr значение FColor::Magenta
39     Выходит из ближайшего цикла или switch — break;
40   Ветка 5
40     Записывает в clr значение FColor::Cyan
40     Выходит из ближайшего цикла или switch — break;
41   Ветка 6
41     Записывает в clr значение FColor::White
41     Выходит из ближайшего цикла или switch — break;
42   Ветка 7
42     Записывает в clr значение FColor(128, 128, 128)
42     Выходит из ближайшего цикла или switch — break;
43   Ветка default
43     Выходит из ближайшего цикла или switch — break;
46 Если (_level > 1)
47   Завершает вызов без значения
49 Объявляет — FBox tmp(ForceInit);
52 Записывает в tmp.Min значение _bounds.Min + Vector3(0.01f, 0.01f, 0.01f)
53 Записывает в tmp.Max значение _bounds.Max - Vector3(0.01f, 0.01f, 0.01f)
58 Перебор — for (auto child : _children)
60   Если (child)
61     Вызывает child->RenderDebug()
```

<a id="sym-821024"></a>

## MeshDetails_Spatial::Node::CreateChild

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.cpp, строка 65 · function

```
MeshDetails_Spatial::Node * MeshDetails_Spatial::Node::CreateChild(int ci,int li,int ni)
```

Границы Ctags · строки 65–74

```
67 Объявляет — FBox bounds = GraphicsUtil::GetChildBounds_Octree(_bounds, (BoundsCorners)ci);
68 Объявляет — Node* child = new Node(_details, this, bounds, ni);
69 Записывает в child->_level значение _level + 1
70 Записывает в child->_triangles значение new std::vector<int>()
71 Записывает в child->_childIndex значение ci
72 Записывает в child->_levelIndex значение li
73 Возвращает child
```

<a id="sym-821025"></a>

## MeshDetails_Spatial::Node::FindTriangle

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.cpp, строка 76 · function

```
int MeshDetails_Spatial::Node::FindTriangle(MeshInfo & mesh,const Vector3 & pos,Vector2 & bcCoord)
```

Границы Ctags · строки 76–113

```
78 Если (HasChildren())
81   Цикл — for (int ci = 0; ci < (int)_children.size(); ci++)
84     Если (_children[ci]->Bounds().IsInside(pos))
85       Возвращает _children[ci]->FindTriangle(mesh, pos, bcCoord)
88   Возвращает -1
92 Цикл — for (int tii = 0; tii < _triangles->size(); tii++)
94   Объявляет — int ti = _triangles->at(tii);
97   Если (mesh.d_Tri()->Triangles()[ti].bounds.IsInside(pos))
99     Объявляет — auto v = mesh.d_Tri()->GetVertices(ti);
102     Объявляет — auto barycentricCoordinates = GraphicsUtil::CalculateBarycentricCoordinates(v[0], v[1], v[2], pos);
104     Если (GraphicsUtil::IsPointInTriangle(barycentricCoordinates))
106       Записывает в bcCoord значение barycentricCoordinates
107       Возвращает ti
112 Возвращает -1
```

<a id="sym-821026"></a>

## MeshDetails_Spatial::Node::Divide

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.cpp, строка 115 · function

```
bool MeshDetails_Spatial::Node::Divide(MeshDetails_Tri * d_tri,Node * triNodes)
```

Границы Ctags · строки 115–192

```
117 Объявляет — int maxLevel;
121 Объявляет — FScopeLock lock(&_mutex);
122 Записывает в maxLevel значение std::max<int>(_details->_maxLevel, _level)
126 Если (_triangles->size() < s_maxTriangles || _level >= s_maxLevel)
127   Возвращает false
130 Цикл — for (int ci = 0; ci < (int)_children.size(); ci++)
132   Объявляет — int nodeId;
134   Объявляет — FScopeLock lock(&_mutex);
135   Операция — ++_details->_nodeId
136   Записывает в nodeId значение _details->_nodeId
138   Записывает в _children[ci] значение CreateChild(ci, _levelIndex * 8 + ci, nodeId)
191 Возвращает true
```

<a id="sym-821027"></a>

## MeshDetails_Spatial::Node::CheckIntersection

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.cpp, строка 194 · function

```
bool MeshDetails_Spatial::Node::CheckIntersection(const FBox & nodeBounds,FRay ray,float & distance,float length,FBox * bounds)
```

Границы Ctags · строки 194–214

```
196 Записывает в distance значение -1.0f
199 Если (bounds != nullptr && !nodeBounds.Intersect(*bounds))
200   Возвращает false
213 Возвращает false
```

<a id="sym-821028"></a>

## MeshDetails_Spatial::Node::GetIntersectingLeafNodes

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.cpp, строка 216 · function

```
std::list<MeshDetails_Spatial::Node * > MeshDetails_Spatial::Node::GetIntersectingLeafNodes(std::list<Node> nodes,FRay ray,float * distance,float length,FBox * bounds,std::list<Node * > * ignoreLeafs)
```

Границы Ctags · строки 216–239

```
238 Возвращает std::list<Node*>()
```

<a id="sym-821029"></a>

## MeshDetails_Spatial::MeshDetails_Spatial

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.cpp, строка 478 · function

```
MeshDetails_Spatial::MeshDetails_Spatial(MeshInfo * mesh)
```

AST · строки 478–480

```
478 Инициализирует — : MeshDetails(mesh)
479 Пустое тело функции.
```

<a id="sym-821030"></a>

## MeshDetails_Spatial::~MeshDetails_Spatial

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.cpp, строка 482 · function

```
MeshDetails_Spatial::~MeshDetails_Spatial()
```

AST · строки 482–484

```
483 Пустое тело функции.
```

<a id="sym-821031"></a>

## MeshDetails_Spatial::Release

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.cpp, строка 486 · function

```
void MeshDetails_Spatial::Release()
```

AST · строки 486–488

```
487 Пустое тело функции.
```

<a id="sym-821032"></a>

## MeshDetails_Spatial::CalculateTri

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.cpp, строка 490 · function

```
void MeshDetails_Spatial::CalculateTri(size_t ti)
```

AST · строки 490–492

```
491 Пустое тело функции.
```

<a id="sym-821033"></a>

## MeshDetails_Spatial::Calculate

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.cpp, строка 494 · function

```
MeshDetailsPAsync MeshDetails_Spatial::Calculate()
```

AST · строки 494–497

```
496 Возвращает cti::make_ready_continuable<MeshDetails*>(this)
```

<a id="sym-821034"></a>

## MeshDetails_Spatial::ONode::ONode

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.h, строка 35 · prototype

```
MeshDetails_Spatial::ONode::ONode(int parentNodeId)
```

[Разбор связанной реализации](symbols-0822.md#sym-821022)

<a id="sym-821035"></a>

## MeshDetails_Spatial::Node::HasChildren

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.h, строка 69 · function

```
bool MeshDetails_Spatial::Node::HasChildren() const
```

AST · строки 69–69

```
69 Возвращает _children[0] != nullptr
```

<a id="sym-821036"></a>

## MeshDetails_Spatial::Node::Triangles

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.h, строка 70 · function

```
const std::vector<int> * MeshDetails_Spatial::Node::Triangles() const
```

AST · строки 70–70

```
70 Возвращает _triangles
```

<a id="sym-821037"></a>

## MeshDetails_Spatial::Node::Bounds

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.h, строка 71 · function

```
const FBox & MeshDetails_Spatial::Node::Bounds() const
```

Границы Ctags · строки 71–71

```
71 Возвращает _bounds
```

<a id="sym-821038"></a>

## MeshDetails_Spatial::Node::Children

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.h, строка 72 · function

```
const std::array<Node *,8> & MeshDetails_Spatial::Node::Children() const
```

Границы Ctags · строки 72–72

```
72 Возвращает _children
```

<a id="sym-821039"></a>

## MeshDetails_Spatial::Node::Parent

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.h, строка 73 · function

```
const Node * MeshDetails_Spatial::Node::Parent() const
```

AST · строки 73–73

```
73 Возвращает _parent
```

<a id="sym-821040"></a>

## MeshDetails_Spatial::Node::NodeId

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.h, строка 74 · function

```
int MeshDetails_Spatial::Node::NodeId() const
```

AST · строки 74–74

```
74 Возвращает _nodeId
```

<a id="sym-821041"></a>

## MeshDetails_Spatial::Node::RenderDebug

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.h, строка 76 · prototype

```
void MeshDetails_Spatial::Node::RenderDebug() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821023)

<a id="sym-821042"></a>

## MeshDetails_Spatial::Node::CreateChild

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.h, строка 77 · prototype

```
Node * MeshDetails_Spatial::Node::CreateChild(int ci,int li,int ni)
```

[Разбор связанной реализации](symbols-0822.md#sym-821024)

<a id="sym-821043"></a>

## MeshDetails_Spatial::Node::FindTriangle

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.h, строка 78 · prototype

```
int MeshDetails_Spatial::Node::FindTriangle(MeshInfo & mesh,const Vector3 & pos,Vector2 & bcCoord)
```

[Разбор связанной реализации](symbols-0822.md#sym-821025)

<a id="sym-821044"></a>

## MeshDetails_Spatial::Node::Divide

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.h, строка 79 · prototype

```
bool MeshDetails_Spatial::Node::Divide(MeshDetails_Tri * d_tri,Node * triNodes)
```

[Разбор связанной реализации](symbols-0822.md#sym-821026)

<a id="sym-821045"></a>

## MeshDetails_Spatial::Node::CheckIntersection

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.h, строка 81 · prototype

```
bool MeshDetails_Spatial::Node::CheckIntersection(const FBox & nodeBounds,FRay ray,float & distance,float length=-1,FBox * bounds=nullptr)
```

[Разбор связанной реализации](symbols-0822.md#sym-821027)

<a id="sym-821046"></a>

## MeshDetails_Spatial::Node::GetIntersectingLeafNodes

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.h, строка 82 · prototype

```
std::list<Node * > MeshDetails_Spatial::Node::GetIntersectingLeafNodes(std::list<Node> nodes,FRay ray,float * distance,float length=-1,FBox * bounds=nullptr,std::list<Node * > * ignoreLeafs=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-821047"></a>

## MeshDetails_Spatial::Node::Node

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.h, строка 91 · function

```
MeshDetails_Spatial::Node::Node(MeshDetails_Spatial * details,Node * parent,const FBox & bounds,int nodeId,std::vector<int> * triangles=nullptr)
```

AST · строки 91–98

```
93 Записывает в _details значение details
94 Записывает в _parent значение parent
95 Записывает в _bounds значение bounds
96 Записывает в _nodeId значение nodeId
97 Записывает в _triangles значение triangles
```

<a id="sym-821048"></a>

## MeshDetails_Spatial::CalculateTri

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.h, строка 126 · prototype

```
UE_API void MeshDetails_Spatial::CalculateTri(size_t ti)
```

[Разбор связанной реализации](symbols-0822.md#sym-821032)

<a id="sym-821049"></a>

## MeshDetails_Spatial::MeshDetails_Spatial

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.h, строка 129 · prototype

```
UE_API MeshDetails_Spatial::MeshDetails_Spatial(MeshInfo * mesh)
```

[Разбор связанной реализации](symbols-0822.md#sym-821029)

<a id="sym-821050"></a>

## MeshDetails_Spatial::~MeshDetails_Spatial

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.h, строка 130 · prototype

```
UE_API MeshDetails_Spatial::~MeshDetails_Spatial()
```

[Разбор связанной реализации](symbols-0822.md#sym-821030)

<a id="sym-821051"></a>

## MeshDetails_Spatial::Calculate

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.h, строка 132 · prototype

```
UE_API MeshDetailsPAsync MeshDetails_Spatial::Calculate()
```

[Разбор связанной реализации](symbols-0822.md#sym-821033)

<a id="sym-821052"></a>

## MeshDetails_Spatial::Release

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Spatial.h, строка 133 · prototype

```
UE_API void MeshDetails_Spatial::Release()
```

[Разбор связанной реализации](symbols-0822.md#sym-821031)

<a id="sym-821053"></a>

## MeshDetails_SpatialUV::MeshDetails_SpatialUV

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_SpatialUV.cpp, строка 11 · function

```
MeshDetails_SpatialUV::MeshDetails_SpatialUV(MeshInfo * mesh)
```

AST · строки 11–13

```
11 Инициализирует — : MeshDetails(mesh)
12 Пустое тело функции.
```

<a id="sym-821054"></a>

## MeshDetails_SpatialUV::~MeshDetails_SpatialUV

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_SpatialUV.cpp, строка 15 · function

```
MeshDetails_SpatialUV::~MeshDetails_SpatialUV()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-821055"></a>

## MeshDetails_SpatialUV::Release

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_SpatialUV.cpp, строка 19 · function

```
void MeshDetails_SpatialUV::Release()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-821056"></a>

## MeshDetails_SpatialUV::CalculateTri

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_SpatialUV.cpp, строка 23 · function

```
void MeshDetails_SpatialUV::CalculateTri(size_t ti)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-821057"></a>

## MeshDetails_SpatialUV::Calculate

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_SpatialUV.cpp, строка 27 · function

```
MeshDetailsPAsync MeshDetails_SpatialUV::Calculate()
```

Возвращает результат cti::make_ready_continuable с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает cti::make_ready_continuable(this)
```

<a id="sym-821058"></a>

## MeshDetails_SpatialUV::CalculateTri

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_SpatialUV.h, строка 14 · prototype

```
UE_API void MeshDetails_SpatialUV::CalculateTri(size_t ti)
```

[Разбор связанной реализации](symbols-0822.md#sym-821056)

<a id="sym-821059"></a>

## MeshDetails_SpatialUV::MeshDetails_SpatialUV

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_SpatialUV.h, строка 17 · prototype

```
UE_API MeshDetails_SpatialUV::MeshDetails_SpatialUV(MeshInfo * mesh)
```

[Разбор связанной реализации](symbols-0822.md#sym-821053)

<a id="sym-821060"></a>

## MeshDetails_SpatialUV::~MeshDetails_SpatialUV

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_SpatialUV.h, строка 18 · prototype

```
UE_API MeshDetails_SpatialUV::~MeshDetails_SpatialUV()
```

[Разбор связанной реализации](symbols-0822.md#sym-821054)

<a id="sym-821061"></a>

## MeshDetails_SpatialUV::Calculate

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_SpatialUV.h, строка 20 · prototype

```
UE_API MeshDetailsPAsync MeshDetails_SpatialUV::Calculate()
```

[Разбор связанной реализации](symbols-0822.md#sym-821057)

<a id="sym-821062"></a>

## MeshDetails_SpatialUV::Release

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_SpatialUV.h, строка 21 · prototype

```
UE_API void MeshDetails_SpatialUV::Release()
```

[Разбор связанной реализации](symbols-0822.md#sym-821055)

<a id="sym-821063"></a>

## MeshDetails_Tri::Triangle::Triangle

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.cpp, строка 11 · function

```
MeshDetails_Tri::Triangle::Triangle(int32 i0,int32 i1,int32 i2)
```

Границы Ctags · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-821064"></a>

## MeshDetails_Tri::Triangle::HasIndex

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.cpp, строка 15 · function

```
bool MeshDetails_Tri::Triangle::HasIndex(int32 i)
```

Границы Ctags · строки 15–18

```
17 Возвращает indices[0] == i || indices[1] == i || indices[2] == i
```

<a id="sym-821065"></a>

## MeshDetails_Tri::Triangle::GetOtherVertices

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.cpp, строка 20 · function

```
std::array<int32,2> MeshDetails_Tri::Triangle::GetOtherVertices(int32 vi) const
```

Границы Ctags · строки 20–28

```
22 Если (vi == indices[0])
23   Возвращает { indices[1], indices[2] }
24 Иначе
24   Если (vi == indices[1])
25     Возвращает { indices[0], indices[2] }
27 Возвращает { indices[1], indices[2] }
```

<a id="sym-821066"></a>

## MeshDetails_Tri::MeshDetails_Tri

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.cpp, строка 33 · function

```
MeshDetails_Tri::MeshDetails_Tri(MeshInfo * mesh)
```

AST · строки 33–35

```
33 Инициализирует — : MeshDetails(mesh)
34 Пустое тело функции.
```

<a id="sym-821067"></a>

## MeshDetails_Tri::~MeshDetails_Tri

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.cpp, строка 37 · function

```
MeshDetails_Tri::~MeshDetails_Tri()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-821068"></a>

## MeshDetails_Tri::CalculateTri

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.cpp, строка 41 · function

```
void MeshDetails_Tri::CalculateTri(size_t ti)
```

AST · строки 41–105

```
43 Вызывает check(_triangles != nullptr)
45 Объявляет — auto& tris = Mesh->CMesh()->triangles;
46 Объявляет — auto& verts = Mesh->CMesh()->vertices;
47 Объявляет — auto& uvs = Mesh->CMesh()->uvs;
48 Объявляет — auto& normals = Mesh->CMesh()->normals;
50 Объявляет — int32 i0 = tris[ti * 3];
51 Объявляет — int32 i1 = tris[ti * 3 + 1];
52 Объявляет — int32 i2 = tris[ti * 3 + 2];
54 Объявляет — Vector2& uv0 = uvs[i0];
55 Объявляет — Vector2& uv1 = uvs[i1];
56 Объявляет — Vector2& uv2 = uvs[i2];
58 Объявляет — Vector3& v0 = verts[i0];
59 Объявляет — Vector3& v1 = verts[i1];
60 Объявляет — Vector3& v2 = verts[i2];
62 Объявляет — Triangle* tri = _triangles + ti;
64 Объявляет — Vector3 e0 = v1 - v0;
65 Объявляет — Vector3 e1 = v2 - v0;
66 Записывает в tri->normal значение Vector3::CrossProduct(e1, e0)
68 Вызывает tri->normal.Normalize()
71 Объявляет — Vector3 v0Normal = normals[i0];
74 Если (Vector3::DotProduct(v0Normal, tri->normal) < 0.0f)
75   Обновляет tri->normal операцией *= с -1.0f
78 Записывает в tri->tangent значение e0
79 Вызывает tri->tangent.Normalize()
81 Записывает в tri->biTangent значение Vector3::CrossProduct(tri->tangent, tri->normal)
87 Записывает в tri->distance значение -(tri->normal.X * v0.X + tri->normal.Y * v0.Y + tri->normal.Z * v0.Z)
90 Записывает в tri->bounds.Min.X значение std::min(std::min(v0.X, v1.X), v2.X)
91 Записывает в tri->bounds.Min.Y значение std::min(std::min(v0.Y, v1.Y), v2.Y)
92 Записывает в tri->bounds.Min.Z значение std::min(std::min(v0.Z, v1.Z), v2.Z)
94 Записывает в tri->bounds.Max.X значение std::max(std::max(v0.X, v1.X), v2.X)
95 Записывает в tri->bounds.Max.Y значение std::max(std::max(v0.Y, v1.Y), v2.Y)
96 Записывает в tri->bounds.Max.Z значение std::max(std::max(v0.Z, v1.Z), v2.Z)
98 Записывает в tri->uvBounds.Min.X значение std::min(std::min(uv0.X, uv1.X), uv2.X)
99 Записывает в tri->uvBounds.Min.Y значение std::min(std::min(uv0.Y, uv1.Y), uv2.Y)
100 Записывает в tri->uvBounds.Min.Z значение -0.1f
102 Записывает в tri->uvBounds.Max.X значение std::max(std::max(uv0.X, uv1.X), uv2.X)
103 Записывает в tri->uvBounds.Max.Y значение std::max(std::max(uv0.Y, uv1.Y), uv2.Y)
104 Записывает в tri->uvBounds.Max.Z значение 0.1f
```

<a id="sym-821069"></a>

## MeshDetails_Tri::Calculate

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.cpp, строка 107 · function

```
MeshDetailsPAsync MeshDetails_Tri::Calculate()
```

AST с фрагментами · строки 107–167

```
109 Если (_triangles != nullptr)
110   Возвращает cti::make_ready_continuable(this)
112 Объявляет — auto& triangles = Mesh->CMesh()->triangles;
113 Объявляет — int32 numTriangleIndices = triangles.Num();
115 Объявляет — auto& vertices = Mesh->CMesh()->vertices;
116 Объявляет — auto& normals = Mesh->CMesh()->normals;
117 Объявляет — auto& tangents = Mesh->CMesh()->tangents;
119 Записывает в _numTriangles значение numTriangleIndices / 3
120 Вызывает check(_numTriangles > 0)
122 Объявляет — HashTypeVec hashes = { Mesh->Hash()->Value(), DataUtil::Hash_GenericString_Name(TEXT("Tri")), };
128 Объявляет — HashType hashValue = DataUtil::Hash(hashes);
129 Записывает в HashValue значение std::make_shared<CHash>(hashValue, true)
131 Объявляет — BufferDescriptor desc;
132 Записывает в desc.Name значение TEXT("Tris")
133 Записывает в desc.Width значение _numTriangles
134 Записывает в desc.Height значение 1
135 Записывает в desc.ItemsPerPoint значение 1
136 Записывает в desc.Format значение BufferFormat::Custom
137 Записывает в desc.Type значение BufferType::MeshDetail
139 Объявляет — size_t dataLength = sizeof(Triangle) * _numTriangles;
140 Объявляет — uint8* data = new uint8 [dataLength];
142 Записывает в _raw значение std::make_shared<RawBuffer>(data, dataLength, desc, HashValue)
144 Записывает в _triangles значение (Triangle*)data
146 Объявляет — size_t numBatches = (size_t)std::ceil((float)_numTriangles / (float)s_maxBatch);
148 Возвращает cti::make_continuable<MeshDetails*>([this, numBatches](auto&& promise) mutable { /// run in another thread Util::OnBackgroundThread([this, numBatches, FWD_PROMISE(promise)]() mutable { ParallelFor(numBatches, [this, numBatches, FWD_PROMISE(promise)](size_t index) mutable { size_t start = index * s_maxBatch; size_t end = std::min(start = s_maxBatch, _numTriangles); for (size_t ti = start; ti < end; ti++) { CalculateTri(ti); } promise.set_value(this); }); }); })
```

<a id="sym-821070"></a>

## MeshDetails_Tri::Calculate::__anonda494d4a0102

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.cpp, строка 149 · function

```
MeshDetails_Tri::Calculate::__anonda494d4a0102(auto&& promise)
```

Лямбда AST с фрагментами · строки 149–166

```
148 Захват лямбды — [this, numBatches]
151 Вложенное определение — Util::OnBackgroundThread([this, numBatches, FWD_PROMISE(promise)]() mutable
165 Фрагмент с неоднозначным синтаксисом — )
165 Операция — ;
```

<a id="sym-821071"></a>

## MeshDetails_Tri::Calculate::__anonda494d4a0102::__anonda494d4a0202

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.cpp, строка 152 · function

```
MeshDetails_Tri::Calculate::__anonda494d4a0102::__anonda494d4a0202()
```

Тело лямбды с фрагментами · строки 152–165

```
153 Вызывает ParallelFor(numBatches, [this, numBatches, FWD_PROMISE(promise)](size_t index) mutable { size_t start = index * s_maxBatch; size_t end = std::min(start = s_maxBatch, _numTriangles); for (size_t ti = start; ti < end; ti++) { CalculateTri(ti); } promise.set_value(this); })
```

<a id="sym-821072"></a>

## MeshDetails_Tri::Calculate::__anonda494d4a0102::__anonda494d4a0202::__anonda494d4a0302

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.cpp, строка 154 · function

```
MeshDetails_Tri::Calculate::__anonda494d4a0102::__anonda494d4a0202::__anonda494d4a0302(size_t index)
```

Лямбда AST · строки 154–164

```
153 Захват лямбды — [this, numBatches, FWD_PROMISE
155 Объявляет — size_t start = index * s_maxBatch;
156 Объявляет — size_t end = std::min(start = s_maxBatch, _numTriangles);
158 Цикл — for (size_t ti = start; ti < end; ti++)
160   Вызывает CalculateTri(ti)
163 Вызывает promise.set_value(this)
```

<a id="sym-821073"></a>

## MeshDetails_Tri::GetIndices

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.cpp, строка 169 · function

```
int32 * MeshDetails_Tri::GetIndices(size_t ti) const
```

AST · строки 169–174

```
171 Вызывает check(_triangles)
172 Вызывает check(ti < (size_t)Mesh->NumTriangles())
173 Возвращает _triangles[ti].indices
```

<a id="sym-821074"></a>

## MeshDetails_Tri::GetVertices

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.cpp, строка 176 · function

```
std::array<Vector3,3> MeshDetails_Tri::GetVertices(size_t ti) const
```

AST · строки 176–182

```
178 Вызывает check(_triangles)
179 Вызывает check(ti < (size_t)Mesh->NumTriangles())
180 Объявляет — int32* i = _triangles[ti].indices;
181 Возвращает Mesh->Vertices(i[0], i[1], i[2])
```

<a id="sym-821075"></a>

## MeshDetails_Tri::GetUVs

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.cpp, строка 184 · function

```
std::array<Vector2,3> MeshDetails_Tri::GetUVs(size_t ti) const
```

AST · строки 184–191

```
186 Вызывает check(_triangles)
187 Вызывает check(ti < (size_t)Mesh->NumTriangles())
188 Объявляет — int32* i = _triangles[ti].indices;
189 Объявляет — auto& uvs = Mesh->CMesh()->uvs;
190 Возвращает { uvs[i[0]], uvs[i[1]], uvs[i[2]] }
```

<a id="sym-821076"></a>

## MeshDetails_Tri::GetNormals

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.cpp, строка 193 · function

```
std::array<Vector3,3> MeshDetails_Tri::GetNormals(size_t ti) const
```

AST · строки 193–200

```
195 Вызывает check(_triangles)
196 Вызывает check(ti < (size_t)Mesh->NumTriangles())
197 Объявляет — int32* i = _triangles[ti].indices;
198 Объявляет — auto& nms = Mesh->CMesh()->normals;
199 Возвращает { nms[i[0]], nms[i[1]], nms[i[2]] }
```

<a id="sym-821077"></a>

## MeshDetails_Tri::GetTangents

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.cpp, строка 202 · function

```
std::array<Tangent,3> MeshDetails_Tri::GetTangents(size_t ti) const
```

AST · строки 202–209

```
204 Вызывает check(_triangles)
205 Вызывает check(ti < (size_t)Mesh->NumTriangles())
206 Объявляет — int32* i = _triangles[ti].indices;
207 Объявляет — auto& tans = Mesh->CMesh()->tangents;
208 Возвращает { tans[i[0]], tans[i[1]], tans[i[2]] }
```

<a id="sym-821078"></a>

## MeshDetails_Tri::Triangle::Triangle

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.h, строка 24 · prototype

```
MeshDetails_Tri::Triangle::Triangle(int32 i0,int32 i1,int32 i2)
```

[Разбор связанной реализации](symbols-0822.md#sym-821063)

<a id="sym-821079"></a>

## MeshDetails_Tri::Triangle::HasIndex

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.h, строка 25 · prototype

```
bool MeshDetails_Tri::Triangle::HasIndex(int32 i)
```

[Разбор связанной реализации](symbols-0822.md#sym-821064)

<a id="sym-821080"></a>

## MeshDetails_Tri::Triangle::GetOtherVertices

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.h, строка 26 · prototype

```
std::array<int32,2> MeshDetails_Tri::Triangle::GetOtherVertices(int32 vi) const
```

[Разбор связанной реализации](symbols-0822.md#sym-821065)

<a id="sym-821081"></a>

## MeshDetails_Tri::CalculateTri

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.h, строка 35 · prototype

```
UE_API void MeshDetails_Tri::CalculateTri(size_t ti)
```

[Разбор связанной реализации](symbols-0822.md#sym-821068)

<a id="sym-821082"></a>

## MeshDetails_Tri::MeshDetails_Tri

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.h, строка 38 · prototype

```
UE_API MeshDetails_Tri::MeshDetails_Tri(MeshInfo * mesh)
```

[Разбор связанной реализации](symbols-0822.md#sym-821066)

<a id="sym-821083"></a>

## MeshDetails_Tri::~MeshDetails_Tri

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.h, строка 39 · prototype

```
UE_API MeshDetails_Tri::~MeshDetails_Tri()
```

[Разбор связанной реализации](symbols-0822.md#sym-821067)

<a id="sym-821084"></a>

## MeshDetails_Tri::Calculate

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.h, строка 41 · prototype

```
UE_API MeshDetailsPAsync MeshDetails_Tri::Calculate()
```

[Разбор связанной реализации](symbols-0822.md#sym-821069)

<a id="sym-821085"></a>

## MeshDetails_Tri::GetIndices

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.h, строка 43 · prototype

```
UE_API int32 * MeshDetails_Tri::GetIndices(size_t ti) const
```

[Разбор связанной реализации](symbols-0822.md#sym-821073)

<a id="sym-821086"></a>

## MeshDetails_Tri::GetVertices

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.h, строка 44 · prototype

```
UE_API std::array<Vector3,3> MeshDetails_Tri::GetVertices(size_t ti) const
```

[Разбор связанной реализации](symbols-0822.md#sym-821074)

<a id="sym-821087"></a>

## MeshDetails_Tri::GetUVs

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.h, строка 45 · prototype

```
UE_API std::array<Vector2,3> MeshDetails_Tri::GetUVs(size_t ti) const
```

[Разбор связанной реализации](symbols-0822.md#sym-821075)

<a id="sym-821088"></a>

## MeshDetails_Tri::GetNormals

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.h, строка 46 · prototype

```
UE_API std::array<Vector3,3> MeshDetails_Tri::GetNormals(size_t ti) const
```

[Разбор связанной реализации](symbols-0822.md#sym-821076)

<a id="sym-821089"></a>

## MeshDetails_Tri::GetTangents

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.h, строка 47 · prototype

```
UE_API std::array<Tangent,3> MeshDetails_Tri::GetTangents(size_t ti) const
```

[Разбор связанной реализации](symbols-0822.md#sym-821077)

<a id="sym-821090"></a>

## MeshDetails_Tri::Triangles

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.h, строка 52 · function

```
Triangle * MeshDetails_Tri::Triangles() const
```

AST · строки 52–52

```
52 Возвращает _triangles
```

<a id="sym-821091"></a>

## MeshDetails_Tri::NumTriangles

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails_Tri.h, строка 53 · function

```
size_t MeshDetails_Tri::NumTriangles() const
```

AST · строки 53–53

```
53 Возвращает _numTriangles
```

<a id="sym-821092"></a>

## MeshInfo::MeshInfo

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.cpp, строка 8 · function

```
MeshInfo::MeshInfo(CoreMeshPtr cmesh)
```

AST · строки 8–12

```
8 Инициализирует — : _cmesh(cmesh)
10 Объявляет — HashType hashValue = DataUtil::Hash_GenericString_Name(cmesh->name);
11 Записывает в _hash значение std::make_shared<CHash>(hashValue, true)
```

<a id="sym-821093"></a>

## MeshInfo::~MeshInfo

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.cpp, строка 14 · function

```
MeshInfo::~MeshInfo()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-821094"></a>

## MeshInfo::NumVertices

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.cpp, строка 18 · function

```
size_t MeshInfo::NumVertices() const
```

Возвращает результат _cmesh->vertices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает _cmesh->vertices.Num()
```

<a id="sym-821095"></a>

## MeshInfo::NumTriangles

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.cpp, строка 23 · function

```
size_t MeshInfo::NumTriangles() const
```

AST · строки 23–26

```
25 Возвращает _cmesh->triangles.Num() / 3
```

<a id="sym-821096"></a>

## MeshInfo::Vertices

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.cpp, строка 28 · function

```
std::array<Vector3,3> MeshInfo::Vertices(int32 i0,int32 i1,int32 i2) const
```

AST · строки 28–31

```
30 Возвращает { _cmesh->vertices[i0], _cmesh->vertices[i1], _cmesh->vertices[i2] }
```

<a id="sym-821097"></a>

## MeshInfo::GetMaterialIndex

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.cpp, строка 33 · function

```
int32 MeshInfo::GetMaterialIndex()
```

AST · строки 33–36

```
35 Возвращает _cmesh->materialIndex
```

<a id="sym-821098"></a>

## MeshInfo::InitBounds

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.cpp, строка 38 · function

```
void MeshInfo::InitBounds(FVector min,FVector max)
```

AST · строки 38–43

```
40 Вызывает _cmesh->bounds.BuildAABB(FVector::ZeroVector,FVector::ZeroVector)
41 Записывает в _cmesh->bounds.Min значение min
42 Записывает в _cmesh->bounds.Max значение max
```

<a id="sym-821099"></a>

## MeshInfo::UpdateBounds

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.cpp, строка 45 · function

```
void MeshInfo::UpdateBounds(const FVector & vert)
```

AST с фрагментами · строки 45–50

```
47 Объявляет — check(CMesh()) MathUtils::UpdateBounds(CMesh()->bounds,vert);
```

<a id="sym-821100"></a>

## MeshInfo::d_Tri

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.cpp, строка 53 · function

```
MeshDetails_Tri * MeshInfo::d_Tri()
```

AST · строки 53–56

```
55 Возвращает GetAttribute<MeshDetails_Tri>("d_Tri")
```

<a id="sym-821101"></a>

## MeshInfo::MeshInfo

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.h, строка 33 · prototype

```
UE_API MeshInfo::MeshInfo(CoreMeshPtr cmesh)
```

[Разбор связанной реализации](symbols-0822.md#sym-821092)

<a id="sym-821102"></a>

## MeshInfo::~MeshInfo

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.h, строка 34 · prototype

```
UE_API MeshInfo::~MeshInfo()
```

[Разбор связанной реализации](symbols-0822.md#sym-821093)

<a id="sym-821103"></a>

## MeshInfo::NumVertices

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.h, строка 36 · prototype

```
UE_API size_t MeshInfo::NumVertices() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821094)

<a id="sym-821104"></a>

## MeshInfo::NumTriangles

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.h, строка 37 · prototype

```
UE_API size_t MeshInfo::NumTriangles() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821095)

<a id="sym-821105"></a>

## MeshInfo::Vertices

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.h, строка 38 · prototype

```
UE_API std::array<Vector3,3> MeshInfo::Vertices(int32 i0,int32 i1,int32 i2) const
```

[Разбор связанной реализации](symbols-0822.md#sym-821096)

<a id="sym-821106"></a>

## MeshInfo::GetMaterialIndex

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.h, строка 39 · prototype

```
UE_API int32 MeshInfo::GetMaterialIndex()
```

[Разбор связанной реализации](symbols-0822.md#sym-821097)

<a id="sym-821107"></a>

## MeshInfo::InitBounds

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.h, строка 40 · prototype

```
UE_API void MeshInfo::InitBounds(FVector min,FVector max)
```

[Разбор связанной реализации](symbols-0822.md#sym-821098)

<a id="sym-821108"></a>

## MeshInfo::UpdateBounds

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.h, строка 41 · prototype

```
UE_API void MeshInfo::UpdateBounds(const FVector & vert)
```

[Разбор связанной реализации](symbols-0822.md#sym-821099)

<a id="sym-821109"></a>

## MeshInfo::d_Tri

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.h, строка 44 · prototype

```
UE_API MeshDetails_Tri * MeshInfo::d_Tri()
```

[Разбор связанной реализации](symbols-0822.md#sym-821100)

<a id="sym-821110"></a>

## MeshInfo::GetAttribute

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.h, строка 47 · function

```
T_Details * MeshInfo::GetAttribute(const char * name,bool create=true)
```

AST · строки 47–65

```
49 Объявляет — FScopeLock lock(&_detailsMutex);
51 Объявляет — auto iter = _details.find(name);
54 Если (iter != _details.end())
55   Возвращает static_cast<T_Details*>(iter->second.get())
57 Если (!create)
58   Возвращает nullptr
60 Объявляет — auto detail = std::make_shared<T_Details>(this);
61 Записывает в _details[name] значение std::static_pointer_cast<MeshDetails>(detail)
63 Возвращает detail.get()
```

<a id="sym-821111"></a>

## MeshInfo::CMesh

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.h, строка 70 · function

```
CoreMeshPtr MeshInfo::CMesh() const
```

AST · строки 70–70

```
70 Возвращает _cmesh
```

<a id="sym-821112"></a>

## MeshInfo::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshInfo.h, строка 71 · function

```
CHashPtr MeshInfo::Hash() const
```

AST · строки 71–71

```
71 Возвращает _hash
```

<a id="sym-821113"></a>

## AProceduralMeshActor::AProceduralMeshActor

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.cpp, строка 16 · function

```
AProceduralMeshActor::AProceduralMeshActor()
```

AST · строки 16–23

```
19 Записывает в PrimaryActorTick.bCanEverTick значение false
20 Вызывает InitMeshObj()
21 Вызывает SetActorLocation(FVector(0, 0, 1))
```

<a id="sym-821114"></a>

## AProceduralMeshActor::~AProceduralMeshActor

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.cpp, строка 25 · function

```
AProceduralMeshActor::~AProceduralMeshActor()
```

Передаёт управление UE_LOGF с аргументами LogTemp, Log, "Actor being destructed". Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает UE_LOGF(LogTemp, Log, "Actor being destructed")
```

<a id="sym-821115"></a>

## AProceduralMeshActor::InitSceneCaptureComponent

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.cpp, строка 30 · function

```
void AProceduralMeshActor::InitSceneCaptureComponent()
```

AST · строки 30–45

```
33 Записывает в _sceneCaptureComp значение CreateDefaultSubobject<USceneCaptureComponent2D>(TEXT("SceneCaptureComponent"))
34 Записывает в _sceneCaptureComp->ProjectionType значение ECameraProjectionMode::Orthographic
35 Записывает в _sceneCaptureComp->OrthoWidth значение 1000.0f
36 Вызывает _sceneCaptureComp->SetRelativeRotation(FQuat::MakeFromEuler(FVector(-90.0f, -90.0f, 180.0f)))
37 Вызывает _sceneCaptureComp->SetRelativeLocation(FVector(0.0f, 0.0f, 500.0f))
38 Записывает в _sceneCaptureComp->bCaptureEveryFrame значение false
39 Записывает в _sceneCaptureComp->bCaptureOnMovement значение false
40 Записывает в _sceneCaptureComp->PrimitiveRenderMode значение ESceneCapturePrimitiveRenderMode::PRM_UseShowOnlyList
41 Вызывает _sceneCaptureComp->ShowOnlyActors.Add(this)
43 Объявляет — ConstructorHelpers::FObjectFinder<UTextureRenderTarget2D> renderTargetAsset(TEXT("/Game/Textures/SceneCapture/RT_SceneCapture.RT_SceneCapture"));
44 Записывает в _sceneCaptureComp->TextureTarget значение renderTargetAsset.Object
```

<a id="sym-821116"></a>

## AProceduralMeshActor::InitMeshObj

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.cpp, строка 47 · function

```
void AProceduralMeshActor::InitMeshObj()
```

AST · строки 47–60

```
49 Записывает в _meshObj значение CreateDefaultSubobject<UProceduralMeshComponent>(TEXT("GeneratedMesh"))
50 Записывает в RootComponent значение _meshObj
52 Записывает в _meshObj->bUseAsyncCooking значение false
58 Вызывает _meshObj->SetBoundsScale(1.0)
```

<a id="sym-821117"></a>

## AProceduralMeshActor::BeginPlay

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.cpp, строка 63 · function

```
void AProceduralMeshActor::BeginPlay()
```

AST · строки 63–67

```
65 Вызывает Super::BeginPlay()
66 Вызывает UE_LOGF(LogTemp, Warning, "Actor lifespan %f", GetLifeSpan())
```

<a id="sym-821118"></a>

## AProceduralMeshActor::Tick

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.cpp, строка 70 · function

```
void AProceduralMeshActor::Tick(float DeltaTime)
```

Передаёт управление Super::Tick с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 70–78

```
72 Вызывает Super::Tick(DeltaTime)
```

<a id="sym-821119"></a>

## AProceduralMeshActor::ToggleDebug

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.cpp, строка 81 · function

```
void AProceduralMeshActor::ToggleDebug(int32 debugType)
```

AST · строки 81–86

```
83 Ветка препроцессора — #if WITH_EDITOR
84   Вызывает DrawDebugLines(_debugPoints[debugType], GetActorRelativeScale3D())
```

<a id="sym-821120"></a>

## AProceduralMeshActor::SetMeshData

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.cpp, строка 88 · function

```
void AProceduralMeshActor::SetMeshData(CoreMeshPtr mesh)
```

AST · строки 88–100

```
90 Вызывает _meshObj->CreateMeshSection_LinearColor(0, mesh->vertices, mesh->triangles, mesh->normals, mesh->uvs, mesh->vertexColors, mesh->tangents, false)
92 Ветка препроцессора — #if WITH_EDITOR
94   Вызывает GEditor->SelectNone(true, true, true)
95   Вызывает GEditor->MoveViewportCamerasToActor(*this, true)
96   Вызывает GEditor->SelectActor(this, true, true)
97   Вызывает _debugPoints.Add(mesh->vertices)
```

<a id="sym-821121"></a>

## AProceduralMeshActor::DrawDebugLines

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.cpp, строка 102 · function

```
void AProceduralMeshActor::DrawDebugLines(TArray<FVector> & positionArray,FVector length)
```

AST · строки 102–110

```
105 Объявляет — FVector offset = GetActorLocation();
106 Перебор — for (FVector& lineStart : positionArray)
108   Вызывает DrawDebugLine(GetWorld(), offset + lineStart, offset + lineStart + (lineStart*length), FColor::Blue, true, -1.F, 0, 2.0f)
```

<a id="sym-821122"></a>

## AProceduralMeshActor::SetMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.cpp, строка 112 · function

```
void AProceduralMeshActor::SetMaterial(UMaterialInterface * mat)
```

AST с фрагментами · строки 112–116

```
114 Вызывает check (_meshObj) _meshObj->SetMaterial(0, mat)
```

<a id="sym-821123"></a>

## AProceduralMeshActor::GetMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.cpp, строка 118 · function

```
UMaterialInterface * AProceduralMeshActor::GetMaterial()
```

AST с фрагментами · строки 118–122

```
120 Вызывает check (_meshObj)
121 Возвращает _meshObj->GetMaterial(0)
```

<a id="sym-821124"></a>

## AProceduralMeshActor::BlitInternal

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.cpp, строка 124 · function

```
void AProceduralMeshActor::BlitInternal(UMaterialInterface * mat)
```

AST · строки 124–134

```
127 Объявляет — UMaterialInterface* orignalMat = _meshObj->OverrideMaterials[0];
128 Вызывает _meshObj->SetMaterial(0, mat)
130 Вызывает _sceneCaptureComp->CaptureScene()
132 Вызывает _meshObj->SetMaterial(0, orignalMat)
```

<a id="sym-821125"></a>

## AProceduralMeshActor::BlitTo

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.cpp, строка 136 · function

```
void AProceduralMeshActor::BlitTo(UTextureRenderTarget2D * rt,UMaterialInterface * mat)
```

AST · строки 136–144

```
138 Объявляет — auto existingRT = _sceneCaptureComp->TextureTarget;
139 Записывает в _sceneCaptureComp->TextureTarget значение rt
141 Вызывает BlitInternal(mat)
143 Записывает в _sceneCaptureComp->TextureTarget значение existingRT
```

<a id="sym-821126"></a>

## AProceduralMeshActor::BeginDestroy

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.cpp, строка 146 · function

```
void AProceduralMeshActor::BeginDestroy()
```

AST · строки 146–153

```
148 Ветка препроцессора — #if WITH_EDITOR
149   Если (GEditor)
150     Вызывает GEditor->SelectNone(true, true, true)
152 Вызывает Super::BeginDestroy()
```

<a id="sym-821127"></a>

## AProceduralMeshActor::BlitInternal

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.h, строка 36 · prototype

```
UE_API void AProceduralMeshActor::BlitInternal(UMaterialInterface * mat)
```

[Разбор связанной реализации](symbols-0822.md#sym-821124)

<a id="sym-821128"></a>

## AProceduralMeshActor::BeginPlay

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.h, строка 40 · prototype

```
UE_API void AProceduralMeshActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0822.md#sym-821117)

Комментарий исходника

```
Called when the game starts or when spawned
```

<a id="sym-821129"></a>

## AProceduralMeshActor::Tick

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.h, строка 42 · prototype

```
UE_API void AProceduralMeshActor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0822.md#sym-821118)

Комментарий исходника

```
Called every frame
```

<a id="sym-821130"></a>

## AProceduralMeshActor::AProceduralMeshActor

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.h, строка 52 · prototype

```
UE_API AProceduralMeshActor::AProceduralMeshActor()
```

[Разбор связанной реализации](symbols-0822.md#sym-821113)

Комментарий исходника

```
Sets default values for this actor's properties
```

<a id="sym-821131"></a>

## AProceduralMeshActor::~AProceduralMeshActor

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.h, строка 53 · prototype

```
UE_API AProceduralMeshActor::~AProceduralMeshActor()
```

[Разбор связанной реализации](symbols-0822.md#sym-821114)

<a id="sym-821132"></a>

## AProceduralMeshActor::InitSceneCaptureComponent

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.h, строка 55 · prototype

```
UE_API void AProceduralMeshActor::InitSceneCaptureComponent()
```

[Разбор связанной реализации](symbols-0822.md#sym-821115)

<a id="sym-821133"></a>

## AProceduralMeshActor::InitMeshObj

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.h, строка 57 · prototype

```
UE_API void AProceduralMeshActor::InitMeshObj()
```

[Разбор связанной реализации](symbols-0822.md#sym-821116)

<a id="sym-821134"></a>

## AProceduralMeshActor::SetMeshData

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.h, строка 59 · prototype

```
UE_API void AProceduralMeshActor::SetMeshData(CoreMeshPtr mesh)
```

[Разбор связанной реализации](symbols-0822.md#sym-821120)

<a id="sym-821135"></a>

## AProceduralMeshActor::DrawDebugLines

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.h, строка 60 · prototype

```
UE_API void AProceduralMeshActor::DrawDebugLines(TArray<FVector> & positionArray,FVector length)
```

[Разбор связанной реализации](symbols-0822.md#sym-821121)

<a id="sym-821136"></a>

## AProceduralMeshActor::SetMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.h, строка 61 · prototype

```
UE_API void AProceduralMeshActor::SetMaterial(UMaterialInterface * mat)
```

[Разбор связанной реализации](symbols-0822.md#sym-821122)

<a id="sym-821137"></a>

## AProceduralMeshActor::GetMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.h, строка 62 · prototype

```
UE_API UMaterialInterface * AProceduralMeshActor::GetMaterial()
```

[Разбор связанной реализации](symbols-0822.md#sym-821123)

<a id="sym-821138"></a>

## AProceduralMeshActor::BlitTo

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.h, строка 64 · prototype

```
UE_API void AProceduralMeshActor::BlitTo(UTextureRenderTarget2D * rt,UMaterialInterface * mat)
```

[Разбор связанной реализации](symbols-0822.md#sym-821125)

<a id="sym-821139"></a>

## AProceduralMeshActor::BeginDestroy

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.h, строка 65 · prototype

```
UE_API void AProceduralMeshActor::BeginDestroy()
```

[Разбор связанной реализации](symbols-0822.md#sym-821126)

<a id="sym-821140"></a>

## AProceduralMeshActor::ToggleDebug

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.h, строка 68 · prototype

```
UE_API void AProceduralMeshActor::ToggleDebug(int32 debugType)
```

[Разбор связанной реализации](symbols-0822.md#sym-821119)

<a id="sym-821141"></a>

## AProceduralMeshActor::GetMeshName

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.h, строка 71 · function

```
const FString & AProceduralMeshActor::GetMeshName()
```

Границы Ctags · строки 71–71

```
71 Возвращает _meshName
```

<a id="sym-821142"></a>

## AProceduralMeshActor::SetMeshName

Plugins/TextureGraph/Source/TextureGraphEngine/3D/ProceduralMeshActor.h, строка 74 · function

```
void AProceduralMeshActor::SetMeshName(const FString & name)
```

Выполняет присваивание _meshName из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в _meshName значение name
```

<a id="sym-821143"></a>

## RenderMesh::RenderMesh

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 30 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END RenderMesh::RenderMesh(const MeshLoadInfo loadInfo)
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-821144"></a>

## RenderMesh::RenderMesh

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 34 · function

```
RenderMesh::RenderMesh(RenderMesh * parent,TArray<MeshInfoPtr> meshes,MaterialInfoPtr matInfo)
```

AST · строки 34–60

```
36 Вызывает verify(!_meshes.Num())
38 Записывает в _parentMesh значение parent
40 Вызывает _meshes.Append(meshes)
41 Вызывает _currentMaterials.Add(matInfo)
43 Объявляет — FBox bounds = FBox(Vector3::ZeroVector, Vector3::ZeroVector);
44 Записывает в bounds.Min значение MathUtils::MaxFVector()
45 Записывает в bounds.Max значение MathUtils::MinFVector()
47 Цикл — for (int meshIndex = 0; meshIndex < meshes.Num(); meshIndex++)
49   Объявляет — MeshInfoPtr meshInfo = meshes[meshIndex];
51   Вызывает MathUtils::EncapsulateBound(bounds, meshInfo->CMesh()->bounds)
53 Записывает в _originalBounds значение bounds
55 Если (_parentMesh)
57   Записывает в _originalScale значение _parentMesh->OriginalScale()
58   Записывает в _viewScale значение _parentMesh->ViewScale()
```

<a id="sym-821145"></a>

## RenderMesh::~RenderMesh

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 62 · function

```
RenderMesh::~RenderMesh()
```

AST · строки 62–65

```
63 Пустое тело функции.
```

<a id="sym-821146"></a>

## RenderMesh::PrepareForRendering

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 67 · function

```
void RenderMesh::PrepareForRendering(UWorld * world,FVector scale)
```

AST · строки 67–76

```
69 Если (_parentMesh)
70   Вызывает _parentMesh->SetViewScale(scale)
72 Записывает в _viewScale значение scale
74 Вызывает SpawnActors(world)
75 Вызывает UpdateMeshTransforms()
```

<a id="sym-821147"></a>

## RenderMesh::Clear

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 78 · function

```
void RenderMesh::Clear()
```

AST · строки 78–86

```
80 Вызывает _meshes.Empty()
82 Записывает в _originalBounds.Max значение MathUtils::MinFVector()
83 Записывает в _originalBounds.Min значение MathUtils::MaxFVector()
85 Вызывает RemoveActors()
```

<a id="sym-821148"></a>

## RenderMesh::UpdateMeshTransforms

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 88 · function

```
void RenderMesh::UpdateMeshTransforms()
```

AST · строки 88–96

```
90 Вызывает UpdateBounds()
92 Перебор — for (AActor* actor : _meshActors)
94   Вызывает actor->SetActorScale3D(_viewScale)
```

<a id="sym-821149"></a>

## RenderMesh::UpdateBounds

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 98 · function

```
void RenderMesh::UpdateBounds()
```

AST · строки 98–103

```
100 Записывает в _viewBounds значение FBox::BuildAABB(_originalBounds.GetCenter(), _originalBounds.GetExtent() * ViewScale())
102 Вызывает UE_LOGF(LogMesh, Log, "Current Bounds: %ls", *(_viewBounds.GetSize().ToString()))
```

<a id="sym-821150"></a>

## RenderMesh::SetMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 105 · function

```
void RenderMesh::SetMaterial(UMaterialInterface * mat)
```

AST · строки 105–130

```
107 Записывает в _currentMat значение mat
109 Защищённый блок — try
111   Цикл — for (int i = 0; i < _meshActors.Num();i++)
113     Объявляет — AProceduralMeshActor* actor = Cast<AProceduralMeshActor>(_meshActors[i]);
115     Если (IsValid(actor))
117       Вызывает actor->SetMaterial(_currentMat)
119     Иначе
121       Выходит из ближайшего цикла или switch — break;
126   Обработчик исключения — catch (const std::exception& e)
128     Вызывает UE_LOGF(LogTemp, Warning, "Exception %s", e.what())
```

<a id="sym-821151"></a>

## RenderMesh::SpawnActors

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 132 · function

```
void RenderMesh::SpawnActors(UWorld * world)
```

AST · строки 132–157

```
134 Вызывает UE_LOGF(LogMesh, Log, "Spawning actors")
136 Вызывает _meshActors.Empty()
138 Если (ensure(world))
140   Перебор — for (MeshInfoPtr meshInfo : _meshes)
142     Объявляет — CoreMeshPtr mesh = meshInfo->CMesh();
144     Вызывает UE_LOGF(LogMesh, Log, "Adding mesh section")
145     Вызывает check(IsInGameThread())
146     Объявляет — AProceduralMeshActor* meshActor = world->SpawnActorDeferred<AProceduralMeshActor>(AProceduralMeshActor::StaticClass(), FTransform::Identity);
148     Если (ensure(meshActor))
150       Вызывает meshActor->SetMeshName(*(mesh->name))
151       Вызывает meshActor->SetMeshData(mesh)
152       Вызывает _meshActors.Add(meshActor)
```

<a id="sym-821152"></a>

## RenderMesh::RemoveActors

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 159 · function

```
void RenderMesh::RemoveActors()
```

AST · строки 159–170

```
161 Объявляет — auto world = Util::GetGameWorld();
162 Перебор — for (AActor* actor : _meshActors)
164   Вызывает UE_LOGF(LogMesh, Log, "Removing mesh section")
166   Вызывает actor->Destroy()
169 Вызывает _meshActors.Empty()
```

<a id="sym-821153"></a>

## RenderMesh::Name

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 173 · function

```
FString RenderMesh::Name() const
```

Возвращает результат TEXT с аргументами "PLANE". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает TEXT("PLANE")
```

<a id="sym-821154"></a>

## RenderMesh::GetMaterialName

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 179 · function

```
FString RenderMesh::GetMaterialName()
```

AST с фрагментами · строки 179–189

```
181 Если (!_parentMesh)
183   Возвращает FString("Texture Set 1")
186 Вызывает check(_currentMaterials.Num() > 0)
188 Возвращает _currentMaterials[0]->name
```

<a id="sym-821155"></a>

## RenderMesh::WorldPosTexture

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 191 · function

```
TiledBlobPtr RenderMesh::WorldPosTexture(MixUpdateCyclePtr cycle,int32 targetId,bool singleBlob)
```

AST · строки 191–202

```
193 Если (!WorldPosition())
195   Объявляет — auto preDilatedPos = T_MeshEncodedAsTexture::Create_WorldPos(cycle, targetId);
196   Объявляет — auto dilatedWorldPos = T_MeshDilateUVs::Create(cycle, targetId, preDilatedPos);
197   Записывает в _worldMapsSingleBlob[WorldTextures::Position] значение dilatedWorldPos
198   Записывает в _worldMaps[WorldTextures::Position] значение T_SplitToTiles::Create(cycle, targetId, dilatedWorldPos)
201 Возвращает (singleBlob ? WorldPositionSingleBlob() : WorldPosition())
```

<a id="sym-821156"></a>

## RenderMesh::WorldNormalsTexture

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 204 · function

```
TiledBlobPtr RenderMesh::WorldNormalsTexture(MixUpdateCyclePtr cycle,int32 targetId,bool singleBlob)
```

AST · строки 204–215

```
206 Если (!WorldNormals())
208   Объявляет — auto preDilatedNormals = T_MeshEncodedAsTexture::Create_WorldNormals(cycle, targetId);
209   Объявляет — auto dilatedNormals = T_MeshDilateUVs::Create(cycle, targetId, preDilatedNormals);
210   Записывает в _worldMapsSingleBlob[WorldTextures::Normals] значение dilatedNormals
211   Записывает в _worldMaps[WorldTextures::Normals] значение T_SplitToTiles::Create(cycle, targetId, dilatedNormals)
214 Возвращает (singleBlob ? WorldNormalsSingleBlob() : WorldNormals())
```

<a id="sym-821157"></a>

## RenderMesh::WorldTangentsTexture

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 217 · function

```
TiledBlobPtr RenderMesh::WorldTangentsTexture(MixUpdateCyclePtr cycle,int32 targetId,bool singleBlob)
```

AST · строки 217–228

```
219 Если (!WorldTangents())
221   Объявляет — auto preDilatedTangents = T_MeshEncodedAsTexture::Create_WorldTangents(cycle, targetId);
222   Объявляет — auto dilatedTangents = T_MeshDilateUVs::Create(cycle, targetId, preDilatedTangents);
223   Записывает в _worldMapsSingleBlob[WorldTextures::Tangents] значение dilatedTangents
224   Записывает в _worldMaps[WorldTextures::Tangents] значение T_SplitToTiles::Create(cycle, targetId, dilatedTangents)
227 Возвращает (singleBlob ? WorldTangentsSingleBlob() : WorldTangents())
```

<a id="sym-821158"></a>

## RenderMesh::WorldUVMaskTexture

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 230 · function

```
TiledBlobPtr RenderMesh::WorldUVMaskTexture(MixUpdateCyclePtr cycle,int32 targetId,bool singleBlob)
```

AST · строки 230–240

```
232 Если (!WorldUVMask())
234   Объявляет — auto uvMask = T_MeshEncodedAsTexture::Create_WorldUVMask(cycle, targetId);
235   Записывает в _worldMapsSingleBlob[WorldTextures::UVMask] значение uvMask
236   Записывает в _worldMaps[WorldTextures::UVMask] значение T_SplitToTiles::Create(cycle, targetId, uvMask)
239 Возвращает (singleBlob ? WorldUVMaskSingleBlob() : WorldUVMask())
```

<a id="sym-821159"></a>

## RenderMesh::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 242 · function

```
CHashPtr RenderMesh::Hash() const
```

AST · строки 242–258

```
244 Если (_hash)
245   Возвращает _hash
247 Вызывает check(IsInGameThread())
249 Вызывает check(_meshes.Num() > 0)
251 Объявляет — CHashPtrVec hashes(_meshes.Num());
253 Цикл — for (size_t mi = 0; mi < _meshes.Num(); mi++)
254   Записывает в hashes[mi] значение _meshes[mi]->Hash()
256 Записывает в _hash значение CHash::ConstructFromSources(hashes)
257 Возвращает _hash
```

<a id="sym-821160"></a>

## RenderMesh::LocalToWorldMatrix

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 260 · function

```
FMatrix RenderMesh::LocalToWorldMatrix() const
```

AST · строки 260–263

```
262 Возвращает _meshActors[0]->ActorToWorld().ToMatrixWithScale()
```

<a id="sym-821161"></a>

## RenderMesh::Init_PSO

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 265 · function

```
void RenderMesh::Init_PSO(FGraphicsPipelineStateInitializer & pso) const
```

AST · строки 265–269

```
267 Записывает в pso.BoundShaderState.VertexDeclarationRHI значение g_coreMeshVertexDecl.RHI_Decl()
268 Записывает в pso.PrimitiveType значение PT_TriangleList
```

<a id="sym-821162"></a>

## RenderMesh::Render_Now

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 271 · function

```
void RenderMesh::Render_Now(FRHICommandList & RHICmdList,int32 targetId) const
```

AST · строки 271–335

```
276 Цикл — for (int32 mi = 0; mi < _meshes.Num(); mi++)
278   Объявляет — CoreMeshPtr cmesh = _meshes[mi]->CMesh();
280   Объявляет — size_t numVertices = cmesh->vertices.Num();
281   Объявляет — size_t numIndices = cmesh->triangles.Num();
282   Вызывает check(numIndices % 3 == 0)
283   Объявляет — size_t numTris = numIndices / 3;
286   Объявляет — size_t vertexSize = sizeof(CoreMeshVertex);
288   Объявляет — static const size_t maxVertices = 16 * 1024;
289   Объявляет — size_t maxChunks = numVertices / maxVertices;
291   Объявляет — TArray<CoreMeshVertex> vertices;
292   Вызывает vertices.SetNumUninitialized(numVertices)
294   Цикл — for (size_t vi = 0; vi < numVertices; vi++)
296     Объявляет — CoreMeshVertex& vertex = vertices[vi];
297     Записывает в vertex.position значение FVector3f(cmesh->vertices[vi].X, cmesh->vertices[vi].Y, cmesh->vertices[vi].Z)
298     Записывает в vertex.uv значение FVector2f(cmesh->uvs[vi].X, cmesh->uvs[vi].Y)
299     Записывает в vertex.normal значение FVector3f(cmesh->normals[vi].X, cmesh->normals[vi].Y, cmesh->normals[vi].Z)
301     Объявляет — const auto& t = cmesh->tangents[vi];
302     Записывает в vertex.tangent значение FVector4f(t.TangentX.X, t.TangentX.Y, t.TangentX.Z, t.bFlipTangentY ? -1.0f : 1.0f)
304     Объявляет — FColor color;
306     Если (cmesh->vertexColors.Num())
308       Записывает в color значение cmesh->vertexColors[vi].ToFColor(false)
310     Иначе
312       Записывает в color значение FColor::Black
315     Записывает в vertex.color значение FVector4f(color.R, color.G, color.B, color.A)
318   Объявляет — TArray<uint32> indices;
319   Вызывает indices.SetNumUninitialized(numIndices)
321   Цикл — for (size_t ii = 0; ii < numIndices; ii++)
323     Записывает в indices[ii] значение cmesh->triangles[ii]
326   Объявляет — FBufferRHIRef vertexBuffer = UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("RenderMesh_VB"), EBufferUsageFlags::Static, MakeConstArrayView(vertices));
327   Объявляет — FBufferRHIRef indexBuffer = UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("RenderMesh_IB"), EBufferUsageFlags::Static, MakeConstArrayView(indices));
329   Вызывает RHICmdList.SetStreamSource(0, vertexBuffer, 0)
330   Вызывает RHICmdList.DrawIndexedPrimitive(indexBuffer, 0, 0, numVertices, 0, numTris, 1)
332   Вызывает vertexBuffer.SafeRelease()
333   Вызывает indexBuffer.SafeRelease()
```

<a id="sym-821163"></a>

## RenderMesh::AddMaterialInfo

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 342 · function

```
void RenderMesh::AddMaterialInfo(int32 id,FString & matName)
```

AST · строки 342–353

```
345 Если (id < _originalMaterials.Num())
346   Выбрасывает исключение — throw std::runtime_error("Material ID already added");
348 Объявляет — MaterialInfoPtr matInfo = std::make_shared<MaterialInfo>();
349 Записывает в matInfo->id значение id
350 Записывает в matInfo->name значение matName
352 Вызывает _originalMaterials.Add(matInfo)
```

<a id="sym-821164"></a>

## RenderMesh::DrawBounds

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 355 · function

```
void RenderMesh::DrawBounds(UWorld * world)
```

AST · строки 355–364

```
357 Ветка препроцессора — #if WITH_EDITOR
359   Вызывает UE_LOGF(LogMesh, Log, "MeshName : %ls : MeshCenter : %ls : Mesh Extents : %ls : Min : %ls : Max : %ls", *GetMaterialName(), *_originalBounds.GetCenter().ToString(),*_originalBounds.GetExtent().ToString(), *_originalBounds.Min.ToString(), *_originalBounds.Max.ToString())
361   Объявляет — FColor color = _parentMesh != nullptr ? FColor::Red : FColor::Green;
362   Вызывает DrawDebugBox(world, _originalBounds.GetCenter(), _originalBounds.GetExtent(),FQuat::Identity,color,false,0.5f, 0, 2)
```

<a id="sym-821165"></a>

## RenderMesh::Create

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.cpp, строка 366 · function

```
RenderMeshPtr RenderMesh::Create(const MeshLoadInfo _loadInfo)
```

AST · строки 366–383

```
368 Объявляет — MeshType meshType = _loadInfo.meshType;
369 Если (meshType==MeshType::Plane)
371   Возвращает std::make_shared<RenderMesh_Procedural>(_loadInfo)
377 Иначе
379   Вызывает UE_LOGF(LogMesh, Log, "MeshAsset : Unkown mesh type %i", int(meshType))
380   Выбрасывает исключение — throw std::make_exception_ptr(std::runtime_error("MeshAsset : MeshType is not handled yet"));
```

<a id="sym-821166"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 79 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMesh,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-821167"></a>

## RenderMesh::AddMaterialInfo

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 112 · prototype

```
UE_API void RenderMesh::AddMaterialInfo(int32 id,FString & matName)
```

[Разбор связанной реализации](symbols-0822.md#sym-821163)

<a id="sym-821168"></a>

## RenderMesh::SpawnActors

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 113 · prototype

```
UE_API void RenderMesh::SpawnActors(UWorld * world)
```

[Разбор связанной реализации](symbols-0822.md#sym-821151)

<a id="sym-821169"></a>

## RenderMesh::UpdateMeshTransforms

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 114 · prototype

```
UE_API void RenderMesh::UpdateMeshTransforms()
```

[Разбор связанной реализации](symbols-0822.md#sym-821148)

<a id="sym-821170"></a>

## RenderMesh::UpdateBounds

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 115 · prototype

```
UE_API void RenderMesh::UpdateBounds()
```

[Разбор связанной реализации](symbols-0822.md#sym-821149)

<a id="sym-821171"></a>

## RenderMesh::LoadInternal

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 117 · prototype

```
void RenderMesh::LoadInternal()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-821172"></a>

## RenderMesh::RenderMesh

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 119 · prototype

```
RenderMesh::RenderMesh()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-821173"></a>

## RenderMesh::RenderMesh

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 120 · prototype

```
UE_API RenderMesh::RenderMesh(const MeshLoadInfo loadInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-821174"></a>

## RenderMesh::RenderMesh

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 121 · prototype

```
UE_API RenderMesh::RenderMesh(RenderMesh * parent,TArray<MeshInfoPtr> mesh,MaterialInfoPtr matInfo)
```

[Разбор связанной реализации](symbols-0822.md#sym-821144)

<a id="sym-821175"></a>

## RenderMesh::~RenderMesh

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 123 · prototype

```
UE_API RenderMesh::~RenderMesh()
```

[Разбор связанной реализации](symbols-0822.md#sym-821145)

<a id="sym-821176"></a>

## RenderMesh::PrepareForRendering

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 125 · prototype

```
UE_API void RenderMesh::PrepareForRendering(UWorld * world,FVector scale)
```

[Разбор связанной реализации](symbols-0822.md#sym-821146)

<a id="sym-821177"></a>

## RenderMesh::DrawBounds

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 127 · prototype

```
UE_API void RenderMesh::DrawBounds(UWorld * world)
```

[Разбор связанной реализации](symbols-0822.md#sym-821164)

<a id="sym-821178"></a>

## RenderMesh::SetMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 128 · prototype

```
UE_API void RenderMesh::SetMaterial(UMaterialInterface * material)
```

[Разбор связанной реализации](symbols-0822.md#sym-821150)

<a id="sym-821179"></a>

## RenderMesh::Load

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 129 · prototype

```
AsyncActionResultPtr RenderMesh::Load()
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-821180"></a>

## RenderMesh::GetMaterialName

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 130 · prototype

```
UE_API FString RenderMesh::GetMaterialName()
```

[Разбор связанной реализации](symbols-0822.md#sym-821154)

<a id="sym-821181"></a>

## RenderMesh::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 132 · prototype

```
UE_API CHashPtr RenderMesh::Hash() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821159)

<a id="sym-821182"></a>

## RenderMesh::LocalToWorldMatrix

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 133 · prototype

```
UE_API FMatrix RenderMesh::LocalToWorldMatrix() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821160)

<a id="sym-821183"></a>

## RenderMesh::RemoveActors

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 134 · prototype

```
UE_API void RenderMesh::RemoveActors()
```

[Разбор связанной реализации](symbols-0822.md#sym-821152)

<a id="sym-821184"></a>

## RenderMesh::Render_Now

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 135 · prototype

```
UE_API void RenderMesh::Render_Now(FRHICommandList & rhi,int32 targetId) const
```

[Разбор связанной реализации](symbols-0822.md#sym-821162)

<a id="sym-821185"></a>

## RenderMesh::Init_PSO

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 136 · prototype

```
UE_API void RenderMesh::Init_PSO(FGraphicsPipelineStateInitializer & pso) const
```

[Разбор связанной реализации](symbols-0822.md#sym-821161)

<a id="sym-821186"></a>

## RenderMesh::WorldPosTexture

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 138 · prototype

```
UE_API TiledBlobPtr RenderMesh::WorldPosTexture(MixUpdateCyclePtr cycle,int32 targetId,bool singleBLob=false)
```

[Разбор связанной реализации](symbols-0822.md#sym-821155)

<a id="sym-821187"></a>

## RenderMesh::WorldNormalsTexture

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 139 · prototype

```
UE_API TiledBlobPtr RenderMesh::WorldNormalsTexture(MixUpdateCyclePtr cycle,int32 targetId,bool singleBLob=false)
```

[Разбор связанной реализации](symbols-0822.md#sym-821156)

<a id="sym-821188"></a>

## RenderMesh::WorldTangentsTexture

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 140 · prototype

```
UE_API TiledBlobPtr RenderMesh::WorldTangentsTexture(MixUpdateCyclePtr cycle,int32 targetId,bool singleBLob=false)
```

[Разбор связанной реализации](symbols-0822.md#sym-821157)

<a id="sym-821189"></a>

## RenderMesh::WorldUVMaskTexture

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 141 · prototype

```
UE_API TiledBlobPtr RenderMesh::WorldUVMaskTexture(MixUpdateCyclePtr cycle,int32 targetId,bool singleBLob=false)
```

[Разбор связанной реализации](symbols-0822.md#sym-821158)

<a id="sym-821190"></a>

## RenderMesh::Name

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 143 · prototype

```
UE_API FString RenderMesh::Name() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821153)

<a id="sym-821191"></a>

## RenderMesh::Clear

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 144 · prototype

```
UE_API void RenderMesh::Clear()
```

[Разбор связанной реализации](symbols-0822.md#sym-821147)

<a id="sym-821192"></a>

## RenderMesh::ContainsWorldTexture

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 146 · function

```
bool RenderMesh::ContainsWorldTexture(WorldTextures texture)
```

AST · строки 146–146

```
146 Возвращает _worldMaps[texture] != nullptr
```

<a id="sym-821193"></a>

## RenderMesh::ContainsWorldNormals

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 147 · function

```
bool RenderMesh::ContainsWorldNormals()
```

AST · строки 147–147

```
147 Возвращает _worldMaps[WorldTextures::Normals] != nullptr
```

<a id="sym-821194"></a>

## RenderMesh::ContainsWorldTangents

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 148 · function

```
bool RenderMesh::ContainsWorldTangents()
```

AST · строки 148–148

```
148 Возвращает _worldMaps[WorldTextures::Tangents] != nullptr
```

<a id="sym-821195"></a>

## RenderMesh::ContainsWorldPosition

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 149 · function

```
bool RenderMesh::ContainsWorldPosition()
```

AST · строки 149–149

```
149 Возвращает _worldMaps[WorldTextures::Position] != nullptr
```

<a id="sym-821196"></a>

## RenderMesh::ContainsWorldUVMask

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 150 · function

```
bool RenderMesh::ContainsWorldUVMask()
```

AST · строки 150–150

```
150 Возвращает _worldMaps[WorldTextures::UVMask] != nullptr
```

<a id="sym-821197"></a>

## RenderMesh::WorldTexture

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 152 · function

```
TiledBlobPtr RenderMesh::WorldTexture(WorldTextures texture)
```

Возвращает результат индексирования _worldMaps значением texture. Проверка допустимости индекса внутри оператора [] зависит от типа _worldMaps.

AST · строки 152–152

```
152 Возвращает _worldMaps[texture]
```

<a id="sym-821198"></a>

## RenderMesh::WorldNormals

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 153 · function

```
TiledBlobPtr RenderMesh::WorldNormals()
```

Возвращает результат индексирования _worldMaps значением WorldTextures::Normals. Проверка допустимости индекса внутри оператора [] зависит от типа _worldMaps.

AST · строки 153–153

```
153 Возвращает _worldMaps[WorldTextures::Normals]
```

<a id="sym-821199"></a>

## RenderMesh::WorldTangents

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 154 · function

```
TiledBlobPtr RenderMesh::WorldTangents()
```

Возвращает результат индексирования _worldMaps значением WorldTextures::Tangents. Проверка допустимости индекса внутри оператора [] зависит от типа _worldMaps.

AST · строки 154–154

```
154 Возвращает _worldMaps[WorldTextures::Tangents]
```

<a id="sym-821200"></a>

## RenderMesh::WorldPosition

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 155 · function

```
TiledBlobPtr RenderMesh::WorldPosition()
```

Возвращает результат индексирования _worldMaps значением WorldTextures::Position. Проверка допустимости индекса внутри оператора [] зависит от типа _worldMaps.

AST · строки 155–155

```
155 Возвращает _worldMaps[WorldTextures::Position]
```

<a id="sym-821201"></a>

## RenderMesh::WorldUVMask

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 156 · function

```
TiledBlobPtr RenderMesh::WorldUVMask()
```

Возвращает результат индексирования _worldMaps значением WorldTextures::UVMask. Проверка допустимости индекса внутри оператора [] зависит от типа _worldMaps.

AST · строки 156–156

```
156 Возвращает _worldMaps[WorldTextures::UVMask]
```

<a id="sym-821202"></a>

## RenderMesh::WorldTextureSingleBlob

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 158 · function

```
TiledBlobPtr RenderMesh::WorldTextureSingleBlob(WorldTextures texture)
```

Возвращает результат индексирования _worldMapsSingleBlob значением texture. Проверка допустимости индекса внутри оператора [] зависит от типа _worldMapsSingleBlob.

AST · строки 158–158

```
158 Возвращает _worldMapsSingleBlob[texture]
```

<a id="sym-821203"></a>

## RenderMesh::WorldNormalsSingleBlob

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 159 · function

```
TiledBlobPtr RenderMesh::WorldNormalsSingleBlob()
```

Возвращает результат индексирования _worldMapsSingleBlob значением WorldTextures::Normals. Проверка допустимости индекса внутри оператора [] зависит от типа _worldMapsSingleBlob.

AST · строки 159–159

```
159 Возвращает _worldMapsSingleBlob[WorldTextures::Normals]
```

<a id="sym-821204"></a>

## RenderMesh::WorldTangentsSingleBlob

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 160 · function

```
TiledBlobPtr RenderMesh::WorldTangentsSingleBlob()
```

Возвращает результат индексирования _worldMapsSingleBlob значением WorldTextures::Tangents. Проверка допустимости индекса внутри оператора [] зависит от типа _worldMapsSingleBlob.

AST · строки 160–160

```
160 Возвращает _worldMapsSingleBlob[WorldTextures::Tangents]
```

<a id="sym-821205"></a>

## RenderMesh::WorldPositionSingleBlob

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 161 · function

```
TiledBlobPtr RenderMesh::WorldPositionSingleBlob()
```

Возвращает результат индексирования _worldMapsSingleBlob значением WorldTextures::Position. Проверка допустимости индекса внутри оператора [] зависит от типа _worldMapsSingleBlob.

AST · строки 161–161

```
161 Возвращает _worldMapsSingleBlob[WorldTextures::Position]
```

<a id="sym-821206"></a>

## RenderMesh::WorldUVMaskSingleBlob

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 162 · function

```
TiledBlobPtr RenderMesh::WorldUVMaskSingleBlob()
```

Возвращает результат индексирования _worldMapsSingleBlob значением WorldTextures::UVMask. Проверка допустимости индекса внутри оператора [] зависит от типа _worldMapsSingleBlob.

AST · строки 162–162

```
162 Возвращает _worldMapsSingleBlob[WorldTextures::UVMask]
```

<a id="sym-821207"></a>

## RenderMesh::ViewScale

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 167 · function

```
const FVector & RenderMesh::ViewScale()
```

Границы Ctags · строки 167–167

```
167 Возвращает (_parentMesh == nullptr) ? _viewScale : _parentMesh->ViewScale()
```

<a id="sym-821208"></a>

## RenderMesh::OriginalScale

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 168 · function

```
const FVector & RenderMesh::OriginalScale()
```

Границы Ctags · строки 168–168

```
168 Возвращает (_parentMesh == nullptr) ? _originalScale : _parentMesh->OriginalScale()
```

<a id="sym-821209"></a>

## RenderMesh::InvOriginalBoundsDiameter

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 169 · function

```
const FVector RenderMesh::InvOriginalBoundsDiameter()
```

AST · строки 169–169

```
169 Возвращает FVector(1.0f / _originalBounds.GetSize().X, 1.0f / _originalBounds.GetSize().Y, 1.0f / _originalBounds.GetSize().Z)
```

<a id="sym-821210"></a>

## RenderMesh::OriginalBounds

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 170 · function

```
const FBox & RenderMesh::OriginalBounds()
```

Границы Ctags · строки 170–170

```
170 Возвращает _originalBounds
```

<a id="sym-821211"></a>

## RenderMesh::SetViewScale

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 171 · function

```
void RenderMesh::SetViewScale(FVector scale)
```

Выполняет присваивание _viewScale из scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 171–171

```
171 Записывает в _viewScale значение scale
```

<a id="sym-821212"></a>

## RenderMesh::GetMeshSplitType

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 172 · function

```
const MeshSplitType RenderMesh::GetMeshSplitType()
```

AST · строки 172–172

```
172 Возвращает _meshSplitType
```

<a id="sym-821213"></a>

## RenderMesh::Meshes

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 174 · function

```
TArray<MeshInfoPtr> & RenderMesh::Meshes()
```

Границы Ctags · строки 174–174

```
174 Возвращает _meshes
```

<a id="sym-821214"></a>

## RenderMesh::Meshes

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 175 · function

```
const TArray<MeshInfoPtr> & RenderMesh::Meshes() const
```

Границы Ctags · строки 175–175

```
175 Возвращает _meshes
```

<a id="sym-821215"></a>

## RenderMesh::OriginalMaterials

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 177 · function

```
const TArray<MaterialInfoPtr> & RenderMesh::OriginalMaterials() const
```

Границы Ctags · строки 177–177

```
177 Возвращает _originalMaterials
```

<a id="sym-821216"></a>

## RenderMesh::CurrentMaterials

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 179 · function

```
const TArray<MaterialInfoPtr> & RenderMesh::CurrentMaterials() const
```

Границы Ctags · строки 179–179

```
179 Возвращает _currentMaterials
```

<a id="sym-821217"></a>

## RenderMesh::Actors

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 181 · function

```
TArray<AActor * > & RenderMesh::Actors()
```

Границы Ctags · строки 181–181

```
181 Возвращает _meshActors
```

<a id="sym-821218"></a>

## RenderMesh::Actors

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 182 · function

```
const TArray<AActor * > & RenderMesh::Actors() const
```

Границы Ctags · строки 182–182

```
182 Возвращает _meshActors
```

<a id="sym-821219"></a>

## RenderMesh::IsPlane

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 183 · function

```
bool RenderMesh::IsPlane()
```

AST · строки 183–183

```
183 Возвращает _isPlane
```

<a id="sym-821220"></a>

## RenderMesh::Create

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh.h, строка 188 · prototype

```
UE_API RenderMeshPtr RenderMesh::Create(const MeshLoadInfo _loadInfo)
```

[Разбор связанной реализации](symbols-0822.md#sym-821165)

Комментарий исходника

```

Static Methods
```

<a id="sym-821221"></a>

## RenderMesh_Editor::RenderMesh_Editor

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Editor.cpp, строка 11 · function

```
RenderMesh_Editor::RenderMesh_Editor()
```

Выполняет присваивание _isPlane из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11–14

```
13 Записывает в _isPlane значение false
```

<a id="sym-821222"></a>

## RenderMesh_Editor::RenderMesh_Editor

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Editor.cpp, строка 16 · function

```
RenderMesh_Editor::RenderMesh_Editor(RenderMesh * parent,TArray<MeshInfoPtr> meshes,MaterialInfoPtr matInfo)
```

AST · строки 16–19

```
16 Инициализирует — : RenderMesh(parent, meshes, matInfo)
17 Пустое тело функции.
```

<a id="sym-821223"></a>

## RenderMesh_Editor::RenderMesh_Editor

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Editor.cpp, строка 21 · function

```
RenderMesh_Editor::RenderMesh_Editor(UStaticMeshComponent * staticMeshComponent,UWorld * world)
```

AST · строки 21–26

```
23 Записывает в World значение world
24 Если (staticMeshComponent)
25   Вызывает MeshComponents.Add(staticMeshComponent)
```

<a id="sym-821224"></a>

## RenderMesh_Editor::PrepareForRendering

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Editor.cpp, строка 28 · function

```
void RenderMesh_Editor::PrepareForRendering(UWorld * world,FVector scale)
```

AST · строки 28–34

```
30 Если (_parentMesh)
31   Вызывает _parentMesh->SetViewScale(scale)
33 Записывает в _viewScale значение scale
```

<a id="sym-821225"></a>

## RenderMesh_Editor::Load

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Editor.cpp, строка 36 · function

```
AsyncActionResultPtr RenderMesh_Editor::Load()
```

AST · строки 36–60

```
39 Записывает в _meshSplitType значение MeshSplitType::Single
42 Если (MeshComponents.Num() <= 0)
43   Возвращает cti::make_ready_continuable(std::make_shared<ActionResult>())
45 Возвращает cti::make_continuable<ActionResultPtr>([this](auto&& promise) { AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, promise = std::forward<decltype(promise)>(promise)]() mutable { try { LoadInternal(); promise.set_value(std::make_shared<ActionResult>()); } catch (cti::exception_t ex) { promise.set_exception(ex); } }); })
```

<a id="sym-821226"></a>

## RenderMesh_Editor::Load::__anon79596e7a0102

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Editor.cpp, строка 46 · function

```
RenderMesh_Editor::Load::__anon79596e7a0102(auto&& promise)
```

Лямбда AST · строки 46–59

```
45 Захват лямбды — [this]
47 Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, promise = std::forward<decltype(promise)>(promise)]() mutable { try { LoadInternal(); promise.set_value(std::make_shared<ActionResult>()); } catch (cti::exception_t ex) { promise.set_exception(ex); } })
```

<a id="sym-821227"></a>

## RenderMesh_Editor::Load::__anon79596e7a0102::__anon79596e7a0202

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Editor.cpp, строка 48 · function

```
RenderMesh_Editor::Load::__anon79596e7a0102::__anon79596e7a0202()
```

Лямбда AST · строки 48–58

```
47 Захват лямбды — [this, promise = std::forward<decltype(promise)>(promise)]
49 Защищённый блок — try
51   Вызывает LoadInternal()
52   Вызывает promise.set_value(std::make_shared<ActionResult>())
54   Обработчик исключения — catch (cti::exception_t ex)
56     Вызывает promise.set_exception(ex)
```

<a id="sym-821228"></a>

## RenderMesh_Editor::SetMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Editor.cpp, строка 62 · function

```
void RenderMesh_Editor::SetMaterial(UMaterialInterface * material)
```

AST · строки 62–73

```
64 Цикл — for (int MeshIndex = 0; MeshIndex < MeshComponents.Num(); MeshIndex++)
66   Объявляет — UStaticMeshComponent* MeshComponent = MeshComponents[MeshIndex];
67   Если (MeshComponent->IsValidLowLevel())
69     Объявляет — MeshInfoPtr MeshInfo = _meshes[MeshIndex];
70     Вызывает MeshComponent->SetMaterial(MeshInfo->GetMaterialIndex(), material)
```

<a id="sym-821229"></a>

## RenderMesh_Editor::LoadInternal

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Editor.cpp, строка 75 · function

```
void RenderMesh_Editor::LoadInternal()
```

AST · строки 75–81

```
77 Перебор — for (UStaticMeshComponent* MeshComponent : MeshComponents)
79   Вызывает LoadSingleMeshComponent(*MeshComponent)
```

<a id="sym-821230"></a>

## RenderMesh_Editor::LoadSingleMeshComponent

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Editor.cpp, строка 82 · function

```
void RenderMesh_Editor::LoadSingleMeshComponent(const UStaticMeshComponent & MeshComponent)
```

AST · строки 82–140

```
84 Объявляет — UStaticMesh* StaticMesh = MeshComponent.GetStaticMesh();
87 Записывает в StaticMesh->bAllowCPUAccess значение true
89 Объявляет — const int32 LODindex = 0;
90 Объявляет — int32 numSections = StaticMesh->GetNumSections(LODindex);
93 Если (!StaticMesh->GetRenderData())
94   Завершает вызов без значения
97 Если (!StaticMesh->GetRenderData()->LODResources.IsValidIndex(LODindex))
98   Завершает вызов без значения
102 Цикл — for (int32 materialIndex = 0; materialIndex < MeshComponent.GetNumMaterials(); ++materialIndex)
104   Объявляет — UMaterialInterface* MaterialInterface = MeshComponent.GetMaterial(materialIndex);
105   Если (MaterialInterface)
107     Объявляет — FString MatName;
108     Вызывает MaterialInterface->GetName(MatName)
109     Вызывает AddMaterialInfo(materialIndex, MatName)
112 Вызывает _currentMaterials.Empty()
113 Вызывает _currentMaterials.Append(_originalMaterials)
115 Объявляет — TArray<FVector> Vertices;
116 Объявляет — TArray<int32> Triangles;
117 Объявляет — TArray<FVector> Normals;
118 Объявляет — TArray<FVector2D> UVs;
119 Объявляет — TArray<FProcMeshTangent> Tangents;
121 Вызывает _originalBounds.Init()
123 Цикл — for (int32 sectionIndex = 0; sectionIndex < numSections; sectionIndex++)
125   Объявляет — CoreMesh* cmesh = new CoreMesh();
126   Объявляет — CoreMeshPtr cmeshPtr = CoreMeshPtr(cmesh);
127   Объявляет — MeshInfoPtr MeshInfo = std::make_shared<::MeshInfo>(cmeshPtr);
129   Записывает в cmesh->bounds значение StaticMesh->GetBoundingBox()
130   Вызывает MeshComponent.GetName(cmesh->name)
132   Объявляет — FMeshSectionInfo sectionInfo = StaticMesh->GetSectionInfoMap().Get(LODindex, sectionIndex);
133   Вызывает UKismetProceduralMeshLibrary::GetSectionFromStaticMesh(StaticMesh, LODindex, sectionIndex, cmesh->vertices, cmesh->triangles, cmesh->normals, cmesh->uvs, cmesh->tangents)
134   Записывает в cmesh->materialIndex значение sectionInfo.MaterialIndex
136   Вызывает MathUtils::EncapsulateBound(_originalBounds, cmeshPtr->bounds)
138   Вызывает _meshes.Add(MeshInfo)
```

<a id="sym-821231"></a>

## RenderMesh_Editor::LoadInternal

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Editor.h, строка 16 · prototype

```
void RenderMesh_Editor::LoadInternal()
```

[Разбор связанной реализации](symbols-0822.md#sym-821229)

<a id="sym-821232"></a>

## RenderMesh_Editor::LoadSingleMeshComponent

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Editor.h, строка 17 · prototype

```
void RenderMesh_Editor::LoadSingleMeshComponent(const UStaticMeshComponent & mesh)
```

[Разбор связанной реализации](symbols-0822.md#sym-821230)

<a id="sym-821233"></a>

## RenderMesh_Editor::RenderMesh_Editor

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Editor.h, строка 20 · prototype

```
RenderMesh_Editor::RenderMesh_Editor()
```

[Разбор связанной реализации](symbols-0822.md#sym-821221)

<a id="sym-821234"></a>

## RenderMesh_Editor::RenderMesh_Editor

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Editor.h, строка 21 · prototype

```
RenderMesh_Editor::RenderMesh_Editor(RenderMesh * parent,TArray<MeshInfoPtr> meshes,MaterialInfoPtr matInfo)
```

[Разбор связанной реализации](symbols-0822.md#sym-821222)

<a id="sym-821235"></a>

## RenderMesh_Editor::RenderMesh_Editor

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Editor.h, строка 22 · prototype

```
RenderMesh_Editor::RenderMesh_Editor(UStaticMeshComponent * staticMeshComponent,UWorld * world)
```

[Разбор связанной реализации](symbols-0822.md#sym-821223)

<a id="sym-821236"></a>

## RenderMesh_Editor::GetMeshComponents

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Editor.h, строка 24 · function

```
TArray<UStaticMeshComponent * > RenderMesh_Editor::GetMeshComponents()
```

AST · строки 24–24

```
24 Возвращает MeshComponents
```

<a id="sym-821237"></a>

## RenderMesh_Editor::Load

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Editor.h, строка 25 · prototype

```
AsyncActionResultPtr RenderMesh_Editor::Load()
```

[Разбор связанной реализации](symbols-0822.md#sym-821225)

<a id="sym-821238"></a>

## RenderMesh_Editor::LocalToWorldMatrix

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Editor.h, строка 26 · function

```
FMatrix RenderMesh_Editor::LocalToWorldMatrix() const
```

AST · строки 26–26

```
26 Возвращает MeshComponents[0]->GetComponentTransform().ToMatrixWithScale()
```

<a id="sym-821239"></a>

## RenderMesh_Editor::PrepareForRendering

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Editor.h, строка 27 · prototype

```
void RenderMesh_Editor::PrepareForRendering(UWorld * world,FVector scale)
```

[Разбор связанной реализации](symbols-0822.md#sym-821224)

<a id="sym-821240"></a>

## RenderMesh_Editor::SetMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Editor.h, строка 28 · prototype

```
void RenderMesh_Editor::SetMaterial(UMaterialInterface * material)
```

[Разбор связанной реализации](symbols-0822.md#sym-821228)

<a id="sym-821241"></a>

## RenderMesh_EditorScene::RenderMesh_EditorScene

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_EditorScene.cpp, строка 8 · function

```
RenderMesh_EditorScene::RenderMesh_EditorScene()
```

Выполняет присваивание _isPlane из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8–11

```
10 Записывает в _isPlane значение false
```

<a id="sym-821242"></a>

## RenderMesh_EditorScene::RenderMesh_EditorScene

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_EditorScene.cpp, строка 13 · function

```
RenderMesh_EditorScene::RenderMesh_EditorScene(RenderMesh * parent,TArray<MeshInfoPtr> meshes,MaterialInfoPtr matInfo)
```

AST · строки 13–16

```
13 Инициализирует — : RenderMesh_Editor(parent, meshes, matInfo)
14 Пустое тело функции.
```

<a id="sym-821243"></a>

## RenderMesh_EditorScene::RenderMesh_EditorScene

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_EditorScene.cpp, строка 18 · function

```
RenderMesh_EditorScene::RenderMesh_EditorScene(AActor * actor)
```

AST · строки 18–22

```
18 Инициализирует — : MeshActor(actor)
21 Вызывает MeshActor->GetComponents<UStaticMeshComponent>(MeshComponents)
```

<a id="sym-821244"></a>

## RenderMesh_EditorScene::PrepareForRendering

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_EditorScene.cpp, строка 24 · function

```
void RenderMesh_EditorScene::PrepareForRendering(UWorld * world,FVector scale)
```

AST · строки 24–32

```
26 Если (_parentMesh)
27   Вызывает _parentMesh->SetViewScale(scale)
29 Записывает в _viewScale значение scale
31 Вызывает UpdateMeshTransforms()
```

<a id="sym-821245"></a>

## RenderMesh_EditorScene::Load

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_EditorScene.cpp, строка 33 · function

```
AsyncActionResultPtr RenderMesh_EditorScene::Load()
```

AST · строки 33–65

```
36 Записывает в _meshSplitType значение MeshSplitType::Single
38 Если (MeshComponents.Num() == 0)
40   Вызывает MeshActor->GetComponents<UStaticMeshComponent>(MeshComponents)
43 Если (GetMeshComponents().Num() <= 0)
44   Возвращает cti::make_exceptional_continuable<ActionResultPtr>(std::make_exception_ptr(std::runtime_error("No mesh components found on actor")))
47 Возвращает cti::make_continuable<ActionResultPtr>([this](auto&& promise) { Util::OnGameThread([this, promise = std::forward<decltype(promise)>(promise)]() mutable { try { LoadInternal(); promise.set_value(ActionResultPtr(new ActionResult(nullptr))); _meshActors.Add(MeshActor); } catch (std::exception_ptr ex) { promise.set_exception(ex); } }); })
```

<a id="sym-821246"></a>

## RenderMesh_EditorScene::Load::__anon76d38aa80102

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_EditorScene.cpp, строка 48 · function

```
RenderMesh_EditorScene::Load::__anon76d38aa80102(auto&& promise)
```

Лямбда AST · строки 48–62

```
47 Захват лямбды — [this]
49 Вызывает Util::OnGameThread([this, promise = std::forward<decltype(promise)>(promise)]() mutable { try { LoadInternal(); promise.set_value(ActionResultPtr(new ActionResult(nullptr))); _meshActors.Add(MeshActor); } catch (std::exception_ptr ex) { promise.set_exception(ex); } })
```

<a id="sym-821247"></a>

## RenderMesh_EditorScene::Load::__anon76d38aa80102::__anon76d38aa80202

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_EditorScene.cpp, строка 50 · function

```
RenderMesh_EditorScene::Load::__anon76d38aa80102::__anon76d38aa80202()
```

Лямбда AST · строки 50–61

```
49 Захват лямбды — [this, promise = std::forward<decltype(promise)>(promise)]
51 Защищённый блок — try
53   Вызывает LoadInternal()
54   Вызывает promise.set_value(ActionResultPtr(new ActionResult(nullptr)))
55   Вызывает _meshActors.Add(MeshActor)
57   Обработчик исключения — catch (std::exception_ptr ex)
59     Вызывает promise.set_exception(ex)
```

<a id="sym-821248"></a>

## RenderMesh_EditorScene::RemoveActors

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_EditorScene.cpp, строка 67 · function

```
void RenderMesh_EditorScene::RemoveActors()
```

AST · строки 67–70

```
68 Пустое тело функции.
```

<a id="sym-821249"></a>

## RenderMesh_EditorScene::RenderMesh_EditorScene

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_EditorScene.h, строка 15 · prototype

```
RenderMesh_EditorScene::RenderMesh_EditorScene()
```

[Разбор связанной реализации](symbols-0822.md#sym-821241)

<a id="sym-821250"></a>

## RenderMesh_EditorScene::RenderMesh_EditorScene

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_EditorScene.h, строка 16 · prototype

```
RenderMesh_EditorScene::RenderMesh_EditorScene(AActor * actor)
```

[Разбор связанной реализации](symbols-0822.md#sym-821243)

<a id="sym-821251"></a>

## RenderMesh_EditorScene::RenderMesh_EditorScene

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_EditorScene.h, строка 17 · prototype

```
RenderMesh_EditorScene::RenderMesh_EditorScene(RenderMesh * parent,TArray<MeshInfoPtr> meshes,MaterialInfoPtr matInfo)
```

[Разбор связанной реализации](symbols-0822.md#sym-821242)

<a id="sym-821252"></a>

## RenderMesh_EditorScene::Load

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_EditorScene.h, строка 19 · prototype

```
AsyncActionResultPtr RenderMesh_EditorScene::Load()
```

[Разбор связанной реализации](symbols-0822.md#sym-821245)

<a id="sym-821253"></a>

## RenderMesh_EditorScene::PrepareForRendering

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_EditorScene.h, строка 20 · prototype

```
void RenderMesh_EditorScene::PrepareForRendering(UWorld * world,FVector scale)
```

[Разбор связанной реализации](symbols-0822.md#sym-821244)

<a id="sym-821254"></a>

## RenderMesh_EditorScene::RemoveActors

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_EditorScene.h, строка 21 · prototype

```
void RenderMesh_EditorScene::RemoveActors()
```

[Разбор связанной реализации](symbols-0822.md#sym-821248)

<a id="sym-821255"></a>

## RenderMesh_Procedural::RenderMesh_Procedural

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Procedural.cpp, строка 7 · function

```
RenderMesh_Procedural::RenderMesh_Procedural(const MeshLoadInfo loadInfo)
```

AST · строки 7–14

```
9 Записывает в _isPlane значение true
10 Записывает в _meshSplitType значение MeshSplitType::Single
11 Записывает в _tesselation значение loadInfo.tesselation
12 Записывает в _dimension значение loadInfo.dimension
13 Записывает в _offSet значение FVector::ZeroVector
```

<a id="sym-821256"></a>

## RenderMesh_Procedural::Load

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Procedural.cpp, строка 16 · function

```
AsyncActionResultPtr RenderMesh_Procedural::Load()
```

AST · строки 16–36

```
19 Возвращает cti::make_continuable<ActionResultPtr>([this](auto&& promise) { AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, promise = std::forward<decltype(promise)>(promise)]() mutable { try { LoadInternal(); promise.set_value(ActionResultPtr(new ActionResult(nullptr))); } catch (std::exception_ptr ex) { promise.set_exception(ex); } }); })
```

<a id="sym-821257"></a>

## RenderMesh_Procedural::Load::__anond90a2bc40102

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Procedural.cpp, строка 20 · function

```
RenderMesh_Procedural::Load::__anond90a2bc40102(auto&& promise)
```

Лямбда AST · строки 20–33

```
19 Захват лямбды — [this]
21 Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, promise = std::forward<decltype(promise)>(promise)]() mutable { try { LoadInternal(); promise.set_value(ActionResultPtr(new ActionResult(nullptr))); } catch (std::exception_ptr ex) { promise.set_exception(ex); } })
```

<a id="sym-821258"></a>

## RenderMesh_Procedural::Load::__anond90a2bc40102::__anond90a2bc40202

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Procedural.cpp, строка 22 · function

```
RenderMesh_Procedural::Load::__anond90a2bc40102::__anond90a2bc40202()
```

Лямбда AST · строки 22–32

```
21 Захват лямбды — [this, promise = std::forward<decltype(promise)>(promise)]
23 Защищённый блок — try
25   Вызывает LoadInternal()
26   Вызывает promise.set_value(ActionResultPtr(new ActionResult(nullptr)))
28   Обработчик исключения — catch (std::exception_ptr ex)
30     Вызывает promise.set_exception(ex)
```

<a id="sym-821259"></a>

## RenderMesh_Procedural::LoadInternal

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Procedural.cpp, строка 38 · function

```
void RenderMesh_Procedural::LoadInternal()
```

AST · строки 38–45

```
40 Объявляет — CoreMeshPtr cmeshPtr = std::make_shared<CoreMesh>();
41 Объявляет — MeshInfoPtr meshInfo = std::make_shared<MeshInfo>(cmeshPtr);
43 Вызывает GenerateProcedural(_tesselation, _dimension, cmeshPtr)
44 Вызывает _meshes.Add(meshInfo)
```

<a id="sym-821260"></a>

## RenderMesh_Procedural::GenerateProcedural

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Procedural.cpp, строка 47 · function

```
void RenderMesh_Procedural::GenerateProcedural(int tesselation,FVector2D dimension,CoreMeshPtr cmesh)
```

AST · строки 47–115

```
50 Объявляет — const float bottomLeft = -MathUtils::GMeterToCm;
51 Объявляет — const float topRight = MathUtils::GMeterToCm;
53 Объявляет — float minX = bottomLeft * (dimension.X/2.0F);
54 Объявляет — float maxX = topRight * (_dimension.X/2.0F);
56 Объявляет — float minY = bottomLeft * (dimension.Y / 2.0F);
57 Объявляет — float maxY = topRight * (_dimension.Y / 2.0F);
59 Записывает в cmesh->bounds значение FBox::BuildAABB(FVector::ZeroVector, FVector::ZeroVector)
60 Записывает в cmesh->bounds.Max значение FVector(FVector2D(maxX, maxY), 0)
61 Записывает в cmesh->bounds.Min значение FVector(FVector2D(minX, minY), 0)
63 Объявляет — TArray<FVector> vertices;
64 Объявляет — TArray<FVector> normals;
65 Объявляет — TArray<FVector2D> uvs;
66 Объявляет — TArray<int32> triangles;
67 Объявляет — TArray<FProcMeshTangent> tangents;
68 Объявляет — int rowSize = FMath::RoundToInt(FMath::Pow(2.0f, FMath::Clamp<float>(tesselation, 0.0f, 10.0f)));
69 Объявляет — float divisionX = (maxX*2.0f) / (float)rowSize;
70 Объявляет — float divisionY = (maxY*2.0f) / (float)rowSize;
75 Объявляет — int width = maxX * 2;
76 Объявляет — int height = maxY * 2;
78 Объявляет — FProcMeshTangent tangent(1.f, 0.f, 0.f);
79 Цикл — for (float y = minY; y <= maxY; y+=divisionY)
80   Цикл — for (float x = minX; x <= maxX; x+=divisionX)
81     Объявляет — FVector vertex(float(x), float(y), 0.f);
83     Вызывает vertices.Add(vertex)
84     Вызывает normals.Add(FVector (0, 0, 1))
85     Объявляет — float uvX = (float(x) + minX) / -width;
86     Объявляет — float uvY = (float(y) - minY) / height;
88     Вызывает uvs.Add(FVector2D(uvY,uvX))
91     Вызывает tangents.Add(tangent)
95 Цикл — for (int vertexIndex = 0, y = 0; y < rowSize; y++, vertexIndex++)
97   Цикл — for (int x = 0; x < rowSize; x++, vertexIndex++)
99     Вызывает triangles.Add(vertexIndex)
100     Вызывает triangles.Add(vertexIndex + rowSize + 1)
101     Вызывает triangles.Add(vertexIndex + 1)
102     Вызывает triangles.Add(vertexIndex + 1)
103     Вызывает triangles.Add(vertexIndex + rowSize + 1)
104     Вызывает triangles.Add(vertexIndex + rowSize + 2)
108 Записывает в cmesh->vertices значение vertices
109 Записывает в cmesh->normals значение normals
110 Записывает в cmesh->tangents значение tangents
111 Записывает в cmesh->triangles значение triangles
112 Записывает в cmesh->uvs значение uvs
114 Записывает в _originalBounds значение cmesh->bounds
```

<a id="sym-821261"></a>

## RenderMesh_Procedural::RenderMesh_Procedural

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Procedural.h, строка 23 · prototype

```
UE_API RenderMesh_Procedural::RenderMesh_Procedural(const MeshLoadInfo loadInfo)
```

[Разбор связанной реализации](symbols-0822.md#sym-821255)

<a id="sym-821262"></a>

## RenderMesh_Procedural::Load

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Procedural.h, строка 24 · prototype

```
UE_API AsyncActionResultPtr RenderMesh_Procedural::Load()
```

[Разбор связанной реализации](symbols-0822.md#sym-821256)

<a id="sym-821263"></a>

## RenderMesh_Procedural::LoadInternal

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Procedural.h, строка 25 · prototype

```
UE_API void RenderMesh_Procedural::LoadInternal()
```

[Разбор связанной реализации](symbols-0822.md#sym-821259)

<a id="sym-821264"></a>

## RenderMesh_Procedural::GenerateProcedural

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Procedural.h, строка 26 · prototype

```
UE_API void RenderMesh_Procedural::GenerateProcedural(int tesselation,FVector2D dimension,CoreMeshPtr cmesh)
```

[Разбор связанной реализации](symbols-0822.md#sym-821260)

<a id="sym-821265"></a>

## RenderMesh_Procedural::Tesselation

Plugins/TextureGraph/Source/TextureGraphEngine/3D/RenderMesh_Procedural.h, строка 31 · function

```
int & RenderMesh_Procedural::Tesselation()
```

Границы Ctags · строки 31–31

```
31 Возвращает _tesselation
```

<a id="sym-821266"></a>

## BinCache::BinCache

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BinCache.h, строка 18 · function

```
BinCache::BinCache(int32 MaxElements=100000)
```

AST · строки 18–20

```
18 Инициализирует — : Cache(MaxElements)
19 Пустое тело функции.
```

<a id="sym-821267"></a>

## BinCache::~BinCache

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BinCache.h, строка 22 · prototype

```
BinCache::~BinCache()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-821268"></a>

## BinCache::Find

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BinCache.h, строка 27 · function

```
const T_Value * BinCache::Find(T_Key Key,bool bTouch)
```

AST · строки 27–37

```
29 Объявляет — const T_Value* Value = nullptr;
31 Если (bTouch)
32   Записывает в Value значение Cache.FindAndTouch(Key)
33 Иначе
34   Записывает в Value значение Cache.Find(Key)
36 Возвращает Value
```

<a id="sym-821269"></a>

## BinCache::UpdateValue

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BinCache.h, строка 39 · function

```
void BinCache::UpdateValue(T_Key Key,T_Value NewValue)
```

Передаёт управление Cache.Add с аргументами Key, NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает Cache.Add(Key, NewValue)
```

<a id="sym-821270"></a>

## BinCache::TouchThreadSafe

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BinCache.h, строка 45 · function

```
void BinCache::TouchThreadSafe(T_Key Key)
```

AST · строки 45–49

```
47 Объявляет — FScopeLock Lock(&CacheLock);
48 Вызывает Touch(Key)
```

<a id="sym-821271"></a>

## BinCache::Touch

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BinCache.h, строка 51 · function

```
void BinCache::Touch(T_Key Key)
```

Передаёт управление Cache.FindAndTouch с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Cache.FindAndTouch(Key)
```

<a id="sym-821272"></a>

## BinCache::RemoveThreadSafe

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BinCache.h, строка 56 · function

```
T_Value BinCache::RemoveThreadSafe(T_Key Key)
```

AST · строки 56–60

```
58 Объявляет — FScopeLock Lock(&CacheLock);
59 Возвращает Remove(Key)
```

<a id="sym-821273"></a>

## BinCache::Remove

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BinCache.h, строка 62 · function

```
T_Value BinCache::Remove(T_Key Key)
```

AST · строки 62–72

```
64 Объявляет — T_Value* ValuePtr = Cache.Find(Key);
65 Объявляет — T_Value Value;
67 Если (ValuePtr)
68   Записывает в Value значение *ValuePtr
70 Вызывает Cache.Remove(Key)
71 Возвращает Value
```

<a id="sym-821274"></a>

## BinCache::InsertThreadSafe

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BinCache.h, строка 74 · function

```
void BinCache::InsertThreadSafe(T_Key Key,T_Value Value)
```

AST · строки 74–78

```
76 Объявляет — FScopeLock Lock(&CacheLock);
77 Вызывает Insert(Key, Value)
```

<a id="sym-821275"></a>

## BinCache::Insert

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BinCache.h, строка 80 · function

```
void BinCache::Insert(T_Key Key,T_Value Value)
```

Передаёт управление Cache.Add с аргументами Key, Value. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает Cache.Add(Key, Value)
```

<a id="sym-821276"></a>

## BinCache::Empty

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BinCache.h, строка 85 · function

```
void BinCache::Empty()
```

AST · строки 85–88

```
87 Вызывает Cache.Empty(Cache.Max())
```

<a id="sym-821277"></a>

## BinCache::GetCache

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BinCache.h, строка 90 · function

```
const LRUCache & BinCache::GetCache() const
```

Границы Ctags · строки 90–90

```
90 Возвращает Cache
```

<a id="sym-821278"></a>

## BinCache::GetCache

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BinCache.h, строка 91 · function

```
LRUCache & BinCache::GetCache()
```

Границы Ctags · строки 91–91

```
91 Возвращает Cache
```

<a id="sym-821279"></a>

## BinCache::GetMutex

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BinCache.h, строка 92 · function

```
FCriticalSection * BinCache::GetMutex()
```

Применяет унарный оператор & к CacheLock и возвращает результат.

Границы Ctags · строки 92–92

```
92 Возвращает &CacheLock
```

<a id="sym-821280"></a>

## DebugBlobLock::DebugBlobLock

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 18 · function

```
DebugBlobLock::DebugBlobLock()
```

AST · строки 18–24

```
20 Если (!TextureGraphEngine::Instance() || !TextureGraphEngine::Blobber())
21   Завершает вызов без значения
23 Вызывает TextureGraphEngine::Blobber()->GetDebugBlobMutex()->Lock()
```

<a id="sym-821281"></a>

## DebugBlobLock::~DebugBlobLock

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 26 · function

```
DebugBlobLock::~DebugBlobLock()
```

AST · строки 26–32

```
28 Если (!TextureGraphEngine::Instance() || !TextureGraphEngine::Blobber())
29   Завершает вызов без значения
31 Вызывает TextureGraphEngine::Blobber()->GetDebugBlobMutex()->Unlock()
```

<a id="sym-821282"></a>

## Blob::Blob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 36 · function

```
Blob::Blob()
```

AST · строки 36–38

```
36 Инициализирует — : Buffer(Device_Null::Get()->Create(BufferDescriptor(), nullptr))
37 Пустое тело функции.
```

<a id="sym-821283"></a>

## Blob::Blob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 40 · function

```
Blob::Blob(DeviceBufferRef InBuffer)
```

AST · строки 40–48

```
41 Инициализирует — : Buffer(InBuffer)
43 Если (InBuffer && InBuffer->IsValid() && !InBuffer->IsNull())
45   Записывает в bIsFinalised значение true
46   Записывает в FinaliseTS значение FDateTime::Now()
```

<a id="sym-821284"></a>

## Blob::Blob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 51 · function

```
Blob::Blob(const BufferDescriptor & InDesc,CHashPtr InHash)
```

AST · строки 51–53

```
51 Инициализирует — : Buffer(Device_Null::Get()->Create(InDesc, InHash))
52 Пустое тело функции.
```

<a id="sym-821285"></a>

## Blob::~Blob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 55 · function

```
Blob::~Blob()
```

AST · строки 55–82

```
57 Ветка препроцессора — #if DEBUG_BLOB_REF_KEEPING == 1
```

<a id="sym-821286"></a>

## Blob::AddTiledOwner

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 85 · function

```
void Blob::AddTiledOwner(BlobPtrW owner)
```

AST · строки 85–91

```
87 Если (HasOwner(owner))
88   Завершает вызов без значения
90 Вызывает _owners.push_back(owner)
```

<a id="sym-821287"></a>

## Blob::AddOwner

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 93 · function

```
void Blob::AddOwner(BlobPtrW owner)
```

AST · строки 93–99

```
95 Если (HasOwner(owner))
96   Завершает вызов без значения
98 Вызывает _owners.push_back(owner)
```

<a id="sym-821288"></a>

## Blob::RemoveOwner

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 101 · function

```
void Blob::RemoveOwner(BlobPtrW owner)
```

AST · строки 101–108

```
103 Объявляет — auto iter = FindOwner(owner);
104 Если (iter == _owners.end())
105   Завершает вызов без значения
107 Вызывает _owners.erase(iter)
```

<a id="sym-821289"></a>

## Blob::RemoveOwner

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 110 · function

```
void Blob::RemoveOwner(Blob * owner)
```

AST · строки 110–117

```
112 Объявляет — auto iter = FindOwner(owner);
113 Если (iter == _owners.end())
114   Завершает вызов без значения
116 Вызывает _owners.erase(iter)
```

<a id="sym-821290"></a>

## Blob::FindOwner

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 119 · function

```
Blob::OwnerList::iterator Blob::FindOwner(BlobPtrW owner)
```

AST · строки 119–125

```
121 Возвращает std::find_if(_owners.begin(), _owners.end(), [&owner](const BlobPtrW& rhs) { return owner.lock() == rhs.lock(); })
```

<a id="sym-821291"></a>

## Blob::FindOwner::__anon237564490102

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 122 · function

```
Blob::FindOwner::__anon237564490102(const BlobPtrW& rhs)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [&owner]
123 Возвращает owner.lock() == rhs.lock()
```

<a id="sym-821292"></a>

## Blob::FindOwner

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 127 · function

```
Blob::OwnerList::iterator Blob::FindOwner(Blob * owner)
```

AST · строки 127–133

```
129 Возвращает std::find_if(_owners.begin(), _owners.end(), [&owner](const BlobPtrW& rhs) { return owner == rhs.lock().get(); })
```

<a id="sym-821293"></a>

## Blob::FindOwner::__anon237564490202

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 130 · function

```
Blob::FindOwner::__anon237564490202(const BlobPtrW& rhs)
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — [&owner]
131 Возвращает owner == rhs.lock().get()
```

<a id="sym-821294"></a>

## Blob::HasOwner

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 135 · function

```
bool Blob::HasOwner(Blob * owner)
```

AST · строки 135–138

```
137 Возвращает FindOwner(owner) != _owners.end()
```

<a id="sym-821295"></a>

## Blob::HasOwner

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 140 · function

```
bool Blob::HasOwner(BlobPtrW owner)
```

AST · строки 140–143

```
142 Возвращает FindOwner(owner) != _owners.end()
```

<a id="sym-821296"></a>

## Blob::DisplayName

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 146 · function

```
FString Blob::DisplayName() const
```

AST · строки 146–151

```
148 Если (!Buffer)
149   Возвращает TEXT("")
150 Возвращает Buffer->GetName()
```

<a id="sym-821297"></a>

## Blob::Touch

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 153 · function

```
void Blob::Touch(uint64 BatchId)
```

AST · строки 153–164

```
156 Если (Buffer)
158   Вызывает Buffer->UpdateAccessInfo(BatchId)
162   Вызывает TextureGraphEngine::GetBlobber()->Touch(this)
```

<a id="sym-821298"></a>

## Blob::UpdateAccessInfo

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 166 · function

```
void Blob::UpdateAccessInfo(uint64 batchId)
```

AST · строки 166–170

```
168 Если (Buffer)
169   Вызывает Buffer->UpdateAccessInfo(batchId)
```

<a id="sym-821299"></a>

## Blob::GetBufferRef

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 172 · function

```
DeviceBufferRef Blob::GetBufferRef() const
```

AST · строки 172–175

```
174 Возвращает Buffer
```

<a id="sym-821300"></a>

## Blob::SetHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 177 · function

```
void Blob::SetHash(CHashPtr Hash)
```

AST · строки 177–181

```
179 Если (Buffer)
180   Вызывает Buffer->SetHash(Hash)
```

<a id="sym-821301"></a>

## Blob::TransferTo

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 183 · function

```
AsyncDeviceBufferRef Blob::TransferTo(Device * TargetDevice)
```

AST · строки 183–199

```
186 Вызывает check(Buffer && Buffer->IsValid())
188 Объявляет — DeviceBufferRef ExistingBuffer = Buffer;
189 Возвращает TargetDevice->Transfer(Buffer).then([this, TargetDevice, ExistingBuffer](DeviceBufferRef NewBuffer) mutable { check(NewBuffer); check(NewBuffer != ExistingBuffer); /// At this point, the old buffer can deallocate Buffer = NewBuffer; return Buffer; })
```

<a id="sym-821302"></a>

## Blob::TransferTo::__anon237564490302

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 190 · function

```
Blob::TransferTo::__anon237564490302(DeviceBufferRef NewBuffer)
```

Лямбда AST · строки 190–198

```
189 Захват лямбды — [this, TargetDevice, ExistingBuffer]
191 Вызывает check(NewBuffer)
192 Вызывает check(NewBuffer != ExistingBuffer)
195 Записывает в Buffer значение NewBuffer
197 Возвращает Buffer
```

<a id="sym-821303"></a>

## Blob::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 201 · function

```
AsyncBufferResultPtr Blob::Bind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

AST · строки 201–230

```
206 Объявляет — Device* Dev = BindInfo.Dev;
207 Если (!Dev)
208   Записывает в Dev значение Buffer->GetOwnerDevice()
210 Вызывает check(Dev)
215 Если (!IsTiled())
216   Вызывает Touch(BindInfo.BatchId)
219 Если (!Buffer->IsCompatible(Dev))
221   Возвращает Dev->Transfer(Buffer).then([this, Transform, BindInfo](DeviceBufferRef Result) { Buffer = Result; return Buffer->Bind(Transform, BindInfo); })
229 Возвращает Buffer->Bind(Transform, BindInfo)
```

<a id="sym-821304"></a>

## Blob::Bind::__anon237564490402

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 222 · function

```
Blob::Bind::__anon237564490402(DeviceBufferRef Result)
```

Лямбда AST · строки 222–225

```
221 Захват лямбды — [this, Transform, BindInfo]
223 Записывает в Buffer значение Result
224 Возвращает Buffer->Bind(Transform, BindInfo)
```

<a id="sym-821305"></a>

## Blob::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 232 · function

```
AsyncBufferResultPtr Blob::Unbind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

Возвращает результат Buffer->Unbind с аргументами Transform, BindInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает Buffer->Unbind(Transform, BindInfo)
```

<a id="sym-821306"></a>

## Blob::IsValid

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 237 · function

```
bool Blob::IsValid() const
```

Возвращает результат Buffer->IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает Buffer->IsValid()
```

<a id="sym-821307"></a>

## Blob::Raw

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 242 · function

```
AsyncRawBufferPtr Blob::Raw()
```

AST · строки 242–264

```
246 Объявляет — CHashPtr PrevHash = Buffer->Hash(false);
248 Возвращает Buffer->Raw().then([this, PrevHash](RawBufferPtr RawObj) { const BufferDescriptor& BufferDesc = Buffer->Descriptor(); CHashPtr Hash = Buffer->Hash(false); if (!BufferDesc.bIsTransient && Hash->IsFinal() && (!PrevHash || !PrevHash->IsFinal())) Buffer = Buffer->GetOwnerDevice()->AddInternal(Buffer); else { HashType PrevHashValue = PrevHash ? PrevHash->Value() : DataUtil::GNullHash; UE_LOGF(LogDevice, VeryVerbose, "DeviceBuffer has a new Hash without owning reference. Unless this is manually cached by the device, this buffer will be deleted which is undesirable. Name: %ls, Hash: %llu [Prev Hash: %llu, Size: %dx%d]", *BufferDesc.Name, PrevHashValue, Hash->Value(), BufferDesc.Width, BufferDesc.Height); } return Buffer->Raw_Now(); })
```

<a id="sym-821308"></a>

## Blob::Raw::__anon237564490502

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 249 · function

```
Blob::Raw::__anon237564490502(RawBufferPtr RawObj)
```

Лямбда AST · строки 249–263

```
248 Захват лямбды — [this, PrevHash]
250 Объявляет — const BufferDescriptor& BufferDesc = Buffer->Descriptor();
251 Объявляет — CHashPtr Hash = Buffer->Hash(false);
253 Если (!BufferDesc.bIsTransient && Hash->IsFinal() && (!PrevHash || !PrevHash->IsFinal()))
254   Записывает в Buffer значение Buffer->GetOwnerDevice()->AddInternal(Buffer)
255 Иначе
257   Объявляет — HashType PrevHashValue = PrevHash ? PrevHash->Value() : DataUtil::GNullHash;
258   Вызывает UE_LOGF(LogDevice, VeryVerbose, "DeviceBuffer has a new Hash without owning reference. Unless this is manually cached by the device, this buffer will be deleted which is undesirable. Name: %ls, Hash: %llu [Prev Hash: %llu, Size: %dx%d]", *BufferDesc.Name, PrevHashValue, Hash->Value(), BufferDesc.Width, BufferDesc.Height)
262 Возвращает Buffer->Raw_Now()
```

<a id="sym-821309"></a>

## Blob::CalcHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 266 · function

```
AscynCHashPtr Blob::CalcHash()
```

AST · строки 266–280

```
269 Если (Buffer)
271   Объявляет — CHashPtr BufferHash = Buffer->Hash(false);
272   Если (BufferHash && BufferHash->IsFinal())
273     Возвращает cti::make_ready_continuable(BufferHash)
276 Возвращает Raw().then([this] { return Buffer->Hash(false); })
```

<a id="sym-821310"></a>

## Blob::CalcHash::__anon237564490602

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 277 · function

```
Blob::CalcHash::__anon237564490602
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — [this]
278 Возвращает Buffer->Hash(false)
```

<a id="sym-821311"></a>

## Blob::IsNull

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 282 · function

```
bool Blob::IsNull() const
```

Возвращает результат Buffer->IsNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает Buffer->IsNull()
```

<a id="sym-821312"></a>

## Blob::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 287 · function

```
CHashPtr Blob::Hash() const
```

Возвращает результат Buffer->Hash с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–292

```
291 Возвращает Buffer->Hash(false)
```

<a id="sym-821313"></a>

## Blob::OnFinaliseInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 294 · function

```
void Blob::OnFinaliseInternal(BlobReadyCallback Callback) const
```

Передаёт управление Callback с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает Callback(this)
```

<a id="sym-821314"></a>

## Blob::OnFinalise

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 299 · function

```
AsyncBlobResultPtr Blob::OnFinalise() const
```

AST с фрагментами · строки 299–312

```
302 Если (IsFinalised())
303   Возвращает cti::make_ready_continuable(this)
305 Возвращает cti::make_continuable<const Blob*>([this](auto&& Promise) { OnFinaliseInternal([this, FWD_PROMISE(Promise)](const Blob* BlobObj) mutable { Promise.set_value(BlobObj); }); })
```

<a id="sym-821315"></a>

## Blob::OnFinalise::__anon237564490702

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 306 · function

```
Blob::OnFinalise::__anon237564490702(auto&& Promise)
```

Лямбда AST с фрагментами · строки 306–311

```
305 Захват лямбды — [this]
307 Фрагмент с неоднозначным синтаксисом — OnFinaliseInternal([this, FWD_PROMISE(Promise)](const Blob* BlobObj) mutable
309 Вызывает Promise.set_value(BlobObj)
310 Фрагмент с неоднозначным синтаксисом — )
310 Операция — ;
```

<a id="sym-821316"></a>

## Blob::OnFinalise::__anon237564490702::__anon237564490802

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 308 · function

```
Blob::OnFinalise::__anon237564490702::__anon237564490802(const Blob* BlobObj)
```

Передаёт управление Promise.set_value с аргументами BlobObj. Сам вызов записан как отдельная инструкция.

Тело лямбды · строки 308–310

```
309 Вызывает Promise.set_value(BlobObj)
```

<a id="sym-821317"></a>

## Blob::Flush

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 314 · function

```
AsyncBufferResultPtr Blob::Flush(const ResourceBindInfo & BindInfo)
```

AST · строки 314–319

```
317 Вызывает check(Buffer)
318 Возвращает Buffer->Flush(BindInfo)
```

<a id="sym-821318"></a>

## Blob::ResetBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 321 · function

```
void Blob::ResetBuffer()
```

AST · строки 321–333

```
323 Если (Buffer)
326   Вызывает Buffer->ReleaseNative()
328   Записывает в Buffer значение Device_Null::Get()->Create(Buffer->Descriptor(), nullptr)
329   Вызывает UE_LOGF(LogData, Log, "Resetting buffer: %ls", *DisplayName())
331 Иначе
332   Записывает в Buffer значение Device_Null::Get()->Create(BufferDescriptor(), nullptr)
```

<a id="sym-821319"></a>

## Blob::PrepareForWrite

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 335 · function

```
AsyncPrepareResult Blob::PrepareForWrite(const ResourceBindInfo & BindInfo)
```

AST · строки 335–344

```
337 Вызывает check(!bIsFinalised || BindInfo.bIsCombined)
338 Вызывает check(Buffer)
340 Если (BindInfo.bIsCombined)
341   Записывает в Buffer->Desc значение GetDescriptor()
343 Возвращает Buffer->PrepareForWrite(BindInfo)
```

<a id="sym-821320"></a>

## Blob::HasMinMax

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 346 · function

```
bool Blob::HasMinMax() const
```

AST · строки 346–349

```
348 Возвращает (MinValue && MaxValue) || (MinMax != nullptr)
```

<a id="sym-821321"></a>

## Blob::GetMinValue

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 351 · function

```
float Blob::GetMinValue() const
```

AST · строки 351–355

```
353 Вызывает check(MinValue)
354 Возвращает *MinValue
```

<a id="sym-821322"></a>

## Blob::GetMaxValue

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 357 · function

```
float Blob::GetMaxValue() const
```

AST · строки 357–361

```
359 Вызывает check(MaxValue)
360 Возвращает *MaxValue
```

<a id="sym-821323"></a>

## Blob::GetMinMaxBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 363 · function

```
BlobPtr Blob::GetMinMaxBlob()
```

AST · строки 363–367

```
365 Вызывает check(MinMax)
366 Возвращает MinMax
```

<a id="sym-821324"></a>

## Blob::SetMinMax

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 369 · function

```
void Blob::SetMinMax(BlobPtr InMinMax)
```

AST · строки 369–393

```
371 Записывает в MinMax значение InMinMax
373 Вызывает InMinMax->OnFinalise() .then([this](const Blob* FinalisedBlob) { check(FinalisedBlob); return MinMax->Raw(); }) .then([this](RawBufferPtr Raw) { check(Raw); const float* data = reinterpret_cast<const float*>(Raw->GetData()); check(data); check(Raw->GetDescriptor().Width == 1 && Raw->GetDescriptor().Height == 1); MinValue = std::make_shared<float>(data[0]); MaxValue = std::make_shared<float>(data[1]); /// We don't need to keep this anymore MinMax = nullptr; })
```

<a id="sym-821325"></a>

## Blob::SetMinMax::__anon237564490902

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 375 · function

```
Blob::SetMinMax::__anon237564490902(const Blob* FinalisedBlob)
```

Лямбда AST · строки 375–378

```
374 Захват лямбды — [this]
376 Вызывает check(FinalisedBlob)
377 Возвращает MinMax->Raw()
```

<a id="sym-821326"></a>

## Blob::SetMinMax::__anon237564490a02

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 380 · function

```
Blob::SetMinMax::__anon237564490a02(RawBufferPtr Raw)
```

Лямбда AST · строки 380–392

```
379 Захват лямбды — [this]
381 Вызывает check(Raw)
382 Объявляет — const float* data = reinterpret_cast<const float*>(Raw->GetData());
384 Вызывает check(data)
385 Вызывает check(Raw->GetDescriptor().Width == 1 && Raw->GetDescriptor().Height == 1)
387 Записывает в MinValue значение std::make_shared<float>(data[0])
388 Записывает в MaxValue значение std::make_shared<float>(data[1])
391 Записывает в MinMax значение nullptr
```

<a id="sym-821327"></a>

## Blob::NumLODLevels

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 395 · function

```
int32 Blob::NumLODLevels() const
```

AST · строки 395–398

```
397 Возвращает (int32)LODLevels.size()
```

<a id="sym-821328"></a>

## Blob::HasLODLevels

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 400 · function

```
bool Blob::HasLODLevels() const
```

AST · строки 400–403

```
402 Возвращает LODLevels.size() > 0
```

<a id="sym-821329"></a>

## Blob::HasLODLevel

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 405 · function

```
bool Blob::HasLODLevel(int32 Index) const
```

AST · строки 405–408

```
407 Возвращает Index >= 0 && Index <= (int32)LODLevels.size() && !LODLevels[Index - 1].expired()
```

<a id="sym-821330"></a>

## Blob::GetLODLevel

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 410 · function

```
BlobPtrW Blob::GetLODLevel(int32 Level)
```

AST · строки 410–414

```
412 Вызывает check(Level > 0 && Level <= (int32)LODLevels.size())
413 Возвращает LODLevels[Level - 1]
```

<a id="sym-821331"></a>

## Blob::SetLODLevel

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 416 · function

```
void Blob::SetLODLevel(int32 Level,BlobPtr LODBlob,BlobPtrW LODParentBlob,BlobPtrW LODSourceBlob,bool bAddToBlobber)
```

AST · строки 416–474

```
418 Вызывает check(LODBlob)
419 Вызывает check(!LODParentBlob.expired())
420 Вызывает check(!LODSourceBlob.expired())
422 Записывает в LODParent значение LODParentBlob
423 Записывает в LODSource значение LODSourceBlob
425 Записывает в LODBlob->bIsLODLevel значение true
427 Если (LODLevels.empty())
431   Объявляет — int32 numLevels = TextureHelper::CalcNumMipLevels(std::max(GetWidth(), GetHeight())) - 1;
433   Если (numLevels > 0)
434     Вызывает LODLevels.resize(numLevels)
437 Вызывает check(Level > 0 && Level <= (int32)LODLevels.size())
438 Вызывает check(LODBlob->GetWidth() < GetWidth() && LODBlob->GetHeight() < GetHeight())
443 Записывает в LODLevels[Level - 1] значение LODBlob
445 Объявляет — BlobPtr ThisBlob = shared_from_this();
448 Если (bAddToBlobber)
450   Ветка препроцессора — #if 0 /// TODO
451     Объявляет — CHashPtr lodHash = Blob::CalculateMipHash(Hash(), Level);
452     Вызывает TextureGraphEngine::Blobber()->AddResult(lodHash, blob)
454     Объявляет — CHashPtr lodHash_0 = Blob::CalculateMipHash(Hash(), 0);
455     Вызывает TextureGraphEngine::Blobber()->AddResult(lodHash_0, thisBlob)
465 Цикл — for (int32 li = 0; li < Level - 1; li++)
467   Объявляет — BlobPtr lodLevel = LODLevels[li].lock();
469   Если (lodLevel)
471     Вызывает lodLevel->SetLODLevel(Level - li - 1, LODBlob, ThisBlob, LODSourceBlob, bAddToBlobber)
```

<a id="sym-821332"></a>

## Blob::UpdateLinkedBlobs

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 476 · function

```
void Blob::UpdateLinkedBlobs(bool bDoFinalise)
```

AST · строки 476–489

```
478 Вызывает check(IsInGameThread())
480 Перебор — for (BlobPtrW LinkedBlobW : LinkedBlobs)
482   Объявляет — BlobPtr LinkedBlob = LinkedBlobW.lock();
484   Если (LinkedBlob && bDoFinalise)
486     Вызывает LinkedBlob->FinaliseFrom(this)
```

<a id="sym-821333"></a>

## Blob::GetHistogram

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 491 · function

```
BlobPtr Blob::GetHistogram() const
```

AST · строки 491–494

```
493 Возвращает Histogram ? Histogram : std::static_pointer_cast<Blob>(TextureHelper::GetBlack())
```

<a id="sym-821334"></a>

## Blob::AddLinkedBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 496 · function

```
void Blob::AddLinkedBlob(BlobPtr LinkedBlob)
```

AST · строки 496–504

```
498 Если (IsFinalised())
500   Вызывает LinkedBlob->FinaliseFrom(this)
501   Завершает вызов без значения
503 Вызывает LinkedBlobs.push_back(LinkedBlob)
```

<a id="sym-821335"></a>

## Blob::SyncWith

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 506 · function

```
void Blob::SyncWith(Blob * RHS)
```

AST · строки 506–525

```
509 Если (!Histogram && RHS->Histogram)
510   Записывает в Histogram значение RHS->Histogram
511 Иначе
511   Если (Histogram && !RHS->Histogram)
512     Записывает в RHS->Histogram значение Histogram
513   Иначе
513     Если (Histogram && RHS->Histogram)
516       Если (RHS->Histogram->IsFinalised() && !Histogram->IsFinalised())
517         Вызывает Histogram->FinaliseFrom(RHS->Histogram.get())
518       Иначе
518         Если (Histogram->IsFinalised() && !RHS->Histogram->IsFinalised())
519           Вызывает RHS->Histogram->FinaliseFrom(Histogram.get())
```

<a id="sym-821336"></a>

## Blob::FinaliseFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 527 · function

```
void Blob::FinaliseFrom(Blob * RHS)
```

AST · строки 527–554

```
531 Объявляет — const bool HadValidBuffer = Buffer && Buffer->IsValid();
532 Объявляет — const bool bIsTransient = Buffer && Buffer->IsValid() && Buffer->IsTransient();
535 Записывает в Buffer значение RHS->Buffer
538 Если (HadValidBuffer && Buffer && Buffer->IsValid())
540   Обновляет Buffer->Desc.bIsTransient операцией &= с bIsTransient
543 Записывает в LODLevels значение RHS->LODLevels
544 Записывает в MinMax значение RHS->MinMax
545 Записывает в MinValue значение RHS->MinValue
546 Записывает в MaxValue значение RHS->MaxValue
548 Записывает в LODParent значение RHS->LODParent
549 Записывает в LODSource значение RHS->LODSource
550 Записывает в bIsLODLevel значение RHS->bIsLODLevel
552 Вызывает SyncWith(RHS)
553 Вызывает FinaliseNow(true, nullptr)
```

<a id="sym-821337"></a>

## Blob::FinaliseNow

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 556 · function

```
void Blob::FinaliseNow(bool bNoCalcHash,CHashPtr FixedHash)
```

AST · строки 556–570

```
559 Если (bIsFinalised)
561   Завершает вызов без значения
564 Вызывает check(IsInGameThread())
566 Записывает в bIsFinalised значение true
567 Записывает в FinaliseTS значение FDateTime::Now()
569 Вызывает UpdateLinkedBlobs(true)
```

<a id="sym-821338"></a>

## Blob::Finalise

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 572 · function

```
AsyncBufferResultPtr Blob::Finalise(bool bNoCalcHash,CHashPtr FixedHash)
```

AST · строки 572–576

```
574 Вызывает FinaliseNow(bNoCalcHash, FixedHash)
575 Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
```

<a id="sym-821339"></a>

## Blob::CalculateMipHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 578 · function

```
CHashPtr Blob::CalculateMipHash(CHashPtr MainHash,int32 Level)
```

AST · строки 578–588

```
580 Объявляет — CHashPtrVec Sources = { MainHash, std::make_shared<CHash>(DataUtil::Hash_Int32(Level), true), std::make_shared<CHash>(DataUtil::Hash_GenericString_Name(FString(LODTransformName)), true) };
587 Возвращает CHash::ConstructFromSources(Sources)
```

<a id="sym-821340"></a>

## Blob::CalculateMipHashes

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.cpp, строка 590 · function

```
CHashPtrVec Blob::CalculateMipHashes(CHashPtr MainHash,CHashPtr ParentHash,int32 Level)
```

AST · строки 590–600

```
592 Объявляет — CHashPtr MainHashAtLOD = CalculateMipHash(MainHash, Level);
593 Объявляет — CHashPtr ParentHashAtLOD = CalculateMipHash(ParentHash, Level);
596 Если (MainHashAtLOD->Value() != ParentHashAtLOD->Value())
597   Возвращает { MainHashAtLOD, ParentHashAtLOD }
599 Возвращает { MainHashAtLOD }
```

<a id="sym-821341"></a>

## DebugBlobLock::DebugBlobLock

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 32 · prototype

```
DebugBlobLock::DebugBlobLock()
```

[Разбор связанной реализации](symbols-0822.md#sym-821280)

<a id="sym-821342"></a>

## DebugBlobLock::~DebugBlobLock

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 33 · prototype

```
DebugBlobLock::~DebugBlobLock()
```

[Разбор связанной реализации](symbols-0822.md#sym-821281)

<a id="sym-821343"></a>

## Blob::AddTiledOwner

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 76 · prototype

```
UE_API void Blob::AddTiledOwner(BlobPtrW owner)
```

[Разбор связанной реализации](symbols-0822.md#sym-821286)

<a id="sym-821344"></a>

## Blob::Blob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 79 · prototype

```
UE_API Blob::Blob()
```

[Разбор связанной реализации](symbols-0822.md#sym-821282)

<a id="sym-821345"></a>

## Blob::OnFinaliseInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 80 · prototype

```
UE_API void Blob::OnFinaliseInternal(BlobReadyCallback callback) const
```

[Разбор связанной реализации](symbols-0822.md#sym-821313)

<a id="sym-821346"></a>

## Blob::ResetBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 81 · prototype

```
UE_API void Blob::ResetBuffer()
```

[Разбор связанной реализации](symbols-0822.md#sym-821318)

<a id="sym-821347"></a>

## Blob::Touch

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 82 · prototype

```
UE_API void Blob::Touch(uint64 BatchId)
```

[Разбор связанной реализации](symbols-0822.md#sym-821297)

<a id="sym-821348"></a>

## Blob::UpdateAccessInfo

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 83 · prototype

```
UE_API void Blob::UpdateAccessInfo(uint64 batchId)
```

[Разбор связанной реализации](symbols-0822.md#sym-821298)

<a id="sym-821349"></a>

## Blob::SetHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 84 · prototype

```
UE_API void Blob::SetHash(CHashPtr Hash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821300)

<a id="sym-821350"></a>

## Blob::UpdateLinkedBlobs

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 86 · prototype

```
UE_API void Blob::UpdateLinkedBlobs(bool bDoFinalise)
```

[Разбор связанной реализации](symbols-0822.md#sym-821332)

<a id="sym-821351"></a>

## Blob::AddLinkedBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 87 · prototype

```
UE_API void Blob::AddLinkedBlob(BlobPtr LinkedBlob)
```

[Разбор связанной реализации](symbols-0822.md#sym-821334)

<a id="sym-821352"></a>

## Blob::FinaliseFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 89 · prototype

```
UE_API void Blob::FinaliseFrom(Blob * RHS)
```

[Разбор связанной реализации](symbols-0822.md#sym-821336)

<a id="sym-821353"></a>

## Blob::SyncWith

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 90 · prototype

```
UE_API void Blob::SyncWith(Blob * RHS)
```

[Разбор связанной реализации](symbols-0822.md#sym-821335)

<a id="sym-821354"></a>

## Blob::Blob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 93 · prototype

```
UE_API Blob::Blob(DeviceBufferRef InBuffer)
```

[Разбор связанной реализации](symbols-0822.md#sym-821283)

<a id="sym-821355"></a>

## Blob::Blob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 94 · prototype

```
UE_API Blob::Blob(const BufferDescriptor & InDesc,CHashPtr InHash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821284)

<a id="sym-821356"></a>

## Blob::Blob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 95 · prototype

```
Blob::Blob(const Blob & InBlob)
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-821357"></a>

## Blob::~Blob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 97 · prototype

```
UE_API Blob::~Blob()
```

[Разбор связанной реализации](symbols-0822.md#sym-821285)

<a id="sym-821358"></a>

## Blob::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 99 · prototype

```
UE_API AsyncBufferResultPtr Blob::Bind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0822.md#sym-821303)

<a id="sym-821359"></a>

## Blob::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 100 · prototype

```
UE_API AsyncBufferResultPtr Blob::Unbind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0822.md#sym-821305)

<a id="sym-821360"></a>

## Blob::IsValid

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 101 · prototype

```
UE_API bool Blob::IsValid() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821306)

<a id="sym-821361"></a>

## Blob::IsNull

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 102 · prototype

```
UE_API bool Blob::IsNull() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821311)

<a id="sym-821362"></a>

## Blob::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 103 · prototype

```
UE_API CHashPtr Blob::Hash() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821312)

<a id="sym-821363"></a>

## Blob::Flush

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 105 · prototype

```
UE_API AsyncBufferResultPtr Blob::Flush(const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0822.md#sym-821317)

Комментарий исходника

```
UE_API virtual void				SetHash(CHashPtr hash);
```

<a id="sym-821364"></a>

## Blob::PrepareForWrite

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 106 · prototype

```
UE_API AsyncPrepareResult Blob::PrepareForWrite(const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0822.md#sym-821319)

<a id="sym-821365"></a>

## Blob::DisplayName

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 112 · prototype

```
UE_API FString Blob::DisplayName() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821296)

<a id="sym-821366"></a>

## Blob::IsFinalised

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 113 · function

```
bool Blob::IsFinalised() const
```

AST · строки 113–113

```
113 Возвращает bIsFinalised
```

<a id="sym-821367"></a>

## Blob::IsTiled

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 114 · function

```
bool Blob::IsTiled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 114–114

```
114 Возвращает false
```

<a id="sym-821368"></a>

## Blob::IsPromise

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 115 · function

```
bool Blob::IsPromise() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–115

```
115 Возвращает false
```

<a id="sym-821369"></a>

## Blob::CanCalculateHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 116 · function

```
bool Blob::CanCalculateHash() const
```

Возвращает результат IsFinalised без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает IsFinalised()
```

<a id="sym-821370"></a>

## Blob::FinaliseNow

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 118 · prototype

```
UE_API void Blob::FinaliseNow(bool bNoCalcHash,CHashPtr FixedHash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821337)

<a id="sym-821371"></a>

## Blob::Finalise

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 119 · prototype

```
UE_API AsyncBufferResultPtr Blob::Finalise(bool bNoCalcHash,CHashPtr FixedHash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821338)

<a id="sym-821372"></a>

## Blob::Raw

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 121 · prototype

```
UE_API AsyncRawBufferPtr Blob::Raw()
```

[Разбор связанной реализации](symbols-0822.md#sym-821307)

<a id="sym-821373"></a>

## Blob::CalcHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 122 · prototype

```
UE_API AscynCHashPtr Blob::CalcHash()
```

[Разбор связанной реализации](symbols-0822.md#sym-821309)

<a id="sym-821374"></a>

## Blob::Name

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 124 · function

```
FString & Blob::Name()
```

Границы Ctags · строки 124–124

```
124 Вызывает check(Buffer)
124 Возвращает Buffer->GetName()
```

<a id="sym-821375"></a>

## Blob::Name

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 125 · function

```
const FString & Blob::Name() const
```

Границы Ctags · строки 125–125

```
125 Вызывает check(Buffer)
125 Возвращает Buffer->GetName()
```

<a id="sym-821376"></a>

## Blob::GetDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 126 · function

```
const BufferDescriptor & Blob::GetDescriptor() const
```

Возвращает результат Buffer->Descriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 126–126

```
126 Возвращает Buffer->Descriptor()
```

<a id="sym-821377"></a>

## Blob::OnFinalise

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 128 · prototype

```
UE_API AsyncBlobResultPtr Blob::OnFinalise() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821314)

<a id="sym-821378"></a>

## Blob::TransferTo

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 130 · prototype

```
UE_API AsyncDeviceBufferRef Blob::TransferTo(Device * TargetDevice)
```

[Разбор связанной реализации](symbols-0822.md#sym-821301)

<a id="sym-821379"></a>

## Blob::GetBufferRef

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 131 · prototype

```
UE_API DeviceBufferRef Blob::GetBufferRef() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821299)

<a id="sym-821380"></a>

## Blob::GetMinMaxBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 136 · prototype

```
UE_API BlobPtr Blob::GetMinMaxBlob()
```

[Разбор связанной реализации](symbols-0822.md#sym-821323)

Комментарий исходника

```

Min/Max related
```

<a id="sym-821381"></a>

## Blob::SetMinMax

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 137 · prototype

```
UE_API void Blob::SetMinMax(BlobPtr InMinMax)
```

[Разбор связанной реализации](symbols-0822.md#sym-821324)

<a id="sym-821382"></a>

## Blob::GetMinValue

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 138 · prototype

```
UE_API float Blob::GetMinValue() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821321)

<a id="sym-821383"></a>

## Blob::GetMaxValue

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 139 · prototype

```
UE_API float Blob::GetMaxValue() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821322)

<a id="sym-821384"></a>

## Blob::HasMinMax

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 140 · prototype

```
UE_API bool Blob::HasMinMax() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821320)

<a id="sym-821385"></a>

## Blob::GetLODLevel

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 144 · prototype

```
UE_API BlobPtrW Blob::GetLODLevel(int32 Level)
```

[Разбор связанной реализации](symbols-0822.md#sym-821330)

Комментарий исходника

```

LOD/MipMaps related
```

<a id="sym-821386"></a>

## Blob::HasLODLevels

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 145 · prototype

```
UE_API bool Blob::HasLODLevels() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821328)

<a id="sym-821387"></a>

## Blob::HasLODLevel

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 146 · prototype

```
UE_API bool Blob::HasLODLevel(int32 Index) const
```

[Разбор связанной реализации](symbols-0822.md#sym-821329)

<a id="sym-821388"></a>

## Blob::NumLODLevels

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 147 · prototype

```
UE_API int32 Blob::NumLODLevels() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821327)

<a id="sym-821389"></a>

## Blob::SetLODLevel

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 148 · prototype

```
UE_API void Blob::SetLODLevel(int32 Level,BlobPtr LODBlob,BlobPtrW LODParentBlob,BlobPtrW LODSourceBlob,bool bAddToBlobber)
```

[Разбор связанной реализации](symbols-0822.md#sym-821331)

<a id="sym-821390"></a>

## Blob::GetHistogram

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 149 · prototype

```
UE_API BlobPtr Blob::GetHistogram() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821333)

<a id="sym-821391"></a>

## Blob::AddOwner

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 155 · prototype

```
UE_API void Blob::AddOwner(BlobPtrW owner)
```

[Разбор связанной реализации](symbols-0822.md#sym-821287)

<a id="sym-821392"></a>

## Blob::RemoveOwner

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 156 · prototype

```
UE_API void Blob::RemoveOwner(BlobPtrW owner)
```

[Разбор связанной реализации](symbols-0822.md#sym-821288)

<a id="sym-821393"></a>

## Blob::RemoveOwner

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 157 · prototype

```
UE_API void Blob::RemoveOwner(Blob * owner)
```

[Разбор связанной реализации](symbols-0822.md#sym-821289)

<a id="sym-821394"></a>

## Blob::HasOwner

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 158 · prototype

```
UE_API bool Blob::HasOwner(BlobPtrW owner)
```

[Разбор связанной реализации](symbols-0822.md#sym-821295)

<a id="sym-821395"></a>

## Blob::HasOwner

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 159 · prototype

```
UE_API bool Blob::HasOwner(Blob * owner)
```

[Разбор связанной реализации](symbols-0822.md#sym-821294)

<a id="sym-821396"></a>

## Blob::FindOwner

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 160 · prototype

```
UE_API OwnerList::iterator Blob::FindOwner(BlobPtrW owner)
```

[Разбор связанной реализации](symbols-0822.md#sym-821290)

<a id="sym-821397"></a>

## Blob::FindOwner

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 161 · prototype

```
UE_API OwnerList::iterator Blob::FindOwner(Blob * owner)
```

[Разбор связанной реализации](symbols-0822.md#sym-821292)

<a id="sym-821398"></a>

## Blob::HasBlobAsTile

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 162 · function

```
bool Blob::HasBlobAsTile(Blob * blob) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 162–162

```
162 Возвращает false
```

<a id="sym-821399"></a>

## Blob::GetWidth

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 168 · function

```
uint32 Blob::GetWidth() const
```

AST · строки 168–168

```
168 Возвращает GetDescriptor().Width
```

<a id="sym-821400"></a>

## Blob::GetHeight

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 169 · function

```
uint32 Blob::GetHeight() const
```

AST · строки 169–169

```
169 Возвращает GetDescriptor().Height
```

<a id="sym-821401"></a>

## Blob::IsWellDefined

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 170 · function

```
bool Blob::IsWellDefined()
```

AST · строки 170–170

```
170 Возвращает !IsLateBound() && GetWidth() > 0 && GetHeight() > 0
```

<a id="sym-821402"></a>

## Blob::GetDeviceType

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 173 · function

```
DeviceType Blob::GetDeviceType() const
```

Возвращает результат Buffer.GetDeviceType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает Buffer.GetDeviceType()
```

<a id="sym-821403"></a>

## Blob::GetReplayCount

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 175 · function

```
int32 Blob::GetReplayCount() const
```

AST · строки 175–175

```
175 Возвращает ReplayCount
```

<a id="sym-821404"></a>

## Blob::FinaliseTimestamp

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 176 · function

```
const FDateTime & Blob::FinaliseTimestamp() const
```

Границы Ctags · строки 176–176

```
176 Возвращает FinaliseTS
```

<a id="sym-821405"></a>

## Blob::IsLateBound

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 177 · function

```
bool Blob::IsLateBound() const
```

AST · строки 177–177

```
177 Возвращает GetDescriptor().Format == BufferFormat::LateBound
```

<a id="sym-821406"></a>

## Blob::GetLODParent

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 178 · function

```
BlobPtrW Blob::GetLODParent() const
```

AST · строки 178–178

```
178 Возвращает LODParent
```

<a id="sym-821407"></a>

## Blob::GetLODSource

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 179 · function

```
BlobPtrW Blob::GetLODSource() const
```

AST · строки 179–179

```
179 Возвращает LODSource
```

<a id="sym-821408"></a>

## Blob::IsLODLevel

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 180 · function

```
bool Blob::IsLODLevel() const
```

AST · строки 180–180

```
180 Возвращает bIsLODLevel
```

<a id="sym-821409"></a>

## Blob::IsTransient

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 181 · function

```
bool Blob::IsTransient() const
```

AST · строки 181–187

```
183 Объявляет — bool TransientBuffer = false;
184 Если (Buffer && !Buffer.IsValid())
185   Записывает в TransientBuffer значение Buffer->IsTransient()
186 Возвращает TransientBuffer || GetDescriptor().bIsTransient
```

<a id="sym-821410"></a>

## Blob::SetHistogram

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 190 · function

```
void Blob::SetHistogram(BlobPtr InHistogram)
```

AST · строки 190–190

```
190 Вызывает check(!Histogram)
190 Записывает в Histogram значение InHistogram
```

<a id="sym-821411"></a>

## Blob::HasHistogram

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 192 · function

```
bool Blob::HasHistogram() const
```

Результат определяет оператор != для левого операнда Histogram и правого операнда nullptr.

AST · строки 192–192

```
192 Возвращает Histogram != nullptr
```

<a id="sym-821412"></a>

## Blob::CalculateMipHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 198 · prototype

```
UE_API CHashPtr Blob::CalculateMipHash(CHashPtr MainHash,int32 Level)
```

[Разбор связанной реализации](symbols-0822.md#sym-821339)

<a id="sym-821413"></a>

## Blob::CalculateMipHashes

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blob.h, строка 199 · prototype

```
UE_API CHashPtrVec Blob::CalculateMipHashes(CHashPtr MainHash,CHashPtr ParentHash,int32 Level)
```

[Разбор связанной реализации](symbols-0822.md#sym-821340)

<a id="sym-821414"></a>

## T_BlobRef::CheckReleaseStrongRef

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 34 · function

```
BlobTypePtr T_BlobRef::CheckReleaseStrongRef() const
```

AST · строки 34–53

```
36 Ветка препроцессора — #if BLOB_REF_SIMPLE == 0
37   Если (KeepStrong)
38     Возвращает PtrStrong
40   Объявляет — auto SPtr = PtrStrong;
43   Записывает в Hash значение PtrStrong->Hash()
46   Если (Hash)
47     Записывает в PtrStrong значение nullptr
49   Возвращает SPtr
50   Ветка препроцессора — #else
51     Возвращает PtrStrong
```

<a id="sym-821415"></a>

## T_BlobRef::CheckShouldKeepStrongRef

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 55 · prototype

```
void T_BlobRef::CheckShouldKeepStrongRef()
```

[Разбор связанной реализации](symbols-0822.md#sym-821542)

<a id="sym-821416"></a>

## T_BlobRef::T_BlobRef

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 58 · function

```
T_BlobRef::T_BlobRef()
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-821417"></a>

## T_BlobRef::~T_BlobRef

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 62 · function

```
T_BlobRef::~T_BlobRef()
```

AST · строки 62–68

```
64 Ветка препроцессора — #if DEBUG_BLOB_REF_KEEPING == 1
65   Если (PtrStrong && PtrStrong.use_count() == 1)
66     Вызывает check(!TextureGraphEngine::Blobber()->IsBlobReferenced(PtrStrong.get()))
```

<a id="sym-821418"></a>

## T_BlobRef::T_BlobRef

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 71 · function

```
T_BlobRef::T_BlobRef(BlobTypePtrW Ptr,bool CheckBlobber=true)
```

AST · строки 71–87

```
71 Инициализирует — : PtrWeak(Ptr), CheckCached(CheckBlobber)
73 Если (PtrWeak.expired())
74   Завершает вызов без значения
76 Объявляет — auto SPtr = PtrWeak.lock();
79 Записывает в Hash значение SPtr->Hash()
81 Если (CheckBlobber || SPtr->IsTransient())
82   Вызывает CheckShouldKeepStrongRef()
85 Если (!Hash || KeepStrong)
86   Записывает в PtrStrong значение SPtr
```

<a id="sym-821419"></a>

## T_BlobRef::T_BlobRef

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 89 · function

```
T_BlobRef::T_BlobRef(BlobTypePtr Ptr,bool CheckBlobber=true)
```

AST · строки 89–102

```
89 Инициализирует — : PtrWeak(Ptr), CheckCached(CheckBlobber)
91 Если (!Ptr)
92   Завершает вызов без значения
94 Записывает в Hash значение Ptr->Hash()
96 Если (CheckBlobber || Ptr->IsTransient())
97   Вызывает CheckShouldKeepStrongRef()
100 Если (!Hash || KeepStrong)
101   Записывает в PtrStrong значение Ptr
```

<a id="sym-821420"></a>

## T_BlobRef::T_BlobRef

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 104 · function

```
T_BlobRef::T_BlobRef(BlobTypePtr Ptr,bool KeepStrong_,bool CheckBlobber)
```

AST · строки 104–119

```
104 Инициализирует — : KeepStrong(KeepStrong_), CheckCached(CheckBlobber)
106 Вызывает check(Ptr)
108 Если ((!KeepStrong && CheckBlobber) || Ptr->IsTransient())
109   Вызывает CheckShouldKeepStrongRef()
111 Если (KeepStrong)
112   Записывает в PtrStrong значение Ptr
114 Записывает в PtrWeak значение Ptr
115 Записывает в Hash значение Ptr->Hash()
118 Вызывает check(Hash)
```

<a id="sym-821421"></a>

## T_BlobRef::T_BlobRef

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 122 · function

```
T_BlobRef::T_BlobRef(BlobTypePtr Ptr,bool KeepStrong,bool CheckBlobber=false)
```

AST · строки 122–124

```
122 Инициализирует — : PtrStrong(Ptr)
123 Пустое тело функции.
```

<a id="sym-821422"></a>

## T_BlobRef::T_BlobRef

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 125 · function

```
T_BlobRef::T_BlobRef(const BlobTypePtr & Ptr)
```

AST · строки 125–127

```
125 Инициализирует — : PtrStrong(Ptr)
126 Пустое тело функции.
```

<a id="sym-821423"></a>

## T_BlobRef::T_BlobRef

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 129 · function

```
T_BlobRef::T_BlobRef(const T_BlobRef<BlobType> & RHS)
```

AST · строки 129–131

```
129 Инициализирует — : PtrStrong(RHS.PtrStrong)
130 Пустое тело функции.
```

<a id="sym-821424"></a>

## T_BlobRef::get

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 134 · prototype

```
std::shared_ptr<BlobType> T_BlobRef::get() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821543)

<a id="sym-821425"></a>

## T_BlobRef::lock

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 135 · function

```
BlobTypePtr T_BlobRef::lock() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает get()
```

<a id="sym-821426"></a>

## T_BlobRef::expired

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 140 · function

```
bool T_BlobRef::expired() const
```

AST · строки 140–143

```
142 Возвращает !get()
```

<a id="sym-821427"></a>

## T_BlobRef::operator ->

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 145 · function

```
BlobType * T_BlobRef::operator ->() const
```

AST · строки 145–148

```
147 Возвращает get().get()
```

<a id="sym-821428"></a>

## T_BlobRef::operator ==

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 150 · function

```
bool T_BlobRef::operator ==(const BlobTypeRef & RHS) const
```

AST · строки 150–150

```
150 Возвращает get() == RHS.get()
```

<a id="sym-821429"></a>

## T_BlobRef::operator !=

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 151 · function

```
bool T_BlobRef::operator !=(const DeviceBufferRef & RHS) const
```

AST · строки 151–151

```
151 Возвращает get() != RHS.get()
```

<a id="sym-821430"></a>

## T_BlobRef::operator !=

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 152 · function

```
bool T_BlobRef::operator !=(const BlobType * RHS) const
```

AST · строки 152–152

```
152 Возвращает get().get() != RHS
```

<a id="sym-821431"></a>

## T_BlobRef::operator ==

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 154 · function

```
bool T_BlobRef::operator ==(const BlobType * RHS) const
```

AST · строки 154–158

```
155 Возвращает get().get() == RHS || *GetHash() == RHS->Hash() || *GetHash() == *RHS->Hash()
```

<a id="sym-821432"></a>

## T_BlobRef::operator =

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 160 · function

```
BlobTypeRef & T_BlobRef::operator =(const BlobTypeRef & RHS) const
```

Границы Ctags · строки 160–190

```
162 Ветка препроцессора — #if BLOB_REF_SIMPLE == 0
163   Записывает в PtrWeak значение RHS.PtrWeak
164   Записывает в Hash значение RHS.Hash
166   Ветка препроцессора — #if DEBUG_BLOB_REF_KEEPING == 1
167     Если (PtrStrong)
169       Если (PtrStrong.use_count() == 1)
170         Вызывает check(!TextureGraphEngine::Blobber()->IsBlobReferenced(PtrStrong.get()))
174   Записывает в PtrStrong значение RHS.PtrStrong
175   Записывает в KeepStrong значение RHS.KeepStrong
176   Записывает в CheckCached значение RHS.CheckCached
178   Если (RHS)
180     Вызывает check(!PtrWeak.expired())
182     Если (!Hash)
183       Записывает в PtrStrong значение PtrWeak.lock()
185   Ветка препроцессора — #else
186     Записывает в PtrStrong значение RHS.PtrStrong
189 Возвращает const_cast<BlobTypeRef&>(*this)
```

<a id="sym-821433"></a>

## T_BlobRef::operator bool

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 192 · function

```
T_BlobRef::operator bool() const
```

Границы Ctags · строки 192–192

```
192 Возвращает !!get()
```

<a id="sym-821434"></a>

## T_BlobRef::operator std::shared_ptr<BlobType>

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 193 · function

```
T_BlobRef::operator std::shared_ptr<BlobType>() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 193–193

```
193 Возвращает get()
```

<a id="sym-821435"></a>

## T_BlobRef::Finalise

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 195 · function

```
void T_BlobRef::Finalise()
```

AST · строки 195–202

```
197 Ветка препроцессора — #if BLOB_REF_SIMPLE == 0
198   Вызывает get()
199   Вызывает check(!PtrStrong)
200   Вызывает check(Hash)
```

<a id="sym-821436"></a>

## T_BlobRef::ShouldCheckCached

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 205 · function

```
bool T_BlobRef::ShouldCheckCached() const
```

AST · строки 205–205

```
205 Возвращает CheckCached
```

<a id="sym-821437"></a>

## T_BlobRef::IsKeepStrong

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 206 · function

```
bool T_BlobRef::IsKeepStrong() const
```

AST · строки 206–206

```
206 Возвращает KeepStrong
```

<a id="sym-821438"></a>

## T_BlobRef::GetHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 207 · function

```
CHashPtr T_BlobRef::GetHash() const
```

AST · строки 207–207

```
207 Вызывает check(get())
207 Возвращает Hash
```

<a id="sym-821439"></a>

## T_BlobRef::IsKeepStrong

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 209 · function

```
bool T_BlobRef::IsKeepStrong() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 209–209

```
209 Возвращает true
```

<a id="sym-821440"></a>

## T_BlobRef::GetHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 210 · function

```
CHashPtr T_BlobRef::GetHash() const
```

AST · строки 210–210

```
210 Вызывает check(get())
210 Возвращает get()->Hash()
```

<a id="sym-821441"></a>

## T_BlobRef::IsNull

Plugins/TextureGraph/Source/TextureGraphEngine/Data/BlobRef.h, строка 213 · function

```
bool T_BlobRef::IsNull() const
```

AST · строки 213–213

```
213 Возвращает !get()
```

<a id="sym-821442"></a>

## DEFINE_LOG_CATEGORY

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogBlob)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-821443"></a>

## Blobber::Blobber

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 18 · function

```
Blobber::Blobber()
```

AST · строки 18–22

```
20 Записывает в ObserverSource значение std::make_shared<BlobberObserverSource>()
21 Записывает в ShouldPrintStats значение false
```

<a id="sym-821444"></a>

## Blobber::~Blobber

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 24 · function

```
Blobber::~Blobber()
```

AST · строки 24–28

```
26 Вызывает TransientBlobs.clear()
27 Вызывает BlobCache.Empty()
```

<a id="sym-821445"></a>

## Blobber::FindInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 30 · function

```
Blobber::BlobCacheEntryPtr Blobber::FindInternal(HashType Hash)
```

AST · строки 30–103

```
32 Если (!bEnableCache)
34   Вызывает UE_LOGF(LogBlob, VeryVerbose, "CACHING DISABLED!")
35   Возвращает nullptr
38 Если (TextureGraphEngine::IsDestroying())
39   Возвращает nullptr
41 Вызывает SCOPE_CYCLE_COUNTER(STAT_Blobber_Find)
43 Вызывает UE_LOGF(LogBlob, VeryVerbose, "Blobber Find_Internal: %#016llx", Hash)
45 Объявляет — FScopeLock CacheLock(&BlobLookupLock);
46 Объявляет — HashType OrgHash = Hash;
47 Объявляет — static const int32 MaxIter = 4;
49 Объявляет — int32 NumIter = 0;
51 Цикл с условием — while (Hash != DataUtil::GNullHash && NumIter++ < MaxIter)
53   Вызывает check(Hash != DataUtil::GNullHash)
54   Объявляет — const BlobCacheEntryPtr* BlobEntry = BlobCache.Find(Hash, false);
57   Если (BlobEntry != nullptr)
59     Вызывает UE_LOGF(LogBlob, VeryVerbose, "Blobber Find_Internal: %#016llu => %ls", Hash, *(*BlobEntry)->BlobObj->Name())
60     Возвращает *BlobEntry
65   Объявляет — FScopeLock HashLock(&HashMutex);
67   Объявляет — auto HashIter = HashMappings.find(Hash);
71   Если (HashIter == HashMappings.end())
73     Вызывает UE_LOGF(LogBlob, VeryVerbose, "Blobber Find_Internal: %#016llx => NONE", Hash)
74     Возвращает nullptr
78   Если (HashIter->second->Value() == Hash)
80     Вызывает UE_LOGF(LogBlob, VeryVerbose, "Blobber Find_Internal: %#016llx => NONE", Hash)
81     Возвращает nullptr
85   Объявляет — CHashPtr MappedHash = HashIter->second;
86   Вызывает UE_LOGF(LogBlob, VeryVerbose, "Blobber Find_Internal Remapped: %#016llu => %#016llu", Hash, MappedHash->Value())
88   Если (Hash == *MappedHash)
90     Вызывает HashMappings.erase(HashIter)
91     Возвращает nullptr
94   Вызывает check(Hash != *MappedHash)
95   Записывает в Hash значение MappedHash->Value()
98   Вызывает check(Hash != OrgHash)
102 Возвращает nullptr
```

<a id="sym-821446"></a>

## Blobber::IsBlobCached

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 105 · function

```
bool Blobber::IsBlobCached(HashType Hash)
```

AST · строки 105–109

```
107 Объявляет — BlobCacheEntryPtr Entry = FindInternal(Hash);
108 Возвращает Entry != nullptr
```

<a id="sym-821447"></a>

## Blobber::FindSingle

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 111 · function

```
BlobRef Blobber::FindSingle(HashType Hash)
```

AST · строки 111–141

```
113 Вызывает UE_LOGF(LogBlob, VeryVerbose, "Blobber Find_Single: %#016llx", Hash)
115 Объявляет — BlobCacheEntryPtr Entry = FindInternal(Hash);
117 Если (Entry)
119   Если (Entry->BlobObj->IsTiled())
122     Объявляет — TiledBlobPtr TiledResult = Entry->AsTiledBlob();
124     Если (TiledResult->Rows() == 1 && TiledResult->Cols() == 1)
126       Объявляет — BlobPtr Tile = TiledResult->GetTile(0, 0);
127       Вызывает check(Tile)
128       Возвращает Tile
134     Возвращает BlobRef(std::static_pointer_cast<Blob>(TiledResult), false)
137   Возвращает BlobRef(Entry->BlobObj, false)
140 Возвращает BlobRef()
```

<a id="sym-821448"></a>

## Blobber::FindTiled

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 143 · function

```
TiledBlobRef Blobber::FindTiled(HashType Hash)
```

AST · строки 143–164

```
145 Вызывает UE_LOGF(LogBlob, VeryVerbose, "Blobber Find_Tiled: %#016llx", Hash)
147 Объявляет — BlobCacheEntryPtr Entry = FindInternal(Hash);
149 Если (Entry)
151   Если (!Entry->BlobObj->IsTiled())
153     Объявляет — BlobPtrTiles Tiles(1, 1);
154     Записывает в Tiles[0][0] значение BlobRef(Entry->BlobObj)
157     Возвращает TiledBlobRef(std::make_shared<TiledBlob>(Entry->BlobObj->GetDescriptor(), Tiles), true, false)
160   Возвращает TiledBlobRef(Entry->AsTiledBlob(), false)
163 Возвращает TiledBlobRef()
```

<a id="sym-821449"></a>

## Blobber::UpdateTransient

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 166 · function

```
void Blobber::UpdateTransient()
```

AST · строки 166–187

```
168 Объявляет — auto Iter = TransientBlobs.begin();
169 Цикл с условием — while (Iter != TransientBlobs.end())
171   Объявляет — BlobCacheEntryPtr& Entry = *Iter;
174   Если (Entry->BlobObj.use_count() == 1)
177     Объявляет — auto Hash = Entry->BlobObj->Hash()->Value();
178     Вызывает UE_LOGF(LogBlob, VeryVerbose, "Removing bIsTransient blob %ls (Hash: %llu)", *Entry->BlobObj->DisplayName(), Hash)
179     Вызывает BlobCache.Remove(Hash)
180     Записывает в Iter значение TransientBlobs.erase(Iter)
182   Иначе
184     Операция — ++Iter
```

<a id="sym-821450"></a>

## Blobber::UpdateTouchedHashes

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 189 · function

```
void Blobber::UpdateTouchedHashes()
```

AST · строки 189–210

```
191 Вызывает check(IsInGameThread())
193 Перебор — for (CHashPtr Hash : TouchedHashes)
195   Объявляет — auto HashValue = Hash->Value();
196   Объявляет — const BlobCacheEntryPtr* Entry = BlobCache.Find(HashValue, true);
198   Если (Entry && *Entry)
200     Вызывает BlobCache.Touch(HashValue)
201     Записывает в (*Entry)->AccessTimestamp значение Util::Time()
203     Объявляет — auto BlobObj = (*Entry)->BlobObj;
204     Если (BlobObj && BlobObj->GetBufferRef())
205       Вызывает BlobObj->GetBufferRef()->GetOwnerDevice()->Touch(HashValue)
209 Вызывает TouchedHashes.clear()
```

<a id="sym-821451"></a>

## Blobber::BlobCacheEntry::~BlobCacheEntry

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 212 · function

```
Blobber::BlobCacheEntry::~BlobCacheEntry()
```

Передаёт управление UE_LOGF с аргументами LogBlob, VeryVerbose, "Deleting blob cache entry ...". Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 212–215

```
214 Вызывает UE_LOGF(LogBlob, VeryVerbose, "Deleting blob cache entry ...")
```

<a id="sym-821452"></a>

## Blobber::UpdateBlobCache

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 217 · function

```
void Blobber::UpdateBlobCache()
```

AST · строки 217–282

```
219 Ветка препроцессора — #if UE_BUILD_DEBUG
220   Если (!EnableGC)
222     Вызывает UE_LOGF(LogBlob, Warning, "GC DISABLED!")
223     Завершает вызов без значения
226 Вызывает check(IsInGameThread())
228 Объявляет — FScopeLock Lock(&BlobLookupLock);
229 Объявляет — auto Iter = BlobCache.GetCache().begin();
230 Объявляет — bool bStop = false;
231 Объявляет — HashTypeVec HashesToRemove;
232 Объявляет — int32 IterCount = 0;
233 Объявляет — double PrevTimestamp = -1;
235 Цикл с условием — while (Iter != BlobCache.GetCache().end() && !bStop)
237   Объявляет — BlobCacheEntryPtr& Entry = *Iter;
238   Вызывает check(Entry && Entry->BlobObj)
241   Если (Entry->BlobObj.use_count() == 1)
243     Вызывает UE_LOGF(LogBlob, VeryVerbose, "Removing permanent blob %ls (Hash: %llu)", *Entry->BlobObj->DisplayName(), Entry->BlobObj->Hash()->Value())
244     Вызывает HashesToRemove.push_back(Iter.Key())
246     Объявляет — HashTypeVec IntermediateHashes = Entry->BlobObj->Hash()->GetIntermediateHashes();
247     Если (!IntermediateHashes.empty())
248       Вызывает HashesToRemove.insert(HashesToRemove.end(), IntermediateHashes.begin(), IntermediateHashes.end())
250     Если (Entry->BlobObj->Hash()->Value() != Iter.Key())
251       Вызывает HashesToRemove.push_back(Entry->BlobObj->Hash()->Value())
253   Иначе
260   Объявляет — double CurrTimestamp = Entry->AccessTimestamp;
261   Вызывает check(PrevTimestamp < 0 || PrevTimestamp <= CurrTimestamp)
263   Записывает в PrevTimestamp значение CurrTimestamp
265   Операция — IterCount++
266   Операция — ++Iter
269 Если (!HashesToRemove.empty())
271   Вызывает UE_LOGF(LogBlob, VeryVerbose, "Removing num items from the cache: %llu", HashesToRemove.size())
272   Цикл — for (size_t RemoveIndex = 0; RemoveIndex < HashesToRemove.size(); RemoveIndex++)
274     Объявляет — HashType HashToRemove = HashesToRemove[RemoveIndex];
275     Вызывает BlobCache.Remove(HashToRemove)
277     Объявляет — auto MappingIter = HashMappings.find(HashToRemove);
278     Если (MappingIter != HashMappings.end())
279       Вызывает HashMappings.erase(MappingIter)
```

<a id="sym-821453"></a>

## Blobber::UpdateIdle

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 284 · function

```
AsyncJobResultPtr Blobber::UpdateIdle()
```

AST · строки 284–303

```
286 Если (LastIdleUpdateTimestamp > InvalidateTimestamp)
287   Возвращает cti::make_ready_continuable<JobResultPtr>(std::make_shared<JobResult>())
290 Вызывает UpdateTransient()
293 Вызывает UpdateTouchedHashes()
296 Вызывает UpdateBlobCache()
299 Вызывает PrintStats()
301 Записывает в LastIdleUpdateTimestamp значение Util::Time()
302 Возвращает cti::make_ready_continuable<JobResultPtr>(std::make_shared<JobResult>())
```

<a id="sym-821454"></a>

## Blobber::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 305 · function

```
void Blobber::Update(float DT)
```

AST · строки 305–320

```
307 Вызывает SCOPE_CYCLE_COUNTER(STAT_Blobber_Update)
318 Если (!TextureGraphEngine::IsTestMode())
319   Вызывает ObserverSource->Broadcast()
```

<a id="sym-821455"></a>

## Blobber::PrintStats

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 322 · function

```
void Blobber::PrintStats()
```

AST · строки 322–383

```
324 Записывает в TimeStatsPrinted значение Util::Time()
326 Объявляет — FScopeLock Lock(&BlobLookupLock);
327 Объявляет — size_t NumObjects = BlobCache.GetCache().Num();
330 Если (!NumObjects)
331   Завершает вызов без значения
333 Объявляет — size_t NumTransient = TransientBlobs.size();
334 Объявляет — size_t NumThumbnails = 0;
335 Объявляет — size_t NumLargeImages = 0;
336 Объявляет — float ThumbnailMemUsage = 0;
337 Объявляет — float LargeImageMemUsage = 0;
338 Объявляет — size_t NumBuffers = 0;
339 Объявляет — size_t NumTiled = 0;
341 Объявляет — auto Iter = BlobCache.GetCache().begin();
343 Цикл с условием — while (Iter != BlobCache.GetCache().end())
345   Объявляет — BlobCacheEntryPtr& Entry = *Iter;
346   Объявляет — BlobPtr BlobObj = Entry->BlobObj;
347   Объявляет — const BufferDescriptor& Desc = BlobObj->GetDescriptor();
348   Объявляет — float* MemUsage = &LargeImageMemUsage;
350   Если (BlobObj->GetWidth() <= RenderMaterial_Thumbnail::GThumbWidth || BlobObj->GetHeight() <= RenderMaterial_Thumbnail::GThumbHeight)
352     Операция — NumThumbnails++
353     Записывает в MemUsage значение &ThumbnailMemUsage
355   Иначе
356     Операция — NumLargeImages++
358   Если (BlobObj->IsTiled())
359     Операция — NumTiled++
361   Объявляет — auto Buffer = BlobObj->GetBufferRef();
363   Если (Buffer)
365     Обновляет *MemUsage операцией += с (float)Buffer->MemSize()
366     Операция — NumBuffers++
369   Операция — ++Iter
372 Объявляет — static constexpr float MBConv = 1024.0f * 1024.0f;
373 Записывает в ThumbnailMemUsage значение ThumbnailMemUsage / MBConv
374 Записывает в LargeImageMemUsage значение LargeImageMemUsage / MBConv
376 Вызывает UE_LOGF(LogBlob, VeryVerbose, "===== BEGIN Blobber STATS =====")
378 Вызывает UE_LOGF(LogBlob, VeryVerbose, "Total Objects    : %llu (Transient: %llu, Tiled: %llu)", NumObjects, NumTransient, NumTiled)
379 Вызывает UE_LOGF(LogBlob, VeryVerbose, "Num Large Images	: %llu (Thumbnails: %llu)", NumLargeImages, NumThumbnails)
380 Вызывает UE_LOGF(LogBlob, VeryVerbose, "Large Image Mem  : %0.2f MB (Thumbnail Mem: %0.2f MB)", LargeImageMemUsage, ThumbnailMemUsage)
382 Вызывает UE_LOGF(LogBlob, VeryVerbose, "===== END Blobber STATS   =====")
```

<a id="sym-821456"></a>

## Blobber::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 385 · function

```
BlobRef Blobber::Create(Device * Dev,RawBufferPtr Raw)
```

AST · строки 385–394

```
387 Вызывает check(Dev)
388 Вызывает check(Raw)
389 Вызывает check(!Raw->Hash()->IsTemp())
391 Объявляет — DeviceBufferRef DevBuffer = Dev->Create(Raw);
393 Возвращает Create(DevBuffer)
```

<a id="sym-821457"></a>

## Blobber::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 396 · function

```
BlobRef Blobber::Create(DeviceBufferRef DevBuffer,bool NoCache)
```

AST · строки 396–401

```
398 Вызывает check(!DevBuffer->Hash()->IsTemp())
399 Объявляет — BlobPtr BlobObj = std::make_shared<Blob>(DevBuffer);
400 Возвращает !NoCache ? AddInternal(BlobObj, BlobCacheOptions()) : BlobRef(BlobObj)
```

<a id="sym-821458"></a>

## Blobber::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 403 · function

```
BlobRef Blobber::Create(const BufferDescriptor & Desc)
```

AST · строки 403–412

```
405 Объявляет — Device* NullDevice = TextureGraphEngine::GetDeviceManager()->GetDevice(DeviceType::Null);
406 Объявляет — RawBufferPtr Raw = std::make_shared<RawBuffer>(Desc);
407 Объявляет — DeviceBufferRef DevBuffer = NullDevice->Create(Raw);
409 Объявляет — BlobPtr BlobObj = std::make_shared<Blob>(DevBuffer);
411 Возвращает AddInternal(BlobObj, BlobCacheOptions())
```

<a id="sym-821459"></a>

## Blobber::UpdateGloballyUniqueHashInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 414 · function

```
void Blobber::UpdateGloballyUniqueHashInternal(HashType OldValue)
```

AST · строки 414–430

```
417 Объявляет — auto Iter = GlobalHashes.find(OldValue);
419 Если (Iter != GlobalHashes.end())
421   Объявляет — CHashPtr Hash = Iter->second;
423   Если (Hash->Value() != OldValue)
426     Вызывает GlobalHashes.erase(Iter)
427     Записывает в GlobalHashes[Hash->Value()] значение Hash
```

<a id="sym-821460"></a>

## Blobber::ClearCache

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 432 · function

```
void Blobber::ClearCache()
```

AST · строки 432–454

```
434 Вызывает check(IsInGameThread())
435 Вызывает check(TextureGraphEngine::IsTestMode())
437 Объявляет — FScopeLock Lock(&BlobLookupLock);
439 Ветка препроцессора — #if DEBUG_BLOB_REF_KEEPING == 1
440   Объявляет — FScopeLock RefLock(&ReferencedBlobsLock);
441   Вызывает ReferencedBlobs.clear()
444 Вызывает TransientBlobs.clear()
445 Вызывает BlobCache.Empty()
446 Вызывает HashMappings.clear()
447 Вызывает GlobalHashes.clear()
449 Цикл — for (size_t di = 0; di < TextureGraphEngine::GetDeviceManager()->GetNumDevices(); di++)
451   Если (TextureGraphEngine::GetDeviceManager()->GetDevice(di))
452     Вызывает TextureGraphEngine::GetDeviceManager()->GetDevice(di)->ClearCache()
```

<a id="sym-821461"></a>

## Blobber::AddReferencedBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 457 · function

```
void Blobber::AddReferencedBlob(Blob * BlobObj,JobArg * Arg)
```

AST · строки 457–480

```
459 Объявляет — FScopeLock Lock(&ReferencedBlobsLock);
461 Объявляет — auto Iter = ReferencedBlobs.find(BlobObj);
463 Если (Iter == ReferencedBlobs.end())
465   Объявляет — DebugRefBlob Ref;
466   Записывает в Ref.RefCount значение 1
468   Если (Arg)
469     Вызывает Ref.JobArgs.push_back(Arg)
471   Записывает в ReferencedBlobs[BlobObj] значение Ref
473 Иначе
475   Если (Arg)
476     Вызывает Iter->second.JobArgs.push_back(Arg)
478   Операция — Iter->second.RefCount++
```

<a id="sym-821462"></a>

## Blobber::RemoveReferencedBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 482 · function

```
void Blobber::RemoveReferencedBlob(Blob * BlobObj,JobArg * Arg)
```

AST · строки 482–500

```
484 Объявляет — FScopeLock Lock(&ReferencedBlobsLock);
486 Объявляет — auto Iter = ReferencedBlobs.find(BlobObj);
487 Вызывает check(Iter != ReferencedBlobs.end())
489 Операция — Iter->second.RefCount--
490 Если (Arg)
492   Объявляет — auto ArgIter = std::find(Iter->second.JobArgs.begin(), Iter->second.JobArgs.end(), Arg);
494   Если (ArgIter != Iter->second.JobArgs.end())
495     Вызывает Iter->second.JobArgs.erase(ArgIter)
498 Если (Iter->second.RefCount <= 0)
499   Вызывает ReferencedBlobs.erase(Iter)
```

<a id="sym-821463"></a>

## Blobber::IsBlobReferenced

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 502 · function

```
bool Blobber::IsBlobReferenced(Blob * BlobObj)
```

AST · строки 502–523

```
504 Объявляет — FScopeLock Lock(&ReferencedBlobsLock);
506 Объявляет — auto Iter = ReferencedBlobs.find(BlobObj);
522 Возвращает Iter != ReferencedBlobs.end()
```

<a id="sym-821464"></a>

## Blobber::UpdateMappingInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 526 · function

```
void Blobber::UpdateMappingInternal(HashType OldValue,CHashPtr NewValue)
```

AST · строки 526–555

```
528 Вызывает check(IsInGameThread())
531 Объявляет — auto Iter = HashMappings.find(OldValue);
533 Если (Iter != HashMappings.end())
535   Объявляет — CHashPtr RHS = Iter->second;
539   Если (*RHS == *NewValue)
540     Завершает вызов без значения
544   Если (RHS->Value() != OldValue)
546     Вызывает UE_LOGF(LogBlob, VeryVerbose, "Hash Remapping: %llu => %llu => %llu", OldValue, RHS->Value(), NewValue->Value())
547     Вызывает AddHashMapping(RHS->Value(), NewValue)
551 Вызывает UE_LOGF(LogBlob, VeryVerbose, "Hash Remapping: %llu => %llu", OldValue, NewValue->Value())
554 Вызывает AddHashMapping(OldValue, NewValue)
```

<a id="sym-821465"></a>

## Blobber::UpdateBlobLookupInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 557 · function

```
void Blobber::UpdateBlobLookupInternal(HashType OldValue,BlobPtr BlobObj)
```

AST · строки 557–581

```
559 Объявляет — CHashPtr NewValue = BlobObj->Hash();
561 Объявляет — FScopeLock Lock(&BlobLookupLock);
563 Объявляет — const BlobCacheEntryPtr* OldEntry = BlobCache.Find(OldValue, false);
566 Если (OldEntry)
568   Вызывает check(*OldEntry)
570   Если (BlobObj != (*OldEntry)->BlobObj || OldValue != NewValue->Value())
573     Объявляет — auto Options = (*OldEntry)->Options;
574     Вызывает BlobCache.Remove(OldValue)
577     Записывает в OldEntry значение nullptr
578     Вызывает AddBlobEntry(NewValue->Value(), BlobObj, Options)
```

<a id="sym-821466"></a>

## Blobber::UpdateBlobHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 583 · function

```
void Blobber::UpdateBlobHash(HashType OldHash,BlobRef InBlob)
```

AST · строки 583–621

```
585 Вызывает check(IsInGameThread())
587 Объявляет — BlobPtr BlobObj = InBlob.lock();
588 Вызывает check(BlobObj)
590 Объявляет — CHashPtr Hash = BlobObj->Hash();
596 Если (OldHash == Hash->Value())
598   Вызывает UE_LOGF(LogBlob, VeryVerbose, "Unchanged Hash passed for update: %llu. Ignoring ...", OldHash)
599   Завершает вызов без значения
603 Объявляет — FScopeLock Lock(&HashMutex);
606 Если (Hash->IsFinal())
608   Объявляет — auto BlobHashIter = HashMappings.find(Hash->Value());
609   Если (BlobHashIter != HashMappings.end())
610     Вызывает HashMappings.erase(BlobHashIter)
613 Вызывает UpdateGloballyUniqueHashInternal(OldHash)
614 Вызывает UpdateMappingInternal(OldHash, Hash)
617 Вызывает UpdateBlobLookupInternal(OldHash, BlobObj)
619 Если (!TextureGraphEngine::IsTestMode())
620   Вызывает ObserverSource->RemapHash(OldHash, Hash->Value())
```

<a id="sym-821467"></a>

## Blobber::UpdateHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 623 · function

```
void Blobber::UpdateHash(HashType OldHash,CHashPtr Hash)
```

AST · строки 623–668

```
625 Вызывает check(IsInGameThread())
628 Вызывает check(OldHash != DataUtil::GNullHash && Hash->IsValid())
630 Если (OldHash == Hash->Value())
632   Вызывает UE_LOGF(LogBlob, VeryVerbose, "Unchanged Hash passed for update: %llu. Ignoring ...", OldHash)
633   Завершает вызов без значения
636 Объявляет — BlobCacheEntryPtr Entry = FindInternal(OldHash);
638 Если (!Entry)
640   Вызывает AddHashMapping(OldHash, Hash)
641   Завершает вызов без значения
644 Объявляет — BlobPtr BlobObj = Entry->BlobObj;
646 Если (!BlobObj->IsTiled())
648   Объявляет — CHashPtr ExistingHash = BlobObj->Hash();
653   Если (ExistingHash->IsFinal())
655     Вызывает AddHashMapping(Hash->Value(), ExistingHash)
656     Вызывает AddHashMapping(OldHash, ExistingHash)
658   Иначе
659     Вызывает BlobObj->GetBufferRef()->SetHash(Hash)
661 Иначе
663   Объявляет — TiledBlobPtr TiledBlobObj = std::static_pointer_cast<TiledBlob>(BlobObj);
664   Записывает в TiledBlobObj->HashValue значение Hash
667 Вызывает UpdateBlobHash(OldHash, BlobObj)
```

<a id="sym-821468"></a>

## Blobber::AddGloballyUniqueHashInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 670 · function

```
CHashPtr Blobber::AddGloballyUniqueHashInternal(CHashPtr Hash)
```

AST · строки 670–684

```
672 Вызывает check(Hash)
674 Объявляет — auto Iter = GlobalHashes.find(Hash->Value());
676 Если (Iter == GlobalHashes.end())
678   Записывает в GlobalHashes[Hash->Value()] значение Hash
680   Возвращает Hash
683 Возвращает Iter->second
```

<a id="sym-821469"></a>

## Blobber::Touch

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 686 · function

```
void Blobber::Touch(const Blob * BlobObj)
```

AST · строки 686–717

```
688 Вызывает check(IsInGameThread())
690 Объявляет — CHashPtr Hash = BlobObj->Hash();
691 Вызывает TouchedHashes.push_back(Hash)
693 Записывает в InvalidateTimestamp значение Util::Time()
700 Ветка препроцессора — #if 0
701   Если (BlobObj->IsTiled())
702     Завершает вызов без значения
705 Ветка препроцессора — #if 0
706   Объявляет — size_t numDevices = Engine::DVM()->NumDevices();
707   Объявляет — HashType blobHash = Hash->Value();
709   Цикл — for (size_t dvi = 0; dvi < numDevices; dvi++)
711     Объявляет — Device* device = Engine::DVM()->GetDevice(dvi);
713     Если (device)
714       Вызывает device->Touch(blobHash)
```

<a id="sym-821470"></a>

## Blobber::AddHashMapping

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 719 · function

```
void Blobber::AddHashMapping(HashType LHS,CHashPtr RHS)
```

AST · строки 719–738

```
722 Если (LHS == RHS->Value())
723   Завершает вызов без значения
725 Вызывает UE_LOGF(LogBlob, VeryVerbose, "Blobber AddHashMapping: %#016llx => %#016llx", LHS, RHS->Value())
727 Объявляет — auto ExistingMapping = HashMappings.find(RHS->Value());
731 Если (!(ExistingMapping == HashMappings.end() || ExistingMapping->second->Value() != LHS))
733   Завершает вызов без значения
737 Записывает в HashMappings[LHS] значение RHS
```

<a id="sym-821471"></a>

## Blobber::AddTiledResult

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 740 · function

```
TiledBlobRef Blobber::AddTiledResult(TiledBlobPtr Result,BlobCacheOptions Options)
```

AST · строки 740–745

```
742 Вызывает check(Result)
743 Объявляет — CHashPtr LHash = Result->Hash();
744 Возвращает AddTiledResult(LHash, Result, Options)
```

<a id="sym-821472"></a>

## Blobber::AddTiledResult

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 747 · function

```
TiledBlobRef Blobber::AddTiledResult(CHashPtr LHash,TiledBlobPtr Result,BlobCacheOptions Options)
```

AST · строки 747–771

```
749 Объявляет — BlobRef Ret = AddResult(LHash, std::static_pointer_cast<Blob>(Result), Options);
750 Вызывает check(Ret->IsTiled())
752 Объявляет — TiledBlobPtr CachedPtr = std::static_pointer_cast<TiledBlob>(Ret.get());
753 Вызывает check(CachedPtr->IsTiled())
755 Если (CachedPtr && Result != CachedPtr)
757   Вызывает CachedPtr->AddLinkedBlob(Result)
770 Возвращает TiledBlobRef(std::static_pointer_cast<TiledBlob>(CachedPtr), Ret.IsKeepStrong(), false)
```

<a id="sym-821473"></a>

## Blobber::AddResult

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 773 · function

```
BlobRef Blobber::AddResult(CHashPtr LHash,BlobRef Result,BlobCacheOptions Options)
```

AST · строки 773–817

```
775 Объявляет — CHashPtr RHash = Result->Hash();
776 Вызывает check(RHash && RHash->IsValid())
778 Если (*RHash != *LHash)
780   Объявляет — FScopeLock Lock(&HashMutex);
782   Объявляет — auto Iter = HashMappings.find(LHash->Value());
785   Если (Iter == HashMappings.end())
788     Вызывает AddHashMapping(LHash->Value(), RHash)
790     Если (!TextureGraphEngine::IsTestMode())
791       Вызывает ObserverSource->AddHash(LHash->Value())
793   Иначе
795     Объявляет — CHashPtr ExistingRHash = Iter->second;
798     Если (ExistingRHash != RHash && *ExistingRHash != *RHash)
804       Вызывает AddHashMapping(RHash->Value(), ExistingRHash)
807       Если (!Result->IsTiled())
810         Вызывает Result->GetBufferRef()->SetHash(ExistingRHash)
816 Возвращает Result
```

<a id="sym-821474"></a>

## Blobber::AddResult

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 819 · function

```
BlobRef Blobber::AddResult(CHashPtr LHash,BlobPtr InBlob,BlobCacheOptions Options)
```

AST · строки 819–830

```
821 Вызывает UE_LOGF(LogBlob, VeryVerbose, "AddResult: %#016llx => %ls", LHash->Value(), *InBlob->Name())
823 Вызывает check(LHash && LHash->IsValid())
824 Вызывает check(InBlob)
826 Объявляет — BlobRef Result = AddInternal(InBlob, Options);
827 Вызывает check(Result.get())
829 Возвращает AddResult(LHash, Result, Options)
```

<a id="sym-821475"></a>

## Blobber::Remove

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 832 · function

```
BlobPtr Blobber::Remove(HashType Hash)
```

AST · строки 832–838

```
834 Объявляет — FScopeLock Lock(&BlobLookupLock);
835 Объявляет — BlobCacheEntryPtr Entry = BlobCache.Remove(Hash);
836 Объявляет — auto BlobObj = Entry->BlobObj;
837 Возвращает BlobObj
```

<a id="sym-821476"></a>

## Blobber::AddBlobEntryThreadSafe

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 840 · function

```
void Blobber::AddBlobEntryThreadSafe(HashType Hash,BlobPtr BlobObj,BlobCacheOptions Options)
```

AST · строки 840–847

```
842 Если (!bEnableCache)
843   Завершает вызов без значения
845 Объявляет — FScopeLock Lock(&BlobLookupLock);
846 Вызывает AddBlobEntry(Hash, BlobObj, Options)
```

<a id="sym-821477"></a>

## Blobber::AddBlobEntry

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 849 · function

```
void Blobber::AddBlobEntry(HashType Hash,BlobPtr BlobObj,BlobCacheOptions Options)
```

AST · строки 849–879

```
851 Если (!bEnableCache)
852   Завершает вызов без значения
854 Ветка препроцессора — #if DEBUG_BLOB_REF_KEEPING == 1
855   Вызывает AddReferencedBlob(BlobObj.get(), nullptr)
859 Объявляет — const BlobCacheEntryPtr* ExistingEntry = BlobCache.Find(Hash, false);
861 Если (ExistingEntry && (*ExistingEntry)->BlobObj == BlobObj)
862   Завершает вызов без значения
864 Вызывает check(!ExistingEntry || (*ExistingEntry)->BlobObj != BlobObj)
866 Объявляет — BlobCacheEntryPtr Entry = std::make_shared<BlobCacheEntry>();
868 Записывает в Entry->BlobObj значение BlobObj
869 Записывает в Entry->Options значение Options
870 Записывает в Entry->CreateTimestamp значение Util::Time()
871 Записывает в Entry->AccessTimestamp значение Entry->CreateTimestamp
873 Если (Options.Discard || Options.NoCacheBatch || BlobObj->IsTransient())
874   Вызывает TransientBlobs.push_back(Entry)
876 Вызывает BlobCache.Insert(Hash, Entry)
878 Записывает в InvalidateTimestamp значение Util::Time()
```

<a id="sym-821478"></a>

## Blobber::RemoveHashMapping

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 881 · function

```
void Blobber::RemoveHashMapping(HashType Hash)
```

AST · строки 881–903

```
883 Вызывает UE_LOGF(LogBlob, Warning, "Removing incorrect hash mapping: %#016llx", Hash)
885 Объявляет — FScopeLock HashLock(&HashMutex);
887 Объявляет — auto HashIter = HashMappings.find(Hash);
891 Если (HashIter == HashMappings.end())
892   Завершает вызов без значения
895 Если (HashIter->second->Value() == Hash)
896   Завершает вызов без значения
899 Объявляет — CHashPtr MappedHash = HashIter->second;
901 Вызывает HashMappings.erase(HashIter)
902 Записывает в Hash значение MappedHash->Value()
```

<a id="sym-821479"></a>

## Blobber::AddInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 905 · function

```
BlobRef Blobber::AddInternal(BlobPtr BlobObj,BlobCacheOptions Options)
```

AST · строки 905–1005

```
907 Объявляет — CHashPtr Hash = BlobObj->Hash();
908 Вызывает check(Hash && !Hash->IsNull())
910 Вызывает UE_LOGF(LogBlob, VeryVerbose, "Blobber Add_Internal BlobObj: %#016llx => %ls", Hash->Value(), *BlobObj->Name())
912 Объявляет — BlobRef Existing = Find(Hash->Value());
915 Если (Existing)
918   Если (BlobObj->IsTiled() != Existing->IsTiled())
920     Вызывает UE_LOGF(LogBlob, VeryVerbose, "Tiled and non-tiled Result mix-up: %ls", *BlobObj->Name())
925     Если (BlobObj->IsTiled() && !Existing->IsTiled())
927       Вызывает UE_LOGF(LogBlob, VeryVerbose, "Incoming BlobObj is tiled and Existing isn't: %ls", *BlobObj->Name())
929       Объявляет — TiledBlobPtr TiledBlobObj = std::static_pointer_cast<TiledBlob>(BlobObj);
934       Если (TiledBlobObj->Rows() == 1 && TiledBlobObj->Cols() == 1)
936         Вызывает TiledBlobObj->SetTile(0, 0, Existing)
937         Возвращает BlobRef(std::static_pointer_cast<Blob>(TiledBlobObj), true, false)
941       Вызывает RemoveHashMapping(Hash->Value())
942       Записывает в Existing значение BlobRef()
946     Иначе
946       Если (!BlobObj->IsTiled() && Existing->IsTiled())
948         Вызывает UE_LOGF(LogBlob, VeryVerbose, "Incoming BlobObj is non-tiled and Existing is: %ls", *BlobObj->Name())
950         Объявляет — TiledBlobPtr ExistingTiled = std::static_pointer_cast<TiledBlob>(Existing.lock());
953         Если (ExistingTiled->Rows() == 1 && ExistingTiled->Cols() == 1)
957           Возвращает ExistingTiled->GetTile(0, 0).lock()
961         Вызывает RemoveHashMapping(Hash->Value())
962         Записывает в Existing значение BlobRef()
966   Если (Existing)
968     Вызывает check(BlobObj->IsTiled() == Existing->IsTiled())
969     Возвращает Existing
975 Если (Hash->IsFinal())
977   Объявляет — CHashPtr UniqueHash = AddGloballyUniqueHash(Hash);
978   Если (UniqueHash != Hash)
979     Вызывает BlobObj->SetHash(UniqueHash)
983 Вызывает AddBlobEntryThreadSafe(Hash->Value(), BlobObj, BlobCacheOptions())
985 Если (!BlobObj->IsTiled())
987   Объявляет — bool bIsTransient = BlobObj->GetBufferRef() ? BlobObj->GetBufferRef()->Descriptor().bIsTransient : false;
989   Если (!bIsTransient && !Options.Discard && !Options.NoCacheBatch && !BlobObj->IsTiled())
991     Если (BlobObj->GetBufferRef() && !Hash->IsFinal())
993       Объявляет — BlobHasherServicePtr BlobHasher = TextureGraphEngine::GetScheduler()->GetBlobHasherService().lock();
994       Если (BlobHasher)
996         Вызывает BlobHasher->Add(BlobRef(BlobObj, true, false))
1000     Вызывает UE_LOGF(LogBlob, Verbose, "Added BlobObj with Hash: %llu [Name: %ls]", Hash->Value(), *BlobObj->Name())
1004 Возвращает BlobObj
```

<a id="sym-821480"></a>

## Blobber::RegisterObserverSource

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 1013 · function

```
void Blobber::RegisterObserverSource(const BlobberObserverSourcePtr & observerSource)
```

AST · строки 1013–1026

```
1015 Если (TextureGraphEngine::IsTestMode())
1016   Завершает вызов без значения
1018 Если (observerSource)
1020   Записывает в ObserverSource значение observerSource
1022 Иначе
1024   Записывает в ObserverSource значение std::make_shared<BlobberObserverSource>()
```

<a id="sym-821481"></a>

## BlobberObserverSource::AddHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 1028 · function

```
void BlobberObserverSource::AddHash(HashType Hash)
```

AST · строки 1028–1032

```
1030 Объявляет — FScopeLock observerLock(&ObserverLock);
1031 Вызывает AddedHashStack.emplace_back(Hash)
```

<a id="sym-821482"></a>

## BlobberObserverSource::RemapHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 1034 · function

```
void BlobberObserverSource::RemapHash(HashType OldHash,HashType NewHash)
```

AST · строки 1034–1039

```
1036 Объявляет — FScopeLock observerLock(&ObserverLock);
1037 Вызывает RemappedHashStack.emplace_back(OldHash)
1038 Вызывает RemappedHashStack.emplace_back(NewHash)
```

<a id="sym-821483"></a>

## BlobberObserverSource::Broadcast

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.cpp, строка 1041 · function

```
void BlobberObserverSource::Broadcast()
```

AST · строки 1041–1059

```
1043 Объявляет — HashArray addedHashes;
1044 Объявляет — HashArray remappedHashes;
1047 Объявляет — FScopeLock observerLock(&ObserverLock);
1048 Записывает в addedHashes значение std::move(AddedHashStack)
1049 Записывает в remappedHashes значение std::move(RemappedHashStack)
1050 Вызывает AddedHashStack.clear()
1051 Вызывает RemappedHashStack.clear()
1054 Если (addedHashes.size() || remappedHashes.size())
1056   Вызывает BlobberUpdated(std::move(addedHashes), std::move(remappedHashes))
1057   Операция — Version++
```

<a id="sym-821484"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBlob,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-821485"></a>

## BlobberObserverSource::AddHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 33 · prototype

```
UE_API void BlobberObserverSource::AddHash(HashType Hash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821481)

<a id="sym-821486"></a>

## BlobberObserverSource::RemapHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 34 · prototype

```
UE_API void BlobberObserverSource::RemapHash(HashType OldHash,HashType NewHash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821482)

<a id="sym-821487"></a>

## BlobberObserverSource::Broadcast

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 48 · prototype

```
UE_API void BlobberObserverSource::Broadcast()
```

[Разбор связанной реализации](symbols-0822.md#sym-821483)

Комментарий исходника

```
Trigger the broadcast of the changes, this call is issued from the Blobber::Update function
```

<a id="sym-821488"></a>

## BlobberObserverSource::BlobberUpdated

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 51 · function

```
void BlobberObserverSource::BlobberUpdated(HashArray && InAddedHashes,HashArray && InRemappedHashes)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-821489"></a>

## BlobberObserverSource::BlobberObserverSource

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 54 · prototype

```
BlobberObserverSource::BlobberObserverSource()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-821490"></a>

## BlobberObserverSource::~BlobberObserverSource

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 55 · prototype

```
BlobberObserverSource::~BlobberObserverSource()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-821491"></a>

## BlobberObserverSource::GetVersion

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 57 · function

```
uint32 BlobberObserverSource::GetVersion() const
```

AST · строки 57–57

```
57 Возвращает Version
```

<a id="sym-821492"></a>

## Blobber::BlobCacheEntry::~BlobCacheEntry

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 83 · prototype

```
Blobber::BlobCacheEntry::~BlobCacheEntry()
```

[Разбор связанной реализации](symbols-0822.md#sym-821451)

<a id="sym-821493"></a>

## Blobber::BlobCacheEntry::AsTiledBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 85 · function

```
TiledBlobPtr Blobber::BlobCacheEntry::AsTiledBlob() const
```

AST · строки 85–85

```
85 Возвращает std::static_pointer_cast<TiledBlob>(BlobObj)
```

<a id="sym-821494"></a>

## Blobber::SetEnableGC

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 136 · function

```
void Blobber::SetEnableGC(bool InEnableGC)
```

Выполняет присваивание EnableGC из InEnableGC. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–136

```
136 Записывает в EnableGC значение InEnableGC
```

<a id="sym-821495"></a>

## Blobber::IsGCEnabled

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 137 · function

```
bool Blobber::IsGCEnabled() const
```

AST · строки 137–137

```
137 Возвращает EnableGC
```

<a id="sym-821496"></a>

## Blobber::AddReferencedBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 154 · prototype

```
UE_API void Blobber::AddReferencedBlob(Blob * BlobObj,JobArg * Arg)
```

[Разбор связанной реализации](symbols-0822.md#sym-821461)

<a id="sym-821497"></a>

## Blobber::RemoveReferencedBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 155 · prototype

```
UE_API void Blobber::RemoveReferencedBlob(Blob * BlobObj,JobArg * Arg)
```

[Разбор связанной реализации](symbols-0822.md#sym-821462)

<a id="sym-821498"></a>

## Blobber::IsBlobReferenced

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 156 · prototype

```
UE_API bool Blobber::IsBlobReferenced(Blob * BlobObj)
```

[Разбор связанной реализации](symbols-0822.md#sym-821463)

<a id="sym-821499"></a>

## Blobber::AddHashMapping

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 166 · prototype

```
UE_API void Blobber::AddHashMapping(HashType LHS,CHashPtr RHS)
```

[Разбор связанной реализации](symbols-0822.md#sym-821470)

<a id="sym-821500"></a>

## Blobber::AddBlobEntry

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 167 · prototype

```
UE_API void Blobber::AddBlobEntry(HashType Hash,BlobPtr BlobObj,BlobCacheOptions Options)
```

[Разбор связанной реализации](symbols-0822.md#sym-821477)

<a id="sym-821501"></a>

## Blobber::AddBlobEntryThreadSafe

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 168 · prototype

```
UE_API void Blobber::AddBlobEntryThreadSafe(HashType Hash,BlobPtr BlobObj,BlobCacheOptions Options)
```

[Разбор связанной реализации](symbols-0822.md#sym-821476)

<a id="sym-821502"></a>

## Blobber::RemoveHashMapping

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 169 · prototype

```
UE_API void Blobber::RemoveHashMapping(HashType Hash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821478)

<a id="sym-821503"></a>

## Blobber::PrintStats

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 171 · prototype

```
UE_API void Blobber::PrintStats()
```

[Разбор связанной реализации](symbols-0822.md#sym-821455)

<a id="sym-821504"></a>

## Blobber::AddInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 172 · prototype

```
UE_API BlobRef Blobber::AddInternal(BlobPtr BlobObj,BlobCacheOptions Options)
```

[Разбор связанной реализации](symbols-0822.md#sym-821479)

<a id="sym-821505"></a>

## Blobber::Remove

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 173 · prototype

```
UE_API BlobPtr Blobber::Remove(HashType Hash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821475)

<a id="sym-821506"></a>

## Blobber::AddGloballyUniqueHashInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 175 · prototype

```
UE_API CHashPtr Blobber::AddGloballyUniqueHashInternal(CHashPtr Hash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821468)

<a id="sym-821507"></a>

## Blobber::UpdateGloballyUniqueHashInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 176 · prototype

```
UE_API void Blobber::UpdateGloballyUniqueHashInternal(HashType OldValue)
```

[Разбор связанной реализации](symbols-0822.md#sym-821459)

<a id="sym-821508"></a>

## Blobber::UpdateMappingInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 177 · prototype

```
UE_API void Blobber::UpdateMappingInternal(HashType OldValue,CHashPtr NewValue)
```

[Разбор связанной реализации](symbols-0822.md#sym-821464)

<a id="sym-821509"></a>

## Blobber::UpdateBlobLookupInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 178 · prototype

```
UE_API void Blobber::UpdateBlobLookupInternal(HashType OldValue,BlobPtr BlobObj)
```

[Разбор связанной реализации](symbols-0822.md#sym-821465)

<a id="sym-821510"></a>

## Blobber::Touch

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 179 · prototype

```
UE_API void Blobber::Touch(const Blob * BlobObj)
```

[Разбор связанной реализации](symbols-0822.md#sym-821469)

<a id="sym-821511"></a>

## Blobber::FindInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 180 · prototype

```
UE_API BlobCacheEntryPtr Blobber::FindInternal(HashType Hash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821445)

<a id="sym-821512"></a>

## Blobber::AddResult

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 181 · prototype

```
UE_API BlobRef Blobber::AddResult(CHashPtr LHash,BlobRef Result,BlobCacheOptions Options)
```

[Разбор связанной реализации](symbols-0822.md#sym-821473)

<a id="sym-821513"></a>

## Blobber::UpdateTransient

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 182 · prototype

```
UE_API void Blobber::UpdateTransient()
```

[Разбор связанной реализации](symbols-0822.md#sym-821449)

<a id="sym-821514"></a>

## Blobber::UpdateTouchedHashes

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 183 · prototype

```
UE_API void Blobber::UpdateTouchedHashes()
```

[Разбор связанной реализации](symbols-0822.md#sym-821450)

<a id="sym-821515"></a>

## Blobber::UpdateBlobCache

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 184 · prototype

```
UE_API void Blobber::UpdateBlobCache()
```

[Разбор связанной реализации](symbols-0822.md#sym-821452)

<a id="sym-821516"></a>

## Blobber::Blobber

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 187 · prototype

```
UE_API Blobber::Blobber()
```

[Разбор связанной реализации](symbols-0822.md#sym-821443)

<a id="sym-821517"></a>

## Blobber::~Blobber

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 188 · prototype

```
UE_API Blobber::~Blobber()
```

[Разбор связанной реализации](symbols-0822.md#sym-821444)

<a id="sym-821518"></a>

## Blobber::FindSingle

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 190 · prototype

```
UE_API BlobRef Blobber::FindSingle(HashType Hash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821447)

<a id="sym-821519"></a>

## Blobber::FindTiled

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 191 · prototype

```
UE_API TiledBlobRef Blobber::FindTiled(HashType Hash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821448)

<a id="sym-821520"></a>

## Blobber::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 193 · prototype

```
UE_API BlobRef Blobber::Create(const BufferDescriptor & Desc)
```

[Разбор связанной реализации](symbols-0822.md#sym-821458)

<a id="sym-821521"></a>

## Blobber::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 194 · prototype

```
UE_API BlobRef Blobber::Create(Device * Dev,RawBufferPtr Raw)
```

[Разбор связанной реализации](symbols-0822.md#sym-821456)

<a id="sym-821522"></a>

## Blobber::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 195 · prototype

```
UE_API BlobRef Blobber::Create(DeviceBufferRef DevBuffer,bool NoCache=false)
```

[Разбор связанной реализации](symbols-0822.md#sym-821457)

<a id="sym-821523"></a>

## Blobber::AddResult

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 197 · prototype

```
UE_API BlobRef Blobber::AddResult(CHashPtr LHash,BlobPtr InBlob,BlobCacheOptions Options={})
```

[Разбор связанной реализации](symbols-0822.md#sym-821474)

<a id="sym-821524"></a>

## Blobber::ClearCache

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 198 · prototype

```
UE_API void Blobber::ClearCache()
```

[Разбор связанной реализации](symbols-0822.md#sym-821460)

<a id="sym-821525"></a>

## Blobber::AddTiledResult

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 205 · prototype

```
UE_API TiledBlobRef Blobber::AddTiledResult(CHashPtr LHash,TiledBlobPtr Result,BlobCacheOptions Options={})
```

[Разбор связанной реализации](symbols-0822.md#sym-821472)

Комментарий исходника

```
In order to minimise the changes brought upon by weak reference work we've made this function.
If we were to force this to take a unique_ptr<TiledBlob> it would've resulted in lots of changes
around asset manager and other bits of code (Jobs etc), that we can do without.
Eventually, this should either go away, or be converted to accept a unique pointer to force stop
shared_ptr being passed around
```

<a id="sym-821526"></a>

## Blobber::AddTiledResult

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 206 · prototype

```
UE_API TiledBlobRef Blobber::AddTiledResult(TiledBlobPtr Result,BlobCacheOptions Options={})
```

[Разбор связанной реализации](symbols-0822.md#sym-821471)

<a id="sym-821527"></a>

## Blobber::UpdateBlobHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 208 · prototype

```
UE_API void Blobber::UpdateBlobHash(HashType OldHash,BlobRef InBlob)
```

[Разбор связанной реализации](symbols-0822.md#sym-821466)

<a id="sym-821528"></a>

## Blobber::UpdateHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 209 · prototype

```
UE_API void Blobber::UpdateHash(HashType OldHash,CHashPtr NewHash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821467)

<a id="sym-821529"></a>

## Blobber::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 210 · prototype

```
UE_API void Blobber::Update(float DT)
```

[Разбор связанной реализации](symbols-0822.md#sym-821454)

<a id="sym-821530"></a>

## Blobber::UpdateIdle

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 211 · prototype

```
UE_API AsyncJobResultPtr Blobber::UpdateIdle()
```

[Разбор связанной реализации](symbols-0822.md#sym-821453)

<a id="sym-821531"></a>

## Blobber::IsBlobCached

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 212 · prototype

```
UE_API bool Blobber::IsBlobCached(HashType Hash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821446)

<a id="sym-821532"></a>

## Blobber::RegisterObserverSource

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 214 · prototype

```
UE_API void Blobber::RegisterObserverSource(const BlobberObserverSourcePtr & observerSource)
```

[Разбор связанной реализации](symbols-0822.md#sym-821480)

<a id="sym-821533"></a>

## Blobber::Find

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 217 · function

```
T_BlobRef<BlobType> Blobber::Find(HashType Hash)
```

AST · строки 217–223

```
219 Объявляет — BlobCacheEntryPtr Entry = FindInternal(Hash);
220 Если (Entry == nullptr)
221   Возвращает nullptr
222 Возвращает T_BlobRef<BlobType>(std::static_pointer_cast<BlobType>(Entry->BlobObj))
```

<a id="sym-821534"></a>

## Blobber::Find

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 226 · function

```
BlobRef Blobber::Find(HashType Hash)
```

Возвращает результат FindSingle с аргументами Hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает FindSingle(Hash)
```

<a id="sym-821535"></a>

## Blobber::Find

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 232 · function

```
TiledBlobRef Blobber::Find(HashType Hash)
```

Возвращает результат FindTiled с аргументами Hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает FindTiled(Hash)
```

<a id="sym-821536"></a>

## Blobber::Find

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 237 · function

```
BlobRef Blobber::Find(HashType Hash)
```

AST · строки 237–240

```
239 Возвращает Find<Blob>(Hash)
```

<a id="sym-821537"></a>

## Blobber::AddGloballyUniqueHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 245 · function

```
CHashPtr Blobber::AddGloballyUniqueHash(CHashPtr Hash)
```

AST · строки 245–249

```
247 Объявляет — FScopeLock lock(&HashMutex);
248 Возвращает AddGloballyUniqueHashInternal(Hash)
```

<a id="sym-821538"></a>

## Blobber::SetEnableCache

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 251 · function

```
void Blobber::SetEnableCache(bool InEnableCache)
```

Выполняет присваивание bEnableCache из InEnableCache. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–251

```
251 Записывает в bEnableCache значение InEnableCache
```

<a id="sym-821539"></a>

## Blobber::IsCacheEnabled

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 252 · function

```
bool Blobber::IsCacheEnabled() const
```

AST · строки 252–252

```
252 Возвращает bEnableCache
```

<a id="sym-821540"></a>

## Blobber::GetObserverSource

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 254 · function

```
BlobberObserverSourcePtr Blobber::GetObserverSource() const
```

AST · строки 254–254

```
254 Возвращает ObserverSource
```

<a id="sym-821541"></a>

## Blobber::GetDebugBlobMutex

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 257 · function

```
FCriticalSection * Blobber::GetDebugBlobMutex()
```

Применяет унарный оператор & к DebugBlobMutex и возвращает результат.

AST · строки 257–257

```
257 Возвращает &DebugBlobMutex
```

<a id="sym-821542"></a>

## T_BlobRef::CheckShouldKeepStrongRef

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 266 · function

```
void T_BlobRef::CheckShouldKeepStrongRef()
```

AST · строки 266–287

```
268 Ветка препроцессора — #if BLOB_REF_SIMPLE == 0
270   Если (KeepStrong || !Hash)
271     Завершает вызов без значения
274   Если (PtrWeak.lock()->IsTransient())
276     Записывает в KeepStrong значение true
277     Завершает вызов без значения
281   Объявляет — T_BlobRef<BlobType> CachedBlob = TextureGraphEngine::Blobber()->Find<BlobType>(Hash->Value());
284   Если (!CachedBlob)
285     Записывает в KeepStrong значение true
```

<a id="sym-821543"></a>

## T_BlobRef::get

Plugins/TextureGraph/Source/TextureGraphEngine/Data/Blobber.h, строка 290 · function

```
std::shared_ptr<BlobType> T_BlobRef::get() const
```

AST · строки 290–331

```
292 Ветка препроцессора — #if BLOB_REF_SIMPLE == 0
293   Если (PtrStrong)
294     Возвращает CheckReleaseStrongRef()
297   Если (!PtrWeak.expired())
299     Объявляет — auto SPtr = PtrWeak.lock();
302     Вызывает check(Hash)
305     Если (!Hash->IsFinal())
306       Записывает в Hash значение SPtr->Hash()
308     Возвращает SPtr
312   Если (!Hash)
313     Возвращает nullptr
316   Если (!TextureGraphEngine::Blobber())
317     Возвращает nullptr
321   Объявляет — T_BlobRef<BlobType> CachedBlob = TextureGraphEngine::Blobber()->Find<BlobType>(Hash->Value());
322   Вызывает check(CachedBlob)
325   Записывает в *this значение CachedBlob
327   Возвращает std::static_pointer_cast<BlobType>(PtrWeak.lock())
328   Ветка препроцессора — #else
329     Возвращает PtrStrong
```

<a id="sym-821544"></a>

## G_Collectible::UpdateAccessInfo

Plugins/TextureGraph/Source/TextureGraphEngine/Data/G_Collectible.cpp, строка 7 · function

```
void G_Collectible::UpdateAccessInfo(uint64 BatchId)
```

AST · строки 7–19

```
10 Вызывает check(IsInGameThread())
12 Если (BatchId == 0)
13   Записывает в BatchId значение JobBatch::CurrentBatchId()
15 Записывает в AccessDetails.Timestamp значение Util::Time()
16 Операция — AccessDetails.Count++
17 Записывает в AccessDetails.BatchId значение BatchId
18 Записывает в AccessDetails.FrameId значение TextureGraphEngine::GetFrameId()
```

<a id="sym-821545"></a>

## AccessInfo::AccessInfo

Plugins/TextureGraph/Source/TextureGraphEngine/Data/G_Collectible.h, строка 21 · function

```
AccessInfo::AccessInfo()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-821546"></a>

## AccessInfo::AccessInfo

Plugins/TextureGraph/Source/TextureGraphEngine/Data/G_Collectible.h, строка 25 · function

```
AccessInfo::AccessInfo(const AccessInfo & RHS)
```

AST · строки 25–28

```
27 Записывает в *this значение RHS
```

<a id="sym-821547"></a>

## AccessInfo::operator =

Plugins/TextureGraph/Source/TextureGraphEngine/Data/G_Collectible.h, строка 30 · function

```
void AccessInfo::operator =(const AccessInfo & RHS)
```

AST · строки 30–36

```
32 Записывает в Timestamp значение RHS.Timestamp.load()
33 Записывает в FrameId значение RHS.FrameId
34 Записывает в BatchId значение RHS.BatchId
35 Записывает в Count значение RHS.Count
```

<a id="sym-821548"></a>

## G_Collectible::UpdateAccessInfo

Plugins/TextureGraph/Source/TextureGraphEngine/Data/G_Collectible.h, строка 47 · prototype

```
UE_API void G_Collectible::UpdateAccessInfo(uint64 BatchId=0)
```

[Разбор связанной реализации](symbols-0822.md#sym-821544)

<a id="sym-821549"></a>

## G_Collectible::~G_Collectible

Plugins/TextureGraph/Source/TextureGraphEngine/Data/G_Collectible.h, строка 48 · prototype

```
G_Collectible::~G_Collectible()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-821550"></a>

## G_Collectible::GetAccessInfo

Plugins/TextureGraph/Source/TextureGraphEngine/Data/G_Collectible.h, строка 53 · function

```
const AccessInfo & G_Collectible::GetAccessInfo() const
```

Границы Ctags · строки 53–53

```
53 Возвращает AccessDetails
```

<a id="sym-821551"></a>

## G_Collectible::IsSame

Plugins/TextureGraph/Source/TextureGraphEngine/Data/G_Collectible.h, строка 54 · function

```
bool G_Collectible::IsSame(const std::atomic<double> & Timestamp) const
```

Результат определяет оператор == для левого операнда AccessDetails.Timestamp и правого операнда Timestamp.

AST · строки 54–54

```
54 Возвращает AccessDetails.Timestamp == Timestamp
```

<a id="sym-821552"></a>

## LruCache::FCacheEntry::FCacheEntry

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 35 · function

```
LruCache::FCacheEntry::FCacheEntry(const KeyType & InKey,const ValueType & InValue)
```

AST · строки 35–40

```
36 Инициализирует — : Key(InKey) , LessRecent(nullptr) , MoreRecent(nullptr) , Value(InValue)
40 Пустое тело функции.
```

<a id="sym-821553"></a>

## LruCache::FCacheEntry::LinkBefore

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 43 · function

```
void LruCache::FCacheEntry::LinkBefore(FCacheEntry * Other)
```

AST · строки 43–51

```
45 Записывает в LessRecent значение Other
47 Если (Other != nullptr)
49   Записывает в Other->MoreRecent значение this
```

<a id="sym-821554"></a>

## LruCache::FCacheEntry::Unlink

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 54 · function

```
void LruCache::FCacheEntry::Unlink()
```

AST · строки 54–68

```
56 Если (LessRecent != nullptr)
58   Записывает в LessRecent->MoreRecent значение MoreRecent
61 Если (MoreRecent != nullptr)
63   Записывает в MoreRecent->LessRecent значение LessRecent
66 Записывает в LessRecent значение nullptr
67 Записывает в MoreRecent значение nullptr
```

<a id="sym-821555"></a>

## LruCache::FKeyFuncs::GetSetKey

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 74 · function

```
const KeyType & LruCache::FKeyFuncs::GetSetKey(const FCacheEntry * Entry)
```

Границы Ctags · строки 74–77

```
76 Возвращает Entry->Key
```

<a id="sym-821556"></a>

## LruCache::FKeyFuncs::Matches

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 79 · function

```
bool LruCache::FKeyFuncs::Matches(KeyType A,KeyType B)
```

Возвращает результат KeyComp::Matches с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает KeyComp::Matches(A, B)
```

<a id="sym-821557"></a>

## LruCache::FKeyFuncs::GetKeyHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 84 · function

```
uint32 LruCache::FKeyFuncs::GetKeyHash(KeyType Key)
```

Возвращает результат KeyComp::GetKeyHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает KeyComp::GetKeyHash(Key)
```

<a id="sym-821558"></a>

## LruCache::LruCache

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 93 · function

```
LruCache::LruCache()
```

AST · строки 93–97

```
94 Инициализирует — : LeastRecent(nullptr) , MostRecent(nullptr) , MaxNumElements(0)
97 Пустое тело функции.
```

<a id="sym-821559"></a>

## LruCache::LruCache

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 104 · function

```
LruCache::LruCache(int32 InMaxNumElements)
```

AST · строки 104–110

```
105 Инициализирует — : LeastRecent(nullptr) , MostRecent(nullptr) , MaxNumElements(InMaxNumElements)
109 Вызывает Empty(InMaxNumElements)
```

<a id="sym-821560"></a>

## LruCache::~LruCache

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 113 · function

```
LruCache::~LruCache()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает Empty()
```

<a id="sym-821561"></a>

## LruCache::Add

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 131 · function

```
void LruCache::Add(const KeyType & Key,const ValueType & Value)
```

AST · строки 131–165

```
133 Вызывает check(MaxNumElements > 0 && "Cannot add values to zero size LruCache")
135 Объявляет — FCacheEntry** EntryPtr = LookupSet.Find(Key);
137 Если (EntryPtr != nullptr)
140   Объявляет — FCacheEntry* Entry = *EntryPtr;
141   Вызывает checkSlow(Entry->Key == Key)
143   Записывает в Entry->Value значение Value
144   Вызывает MarkAsRecent(*Entry)
146 Иначе
149   Если (LookupSet.Num() == MaxNumElements)
151     Вызывает Remove(LeastRecent)
154   Объявляет — FCacheEntry* NewEntry = new FCacheEntry(Key, Value);
155   Вызывает NewEntry->LinkBefore(MostRecent)
156   Записывает в MostRecent значение NewEntry
158   Если (LeastRecent == nullptr)
160     Записывает в LeastRecent значение NewEntry
163   Вызывает LookupSet.Add(NewEntry)
```

<a id="sym-821562"></a>

## LruCache::Contains

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 174 · function

```
bool LruCache::Contains(const KeyType & Key) const
```

Возвращает результат LookupSet.Contains с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает LookupSet.Contains(Key)
```

<a id="sym-821563"></a>

## LruCache::ContainsByPredicate

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 187 · function

```
bool LruCache::ContainsByPredicate(Predicate Pred) const
```

AST · строки 187–198

```
189 Перебор — for (const FCacheEntry* Entry : LookupSet)
191   Если (Pred(Entry->Key, Entry->Value))
193     Возвращает true
197 Возвращает false
```

<a id="sym-821564"></a>

## LruCache::Empty

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 206 · function

```
void LruCache::Empty(int32 InMaxNumElements=0)
```

AST · строки 206–220

```
208 Вызывает check(InMaxNumElements >= 0)
210 Перебор — for (FCacheEntry* Entry : LookupSet)
212   Операция — delete Entry
215 Записывает в MaxNumElements значение InMaxNumElements
216 Вызывает LookupSet.Empty(MaxNumElements)
218 Записывает в MostRecent значение nullptr
219 Записывает в LeastRecent значение nullptr
```

<a id="sym-821565"></a>

## LruCache::FilterByPredicate

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 230 · function

```
TArray<ValueType> LruCache::FilterByPredicate(Predicate Pred) const
```

AST · строки 230–243

```
232 Объявляет — TArray<ValueType> Result;
234 Перебор — for (const FCacheEntry* Entry : LookupSet)
236   Если (Pred(Entry->Key, Entry->Value))
238     Вызывает Result.Add(Entry->Value)
242 Возвращает Result
```

<a id="sym-821566"></a>

## LruCache::Find

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 252 · function

```
const ValueType * LruCache::Find(const KeyType & Key) const
```

AST · строки 252–262

```
254 Объявляет — FCacheEntry*const * EntryPtr = LookupSet.Find(Key);
256 Если (EntryPtr != nullptr)
258   Возвращает &(*EntryPtr)->Value
261 Возвращает nullptr
```

<a id="sym-821567"></a>

## LruCache::Find

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 264 · function

```
ValueType * LruCache::Find(const KeyType & Key)
```

AST · строки 264–274

```
266 Объявляет — FCacheEntry* const* EntryPtr = LookupSet.Find(Key);
268 Если (EntryPtr != nullptr)
270   Возвращает &(*EntryPtr)->Value
273 Возвращает nullptr
```

<a id="sym-821568"></a>

## LruCache::FindChecked

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 282 · function

```
const ValueType & LruCache::FindChecked(const KeyType & Key) const
```

Границы Ctags · строки 282–289

```
284 Объявляет — FCacheEntry*const * EntryPtr = LookupSet.Find(Key);
286 Вызывает check(EntryPtr)
288 Возвращает (*EntryPtr)->Value
```

<a id="sym-821569"></a>

## LruCache::FindRef

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 297 · function

```
ValueType LruCache::FindRef(const KeyType & Key) const
```

AST · строки 297–307

```
299 Объявляет — FCacheEntry*const * EntryPtr = LookupSet.Find(Key);
301 Если (EntryPtr != nullptr)
303   Возвращает (*EntryPtr)->Value
306 Возвращает ValueType()
```

<a id="sym-821570"></a>

## LruCache::FindAndTouch

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 316 · function

```
const ValueType * LruCache::FindAndTouch(const KeyType & Key)
```

AST · строки 316–328

```
318 Объявляет — FCacheEntry** EntryPtr = LookupSet.Find(Key);
320 Если (EntryPtr == nullptr)
322   Возвращает nullptr
325 Вызывает MarkAsRecent(**EntryPtr)
327 Возвращает &(*EntryPtr)->Value
```

<a id="sym-821571"></a>

## LruCache::FindAndTouchChecked

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 336 · function

```
const ValueType & LruCache::FindAndTouchChecked(const KeyType & Key)
```

Границы Ctags · строки 336–345

```
338 Объявляет — FCacheEntry** EntryPtr = LookupSet.Find(Key);
340 Вызывает check(EntryPtr)
342 Вызывает MarkAsRecent(**EntryPtr)
344 Возвращает (*EntryPtr)->Value
```

<a id="sym-821572"></a>

## LruCache::FindAndTouchRef

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 353 · function

```
ValueType LruCache::FindAndTouchRef(const KeyType & Key)
```

AST · строки 353–365

```
355 Объявляет — FCacheEntry** EntryPtr = LookupSet.Find(Key);
357 Если (EntryPtr == nullptr)
359   Возвращает ValueType()
362 Вызывает MarkAsRecent(**EntryPtr)
364 Возвращает (*EntryPtr)->Value
```

<a id="sym-821573"></a>

## LruCache::FindByPredicate

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 375 · function

```
const ValueType * LruCache::FindByPredicate(Predicate Pred) const
```

AST · строки 375–386

```
377 Перебор — for (const FCacheEntry* Entry : LookupSet)
379   Если (Pred(Entry->Key, Entry->Value))
381     Возвращает Entry->Value
385 Возвращает nullptr
```

<a id="sym-821574"></a>

## LruCache::GetKeys

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 394 · function

```
void LruCache::GetKeys(TArray<KeyType> & OutKeys) const
```

AST · строки 394–400

```
396 Перебор — for (const FCacheEntry* Entry : LookupSet)
398   Вызывает OutKeys.Add(Entry->Key)
```

<a id="sym-821575"></a>

## LruCache::Max

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 408 · function

```
int32 LruCache::Max() const
```

AST · строки 408–411

```
410 Возвращает MaxNumElements
```

<a id="sym-821576"></a>

## LruCache::Num

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 419 · function

```
int32 LruCache::Num() const
```

Возвращает результат LookupSet.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает LookupSet.Num()
```

<a id="sym-821577"></a>

## LruCache::Remove

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 430 · function

```
ValueType LruCache::Remove(const KeyType & Key)
```

AST · строки 430–440

```
432 Объявляет — FCacheEntry** EntryPtr = LookupSet.Find(Key);
434 Если (EntryPtr != nullptr)
436   Возвращает Remove(*EntryPtr)
439 Возвращает ValueType()
```

<a id="sym-821578"></a>

## LruCache::RemoveByPredicate

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 450 · function

```
int32 LruCache::RemoveByPredicate(Predicate Pred)
```

AST · строки 450–464

```
452 Объявляет — int32 NumRemoved = 0;
454 Перебор — for (const FCacheEntry* Entry : LookupSet)
456   Если (Pred(Entry->Key, Entry->Value))
458     Вызывает Remove(const_cast<FCacheEntry*>(Entry))
459     Операция — ++NumRemoved
463 Возвращает NumRemoved
```

<a id="sym-821579"></a>

## LruCache::RemoveLeastRecent

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 471 · function

```
ValueType LruCache::RemoveLeastRecent()
```

AST · строки 471–477

```
473 Вызывает check(LeastRecent)
474 Объявляет — ValueType LeastRecentElement = MoveTemp(LeastRecent->Value);
475 Вызывает Remove(LeastRecent)
476 Возвращает LeastRecentElement
```

<a id="sym-821580"></a>

## LruCache::TBaseIterator::TBaseIterator

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 491 · function

```
LruCache::TBaseIterator::TBaseIterator()
```

Границы Ctags · строки 491–493

```
493 Пустое тело функции.
```

<a id="sym-821581"></a>

## LruCache::TBaseIterator::TBaseIterator

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 495 · function

```
LruCache::TBaseIterator::TBaseIterator(const LruCache & Cache)
```

Границы Ctags · строки 495–497

```
497 Пустое тело функции.
```

<a id="sym-821582"></a>

## LruCache::TBaseIterator::operator ++

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 501 · function

```
TBaseIterator & LruCache::TBaseIterator::operator ++()
```

Границы Ctags · строки 501–505

```
503 Вызывает Increment()
504 Возвращает *this
```

<a id="sym-821583"></a>

## LruCache::operator ==

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 507 · function

```
bool LruCache::operator ==(const TBaseIterator & Lhs,const TBaseIterator & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.CurrentEntry и правого операнда Rhs.CurrentEntry.

AST · строки 507–510

```
509 Возвращает Lhs.CurrentEntry == Rhs.CurrentEntry
```

<a id="sym-821584"></a>

## LruCache::operator !=

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 512 · function

```
bool LruCache::operator !=(const TBaseIterator & Lhs,const TBaseIterator & Rhs)
```

Результат определяет оператор != для левого операнда Lhs.CurrentEntry и правого операнда Rhs.CurrentEntry.

AST · строки 512–515

```
514 Возвращает Lhs.CurrentEntry != Rhs.CurrentEntry
```

<a id="sym-821585"></a>

## LruCache::TBaseIterator::operator ->

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 517 · function

```
ValueType & LruCache::TBaseIterator::operator ->() const
```

Границы Ctags · строки 517–521

```
519 Вызывает check(CurrentEntry != nullptr)
520 Возвращает CurrentEntry->Value
```

<a id="sym-821586"></a>

## LruCache::TBaseIterator::operator *

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 523 · function

```
ValueType & LruCache::TBaseIterator::operator *() const
```

Границы Ctags · строки 523–527

```
525 Вызывает check(CurrentEntry != nullptr)
526 Возвращает CurrentEntry->Value
```

<a id="sym-821587"></a>

## LruCache::TBaseIterator::operator bool

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 529 · function

```
LruCache::TBaseIterator::operator bool() const
```

Границы Ctags · строки 529–532

```
531 Возвращает (CurrentEntry != nullptr)
```

<a id="sym-821588"></a>

## LruCache::TBaseIterator::operator !

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 534 · function

```
bool LruCache::TBaseIterator::operator !() const
```

AST · строки 534–537

```
536 Возвращает !(bool)*this
```

<a id="sym-821589"></a>

## LruCache::TBaseIterator::Key

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 541 · function

```
KeyType & LruCache::TBaseIterator::Key() const
```

Границы Ctags · строки 541–545

```
543 Вызывает check(CurrentEntry != nullptr)
544 Возвращает CurrentEntry->Key
```

<a id="sym-821590"></a>

## LruCache::TBaseIterator::Value

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 547 · function

```
ValueType & LruCache::TBaseIterator::Value() const
```

Границы Ctags · строки 547–551

```
549 Вызывает check(CurrentEntry != nullptr)
550 Возвращает CurrentEntry->Value
```

<a id="sym-821591"></a>

## LruCache::TBaseIterator::GetCurrentEntry

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 555 · function

```
FCacheEntry * LruCache::TBaseIterator::GetCurrentEntry()
```

AST · строки 555–558

```
557 Возвращает CurrentEntry
```

<a id="sym-821592"></a>

## LruCache::TBaseIterator::Increment

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 560 · function

```
void LruCache::TBaseIterator::Increment()
```

AST · строки 560–564

```
562 Вызывает check(CurrentEntry != nullptr)
563 Записывает в CurrentEntry значение CurrentEntry->MoreRecent
```

<a id="sym-821593"></a>

## LruCache::TConstIterator::TConstIterator

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 580 · function

```
LruCache::TConstIterator::TConstIterator()
```

Границы Ctags · строки 580–582

```
582 Пустое тело функции.
```

<a id="sym-821594"></a>

## LruCache::TConstIterator::TConstIterator

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 584 · function

```
LruCache::TConstIterator::TConstIterator(const LruCache & Cache)
```

Границы Ctags · строки 584–586

```
586 Пустое тело функции.
```

<a id="sym-821595"></a>

## LruCache::TIterator::TIterator

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 598 · function

```
LruCache::TIterator::TIterator()
```

Границы Ctags · строки 598–601

```
601 Пустое тело функции.
```

<a id="sym-821596"></a>

## LruCache::TIterator::TIterator

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 603 · function

```
LruCache::TIterator::TIterator(LruCache & InCache)
```

Границы Ctags · строки 603–606

```
606 Пустое тело функции.
```

<a id="sym-821597"></a>

## LruCache::TIterator::RemoveCurrentAndIncrement

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 609 · function

```
void LruCache::TIterator::RemoveCurrentAndIncrement()
```

AST · строки 609–616

```
611 Вызывает check(Cache != nullptr)
613 Объявляет — FCacheEntry* MoreRecentEntry = this->GetCurrentEntry();
614 Вызывает this->Increment()
615 Вызывает Cache->Remove(MoreRecentEntry)
```

<a id="sym-821598"></a>

## LruCache::MarkAsRecent

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 630 · function

```
void LruCache::MarkAsRecent(FCacheEntry & Entry)
```

AST · строки 630–648

```
632 Вызывает check(LeastRecent != nullptr)
633 Вызывает check(MostRecent != nullptr)
636 Если ((&Entry == LeastRecent) && (LeastRecent->MoreRecent != nullptr))
638   Записывает в LeastRecent значение LeastRecent->MoreRecent
642 Если (&Entry != MostRecent)
644   Вызывает Entry.Unlink()
645   Вызывает Entry.LinkBefore(MostRecent)
646   Записывает в MostRecent значение &Entry
```

<a id="sym-821599"></a>

## LruCache::Remove

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 655 · function

```
ValueType LruCache::Remove(FCacheEntry * Entry)
```

AST · строки 655–680

```
657 Если (Entry == nullptr)
659   Возвращает ValueType()
662 Вызывает LookupSet.Remove(Entry->Key)
664 Если (Entry == LeastRecent)
666   Записывает в LeastRecent значение Entry->MoreRecent
669 Если (Entry == MostRecent)
671   Записывает в MostRecent значение Entry->LessRecent
674 Объявляет — ValueType ReturnVal = Entry->Value;
676 Вызывает Entry->Unlink()
677 Операция — delete Entry
679 Возвращает ReturnVal
```

<a id="sym-821600"></a>

## LruCache::begin

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 684 · function

```
TIterator LruCache::begin()
```

Возвращает результат TIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 684–684

```
684 Возвращает TIterator(*this)
```

<a id="sym-821601"></a>

## LruCache::begin

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 685 · function

```
TConstIterator LruCache::begin() const
```

Возвращает результат TConstIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 685–685

```
685 Возвращает TConstIterator(*this)
```

<a id="sym-821602"></a>

## LruCache::end

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 686 · function

```
TIterator LruCache::end()
```

Возвращает результат TIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 686–686

```
686 Возвращает TIterator()
```

<a id="sym-821603"></a>

## LruCache::end

Plugins/TextureGraph/Source/TextureGraphEngine/Data/LruCache.h, строка 687 · function

```
TConstIterator LruCache::end() const
```

Возвращает результат TConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 687–687

```
687 Возвращает TConstIterator()
```

<a id="sym-821604"></a>

## BufferDescriptor::FormatToString

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 16 · function

```
const char * BufferDescriptor::FormatToString(BufferFormat InFormat)
```

AST · строки 16–35

```
18 Выбор ветви — switch (InFormat)
20   Ветка BufferFormat::Float
21     Возвращает "Float"
22   Ветка BufferFormat::Byte
23     Возвращает "Byte"
24   Ветка BufferFormat::Int
25     Возвращает "Int"
26   Ветка BufferFormat::Short
27     Возвращает "Short"
28   Ветка BufferFormat::Half
29     Возвращает "Half"
30   Ветка default
31     Выходит из ближайшего цикла или switch — break;
34 Возвращает ""
```

<a id="sym-821605"></a>

## BufferDescriptor::BufferDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 37 · function

```
BufferDescriptor::BufferDescriptor(uint32 InWidth,uint32 InHeight,uint32 InItemsPerPoint,BufferFormat InFormat,FLinearColor InDefaultValue,BufferType InType,bool bInMipMaps,bool bInSRGB)
```

AST · строки 37–48

```
39 Инициализирует — : Width(InWidth) , Height(InHeight) , ItemsPerPoint(InItemsPerPoint) , Format(InFormat) , Type(InType) , DefaultValue(InDefaultValue) , bIsSRGB(bInSRGB) , bMipMaps(bInMipMaps)
47 Пустое тело функции.
```

<a id="sym-821606"></a>

## BufferDescriptor::IsValid

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 50 · function

```
bool BufferDescriptor::IsValid() const
```

AST · строки 50–53

```
52 Возвращает Width > 0 && Height > 0 && !IsLateBound() && !IsAuto() && ItemsPerPoint > 0
```

<a id="sym-821607"></a>

## BufferDescriptor::HashValue

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 55 · function

```
HashType BufferDescriptor::HashValue() const
```

AST · строки 55–65

```
57 Объявляет — std::vector<HashType> Hashes = { FormatHashValue(), DataUtil::Hash_Simple(DefaultValue), !Name.IsEmpty() ? DataUtil::Hash_Simple(Name) : 0, };
64 Возвращает DataUtil::Hash(Hashes)
```

<a id="sym-821608"></a>

## BufferDescriptor::operator !=

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 67 · function

```
bool BufferDescriptor::operator !=(const BufferDescriptor & RHS) const
```

AST · строки 67–70

```
69 Возвращает !(*this == RHS)
```

<a id="sym-821609"></a>

## BufferDescriptor::operator ==

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 72 · function

```
bool BufferDescriptor::operator ==(const BufferDescriptor & rhs) const
```

AST · строки 72–91

```
74 Объявляет — bool bIsSame = true;
76 Если (Width > 0 && rhs.Width > 0)
77   Обновляет bIsSame операцией &= с Width == rhs.Width
79 Если (bIsSame && Height > 0 && rhs.Height > 0)
80   Обновляет bIsSame операцией &= с Height == rhs.Height
82 Если (bIsSame && ItemsPerPoint > 0 && rhs.ItemsPerPoint > 0)
83   Обновляет bIsSame операцией &= с ItemsPerPoint == rhs.ItemsPerPoint
85 Если (bIsSame && Format != BufferFormat::Auto && rhs.Format != BufferFormat::Auto)
86   Обновляет bIsSame операцией &= с Format == rhs.Format
88 Обновляет bIsSame операцией &= с bIsSRGB == rhs.bIsSRGB
90 Возвращает bIsSame
```

<a id="sym-821610"></a>

## BufferDescriptor::FormatHashValue

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 93 · function

```
HashType BufferDescriptor::FormatHashValue() const
```

AST · строки 93–119

```
95 Объявляет — std::vector<HashType> Hashes = { MX_HASH_VAL_DEF(Width), MX_HASH_VAL_DEF(Height), MX_HASH_VAL_DEF(ItemsPerPoint), MX_HASH_VAL_DEF(Format), MX_HASH_VAL_DEF(Type), MX_HASH_VAL_DEF(bMipMaps), MX_HASH_VAL_DEF(bIsSRGB), };
106 Объявляет — std::vector<HashType> MetaHashes;
108 Если (Metadata.size())
110   Вызывает MetaHashes.reserve(Metadata.size())
112   Перебор — for (const FString& meta : Metadata)
113     Вызывает MetaHashes.push_back(DataUtil::Hash_GenericString_Name(meta))
115   Вызывает Hashes.insert(Hashes.end(), MetaHashes.begin(), MetaHashes.end())
118 Возвращает DataUtil::Hash(Hashes)
```

<a id="sym-821611"></a>

## BufferDescriptor::BufferFormatSize

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 121 · function

```
size_t BufferDescriptor::BufferFormatSize(BufferFormat InFormat)
```

AST · строки 121–138

```
123 Выбор ветви — switch (InFormat)
125   Ветка BufferFormat::Byte
126     Возвращает sizeof(char)
127   Ветка BufferFormat::Float
128     Возвращает sizeof(float)
129   Ветка BufferFormat::Half
130     Возвращает sizeof(float) >> 1
131   Ветка BufferFormat::Int
132     Возвращает sizeof(int)
133   Ветка BufferFormat::Short
134     Возвращает sizeof(short)
137 Возвращает 0
```

<a id="sym-821612"></a>

## BufferDescriptor::BufferFormatFromPixelFormat

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 140 · function

```
BufferFormat BufferDescriptor::BufferFormatFromPixelFormat(EPixelFormat PixelFormat)
```

AST · строки 140–171

```
142 Выбор ветви — switch (PixelFormat)
144   Ветка PF_R8
145   Ветка PF_G8
146   Ветка PF_R8G8
147   Ветка PF_B8G8R8A8
148   Ветка PF_A8R8G8B8
149   Ветка PF_R8G8B8A8
150     Возвращает BufferFormat::Byte
151   Ветка PF_R16F
152   Ветка PF_G16R16F
153   Ветка PF_FloatRGB
154   Ветка PF_FloatRGBA
155   Ветка PF_A16B16G16R16
156     Возвращает BufferFormat::Half
157   Ветка PF_G16
158   Ветка PF_R16G16B16A16_UINT
159     Возвращает BufferFormat::Short
160   Ветка PF_R32_FLOAT
161   Ветка PF_G32R32F
162   Ветка PF_R32G32B32F
163   Ветка PF_A32B32G32R32F
164     Возвращает BufferFormat::Float
165   Ветка default
166     Выходит из ближайшего цикла или switch — break;
170 Возвращает BufferFormat::Float
```

<a id="sym-821613"></a>

## BufferDescriptor::BufferPixelFormat

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 173 · function

```
EPixelFormat BufferDescriptor::BufferPixelFormat(BufferFormat InFormat,uint32 InItemsPerPoint)
```

AST · строки 173–237

```
175 Если (InItemsPerPoint == 1)
177   Выбор ветви — switch (InFormat)
179     Ветка BufferFormat::Byte
180       Возвращает EPixelFormat::PF_G8
181     Ветка BufferFormat::Float
182       Возвращает EPixelFormat::PF_R32_FLOAT
183     Ветка BufferFormat::Half
184       Возвращает EPixelFormat::PF_R16F
185     Ветка BufferFormat::Int
186       Возвращает EPixelFormat::PF_R32_SINT
187     Ветка BufferFormat::Short
188       Возвращает EPixelFormat::PF_R16_SINT
191 Иначе
191   Если (InItemsPerPoint == 2)
193     Выбор ветви — switch (InFormat)
195       Ветка BufferFormat::Byte
196         Возвращает EPixelFormat::PF_R8G8
197       Ветка BufferFormat::Float
198         Возвращает EPixelFormat::PF_G32R32F
199       Ветка BufferFormat::Half
200         Возвращает EPixelFormat::PF_G16R16F
201       Ветка BufferFormat::Int
202         Возвращает EPixelFormat::PF_R32G32_UINT
203       Ветка BufferFormat::Short
204         Возвращает EPixelFormat::PF_R16G16_UINT
207 Если (InItemsPerPoint == 3)
209   Выбор ветви — switch (InFormat)
211     Ветка BufferFormat::Byte
212       Возвращает EPixelFormat::PF_B8G8R8A8
213     Ветка BufferFormat::Float
214       Возвращает EPixelFormat::PF_R32G32B32F
215     Ветка BufferFormat::Half
216       Возвращает EPixelFormat::PF_FloatRGB
219 Если (InItemsPerPoint == 4)
221   Выбор ветви — switch (InFormat)
223     Ветка BufferFormat::Byte
224       Возвращает EPixelFormat::PF_B8G8R8A8
225     Ветка BufferFormat::Float
226       Возвращает EPixelFormat::PF_A32B32G32R32F
227     Ветка BufferFormat::Half
228       Возвращает EPixelFormat::PF_FloatRGBA
229     Ветка BufferFormat::Int
230       Возвращает EPixelFormat::PF_R32G32B32A32_UINT
231     Ветка BufferFormat::Short
232       Возвращает EPixelFormat::PF_R16G16B16A16_UINT
236 Возвращает EPixelFormat::PF_Unknown
```

<a id="sym-821614"></a>

## BufferDescriptor::IsFinal

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 239 · function

```
bool BufferDescriptor::IsFinal() const
```

AST · строки 239–246

```
241 Возвращает Width > 0 && Height > 0 && ItemsPerPoint > 0 && Format != BufferFormat::Auto
```

<a id="sym-821615"></a>

## BufferDescriptor::Combine

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 248 · function

```
BufferDescriptor BufferDescriptor::Combine(const BufferDescriptor & Desc1,const BufferDescriptor & Desc2)
```

AST · строки 248–270

```
250 Объявляет — BufferDescriptor CombinedDesc;
252 Записывает в CombinedDesc.Width значение std::max(Desc1.Width, Desc2.Width)
253 Записывает в CombinedDesc.Height значение std::max(Desc1.Height, Desc2.Height)
254 Записывает в CombinedDesc.Format значение std::max(Desc1.Format, Desc2.Format)
255 Записывает в CombinedDesc.ItemsPerPoint значение std::max(Desc1.ItemsPerPoint, Desc2.ItemsPerPoint)
256 Записывает в CombinedDesc.DefaultValue значение Desc1.DefaultValue
257 Записывает в CombinedDesc.bIsSRGB значение Desc1.bIsSRGB || Desc2.bIsSRGB
258 Записывает в CombinedDesc.bMipMaps значение Desc1.bMipMaps || Desc2.bMipMaps
261 Если (Desc1.Format == BufferFormat::LateBound || Desc2.Format == BufferFormat::LateBound)
265   Записывает в CombinedDesc.Width значение CombinedDesc.Height = CombinedDesc.ItemsPerPoint = 0
266   Записывает в CombinedDesc.Format значение BufferFormat::LateBound
269 Возвращает CombinedDesc
```

<a id="sym-821616"></a>

## BufferDescriptor::CombineWithPreference

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 272 · function

```
BufferDescriptor BufferDescriptor::CombineWithPreference(const BufferDescriptor * BaseDesc,const BufferDescriptor * OverrideDesc,const BufferDescriptor * RefDesc)
```

AST · строки 272–322

```
274 Объявляет — BufferDescriptor CombinedDesc = *BaseDesc;
276 Если (OverrideDesc)
278   Если (OverrideDesc->Width)
280     Записывает в CombinedDesc.Width значение OverrideDesc->Width
283   Если (OverrideDesc->Height)
285     Записывает в CombinedDesc.Height значение OverrideDesc->Height
289   Если (!OverrideDesc->IsAuto() && !OverrideDesc->IsLateBound())
290     Записывает в CombinedDesc.Format значение OverrideDesc->Format
292   Если (OverrideDesc->ItemsPerPoint > 0)
293     Записывает в CombinedDesc.ItemsPerPoint значение OverrideDesc->ItemsPerPoint
295   Обновляет CombinedDesc.bMipMaps операцией |= с OverrideDesc->bMipMaps
296   Обновляет CombinedDesc.bIsSRGB операцией |= с OverrideDesc->bIsSRGB
299 Если (RefDesc)
301   Если (CombinedDesc.Width <= 0 && RefDesc->Width > 0)
303     Записывает в CombinedDesc.Width значение RefDesc->Width
306   Если (CombinedDesc.Height <= 0 && RefDesc->Height > 0)
308     Записывает в CombinedDesc.Height значение RefDesc->Height
311   Если (CombinedDesc.IsAuto() && !RefDesc->IsAuto())
312     Записывает в CombinedDesc.Format значение RefDesc->Format
314   Если (CombinedDesc.ItemsPerPoint <= 0)
315     Записывает в CombinedDesc.ItemsPerPoint значение RefDesc->ItemsPerPoint
317   Обновляет CombinedDesc.bMipMaps операцией |= с RefDesc->bMipMaps
318   Обновляет CombinedDesc.bIsSRGB операцией |= с RefDesc->bIsSRGB
321 Возвращает CombinedDesc
```

<a id="sym-821617"></a>

## BufferDescriptor::TextureSourceFormat

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 324 · function

```
ETextureSourceFormat BufferDescriptor::TextureSourceFormat(BufferFormat InFormat,uint32 InItemsPerPoint)
```

AST · строки 324–347

```
326 Если (InFormat == BufferFormat::Byte)
328   Если (InItemsPerPoint == 1)
329     Возвращает TSF_G8
330   Иначе
330     Если (InItemsPerPoint == 4)
331       Возвращает TSF_BGRA8
333 Иначе
333   Если (InFormat == BufferFormat::Short)
335     Если (InItemsPerPoint == 1)
336       Возвращает TSF_G16
337     Иначе
337       Если (InItemsPerPoint == 4)
338         Возвращает TSF_RGBA16
340   Иначе
340     Если (InFormat == BufferFormat::Half)
342       Если (InItemsPerPoint == 4)
343         Возвращает TSF_RGBA16F
346 Возвращает TSF_Invalid
```

<a id="sym-821618"></a>

## BufferDescriptor::TextureSourceFormat

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 349 · function

```
ETextureSourceFormat BufferDescriptor::TextureSourceFormat() const
```

Возвращает результат TextureSourceFormat с аргументами Format, ItemsPerPoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–352

```
351 Возвращает TextureSourceFormat(Format, ItemsPerPoint)
```

<a id="sym-821619"></a>

## RawBuffer::RawBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 360 · function

```
RawBuffer::RawBuffer(const uint8 * InData,size_t InLength,const BufferDescriptor & InDesc,CHashPtr InHashValue,bool bInIsMemoryAutoManaged)
```

AST · строки 360–378

```
361 Инициализирует — : Data(InData) , Length(InLength) , Desc(InDesc) , bIsMemoryAutoManaged(bInIsMemoryAutoManaged)
367 Если (InLength <= 0 && !InHashValue)
368   Записывает в HashValue значение std::make_shared<CHash>(InDesc.HashValue(), false)
369 Иначе
369   Если (InHashValue)
371     Записывает в HashValue значение InHashValue
373   Иначе
375     Объявляет — HashType FinalHash = DataUtil::Hash(InData, InLength);
376     Записывает в HashValue значение std::make_shared<CHash>(FinalHash, true)
```

<a id="sym-821620"></a>

## RawBuffer::RawBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 380 · function

```
RawBuffer::RawBuffer(const RawBufferPtrTiles & InTiles)
```

AST · строки 380–382

```
381 Пустое тело функции.
```

<a id="sym-821621"></a>

## RawBuffer::RawBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 384 · function

```
RawBuffer::RawBuffer(const BufferDescriptor & InDesc)
```

AST · строки 384–387

```
384 Инициализирует — : Desc(InDesc)
386 Записывает в HashValue значение std::make_shared<CHash>(InDesc.HashValue(), false)
```

<a id="sym-821622"></a>

## RawBuffer::~RawBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 389 · function

```
RawBuffer::~RawBuffer()
```

AST · строки 389–399

```
391 Вызывает UE_LOGF(LogData, VeryVerbose, "RawBuffer DELETING: %llu [Name: %ls, Size: %dx%d]", HashValue->Value(), *Desc.Name, Width(), Height())
393 Если (!bIsMemoryAutoManaged)
395   Вызывает FreeDisk()
396   Вызывает FreeCompressed()
397   Вызывает FreeUncompressed()
```

<a id="sym-821623"></a>

## RawBuffer::FreeDisk

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 401 · function

```
void RawBuffer::FreeDisk()
```

AST · строки 401–408

```
403 Если (!FileName.IsEmpty() && FPaths::ValidatePath(FileName) && FPaths::FileExists(FileName))
405   Вызывает IFileManager::Get().Delete(*FileName)
406   Записывает в FileName значение TEXT("")
```

<a id="sym-821624"></a>

## RawBuffer::FreeUncompressed

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 410 · function

```
void RawBuffer::FreeUncompressed()
```

AST · строки 410–414

```
412 Операция — delete[] Data
413 Записывает в Data значение nullptr
```

<a id="sym-821625"></a>

## RawBuffer::FreeCompressed

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 416 · function

```
void RawBuffer::FreeCompressed()
```

AST · строки 416–423

```
418 Если (CompressedData)
419   Вызывает free((void*)CompressedData)
421 Записывает в CompressedData значение nullptr
422 Записывает в CompressedLength значение 0
```

<a id="sym-821626"></a>

## RawBuffer::ChooseBestCompressionFormat

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 425 · function

```
RawBufferCompressionType RawBuffer::ChooseBestCompressionFormat() const
```

AST · строки 425–435

```
427 Если (Desc.Type != BufferType::Image)
428   Возвращает GDefaultCompression
430 Объявляет — ETextureSourceFormat srcFormat = Desc.TextureSourceFormat();
431 Если (srcFormat != TSF_Invalid)
432   Возвращает RawBufferCompressionType::PNG
434 Возвращает GDefaultCompression
```

<a id="sym-821627"></a>

## RawBuffer::LoadRawBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 437 · function

```
AsyncRawBufferP RawBuffer::LoadRawBuffer(bool bInDoUncompress,bool bFreeMemory)
```

AST · строки 437–477

```
439 Вызывает check(IsInGameThread())
442 Если (bInDoUncompress)
445   Если (Data)
446     Возвращает cti::make_ready_continuable(this)
448   Иначе
448     Если (CompressedData)
449       Возвращает Uncompress(bFreeMemory)
451     Иначе
451       Если (!FileName.IsEmpty())
452         Возвращает ReadFromFile(bInDoUncompress)
455   Объявляет — FString errorStr = FString::Printf(TEXT("Invalid raw buffer state or invalid flags passed. Hash: %llu"), HashValue->Value());
456   Вызывает UE_LOGF(LogData, Error, "%ls", *errorStr)
458   Возвращает cti::make_exceptional_continuable<RawBuffer*>(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr))))
465 Если (Data || CompressedData)
466   Возвращает cti::make_ready_continuable(this)
469 Иначе
469   Если (!FileName.IsEmpty())
470     Возвращает ReadFromFile(false)
473 Объявляет — FString errorStr = FString::Printf(TEXT("Invalid raw buffer state or invalid flags passed. Hash: %llu"), HashValue->Value());
474 Вызывает UE_LOGF(LogData, Error, "%ls", *errorStr)
476 Возвращает cti::make_exceptional_continuable<RawBuffer*>(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr))))
```

<a id="sym-821628"></a>

## RawBuffer::WriteToFile

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 479 · function

```
AsyncRawBufferP RawBuffer::WriteToFile(const FString & InFileName,bool bFreeMemory)
```

AST · строки 479–557

```
481 Вызывает check(IsInGameThread())
483 Если (!FileName.IsEmpty() && FPaths::FileExists(FileName))
484   Возвращает cti::make_ready_continuable(this)
486 Вызывает check(!InFileName.IsEmpty())
488 Если (!FPaths::ValidatePath(InFileName))
491   Объявляет — FString errorStr = FString::Printf(TEXT("Invalid path specified: %s"), *InFileName);
492   Вызывает UE_LOGF(LogData, Error, "%ls", *errorStr)
494   Возвращает cti::make_exceptional_continuable<RawBuffer*>(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr))))
497 Записывает в FileName значение InFileName
500 Возвращает Compress() .then([this, bFreeMemory]() { check(CompressedData); return cti::make_continuable<RawBuffer*>([this, bFreeMemory](auto&& promise) { AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, bFreeMemory, promise = std::forward<decltype(promise)>(promise)]() mutable { TUniquePtr<FArchive> Ar = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*FileName, 0)); if (!Ar) { Util::OnGameThread([this, promise = std::forward<decltype(promise)>(promise)]() mutable { FString errorStr = FString::Printf(TEXT("Error creating writer for file: %s"), *FileName); UE_LOGF(LogData, Error, "%ls", *errorStr); promise.set_exception(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr)))); }); return; } RawBuffer::FileHeader Header = { (uint64)sizeof(FileHeader), (uint64)CompressionType, (uint64)CompressedLength }; Ar->Serialize(&Header, sizeof(RawBuffer::FileHeader)); Ar->Serialize((void*)CompressedData, CompressedLength); // Always explicitly close to catch errors from flush/close Ar->Close(); if (!Ar->IsError() && !Ar->IsCriticalError()) { if (bFreeMemory) { FreeCompressed(); } Util::OnGameThread([this, promise = std::forward<decltype(promise)>(promise)]() mutable { promise.set_value(this); }); return; } Util::OnGameThread([this, Promise = std::forward<decltype(promise)>(promise)]() mutable { FString errorStr = FString::Printf(TEXT("Critical error occured while writing file: %s"), *FileName); UE_LOGF(LogData, Error, "%ls", *errorStr); Promise.set_exception(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr)))); }); }); }); })
```

<a id="sym-821629"></a>

## RawBuffer::WriteToFile::__anon07cf230e0102

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 502 · function

```
RawBuffer::WriteToFile::__anon07cf230e0102()
```

Лямбда AST · строки 502–556

```
501 Захват лямбды — [this, bFreeMemory]
503 Вызывает check(CompressedData)
504 Возвращает cti::make_continuable<RawBuffer*>([this, bFreeMemory](auto&& promise) { AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, bFreeMemory, promise = std::forward<decltype(promise)>(promise)]() mutable { TUniquePtr<FArchive> Ar = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*FileName, 0)); if (!Ar) { Util::OnGameThread([this, promise = std::forward<decltype(promise)>(promise)]() mutable { FString errorStr = FString::Printf(TEXT("Error creating writer for file: %s"), *FileName); UE_LOGF(LogData, Error, "%ls", *errorStr); promise.set_exception(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr)))); }); return; } RawBuffer::FileHeader Header = { (uint64)sizeof(FileHeader), (uint64)CompressionType, (uint64)CompressedLength }; Ar->Serialize(&Header, sizeof(RawBuffer::FileHeader)); Ar->Serialize((void*)CompressedData, CompressedLength); // Always explicitly close to catch errors from flush/close Ar->Close(); if (!Ar->IsError() && !Ar->IsCriticalError()) { if (bFreeMemory) { FreeCompressed(); } Util::OnGameThread([this, promise = std::forward<decltype(promise)>(promise)]() mutable { promise.set_value(this); }); return; } Util::OnGameThread([this, Promise = std::forward<decltype(promise)>(promise)]() mutable { FString errorStr = FString::Printf(TEXT("Critical error occured while writing file: %s"), *FileName); UE_LOGF(LogData, Error, "%ls", *errorStr); Promise.set_exception(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr)))); }); }); })
```

<a id="sym-821630"></a>

## RawBuffer::WriteToFile::__anon07cf230e0102::__anon07cf230e0202

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 505 · function

```
RawBuffer::WriteToFile::__anon07cf230e0102::__anon07cf230e0202(auto&& promise)
```

Лямбда AST · строки 505–555

```
504 Захват лямбды — [this, bFreeMemory]
506 Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, bFreeMemory, promise = std::forward<decltype(promise)>(promise)]() mutable { TUniquePtr<FArchive> Ar = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*FileName, 0)); if (!Ar) { Util::OnGameThread([this, promise = std::forward<decltype(promise)>(promise)]() mutable { FString errorStr = FString::Printf(TEXT("Error creating writer for file: %s"), *FileName); UE_LOGF(LogData, Error, "%ls", *errorStr); promise.set_exception(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr)))); }); return; } RawBuffer::FileHeader Header = { (uint64)sizeof(FileHeader), (uint64)CompressionType, (uint64)CompressedLength }; Ar->Serialize(&Header, sizeof(RawBuffer::FileHeader)); Ar->Serialize((void*)CompressedData, CompressedLength); // Always explicitly close to catch errors from flush/close Ar->Close(); if (!Ar->IsError() && !Ar->IsCriticalError()) { if (bFreeMemory) { FreeCompressed(); } Util::OnGameThread([this, promise = std::forward<decltype(promise)>(promise)]() mutable { promise.set_value(this); }); return; } Util::OnGameThread([this, Promise = std::forward<decltype(promise)>(promise)]() mutable { FString errorStr = FString::Printf(TEXT("Critical error occured while writing file: %s"), *FileName); UE_LOGF(LogData, Error, "%ls", *errorStr); Promise.set_exception(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr)))); }); })
```

<a id="sym-821631"></a>

## RawBuffer::WriteToFile::__anon07cf230e0102::__anon07cf230e0202::__anon07cf230e0302

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 507 · function

```
RawBuffer::WriteToFile::__anon07cf230e0102::__anon07cf230e0202::__anon07cf230e0302()
```

Лямбда AST · строки 507–554

```
506 Захват лямбды — [this, bFreeMemory, promise = std::forward<decltype(promise)>(promise)]
508 Объявляет — TUniquePtr<FArchive> Ar = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*FileName, 0));
510 Если (!Ar)
512   Вызывает Util::OnGameThread([this, promise = std::forward<decltype(promise)>(promise)]() mutable { FString errorStr = FString::Printf(TEXT("Error creating writer for file: %s"), *FileName); UE_LOGF(LogData, Error, "%ls", *errorStr); promise.set_exception(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr)))); })
518   Завершает вызов без значения
521 Объявляет — RawBuffer::FileHeader Header = { (uint64)sizeof(FileHeader), (uint64)CompressionType, (uint64)CompressedLength };
528 Вызывает Ar->Serialize(&Header, sizeof(RawBuffer::FileHeader))
529 Вызывает Ar->Serialize((void*)CompressedData, CompressedLength)
532 Вызывает Ar->Close()
534 Если (!Ar->IsError() && !Ar->IsCriticalError())
536   Если (bFreeMemory)
538     Вызывает FreeCompressed()
541   Вызывает Util::OnGameThread([this, promise = std::forward<decltype(promise)>(promise)]() mutable { promise.set_value(this); })
545   Завершает вызов без значения
548 Вызывает Util::OnGameThread([this, Promise = std::forward<decltype(promise)>(promise)]() mutable { FString errorStr = FString::Printf(TEXT("Critical error occured while writing file: %s"), *FileName); UE_LOGF(LogData, Error, "%ls", *errorStr); Promise.set_exception(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr)))); })
```

<a id="sym-821632"></a>

## RawBuffer::WriteToFile::__anon07cf230e0102::__anon07cf230e0202::__anon07cf230e0302::__anon07cf230e0402

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 513 · function

```
RawBuffer::WriteToFile::__anon07cf230e0102::__anon07cf230e0202::__anon07cf230e0302::__anon07cf230e0402()
```

Лямбда AST · строки 513–517

```
512 Захват лямбды — [this, promise = std::forward<decltype(promise)>(promise)]
514 Объявляет — FString errorStr = FString::Printf(TEXT("Error creating writer for file: %s"), *FileName);
515 Вызывает UE_LOGF(LogData, Error, "%ls", *errorStr)
516 Вызывает promise.set_exception(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr))))
```

<a id="sym-821633"></a>

## RawBuffer::WriteToFile::__anon07cf230e0102::__anon07cf230e0202::__anon07cf230e0302::__anon07cf230e0502

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 542 · function

```
RawBuffer::WriteToFile::__anon07cf230e0102::__anon07cf230e0202::__anon07cf230e0302::__anon07cf230e0502()
```

Лямбда AST · строки 542–544

```
541 Захват лямбды — [this, promise = std::forward<decltype(promise)>(promise)]
543 Вызывает promise.set_value(this)
```

<a id="sym-821634"></a>

## RawBuffer::WriteToFile::__anon07cf230e0102::__anon07cf230e0202::__anon07cf230e0302::__anon07cf230e0602

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 549 · function

```
RawBuffer::WriteToFile::__anon07cf230e0102::__anon07cf230e0202::__anon07cf230e0302::__anon07cf230e0602()
```

Лямбда AST · строки 549–553

```
548 Захват лямбды — [this, Promise = std::forward<decltype(promise)>(promise)]
550 Объявляет — FString errorStr = FString::Printf(TEXT("Critical error occured while writing file: %s"), *FileName);
551 Вызывает UE_LOGF(LogData, Error, "%ls", *errorStr)
552 Вызывает Promise.set_exception(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr))))
```

<a id="sym-821635"></a>

## RawBuffer::ReadFromFile

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 559 · function

```
AsyncRawBufferP RawBuffer::ReadFromFile(bool bDoUncompress)
```

AST · строки 559–624

```
561 Вызывает check(!FileName.IsEmpty() && FPaths::ValidatePath(FileName))
563 Возвращает cti::make_continuable<RawBuffer*>([this](auto&& promise) { AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, promise = std::forward<decltype(promise)>(promise)]() mutable { TUniquePtr<FArchive> Ar = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*FileName, 0)); if (!Ar) { Util::OnGameThread([this, Promise = std::forward<decltype(promise)>(promise)]() mutable { FString errorStr = FString::Printf(TEXT("Error creating reader for file: %s"), *FileName); UE_LOGF(LogData, Error, "%ls", *errorStr); Promise.set_exception(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr)))); }); return; } RawBuffer::FileHeader Header = { (uint64)sizeof(FileHeader), (uint64)CompressionType, (uint64)CompressedLength }; Ar->Serialize(&Header, sizeof(RawBuffer::FileHeader)); CompressionType = (RawBufferCompressionType)Header.CompressionType; CompressedLength = Header.CompressedLength; check(CompressedLength > 0); CompressedData = (uint8*)malloc(CompressedLength); Ar->Serialize((void*)CompressedData, CompressedLength); // Always explicitly close to catch errors from flush/close Ar->Close(); if (!Ar->IsError() && !Ar->IsCriticalError()) { Util::OnGameThread([this, Promise = std::forward<decltype(promise)>(promise)]() mutable { Promise.set_value(this); }); return; } Util::OnGameThread([this, Promise = std::forward<decltype(promise)>(promise)]() mutable { FString errorStr = FString::Printf(TEXT("Critical error occured while reading from file: %s"), *FileName); UE_LOGF(LogData, Error, "%ls", *errorStr); Promise.set_exception(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr)))); }); }); }) .then([this, bDoUncompress]() { if (!bDoUncompress) return (AsyncRawBufferP)cti::make_ready_continuable(this); return Uncompress(true); })
```

<a id="sym-821636"></a>

## RawBuffer::ReadFromFile::__anon07cf230e0702

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 564 · function

```
RawBuffer::ReadFromFile::__anon07cf230e0702(auto&& promise)
```

Лямбда AST · строки 564–616

```
563 Захват лямбды — [this]
565 Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, promise = std::forward<decltype(promise)>(promise)]() mutable { TUniquePtr<FArchive> Ar = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*FileName, 0)); if (!Ar) { Util::OnGameThread([this, Promise = std::forward<decltype(promise)>(promise)]() mutable { FString errorStr = FString::Printf(TEXT("Error creating reader for file: %s"), *FileName); UE_LOGF(LogData, Error, "%ls", *errorStr); Promise.set_exception(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr)))); }); return; } RawBuffer::FileHeader Header = { (uint64)sizeof(FileHeader), (uint64)CompressionType, (uint64)CompressedLength }; Ar->Serialize(&Header, sizeof(RawBuffer::FileHeader)); CompressionType = (RawBufferCompressionType)Header.CompressionType; CompressedLength = Header.CompressedLength; check(CompressedLength > 0); CompressedData = (uint8*)malloc(CompressedLength); Ar->Serialize((void*)CompressedData, CompressedLength); // Always explicitly close to catch errors from flush/close Ar->Close(); if (!Ar->IsError() && !Ar->IsCriticalError()) { Util::OnGameThread([this, Promise = std::forward<decltype(promise)>(promise)]() mutable { Promise.set_value(this); }); return; } Util::OnGameThread([this, Promise = std::forward<decltype(promise)>(promise)]() mutable { FString errorStr = FString::Printf(TEXT("Critical error occured while reading from file: %s"), *FileName); UE_LOGF(LogData, Error, "%ls", *errorStr); Promise.set_exception(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr)))); }); })
```

<a id="sym-821637"></a>

## RawBuffer::ReadFromFile::__anon07cf230e0702::__anon07cf230e0802

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 566 · function

```
RawBuffer::ReadFromFile::__anon07cf230e0702::__anon07cf230e0802()
```

Лямбда AST · строки 566–615

```
565 Захват лямбды — [this, promise = std::forward<decltype(promise)>(promise)]
567 Объявляет — TUniquePtr<FArchive> Ar = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*FileName, 0));
569 Если (!Ar)
571   Вызывает Util::OnGameThread([this, Promise = std::forward<decltype(promise)>(promise)]() mutable { FString errorStr = FString::Printf(TEXT("Error creating reader for file: %s"), *FileName); UE_LOGF(LogData, Error, "%ls", *errorStr); Promise.set_exception(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr)))); })
577   Завершает вызов без значения
580 Объявляет — RawBuffer::FileHeader Header = { (uint64)sizeof(FileHeader), (uint64)CompressionType, (uint64)CompressedLength };
587 Вызывает Ar->Serialize(&Header, sizeof(RawBuffer::FileHeader))
589 Записывает в CompressionType значение (RawBufferCompressionType)Header.CompressionType
590 Записывает в CompressedLength значение Header.CompressedLength
592 Вызывает check(CompressedLength > 0)
593 Записывает в CompressedData значение (uint8*)malloc(CompressedLength)
595 Вызывает Ar->Serialize((void*)CompressedData, CompressedLength)
598 Вызывает Ar->Close()
600 Если (!Ar->IsError() && !Ar->IsCriticalError())
602   Вызывает Util::OnGameThread([this, Promise = std::forward<decltype(promise)>(promise)]() mutable { Promise.set_value(this); })
606   Завершает вызов без значения
609 Вызывает Util::OnGameThread([this, Promise = std::forward<decltype(promise)>(promise)]() mutable { FString errorStr = FString::Printf(TEXT("Critical error occured while reading from file: %s"), *FileName); UE_LOGF(LogData, Error, "%ls", *errorStr); Promise.set_exception(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr)))); })
```

<a id="sym-821638"></a>

## RawBuffer::ReadFromFile::__anon07cf230e0702::__anon07cf230e0802::__anon07cf230e0902

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 572 · function

```
RawBuffer::ReadFromFile::__anon07cf230e0702::__anon07cf230e0802::__anon07cf230e0902()
```

Лямбда AST · строки 572–576

```
571 Захват лямбды — [this, Promise = std::forward<decltype(promise)>(promise)]
573 Объявляет — FString errorStr = FString::Printf(TEXT("Error creating reader for file: %s"), *FileName);
574 Вызывает UE_LOGF(LogData, Error, "%ls", *errorStr)
575 Вызывает Promise.set_exception(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr))))
```

<a id="sym-821639"></a>

## RawBuffer::ReadFromFile::__anon07cf230e0702::__anon07cf230e0802::__anon07cf230e0a02

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 603 · function

```
RawBuffer::ReadFromFile::__anon07cf230e0702::__anon07cf230e0802::__anon07cf230e0a02()
```

Лямбда AST · строки 603–605

```
602 Захват лямбды — [this, Promise = std::forward<decltype(promise)>(promise)]
604 Вызывает Promise.set_value(this)
```

<a id="sym-821640"></a>

## RawBuffer::ReadFromFile::__anon07cf230e0702::__anon07cf230e0802::__anon07cf230e0b02

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 610 · function

```
RawBuffer::ReadFromFile::__anon07cf230e0702::__anon07cf230e0802::__anon07cf230e0b02()
```

Лямбда AST · строки 610–614

```
609 Захват лямбды — [this, Promise = std::forward<decltype(promise)>(promise)]
611 Объявляет — FString errorStr = FString::Printf(TEXT("Critical error occured while reading from file: %s"), *FileName);
612 Вызывает UE_LOGF(LogData, Error, "%ls", *errorStr)
613 Вызывает Promise.set_exception(std::make_exception_ptr(std::runtime_error(TCHAR_TO_UTF8(*errorStr))))
```

<a id="sym-821641"></a>

## RawBuffer::ReadFromFile::__anon07cf230e0c02

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 618 · function

```
RawBuffer::ReadFromFile::__anon07cf230e0c02()
```

Лямбда AST · строки 618–623

```
617 Захват лямбды — [this, bDoUncompress]
619 Если (!bDoUncompress)
620   Возвращает (AsyncRawBufferP)cti::make_ready_continuable(this)
622 Возвращает Uncompress(true)
```

<a id="sym-821642"></a>

## RawBuffer::Compress

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 626 · function

```
AsyncRawBufferP RawBuffer::Compress(RawBufferCompressionType InCompressionType,bool bFreeMemory)
```

AST · строки 626–673

```
628 Вызывает check(IsInGameThread())
631 Если (CompressionType != RawBufferCompressionType::None && CompressedData)
632   Возвращает cti::make_ready_continuable(this)
634 Если (Length <= (uint64)GMinCompress)
635   Возвращает cti::make_ready_continuable(this)
637 Возвращает cti::make_continuable<RawBuffer*>([this, InCompressionType, bFreeMemory](auto&& Promise) { AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, InCompressionType, bFreeMemory, promise = std::forward<decltype(Promise)>(Promise)]() mutable { if (InCompressionType == RawBufferCompressionType::Auto) InCompressionType = ChooseBestCompressionFormat(); /// Couldn't find a suitable compression InFormat check(InCompressionType != RawBufferCompressionType::None); bool bDidCompress = false; if (InCompressionType == RawBufferCompressionType::ZLib) bDidCompress = CompressGeneric(NAME_Zlib, InCompressionType); else if (InCompressionType == RawBufferCompressionType::GZip) bDidCompress = CompressGeneric(NAME_Gzip, InCompressionType); else if (InCompressionType == RawBufferCompressionType::PNG) bDidCompress = CompressPNG(); else if (InCompressionType == RawBufferCompressionType::LZ4) bDidCompress = CompressGeneric(NAME_LZ4, InCompressionType); if (bDidCompress) { if (bFreeMemory) { /// We free up the _data but keep the _length FreeUncompressed(); } } Util::OnGameThread([this, Promise = std::forward<decltype(promise)>(promise)]() mutable { Promise.set_value(this); }); }); })
```

<a id="sym-821643"></a>

## RawBuffer::Compress::__anon07cf230e0d02

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 638 · function

```
RawBuffer::Compress::__anon07cf230e0d02(auto&& Promise)
```

Лямбда AST · строки 638–672

```
637 Захват лямбды — [this, InCompressionType, bFreeMemory]
639 Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, InCompressionType, bFreeMemory, promise = std::forward<decltype(Promise)>(Promise)]() mutable { if (InCompressionType == RawBufferCompressionType::Auto) InCompressionType = ChooseBestCompressionFormat(); /// Couldn't find a suitable compression InFormat check(InCompressionType != RawBufferCompressionType::None); bool bDidCompress = false; if (InCompressionType == RawBufferCompressionType::ZLib) bDidCompress = CompressGeneric(NAME_Zlib, InCompressionType); else if (InCompressionType == RawBufferCompressionType::GZip) bDidCompress = CompressGeneric(NAME_Gzip, InCompressionType); else if (InCompressionType == RawBufferCompressionType::PNG) bDidCompress = CompressPNG(); else if (InCompressionType == RawBufferCompressionType::LZ4) bDidCompress = CompressGeneric(NAME_LZ4, InCompressionType); if (bDidCompress) { if (bFreeMemory) { /// We free up the _data but keep the _length FreeUncompressed(); } } Util::OnGameThread([this, Promise = std::forward<decltype(promise)>(promise)]() mutable { Promise.set_value(this); }); })
```

<a id="sym-821644"></a>

## RawBuffer::Compress::__anon07cf230e0d02::__anon07cf230e0e02

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 640 · function

```
RawBuffer::Compress::__anon07cf230e0d02::__anon07cf230e0e02()
```

Лямбда AST · строки 640–671

```
639 Захват лямбды — [this, InCompressionType, bFreeMemory, promise = std::forward<decltype(Promise)>(Promise)]
641 Если (InCompressionType == RawBufferCompressionType::Auto)
642   Записывает в InCompressionType значение ChooseBestCompressionFormat()
645 Вызывает check(InCompressionType != RawBufferCompressionType::None)
647 Объявляет — bool bDidCompress = false;
649 Если (InCompressionType == RawBufferCompressionType::ZLib)
650   Записывает в bDidCompress значение CompressGeneric(NAME_Zlib, InCompressionType)
651 Иначе
651   Если (InCompressionType == RawBufferCompressionType::GZip)
652     Записывает в bDidCompress значение CompressGeneric(NAME_Gzip, InCompressionType)
653   Иначе
653     Если (InCompressionType == RawBufferCompressionType::PNG)
654       Записывает в bDidCompress значение CompressPNG()
655     Иначе
655       Если (InCompressionType == RawBufferCompressionType::LZ4)
656         Записывает в bDidCompress значение CompressGeneric(NAME_LZ4, InCompressionType)
658 Если (bDidCompress)
660   Если (bFreeMemory)
663     Вызывает FreeUncompressed()
667 Вызывает Util::OnGameThread([this, Promise = std::forward<decltype(promise)>(promise)]() mutable { Promise.set_value(this); })
```

<a id="sym-821645"></a>

## RawBuffer::Compress::__anon07cf230e0d02::__anon07cf230e0e02::__anon07cf230e0f02

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 668 · function

```
RawBuffer::Compress::__anon07cf230e0d02::__anon07cf230e0e02::__anon07cf230e0f02()
```

Лямбда AST · строки 668–670

```
667 Захват лямбды — [this, Promise = std::forward<decltype(promise)>(promise)]
669 Вызывает Promise.set_value(this)
```

<a id="sym-821646"></a>

## RawBuffer::Uncompress

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 675 · function

```
AsyncRawBufferP RawBuffer::Uncompress(bool bFreeMemory)
```

AST · строки 675–713

```
677 Вызывает check(IsInGameThread())
680 Если (CompressionType == RawBufferCompressionType::None)
681   Возвращает cti::make_ready_continuable(this)
683 Возвращает cti::make_continuable<RawBuffer*>([this, bFreeMemory](auto&& promise) { AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, bFreeMemory, promise = std::forward<decltype(promise)>(promise)]() mutable { bool bDidUncompress = false; if (CompressionType == RawBufferCompressionType::ZLib) bDidUncompress = UncompressGeneric(NAME_Zlib); else if (CompressionType == RawBufferCompressionType::GZip) bDidUncompress = UncompressGeneric(NAME_Gzip); else if (CompressionType == RawBufferCompressionType::PNG) bDidUncompress = UncompressPNG(); else if (CompressionType == RawBufferCompressionType::LZ4) bDidUncompress = UncompressGeneric(NAME_LZ4); if (bDidUncompress) { if (bFreeMemory) { /// We free up the compressed data FreeCompressed(); } } Util::OnGameThread([this, Promise = std::forward<decltype(promise)>(promise)]() mutable { Promise.set_value(this); }); }); })
```

<a id="sym-821647"></a>

## RawBuffer::Uncompress::__anon07cf230e1002

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 684 · function

```
RawBuffer::Uncompress::__anon07cf230e1002(auto&& promise)
```

Лямбда AST · строки 684–712

```
683 Захват лямбды — [this, bFreeMemory]
685 Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, bFreeMemory, promise = std::forward<decltype(promise)>(promise)]() mutable { bool bDidUncompress = false; if (CompressionType == RawBufferCompressionType::ZLib) bDidUncompress = UncompressGeneric(NAME_Zlib); else if (CompressionType == RawBufferCompressionType::GZip) bDidUncompress = UncompressGeneric(NAME_Gzip); else if (CompressionType == RawBufferCompressionType::PNG) bDidUncompress = UncompressPNG(); else if (CompressionType == RawBufferCompressionType::LZ4) bDidUncompress = UncompressGeneric(NAME_LZ4); if (bDidUncompress) { if (bFreeMemory) { /// We free up the compressed data FreeCompressed(); } } Util::OnGameThread([this, Promise = std::forward<decltype(promise)>(promise)]() mutable { Promise.set_value(this); }); })
```

<a id="sym-821648"></a>

## RawBuffer::Uncompress::__anon07cf230e1002::__anon07cf230e1102

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 686 · function

```
RawBuffer::Uncompress::__anon07cf230e1002::__anon07cf230e1102()
```

Лямбда AST · строки 686–711

```
685 Захват лямбды — [this, bFreeMemory, promise = std::forward<decltype(promise)>(promise)]
687 Объявляет — bool bDidUncompress = false;
689 Если (CompressionType == RawBufferCompressionType::ZLib)
690   Записывает в bDidUncompress значение UncompressGeneric(NAME_Zlib)
691 Иначе
691   Если (CompressionType == RawBufferCompressionType::GZip)
692     Записывает в bDidUncompress значение UncompressGeneric(NAME_Gzip)
693   Иначе
693     Если (CompressionType == RawBufferCompressionType::PNG)
694       Записывает в bDidUncompress значение UncompressPNG()
695     Иначе
695       Если (CompressionType == RawBufferCompressionType::LZ4)
696         Записывает в bDidUncompress значение UncompressGeneric(NAME_LZ4)
698 Если (bDidUncompress)
700   Если (bFreeMemory)
703     Вызывает FreeCompressed()
707 Вызывает Util::OnGameThread([this, Promise = std::forward<decltype(promise)>(promise)]() mutable { Promise.set_value(this); })
```

<a id="sym-821649"></a>

## RawBuffer::Uncompress::__anon07cf230e1002::__anon07cf230e1102::__anon07cf230e1202

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 708 · function

```
RawBuffer::Uncompress::__anon07cf230e1002::__anon07cf230e1102::__anon07cf230e1202()
```

Лямбда AST · строки 708–710

```
707 Захват лямбды — [this, Promise = std::forward<decltype(promise)>(promise)]
709 Вызывает Promise.set_value(this)
```

<a id="sym-821650"></a>

## RawBuffer::CompressPNG

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 715 · function

```
bool RawBuffer::CompressPNG()
```

AST · строки 715–744

```
718 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
719 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(EImageFormat::PNG);
722 Объявляет — auto SrcFormat = Desc.TextureSourceFormat();
723 Если (SrcFormat == TSF_Invalid)
724   Возвращает false
726 Объявляет — ERGBFormat RawFormat = (SrcFormat == TSF_G8 || SrcFormat == TSF_G16) ? ERGBFormat::Gray : ERGBFormat::RGBA;
727 Если (ImageWrapper.IsValid() && ImageWrapper->SetRaw(Data, Length, Desc.Width, Desc.Height, RawFormat, (SrcFormat == TSF_G16 || SrcFormat == TSF_RGBA16) ? 16 : 8))
729   Объявляет — const TArray64<uint8>& ImageCompressedData = ImageWrapper->GetCompressed();
730   Если (ImageCompressedData.Num() > 0)
732     Записывает в CompressedLength значение ImageCompressedData.Num()
733     Записывает в CompressedData значение (uint8*) malloc(CompressedLength)
735     Вызывает FMemory::Memcpy((void*)CompressedData, ImageCompressedData.GetData(), CompressedLength)
737     Записывает в CompressionType значение RawBufferCompressionType::PNG
739     Возвращает true
743 Возвращает false
```

<a id="sym-821651"></a>

## RawBuffer::UncompressPNG

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 746 · function

```
bool RawBuffer::UncompressPNG()
```

AST · строки 746–778

```
749 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
750 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(EImageFormat::PNG);
753 Объявляет — auto SrcFormat = Desc.TextureSourceFormat();
754 Если (SrcFormat == TSF_Invalid)
755   Возвращает false
757 Если (ImageWrapper.IsValid() && ImageWrapper->SetCompressed((const void*)CompressedData, CompressedLength))
759   Объявляет — ERGBFormat RawFormat = (SrcFormat == TSF_G8 || SrcFormat == TSF_G16) ? ERGBFormat::Gray : ERGBFormat::RGBA;
760   Объявляет — int32 BitDepth = (SrcFormat == TSF_G16 || SrcFormat == TSF_RGBA16) ? 16 : 8;
761   Объявляет — TArray64<uint8> UncompressedData;
763   Если (ImageWrapper->GetRaw(RawFormat, BitDepth, UncompressedData))
765     Если (UncompressedData.Num() > 0)
767       Записывает в Length значение UncompressedData.Num()
768       Записывает в Data значение new uint8 [Length]
770       Вызывает FMemory::Memcpy((void*)Data, UncompressedData.GetData(), Length)
772       Возвращает true
777 Возвращает false
```

<a id="sym-821652"></a>

## RawBuffer::CompressGeneric

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 780 · function

```
bool RawBuffer::CompressGeneric(FName InName,RawBufferCompressionType InType)
```

AST · строки 780–800

```
782 Объявляет — int32 CurrentCompressedLength = Length;
783 Объявляет — uint8* NewCompressedData = (uint8*)malloc(CurrentCompressedLength);
785 Объявляет — bool bDidCompress = FCompression::CompressMemory(InName, (void*)NewCompressedData, CurrentCompressedLength, (const void*)Data, Length);
787 Если (bDidCompress)
790   Если (CurrentCompressedLength < Length)
791     Записывает в CompressedData значение (uint8*) realloc((void*)NewCompressedData, CurrentCompressedLength)
793   Записывает в CompressedLength значение CurrentCompressedLength
794   Записывает в CompressionType значение InType
796 Иначе
797   Вызывает free((void*)NewCompressedData)
799 Возвращает bDidCompress
```

<a id="sym-821653"></a>

## RawBuffer::UncompressGeneric

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 802 · function

```
bool RawBuffer::UncompressGeneric(FName InName)
```

AST · строки 802–810

```
805 Вызывает check(Length > 0)
807 Записывает в Data значение new uint8 [Length]
809 Возвращает FCompression::UncompressMemory(InName, (void*)Data, (int32)Length, (const void*)CompressedData, (int32)CompressedLength)
```

<a id="sym-821654"></a>

## RawBuffer::GetAsLinearColor

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 812 · function

```
void RawBuffer::GetAsLinearColor(TArray<FLinearColor> & Pixels) const
```

AST · строки 812–917

```
814 Вызывает Pixels.AddDefaulted(Desc.Width * Desc.Height)
816 Вызывает ParallelFor(Pixels.Num(), [&](int32 Pixel) { Pixels[Pixel] = GetAsLinearColor(Pixel); })
```

<a id="sym-821655"></a>

## RawBuffer::GetAsLinearColor::__anon07cf230e1302

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 817 · function

```
RawBuffer::GetAsLinearColor::__anon07cf230e1302(int32 Pixel)
```

Лямбда AST · строки 817–819

```
816 Захват лямбды — [&]
818 Записывает в Pixels[Pixel] значение GetAsLinearColor(Pixel)
```

<a id="sym-821656"></a>

## RawBuffer::GetAsLinearColor

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 919 · function

```
FLinearColor RawBuffer::GetAsLinearColor(int PixelIndex) const
```

AST · строки 919–993

```
921 Объявляет — FLinearColor LinearColor = FLinearColor::Black;
923 Если (Desc.ItemsPerPoint == 4)
925   Если (Desc.Format == BufferFormat::Byte)
927     Объявляет — auto Color = *(FColor*)(Data + (PixelIndex * sizeof(FColor)));
928     Записывает в LinearColor значение Color.ReinterpretAsLinear()
930   Иначе
930     Если (Desc.Format == BufferFormat::Half)
932       Объявляет — auto Color = *(FFloat16Color*)(Data + (PixelIndex * sizeof(FFloat16Color)));
933       Записывает в LinearColor значение Color.GetFloats()
935     Иначе
935       Если (Desc.Format == BufferFormat::Float)
937         Объявляет — auto Color = *(FLinearColor*)(Data + (PixelIndex * sizeof(FLinearColor)));
938         Записывает в LinearColor значение Color
941 Иначе
941   Если (Desc.ItemsPerPoint == 2)
943     Если (Desc.Format == BufferFormat::Byte)
945       Объявляет — auto RColor = *(uint8*)(Data + (PixelIndex * Desc.ItemsPerPoint + 0) * sizeof(uint8));
946       Объявляет — auto GColor = *(uint8*)(Data + (PixelIndex * Desc.ItemsPerPoint + 1) * sizeof(uint8));
948       Записывает в LinearColor.R значение RColor / 255.f
949       Записывает в LinearColor.G значение GColor / 255.f
950       Записывает в LinearColor.A значение 1
952     Иначе
952       Если (Desc.Format == BufferFormat::Half)
954         Объявляет — auto RColor = *(FFloat16*)(Data + ((PixelIndex * Desc.ItemsPerPoint + 0) * sizeof(FFloat16)));
955         Объявляет — auto GColor = *(FFloat16*)(Data + ((PixelIndex * Desc.ItemsPerPoint + 1) * sizeof(FFloat16)));
957         Записывает в LinearColor.R значение RColor.GetFloat()
958         Записывает в LinearColor.G значение GColor.GetFloat()
959         Записывает в LinearColor.A значение 1
961       Иначе
961         Если (Desc.Format == BufferFormat::Float)
963           Объявляет — auto RColor = *(float*)(Data + ((PixelIndex * Desc.ItemsPerPoint + 0) * sizeof(float)));
964           Объявляет — auto GColor = *(float*)(Data + ((PixelIndex * Desc.ItemsPerPoint + 1) * sizeof(float)));
966           Записывает в LinearColor.R значение RColor
967           Записывает в LinearColor.G значение GColor
968           Записывает в LinearColor.A значение 1
971   Иначе
971     Если (Desc.ItemsPerPoint == 1)
973       Если (Desc.Format == BufferFormat::Byte)
975         Объявляет — auto RColor = *(uint8*)(Data + (PixelIndex * sizeof(uint8)));
976         Записывает в LinearColor.R значение RColor / 255.f
977         Записывает в LinearColor.A значение 1
979       Иначе
979         Если (Desc.Format == BufferFormat::Half)
981           Объявляет — auto RColor = *(FFloat16*)(Data + (PixelIndex * sizeof(FFloat16)));
982           Записывает в LinearColor.R значение RColor.GetFloat()
983           Записывает в LinearColor.A значение 1
985         Иначе
985           Если (Desc.Format == BufferFormat::Float)
987             Объявляет — auto RColor = *(float*)(Data + (PixelIndex * sizeof(float)));
988             Записывает в LinearColor.R значение RColor
989             Записывает в LinearColor.A значение 1
992 Возвращает LinearColor
```

<a id="sym-821657"></a>

## RawBuffer::IsPadded

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 995 · function

```
bool RawBuffer::IsPadded() const
```

AST · строки 995–1000

```
997 Объявляет — const EPixelFormat PixelFormat = BufferDescriptor::BufferPixelFormat(GetDescriptor().Format, GetDescriptor().ItemsPerPoint);
998 Объявляет — const uint32 PaddedWidth = GetLength() / (Height() * GPixelFormats[PixelFormat].BlockBytes);
999 Возвращает (PaddedWidth != Width())
```

<a id="sym-821658"></a>

## RawBuffer::GetUnpaddedSize

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 1001 · function

```
size_t RawBuffer::GetUnpaddedSize()
```

AST · строки 1001–1008

```
1003 Объявляет — const EPixelFormat PixelFormat = BufferDescriptor::BufferPixelFormat(GetDescriptor().Format, GetDescriptor().ItemsPerPoint);
1004 Объявляет — const int32 NumBlocksX = Width() / GPixelFormats[PixelFormat].BlockSizeX;
1005 Объявляет — const int32 NumBlocksY = Height() / GPixelFormats[PixelFormat].BlockSizeY;
1006 Объявляет — const uint32 DestStride = NumBlocksX * GPixelFormats[PixelFormat].BlockBytes;
1007 Возвращает DestStride * NumBlocksY
```

<a id="sym-821659"></a>

## RawBuffer::CopyUnpaddedBytes

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.cpp, строка 1010 · function

```
void RawBuffer::CopyUnpaddedBytes(uint8 * DestData)
```

AST · строки 1010–1047

```
1013 Вызывает check (IsPadded())
1016 Вызывает check (DestData != nullptr)
1018 Объявляет — const EPixelFormat PixelFormat = BufferDescriptor::BufferPixelFormat(GetDescriptor().Format, GetDescriptor().ItemsPerPoint);
1019 Объявляет — const uint32 PaddedWidth = GetLength() / (Height() * GPixelFormats[PixelFormat].BlockBytes);
1022 Объявляет — const uint32 SrcStride = (PaddedWidth / GPixelFormats[PixelFormat].BlockSizeX) * GPixelFormats[PixelFormat].BlockBytes;
1025 Объявляет — const int32 NumBlocksX = Width() / GPixelFormats[PixelFormat].BlockSizeX;
1026 Объявляет — const int32 NumBlocksY = Height() / GPixelFormats[PixelFormat].BlockSizeY;
1027 Объявляет — const uint32 DestStride = NumBlocksX * GPixelFormats[PixelFormat].BlockBytes;
1028 Объявляет — const int64 DestSize = DestStride * NumBlocksY;
1030 Объявляет — const uint8* RawDataPtr = GetData();
1031 Объявляет — const uint8* SrcPtr = RawDataPtr;
1032 Объявляет — uint8* DestPtr = DestData;
1035 Вызывает checkf (DestData <= RawDataPtr || DestData + DestSize >= RawDataPtr + GetLength(), TEXT("OutDestPtr is out of bounds of the RawDataPtr buffer."))
1039 Цикл — for (uint32 Row = 0; Row < Height(); Row++)
1042   Вызывает FMemory::Memcpy(DestPtr, SrcPtr, DestStride)
1043   Обновляет DestPtr операцией += с DestStride
1044   Обновляет SrcPtr операцией += с SrcStride
```

<a id="sym-821660"></a>

## BufferDescriptor::HashValue

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 84 · prototype

```
UE_API HashType BufferDescriptor::HashValue() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821607)

<a id="sym-821661"></a>

## BufferDescriptor::FormatHashValue

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 85 · prototype

```
UE_API HashType BufferDescriptor::FormatHashValue() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821610)

<a id="sym-821662"></a>

## BufferDescriptor::FormatToString

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 86 · prototype

```
UE_API const char * BufferDescriptor::FormatToString(BufferFormat InFormat)
```

[Разбор связанной реализации](symbols-0822.md#sym-821604)

<a id="sym-821663"></a>

## BufferDescriptor::BufferDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 88 · function

```
BufferDescriptor::BufferDescriptor()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-821664"></a>

## BufferDescriptor::BufferDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 89 · prototype

```
UE_API BufferDescriptor::BufferDescriptor(uint32 InWidth,uint32 InHeight,uint32 InItemsPerPoint,BufferFormat InFormat=BufferFormat::Float,FLinearColor InDefaultValue=FLinearColor::Black,BufferType InType=BufferType::Image,bool bInMipMaps=false,bool bInSRGB=false)
```

[Разбор связанной реализации](symbols-0822.md#sym-821605)

<a id="sym-821665"></a>

## BufferDescriptor::BufferPixelFormat

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 92 · prototype

```
UE_API EPixelFormat BufferDescriptor::BufferPixelFormat(BufferFormat InFormat,uint32 InItemsPerPoint)
```

[Разбор связанной реализации](symbols-0822.md#sym-821613)

<a id="sym-821666"></a>

## BufferDescriptor::BufferFormatFromPixelFormat

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 93 · prototype

```
UE_API BufferFormat BufferDescriptor::BufferFormatFromPixelFormat(EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-0822.md#sym-821612)

<a id="sym-821667"></a>

## BufferDescriptor::BufferFormatSize

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 94 · prototype

```
UE_API size_t BufferDescriptor::BufferFormatSize(BufferFormat InFormat)
```

[Разбор связанной реализации](symbols-0822.md#sym-821611)

<a id="sym-821668"></a>

## BufferDescriptor::TextureSourceFormat

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 95 · prototype

```
UE_API ETextureSourceFormat BufferDescriptor::TextureSourceFormat(BufferFormat InFormat,uint32 InItemsPerPoint)
```

[Разбор связанной реализации](symbols-0822.md#sym-821617)

<a id="sym-821669"></a>

## BufferDescriptor::Combine

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 96 · prototype

```
UE_API BufferDescriptor BufferDescriptor::Combine(const BufferDescriptor & Desc1,const BufferDescriptor & Desc2)
```

[Разбор связанной реализации](symbols-0822.md#sym-821615)

<a id="sym-821670"></a>

## BufferDescriptor::CombineWithPreference

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 97 · prototype

```
UE_API BufferDescriptor BufferDescriptor::CombineWithPreference(const BufferDescriptor * BaseDesc,const BufferDescriptor * OverrideDesc,const BufferDescriptor * RefDesc)
```

[Разбор связанной реализации](symbols-0822.md#sym-821616)

<a id="sym-821671"></a>

## BufferDescriptor::TextureSourceFormat

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 99 · prototype

```
UE_API ETextureSourceFormat BufferDescriptor::TextureSourceFormat() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821618)

<a id="sym-821672"></a>

## BufferDescriptor::IsValid

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 100 · prototype

```
UE_API bool BufferDescriptor::IsValid() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821606)

<a id="sym-821673"></a>

## BufferDescriptor::IsFinal

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 101 · prototype

```
UE_API bool BufferDescriptor::IsFinal() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821614)

<a id="sym-821674"></a>

## BufferDescriptor::FormatSize

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 103 · function

```
size_t BufferDescriptor::FormatSize() const
```

Возвращает результат BufferDescriptor::BufferFormatSize с аргументами Format. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает BufferDescriptor::BufferFormatSize(Format)
```

<a id="sym-821675"></a>

## BufferDescriptor::Pitch

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 104 · function

```
size_t BufferDescriptor::Pitch() const
```

AST · строки 104–104

```
104 Возвращает Width * FormatSize() * ItemsPerPoint
```

<a id="sym-821676"></a>

## BufferDescriptor::Size

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 105 · function

```
size_t BufferDescriptor::Size() const
```

AST · строки 105–105

```
105 Возвращает Pitch() * Height
```

<a id="sym-821677"></a>

## BufferDescriptor::PixelFormat

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 106 · function

```
EPixelFormat BufferDescriptor::PixelFormat() const
```

Возвращает результат BufferDescriptor::BufferPixelFormat с аргументами Format, ItemsPerPoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает BufferDescriptor::BufferPixelFormat(Format, ItemsPerPoint)
```

<a id="sym-821678"></a>

## BufferDescriptor::HasMetadata

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 108 · function

```
bool BufferDescriptor::HasMetadata(const FString & meta) const
```

AST · строки 108–108

```
108 Возвращает Metadata.find(meta) != Metadata.end()
```

<a id="sym-821679"></a>

## BufferDescriptor::HasMetadata

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 109 · function

```
bool BufferDescriptor::HasMetadata(FString && meta) const
```

AST · строки 109–109

```
109 Возвращает Metadata.find(meta) != Metadata.end()
```

<a id="sym-821680"></a>

## BufferDescriptor::IsLateBound

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 110 · function

```
bool BufferDescriptor::IsLateBound() const
```

Результат определяет оператор == для левого операнда Format и правого операнда BufferFormat::LateBound.

AST · строки 110–110

```
110 Возвращает Format == BufferFormat::LateBound
```

<a id="sym-821681"></a>

## BufferDescriptor::IsAuto

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 111 · function

```
bool BufferDescriptor::IsAuto() const
```

Результат определяет оператор == для левого операнда Format и правого операнда BufferFormat::Auto.

AST · строки 111–111

```
111 Возвращает Format == BufferFormat::Auto
```

<a id="sym-821682"></a>

## BufferDescriptor::IsAutoWidth

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 112 · function

```
bool BufferDescriptor::IsAutoWidth() const
```

Результат определяет оператор <= для левого операнда Width и правого операнда 0.

AST · строки 112–112

```
112 Возвращает Width <= 0
```

<a id="sym-821683"></a>

## BufferDescriptor::IsAutoHeight

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 113 · function

```
bool BufferDescriptor::IsAutoHeight() const
```

Результат определяет оператор <= для левого операнда Height и правого операнда 0.

AST · строки 113–113

```
113 Возвращает Height <= 0
```

<a id="sym-821684"></a>

## BufferDescriptor::IsAutoSize

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 114 · function

```
bool BufferDescriptor::IsAutoSize() const
```

AST · строки 114–114

```
114 Возвращает IsAutoWidth() || IsAutoHeight()
```

<a id="sym-821685"></a>

## BufferDescriptor::AddMetadata

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 116 · function

```
void BufferDescriptor::AddMetadata(const FString & meta)
```

Передаёт управление Metadata.insert с аргументами meta. Сам вызов записан как отдельная инструкция.

AST · строки 116–116

```
116 Вызывает Metadata.insert(meta)
```

<a id="sym-821686"></a>

## BufferDescriptor::AddMetadata

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 117 · function

```
void BufferDescriptor::AddMetadata(FString && meta)
```

Передаёт управление Metadata.insert с аргументами meta. Сам вызов записан как отдельная инструкция.

AST · строки 117–117

```
117 Вызывает Metadata.insert(meta)
```

<a id="sym-821687"></a>

## BufferDescriptor::operator ==

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 119 · prototype

```
UE_API bool BufferDescriptor::operator ==(const BufferDescriptor & rhs) const
```

[Разбор связанной реализации](symbols-0822.md#sym-821609)

<a id="sym-821688"></a>

## BufferDescriptor::operator !=

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 120 · prototype

```
UE_API bool BufferDescriptor::operator !=(const BufferDescriptor & RHS) const
```

[Разбор связанной реализации](symbols-0822.md#sym-821608)

<a id="sym-821689"></a>

## BufferDescriptor::AllowUAV

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 122 · function

```
void BufferDescriptor::AllowUAV()
```

Передаёт управление AddMetadata с аргументами RawBufferMetadataDefs::G_FX_UAV. Сам вызов записан как отдельная инструкция.

AST · строки 122–122

```
122 Вызывает AddMetadata(RawBufferMetadataDefs::G_FX_UAV)
```

<a id="sym-821690"></a>

## BufferDescriptor::RequiresUAV

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 123 · function

```
bool BufferDescriptor::RequiresUAV() const
```

Возвращает результат HasMetadata с аргументами RawBufferMetadataDefs::G_FX_UAV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает HasMetadata(RawBufferMetadataDefs::G_FX_UAV)
```

<a id="sym-821691"></a>

## RawBuffer::ChooseBestCompressionFormat

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 187 · prototype

```
UE_API RawBufferCompressionType RawBuffer::ChooseBestCompressionFormat() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821626)

<a id="sym-821692"></a>

## RawBuffer::FreeUncompressed

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 189 · prototype

```
UE_API void RawBuffer::FreeUncompressed()
```

[Разбор связанной реализации](symbols-0822.md#sym-821624)

<a id="sym-821693"></a>

## RawBuffer::FreeCompressed

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 190 · prototype

```
UE_API void RawBuffer::FreeCompressed()
```

[Разбор связанной реализации](symbols-0822.md#sym-821625)

<a id="sym-821694"></a>

## RawBuffer::FreeDisk

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 191 · prototype

```
UE_API void RawBuffer::FreeDisk()
```

[Разбор связанной реализации](symbols-0822.md#sym-821623)

<a id="sym-821695"></a>

## RawBuffer::UncompressPNG

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 193 · prototype

```
UE_API bool RawBuffer::UncompressPNG()
```

[Разбор связанной реализации](symbols-0822.md#sym-821651)

<a id="sym-821696"></a>

## RawBuffer::UncompressGeneric

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 194 · prototype

```
UE_API bool RawBuffer::UncompressGeneric(FName InName)
```

[Разбор связанной реализации](symbols-0822.md#sym-821653)

<a id="sym-821697"></a>

## RawBuffer::CompressPNG

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 196 · prototype

```
UE_API bool RawBuffer::CompressPNG()
```

[Разбор связанной реализации](symbols-0822.md#sym-821650)

<a id="sym-821698"></a>

## RawBuffer::CompressGeneric

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 197 · prototype

```
UE_API bool RawBuffer::CompressGeneric(FName InName,RawBufferCompressionType InType)
```

[Разбор связанной реализации](symbols-0822.md#sym-821652)

<a id="sym-821699"></a>

## RawBuffer::ReadFromFile

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 199 · prototype

```
UE_API AsyncRawBufferP RawBuffer::ReadFromFile(bool bDoUncompress=false)
```

[Разбор связанной реализации](symbols-0822.md#sym-821635)

<a id="sym-821700"></a>

## RawBuffer::RawBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 202 · prototype

```
UE_API RawBuffer::RawBuffer(const uint8 * InData,size_t InLength,const BufferDescriptor & InDesc,CHashPtr InHashValue=nullptr,bool bInIsMemoryAutoManaged=false)
```

[Разбор связанной реализации](symbols-0822.md#sym-821619)

<a id="sym-821701"></a>

## RawBuffer::RawBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 203 · prototype

```
UE_API RawBuffer::RawBuffer(const BufferDescriptor & InDesc)
```

[Разбор связанной реализации](symbols-0822.md#sym-821621)

<a id="sym-821702"></a>

## RawBuffer::RawBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 204 · prototype

```
UE_API RawBuffer::RawBuffer(const RawBufferPtrTiles & InTiles)
```

[Разбор связанной реализации](symbols-0822.md#sym-821620)

<a id="sym-821703"></a>

## RawBuffer::~RawBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 205 · prototype

```
UE_API RawBuffer::~RawBuffer()
```

[Разбор связанной реализации](symbols-0822.md#sym-821622)

<a id="sym-821704"></a>

## RawBuffer::Compress

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 207 · prototype

```
UE_API AsyncRawBufferP RawBuffer::Compress(RawBufferCompressionType InCompressionType=RawBufferCompressionType::Auto,bool bFreeMemory=true)
```

[Разбор связанной реализации](symbols-0822.md#sym-821642)

<a id="sym-821705"></a>

## RawBuffer::Uncompress

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 208 · prototype

```
UE_API AsyncRawBufferP RawBuffer::Uncompress(bool bFreeMemory=true)
```

[Разбор связанной реализации](symbols-0822.md#sym-821646)

<a id="sym-821706"></a>

## RawBuffer::WriteToFile

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 210 · prototype

```
UE_API AsyncRawBufferP RawBuffer::WriteToFile(const FString & InFileName,bool bFreeMemory=true)
```

[Разбор связанной реализации](symbols-0822.md#sym-821628)

<a id="sym-821707"></a>

## RawBuffer::LoadRawBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 212 · prototype

```
UE_API AsyncRawBufferP RawBuffer::LoadRawBuffer(bool bInDoUncompress,bool bFreeMemory=true)
```

[Разбор связанной реализации](symbols-0822.md#sym-821627)

<a id="sym-821708"></a>

## RawBuffer::GetAsLinearColor

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 214 · prototype

```
UE_API void RawBuffer::GetAsLinearColor(TArray<FLinearColor> & Pixels) const
```

[Разбор связанной реализации](symbols-0822.md#sym-821654)

<a id="sym-821709"></a>

## RawBuffer::GetAsLinearColor

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 215 · prototype

```
UE_API FLinearColor RawBuffer::GetAsLinearColor(int PixelIndex) const
```

[Разбор связанной реализации](symbols-0822.md#sym-821656)

<a id="sym-821710"></a>

## RawBuffer::IsPadded

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 217 · prototype

```
UE_API bool RawBuffer::IsPadded() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821657)

<a id="sym-821711"></a>

## RawBuffer::GetUnpaddedSize

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 218 · prototype

```
UE_API size_t RawBuffer::GetUnpaddedSize()
```

[Разбор связанной реализации](symbols-0822.md#sym-821658)

<a id="sym-821712"></a>

## RawBuffer::CopyUnpaddedBytes

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 219 · prototype

```
UE_API void RawBuffer::CopyUnpaddedBytes(uint8 * DestData)
```

[Разбор связанной реализации](symbols-0822.md#sym-821659)

<a id="sym-821713"></a>

## RawBuffer::GetData

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 223 · function

```
const uint8 * RawBuffer::GetData() const
```

AST · строки 223–223

```
223 Возвращает Data
```

<a id="sym-821714"></a>

## RawBuffer::GetLength

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 224 · function

```
size_t RawBuffer::GetLength() const
```

AST · строки 224–224

```
224 Возвращает Length
```

<a id="sym-821715"></a>

## RawBuffer::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 225 · function

```
CHashPtr RawBuffer::Hash() const
```

AST · строки 225–225

```
225 Возвращает HashValue
```

<a id="sym-821716"></a>

## RawBuffer::GetName

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 226 · function

```
const FString & RawBuffer::GetName() const
```

Границы Ctags · строки 226–226

```
226 Возвращает Desc.Name
```

<a id="sym-821717"></a>

## RawBuffer::GetDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 227 · function

```
const BufferDescriptor & RawBuffer::GetDescriptor() const
```

Границы Ctags · строки 227–227

```
227 Возвращает Desc
```

<a id="sym-821718"></a>

## RawBuffer::Width

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 228 · function

```
uint32 RawBuffer::Width() const
```

AST · строки 228–228

```
228 Возвращает Desc.Width
```

<a id="sym-821719"></a>

## RawBuffer::Height

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 229 · function

```
uint32 RawBuffer::Height() const
```

AST · строки 229–229

```
229 Возвращает Desc.Height
```

<a id="sym-821720"></a>

## RawBuffer::IsTransient

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 230 · function

```
bool RawBuffer::IsTransient() const
```

AST · строки 230–230

```
230 Возвращает Desc.bIsTransient
```

<a id="sym-821721"></a>

## RawBuffer::IsCompressed

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 231 · function

```
bool RawBuffer::IsCompressed() const
```

Результат определяет оператор != для левого операнда CompressedData и правого операнда nullptr.

AST · строки 231–231

```
231 Возвращает CompressedData != nullptr
```

<a id="sym-821722"></a>

## RawBuffer::HasData

Plugins/TextureGraph/Source/TextureGraphEngine/Data/RawBuffer.h, строка 232 · function

```
bool RawBuffer::HasData() const
```

AST · строки 232–232

```
232 Вызывает check(IsInGameThread())
232 Возвращает Data != nullptr
```

<a id="sym-821723"></a>

## TiledBlob::TiledBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 18 · function

```
TiledBlob::TiledBlob(const BufferDescriptor & InDesc,const BlobPtrTiles & Tiles)
```

AST · строки 18–51

```
19 Инициализирует — : Blob(InDesc, nullptr) , Tiles(Tiles) , Desc(InDesc) , bTiledTarget(Tiles.Rows() > 1 || Tiles.Cols() > 1)
24 Если (Desc.Format != BufferFormat::LateBound)
26   Записывает в Desc.Width значение std::max(Desc.Width, static_cast<uint32>(Tiles.Rows()))
27   Записывает в Desc.Height значение std::max(Desc.Height, static_cast<uint32>(Tiles.Cols()))
30 Вызывает CalcHashNow()
31 Вызывает Buffer.reset()
33 Записывает в bIsFinalised значение true
35 Цикл — for (size_t RowId = 0; RowId < Tiles.Rows() && bIsFinalised; RowId++)
37   Цикл — for (size_t ColId = 0; ColId < Tiles.Cols() && bIsFinalised; ColId++)
39     Вызывает check(Tiles[RowId][ColId])
40     Объявляет — BlobPtr Tile = Tiles[RowId][ColId];
43     Вызывает check(!Tile->IsTiled())
45     Обновляет bIsFinalised операцией &= с Tile->bIsFinalised
49 Если (bIsFinalised)
50   Записывает в FinaliseTS значение FDateTime::Now()
```

<a id="sym-821724"></a>

## TiledBlob::InitFromTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 53 · function

```
std::shared_ptr<TiledBlob> TiledBlob::InitFromTiles(const BufferDescriptor & InDesc,BlobPtrTiles & Tiles)
```

AST · строки 53–78

```
55 Объявляет — BufferDescriptor Desc = InDesc;
57 Записывает в Desc.Width значение std::max(Desc.Width, static_cast<uint32>(Tiles.Rows()))
58 Записывает в Desc.Height значение std::max(Desc.Height, static_cast<uint32>(Tiles.Cols()))
60 Объявляет — TiledBlobPtr TBlob = std::make_shared<TiledBlob>(Desc, Tiles);
62 Цикл — for (size_t RowId = 0; RowId < Tiles.Rows(); RowId++)
64   Цикл — for (size_t ColId = 0; ColId < Tiles.Cols(); ColId++)
66     Вызывает check(Tiles[RowId][ColId])
67     Объявляет — BlobPtr Tile = Tiles[RowId][ColId];
70     Вызывает check(!Tile->IsTiled())
75 Записывает в TBlob->bIsFinalised значение true
77 Возвращает TBlob
```

<a id="sym-821725"></a>

## TiledBlob::TiledBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 80 · function

```
TiledBlob::TiledBlob(BlobRef BlobObj)
```

AST · строки 80–85

```
81 Инициализирует — : TiledBlob(BlobObj->GetDescriptor(), BlobPtrTiles({BlobObj}, 1, 1))
84 Вызывает check(BlobObj && !BlobObj->IsTiled())
```

<a id="sym-821726"></a>

## TiledBlob::TiledBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 87 · function

```
TiledBlob::TiledBlob(DeviceBufferRef Buffer)
```

AST · строки 87–93

```
88 Инициализирует — : Blob(Buffer) , Tiles(0, 0) , Desc(Buffer->Descriptor())
91 Пустое тело функции.
```

<a id="sym-821727"></a>

## TiledBlob::TiledBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 95 · function

```
TiledBlob::TiledBlob(const BufferDescriptor & InDesc,size_t NumRows,size_t NumCols,CHashPtr InHashValue)
```

AST · строки 95–110

```
96 Инициализирует — : Blob(InDesc, InHashValue) , Tiles(NumRows, NumCols) , HashValue(InHashValue) , Desc(InDesc)
101 Вызывает check(NumRows > 0 && NumCols > 0)
103 Если (Desc.Format != BufferFormat::LateBound)
105   Записывает в Desc.Width значение std::max(Desc.Width, static_cast<uint32>(Tiles.Rows()))
106   Записывает в Desc.Height значение std::max(Desc.Height, static_cast<uint32>(Tiles.Cols()))
109 Вызывает check(HashValue)
```

<a id="sym-821728"></a>

## TiledBlob::~TiledBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 112 · function

```
TiledBlob::~TiledBlob()
```

AST · строки 112–116

```
114 Вызывает UE_LOGF(LogData, VeryVerbose, "Deleting TiledBlob: %ls [%dx%d]", *Desc.Name, Desc.Width, Desc.Height)
115 Вызывает Tiles.Clear()
```

<a id="sym-821729"></a>

## TiledBlob::AsTiledBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 118 · function

```
TiledBlobPtr TiledBlob::AsTiledBlob(BlobPtr BlobObj)
```

AST · строки 118–123

```
120 Если (BlobObj->IsTiled())
121   Возвращает std::static_pointer_cast<TiledBlob>(BlobObj)
122 Возвращает std::make_shared<TiledBlob>(BlobObj)
```

<a id="sym-821730"></a>

## TiledBlob::FinaliseFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 125 · function

```
void TiledBlob::FinaliseFrom(Blob * RHS)
```

AST · строки 125–144

```
127 Вызывает check(RHS->IsTiled())
128 Объявляет — TiledBlob* RHSTiled = static_cast<TiledBlob*>(RHS);
130 Записывает в Tiles значение RHSTiled->Tiles
131 Вызывает SetHash(RHSTiled->HashValue)
133 Объявляет — bool bIsTransient = Desc.bIsTransient;
134 Записывает в Desc значение RHSTiled->Desc
137 Записывает в Desc.bIsTransient значение bIsTransient
139 Записывает в bReady значение RHSTiled->bReady
140 Записывает в bTiledTarget значение RHSTiled->bTiledTarget
141 Записывает в SingleBlob значение RHSTiled->SingleBlob
143 Вызывает Blob::FinaliseFrom(RHS)
```

<a id="sym-821731"></a>

## TiledBlob::SetTransient

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 146 · function

```
void TiledBlob::SetTransient()
```

Выполняет присваивание Desc.bIsTransient из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в Desc.bIsTransient значение true
```

<a id="sym-821732"></a>

## TiledBlob::HasBlobAsTile

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 152 · function

```
bool TiledBlob::HasBlobAsTile(Blob * BlobObj) const
```

AST · строки 152–167

```
154 Вызывает check(IsInGameThread())
155 Вызывает check(BlobObj)
157 Цикл — for (size_t RowId = 0; RowId < Tiles.Rows(); RowId++)
159   Цикл — for (size_t ColId = 0; ColId < Tiles.Cols(); ColId++)
161     Если (Tiles[RowId][ColId] == BlobObj)
162       Возвращает true
166 Возвращает false
```

<a id="sym-821733"></a>

## TiledBlob::SetTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 170 · function

```
void TiledBlob::SetTiles(const BlobPtrTiles & InTiles)
```

AST · строки 170–174

```
172 Записывает в Tiles значение InTiles
173 Вызывает CalcHashNow()
```

<a id="sym-821734"></a>

## TiledBlob::SetTile

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 176 · function

```
void TiledBlob::SetTile(int32 X,int32 Y,BlobRef Tile)
```

AST · строки 176–191

```
178 Ветка препроцессора — #if DEBUG_BLOB_REF_KEEPING == 1
179   Если (Tiles[RowId][ColId])
180     Вызывает Tiles[RowId][ColId]->RemoveOwner(this)
183 Объявляет — auto Self = shared_from_this();
184 Вызывает check(Tile)
186 Ветка препроцессора — #if DEBUG_BLOB_REF_KEEPING == 1
187   Вызывает Tile.lock()->AddOwner(Self)
190 Записывает в Tiles[X][Y] значение BlobRef(Tile)
```

<a id="sym-821735"></a>

## TiledBlob::operator =

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 193 · function

```
TiledBlob & TiledBlob::operator =(const TiledBlob & RHS)
```

Границы Ctags · строки 193–221

```
195 Записывает в Buffer значение RHS.Buffer
196 Записывает в bIsFinalised значение RHS.bIsFinalised
197 Записывает в FinaliseTS значение RHS.FinaliseTS
198 Записывает в ReplayCount значение RHS.ReplayCount
200 Записывает в Tiles значение RHS.Tiles
201 Вызывает SetHash(RHS.HashValue)
204 Вызывает check((Tiles.Rows() > 1 && Tiles.Cols() > 1) || ((Tiles.Rows() == 1 && Tiles.Cols() == 1) && (HashValue->IsFinal() || (HashValue->IsTemp() && HashValue->NumSources() == 2))))
207 Записывает в Desc значение RHS.Desc
208 Записывает в bReady значение RHS.bReady
209 Записывает в bTiledTarget значение RHS.bTiledTarget
211 Записывает в MinMax значение RHS.MinMax
212 Записывает в MinValue значение RHS.MinValue
213 Записывает в MaxValue значение RHS.MaxValue
215 Записывает в LODParent значение RHS.LODParent
216 Записывает в LODSource значение RHS.LODSource
217 Записывает в LODLevels значение RHS.LODLevels
218 Записывает в bIsLODLevel значение RHS.bIsLODLevel
220 Возвращает *this
```

<a id="sym-821736"></a>

## TiledBlob::ResolveLateBound

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 223 · function

```
void TiledBlob::ResolveLateBound(const BufferDescriptor & InDesc,bool bOverrideExisting)
```

AST · строки 223–255

```
225 Объявляет — auto ExistingDesc = Desc;
227 Записывает в Desc значение InDesc
233 Если (!bOverrideExisting)
235   Если (ExistingDesc.Width > 0)
236     Записывает в Desc.Width значение ExistingDesc.Width
238   Если (ExistingDesc.Height > 0)
239     Записывает в Desc.Height значение ExistingDesc.Height
241   Если (ExistingDesc.ItemsPerPoint > 0)
242     Записывает в Desc.ItemsPerPoint значение ExistingDesc.ItemsPerPoint
244   Записывает в Desc.Metadata значение ExistingDesc.Metadata
245   Записывает в Desc.Name значение ExistingDesc.Name
248 Записывает в Desc.Width значение std::max(Desc.Width, static_cast<uint32>(Tiles.Rows()))
249 Записывает в Desc.Height значение std::max(Desc.Height, static_cast<uint32>(Tiles.Cols()))
252 Вызывает check(Desc.Format != BufferFormat::LateBound)
253 Вызывает check(Desc.Width > 0 && Desc.Height > 0)
254 Вызывает check(Desc.ItemsPerPoint > 0)
```

<a id="sym-821737"></a>

## TiledBlob::ResolveLateBound

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 257 · function

```
void TiledBlob::ResolveLateBound(BlobPtr Ref)
```

AST · строки 257–265

```
259 Вызывает check(Ref)
262 Объявляет — auto RefDesc = Ref->GetDescriptor();
264 Вызывает ResolveLateBound(RefDesc, false)
```

<a id="sym-821738"></a>

## TiledBlob::CopyResolveLateBound

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 267 · function

```
void TiledBlob::CopyResolveLateBound(BlobPtr RHS_)
```

AST · строки 267–289

```
269 Вызывает check(RHS_ != nullptr)
271 Если (RHS_->IsTiled())
272   Записывает в *this значение *static_cast<const TiledBlob*>(RHS_.get())
273 Иначе
276   Вызывает Tiles.Resize(1, 1)
277   Вызывает SetTile(0, 0, RHS_)
279   Записывает в Desc значение RHS_->GetDescriptor()
281   Вызывает CalcHashNow()
283   Записывает в bReady значение true
284   Записывает в bTiledTarget значение false
287 Записывает в bIsFinalised значение true
288 Записывает в FinaliseTS значение FDateTime::Now()
```

<a id="sym-821739"></a>

## TiledBlob::GetBufferRef

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 291 · function

```
DeviceBufferRef TiledBlob::GetBufferRef() const
```

AST · строки 291–300

```
293 Если (bTiledTarget)
294   Возвращает Buffer
296 Вызывает check(Tiles.Rows() == 1 && Tiles.Cols() == 1)
297 Вызывает check(Tiles[0][0])
299 Возвращает Tiles[0][0]->GetBufferRef()
```

<a id="sym-821740"></a>

## TiledBlob::MakeSingleBlob_Internal

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 302 · function

```
void TiledBlob::MakeSingleBlob_Internal()
```

AST · строки 302–322

```
305 Вызывает check(IsInGameThread())
306 Вызывает check(HashValue && HashValue->IsValid())
308 Если (Rows() > 1 || Cols() > 1)
310   Вызывает check(Buffer && Buffer->IsValid())
312   Записывает в SingleBlob значение std::make_shared<Blob>(Buffer)
313   Вызывает Tiles.Clear()
315   Вызывает Tiles.Resize(1, 1)
316   Записывает в Tiles[0][0] значение SingleBlob
319 Записывает в Buffer значение DeviceBufferRef()
321 Вызывает UpdateLinkedBlobs(false)
```

<a id="sym-821741"></a>

## TiledBlob::MakeSingleBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 324 · function

```
AsyncBufferResultPtr TiledBlob::MakeSingleBlob()
```

AST · строки 324–342

```
327 Вызывает check(IsInGameThread())
328 Вызывает check(HashValue && HashValue->IsValid())
331 Если ((Buffer && bReady) || !bTiledTarget)
333   Вызывает MakeSingleBlob_Internal()
334   Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
337 Возвращает CombineTiles(false, false).then([this]() { MakeSingleBlob_Internal(); return std::make_shared<BufferResult>(); })
```

<a id="sym-821742"></a>

## TiledBlob::MakeSingleBlob::__anonef2838db0102

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 338 · function

```
TiledBlob::MakeSingleBlob::__anonef2838db0102()
```

Лямбда AST · строки 338–341

```
337 Захват лямбды — [this]
339 Вызывает MakeSingleBlob_Internal()
340 Возвращает std::make_shared<BufferResult>()
```

<a id="sym-821743"></a>

## TiledBlob::CombineTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 344 · function

```
AsyncBufferResultPtr TiledBlob::CombineTiles(bool bTouch,bool bIsArray,uint64 BatchId)
```

AST · строки 344–406

```
347 Если (bReady)
349   Если (Buffer && Buffer.IsValid())
350     Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
351   Иначе
351     Если (SingleBlob)
352       Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
355 Вызывает check(Tiles[0][0])
356 Объявляет — const BlobPtr Tile0 = Tiles[0][0];
357 Объявляет — Device* Dev = Tile0->GetBufferRef()->GetOwnerDevice();
359 Если (Rows() == 1 && Cols() == 1)
361   Вызывает check(Tile0->GetBufferRef() && Tile0->GetBufferRef().IsValid())
362   Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
365 Объявляет — T_Tiles<DeviceBufferRef> TileBuffers(Rows(), Cols());
367 Цикл — for (int32 RowId = 0; RowId < Rows(); RowId++)
369   Цикл — for (int32 ColId = 0; ColId < Cols(); ColId++)
371     Вызывает check(Tiles[RowId][ColId])
373     Объявляет — const BlobPtr Tile = GetTile(RowId, ColId);
374     Вызывает check(Tile->GetBufferRef())
376     Записывает в TileBuffers[RowId][ColId] значение Tile->GetBufferRef()
379     Если (bTouch)
380       Вызывает Tile->Touch(BatchId)
385 Если (!HashValue)
386   Вызывает CalcHashNow()
389 Вызывает UE_LOGF(LogData, VeryVerbose, "*** Combine TiledBlob: %ls [Hash: %llu] [T0: %ls] ***", *Desc.Name, HashValue->Value(), *Tile0->Name())
391 Объявляет — const CombineSplitArgs CombineArgs { .Buffer = Buffer, .Tiles = TileBuffers, .IsArray = bIsArray, .BufferHash = HashValue };
399 Возвращает Dev->CombineFromTiles(CombineArgs).then([this](DeviceBufferRef CombinedBuffer) { check(CombinedBuffer->Hash(false) && CombinedBuffer->Hash(false)->IsValid()); Buffer = CombinedBuffer; bReady = true; return cti::make_ready_continuable(std::make_shared<BufferResult>()); })
```

<a id="sym-821744"></a>

## TiledBlob::CombineTiles::__anonef2838db0202

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 400 · function

```
TiledBlob::CombineTiles::__anonef2838db0202(DeviceBufferRef CombinedBuffer)
```

Лямбда AST · строки 400–405

```
399 Захват лямбды — [this]
401 Вызывает check(CombinedBuffer->Hash(false) && CombinedBuffer->Hash(false)->IsValid())
402 Записывает в Buffer значение CombinedBuffer
403 Записывает в bReady значение true
404 Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
```

<a id="sym-821745"></a>

## TiledBlob::TouchTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 408 · function

```
void TiledBlob::TouchTiles(uint64 BatchId)
```

AST · строки 408–418

```
410 Цикл — for (size_t RowId = 0; RowId < Tiles.Rows(); RowId++)
412   Цикл — for (size_t ColId = 0; ColId < Tiles.Cols(); ColId++)
414     Объявляет — const BlobPtr& Tile = Tiles[RowId][ColId];
415     Вызывает Tile->Touch(BatchId)
```

<a id="sym-821746"></a>

## TiledBlob::Touch

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 420 · function

```
void TiledBlob::Touch(uint64 BatchId)
```

AST · строки 420–427

```
422 Вызывает Blob::Touch(BatchId)
426 Вызывает UpdateAccessInfo(BatchId)
```

<a id="sym-821747"></a>

## TiledBlob::CalcHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 429 · function

```
AscynCHashPtr TiledBlob::CalcHash()
```

AST · строки 429–472

```
431 Если (HashValue && HashValue->IsFinal())
432   Возвращает cti::make_ready_continuable(HashValue)
434 Вызывает UE_LOGF(LogBlob, VeryVerbose, "Finalising TiledBlob hash: %ls", *Desc.Name)
436 Объявляет — std::vector<std::decay_t<AscynCHashPtr>, std::allocator<std::decay_t<AscynCHashPtr>>> Promises;
437 Объявляет — std::unordered_map<HashType, bool> handled;
439 Объявляет — size_t NumRows = Tiles.Rows();
440 Объявляет — size_t NumCols = Tiles.Cols();
442 Цикл — for (size_t RowId = 0; RowId < NumRows; RowId++)
444   Цикл — for (size_t ColId = 0; ColId < NumCols; ColId++)
446     Объявляет — BlobPtr Tile = Tiles[RowId][ColId];
447     Объявляет — CHashPtr TileHash = Tile->Hash();
449     Если (Tile && (!TileHash || !TileHash->IsFinal()) && handled.find(TileHash->Value()) == handled.end())
453       Вызывает Promises.push_back(Tile->CalcHash())
454       Записывает в handled[TileHash->Value()] значение true
459 Если (!Promises.empty())
461   Возвращает cti::when_all(Promises.begin(), Promises.end()).then([this](std::vector<CHashPtr>) mutable { CalcHashNow(); check(HashValue->IsFinal()); return HashValue; })
469 Вызывает CalcHashNow()
471 Возвращает cti::make_ready_continuable(HashValue)
```

<a id="sym-821748"></a>

## TiledBlob::CalcHash::__anonef2838db0302

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 462 · function

```
TiledBlob::CalcHash::__anonef2838db0302(std::vector<CHashPtr>)
```

Лямбда AST · строки 462–466

```
461 Захват лямбды — [this]
463 Вызывает CalcHashNow()
464 Вызывает check(HashValue->IsFinal())
465 Возвращает HashValue
```

<a id="sym-821749"></a>

## TiledBlob::SetHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 474 · function

```
void TiledBlob::SetHash(CHashPtr InHashValue)
```

AST · строки 474–487

```
476 Вызывает check(InHashValue)
477 Вызывает check(IsInGameThread() || InHashValue->IsFinal())
479 Если (HashValue && *HashValue == *InHashValue)
480   Завершает вызов без значения
483 Если (HashValue)
484   Записывает в HashValue значение CHash::UpdateHash(InHashValue, HashValue)
485 Иначе
486   Записывает в HashValue значение InHashValue
```

<a id="sym-821750"></a>

## TiledBlob::CalcHashNow

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 489 · function

```
void TiledBlob::CalcHashNow() const
```

AST · строки 489–547

```
491 Если (!Tiles.Rows() || !Tiles.Cols() || !Tiles[0][0])
492   Завершает вызов без значения
495 Если (Tiles.Rows() == 1 && Tiles.Cols() == 1)
497   Если (!Tiles[0][0] || !Tiles[0][0]->IsValid())
498     Завершает вызов без значения
500   Записывает в Desc значение Tiles[0][0]->GetDescriptor()
501   Вызывает const_cast<TiledBlob*>(this)->SetHash(Tiles[0][0]->Hash())
503   Завершает вызов без значения
506 Записывает в HashValue значение nullptr
508 Объявляет — const size_t NumRows = Tiles.Rows();
509 Объявляет — const size_t NumCols = Tiles.Cols();
510 Объявляет — bool CalculateDim = false;
512 Если (!Desc.Width || !Desc.Height)
514   Записывает в Desc значение Tiles[0][0]->GetDescriptor()
515   Записывает в Desc.Width значение 0
516   Записывает в Desc.Height значение 0
517   Записывает в CalculateDim значение true
520 Объявляет — T_Tiles<CHashPtr> TileHashes(NumRows, NumCols);
522 Цикл — for (size_t RowId = 0; RowId < NumRows; RowId++)
524   Если (CalculateDim && RowId == 0)
525     Обновляет Desc.Width операцией += с Tiles[RowId][0]->GetWidth()
527   Цикл — for (size_t ColId = 0; ColId < NumCols; ColId++)
529     Объявляет — BlobPtr Tile = Tiles[RowId][ColId];
531     Если (!Tile)
532       Завершает вызов без значения
534     Объявляет — CHashPtr TileHash = Tile->Hash();
536     Если (!TileHash)
537       Завершает вызов без значения
539     Записывает в TileHashes[RowId][ColId] значение TileHash
541     Если (CalculateDim && ColId == 0)
542       Обновляет Desc.Width операцией += с Tiles[ColId][0]->GetWidth()
546 Вызывает const_cast<TiledBlob*>(this)->SetHash(CHash::ConstructFromSources(TileHashes.Tiles()))
```

<a id="sym-821751"></a>

## TiledBlob::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 549 · function

```
CHashPtr TiledBlob::Hash() const
```

AST · строки 549–555

```
551 Если (!HashValue)
552   Вызывает CalcHashNow()
554 Возвращает HashValue
```

<a id="sym-821752"></a>

## TiledBlob::TransferTo

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 557 · function

```
AsyncDeviceBufferRef TiledBlob::TransferTo(Device * Target)
```

AST · строки 557–590

```
559 Объявляет — auto TargetName = Device::DeviceType_Names(Target->GetType());
562 Объявляет — std::vector<AsyncDeviceBufferRef> Promises;
564 Цикл — for (size_t RowId = 0; RowId < Tiles.Rows(); RowId++)
566   Цикл — for (size_t ColId = 0; ColId < Tiles.Cols(); ColId++)
568     Объявляет — BlobPtr Tile = Tiles[RowId][ColId];
569     Вызывает check(Tile)
571     Если (!Tile->GetBufferRef()->IsCompatible(Target))
573       Вызывает UE_LOGF(LogData, Log, "TransferTo %ls TiledBlob: %ls Tile [%zu, %zu]", *TargetName, *Desc.Name, RowId, ColId)
574       Вызывает Promises.emplace_back(Tile->TransferTo(Target))
579 Если (!Promises.empty())
581   Возвращает cti::when_all(Promises.begin(), Promises.end()).then([this, TargetName](auto) mutable { /// Return this tiledBlob Buffer which is empty but this is just to fit the signature UE_LOGF(LogData, Log, "TransferTo %ls TiledBlob: %ls DONE", *TargetName, *Desc.Name); return Buffer; })
589 Возвращает cti::make_ready_continuable(Buffer)
```

<a id="sym-821753"></a>

## TiledBlob::TransferTo::__anonef2838db0402

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 582 · function

```
TiledBlob::TransferTo::__anonef2838db0402(auto)
```

Лямбда AST · строки 582–586

```
581 Захват лямбды — [this, TargetName]
584 Вызывает UE_LOGF(LogData, Log, "TransferTo %ls TiledBlob: %ls DONE", *TargetName, *Desc.Name)
585 Возвращает Buffer
```

<a id="sym-821754"></a>

## TiledBlob::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 594 · function

```
AsyncBufferResultPtr TiledBlob::Bind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

AST · строки 594–709

```
596 Вызывает check(IsInGameThread())
599 Вызывает Touch(BindInfo.BatchId)
602 Если (Tiles.Rows() && Tiles.Cols())
605   Если (Tiles.Rows() > 1 || Tiles.Cols() > 1)
607     Ветка препроцессора — #ifdef TILED_BLOB_DEVICE_OPTIMISED_PATH
608       Если (bReady)
611         Вызывает TouchTiles(BindInfo.BatchId)
612         Возвращает Blob::Bind(Transform, BindInfo)
618       Если (!Buffer)
619         Записывает в Buffer значение BindInfo.Dev->Create(Desc, HashValue)
626       Возвращает CombineTiles(true, BindInfo.bIsCombined, BindInfo.BatchId).then([this, Transform, BindInfo] { TouchTiles(BindInfo.BatchId); Buffer->GetName() = BindInfo.Target; return Blob::Bind(Transform, BindInfo); })
660       Ветка препроцессора — #else
668         Если (!_ready)
670           Объявляет — RawBufferPtrTiles Tiles(Tiles.Rows(), Tiles.Cols());
672           Цикл — for (size_t RowId = 0; RowId < Tiles.Rows(); RowId++)
674             Цикл — for (size_t ColId = 0; ColId < Tiles.Cols(); ColId++)
676               Объявляет — RawBufferPtr TileRaw = Tiles[RowId][ColId]->Raw();
677               Вызывает check(TileRaw)
678               Записывает в Tiles[RowId][ColId] значение TileRaw
684           Вызывает UE_LOGF(LogData, VeryVerbose, "*** BEGIN Combine TiledBlob: %ls [Hash: %llu] [T0: %ls] ***", *_desc.name, _hash, *Tiles[0][0]->Name())
685           Объявляет — double startTime = Util::Time();
686           Объявляет — RawBufferPtr Raw = TextureHelper::CombineRaw_Tiles(Tiles, _hash, true);
687           Вызывает UE_LOGF(LogData, VeryVerbose, "*** END Combine TiledBlob: %ls [Hash: %llu] [T0: %ls] ***", *_desc.name, _hash, *Tiles[0][0]->Name())
689           Записывает в Raw->Name() значение BindInfo.Target
690           Возвращает _buffer->UpdateRaw(Raw, Raw->Hash(), 0).then([this, &BindInfo]() { return Blob::Bind(Transform, BindInfo); })
696           Записывает в _ready значение true
699         Возвращает Blob::Bind(Transform, BindInfo)
703   Вызывает check(Tiles[0][0])
704   Возвращает Tiles[0][0]->Bind(Transform, BindInfo)
707 Вызывает check(Buffer)
708 Возвращает Blob::Bind(Transform, BindInfo)
```

<a id="sym-821755"></a>

## TiledBlob::Bind::__anonef2838db0502

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 627 · function

```
TiledBlob::Bind::__anonef2838db0502
```

Лямбда AST · строки 627–631

```
626 Захват лямбды — [this, Transform, BindInfo]
628 Вызывает TouchTiles(BindInfo.BatchId)
629 Записывает в Buffer->GetName() значение BindInfo.Target
630 Возвращает Blob::Bind(Transform, BindInfo)
```

<a id="sym-821756"></a>

## TiledBlob::ResetBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 711 · function

```
void TiledBlob::ResetBuffer()
```

Выполняет присваивание bReady из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 711–718

```
717 Записывает в bReady значение false
```

<a id="sym-821757"></a>

## TiledBlob::PrepareForWrite

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 720 · function

```
AsyncPrepareResult TiledBlob::PrepareForWrite(const ResourceBindInfo & BindInfo_)
```

AST с фрагментами · строки 720–760

```
722 Объявляет — bool bCreateTexArray = false;
724 Если (BindInfo_.bIsCombined)
726   Записывает в bCreateTexArray значение true
729 Если ((Buffer || bReady) && !bCreateTexArray)
731   Записывает в bReady значение true
732   Возвращает cti::make_ready_continuable(0)
735 Если ((Tiles.Rows() > 1 && Tiles.Cols() > 1) || bCreateTexArray)
737   Если (!Buffer || bCreateTexArray)
739     Объявляет — ResourceBindInfo BindInfo = BindInfo_;
741     Ветка препроцессора — #ifndef TILED_BLOB_DEVICE_OPTIMISED_PATH
742       Записывает в BindInfo.staticBuffer значение true
745     Вызывает check(BindInfo.Dev)
746     Если (!Buffer)
747       Записывает в Buffer значение BindInfo.Dev->Create(Desc, HashValue)
749     Возвращает Blob::PrepareForWrite(BindInfo)
753 Вызывает check(Tiles[0][0])
755 Возвращает Tiles[0][0]->PrepareForWrite(BindInfo_).then([this]() { Buffer = Tiles[0][0]->GetBufferRef(); return 0; })
```

<a id="sym-821758"></a>

## TiledBlob::PrepareForWrite::__anonef2838db0602

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 756 · function

```
TiledBlob::PrepareForWrite::__anonef2838db0602()
```

Лямбда AST · строки 756–759

```
755 Захват лямбды — [this]
757 Записывает в Buffer значение Tiles[0][0]->GetBufferRef()
758 Возвращает 0
```

<a id="sym-821759"></a>

## TiledBlob::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 762 · function

```
AsyncBufferResultPtr TiledBlob::Unbind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

AST · строки 762–799

```
764 Вызывает check(IsInGameThread())
766 Если (Tiles.Rows() > 1 || Tiles.Cols() > 1)
769   Если (BindInfo.bWriteTarget)
770     Записывает в bReady значение true
771     Вызывает check(Buffer)
775   Если (!bReady || !Buffer)
776     Возвращает cti::make_ready_continuable<BufferResultPtr>(std::make_shared<BufferResult>())
779   Возвращает Blob::Unbind(Transform, BindInfo).then([this](BufferResultPtr Result) { /// We don't need the Raw Buffer here anymore [tiled buffers are large and expensive!]
			/// though we still want to keep the native Dev buffers
			/// However, before we do that we need to ensure that the Buffer has been transferred
			/// to the Tiles, if it was being rendered to in non-tiled mode

			/// If its already a tiled Target, then we don't need to do anything at all if (bTiledTarget) { ResetBuffer(); return Result; } /// Otherwise, we must Tile it now return Result; })
797 Иначе
798   Возвращает Tiles[0][0]->Unbind(Transform, BindInfo)
```

<a id="sym-821760"></a>

## TiledBlob::Unbind::__anonef2838db0702

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 780 · function

```
TiledBlob::Unbind::__anonef2838db0702(BufferResultPtr Result)
```

Лямбда AST · строки 780–795

```
779 Захват лямбды — [this]
787 Если (bTiledTarget)
789   Вызывает ResetBuffer()
790   Возвращает Result
794 Возвращает Result
```

<a id="sym-821761"></a>

## TiledBlob::TileBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 801 · function

```
AsyncBufferResultPtr TiledBlob::TileBuffer(DeviceBufferRef Buffer,BlobPtrTiles & Tiles)
```

AST с фрагментами · строки 801–843

```
803 Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_TiledBlob_TileBuffer) const
804 Объявляет — size_t NumRows = Tiles.Rows();
805 Объявляет — const size_t NumCols = Tiles.Cols();
806 Объявляет — T_Tiles<DeviceBufferRef>* TilesBuffers = new T_Tiles<DeviceBufferRef>(NumRows, NumCols);
808 Объявляет — int totalTiles = Tiles.Rows() * Tiles.Cols();
812 Цикл — for (size_t RowId = 0; RowId < NumRows; RowId++)
814   Цикл — for (size_t ColId = 0; ColId < NumCols; ColId++)
816     Вызывает check(Tiles[RowId][ColId])
817     Записывает в (*TilesBuffers)(RowId, ColId) значение Tiles[RowId][ColId]->GetBufferRef()
821 Вызывает check(Buffer->GetOwnerDevice())
823 Объявляет — CombineSplitArgs splitArgs { Buffer, *TilesBuffers};
825 Возвращает Buffer->GetOwnerDevice()->SplitToTiles(splitArgs).then([Buffer, &Tiles, TilesBuffers](DeviceBufferRef) mutable { for (size_t RowId = 0; RowId < Tiles.Rows(); RowId++) { for (size_t ColId = 0; ColId < Tiles.Cols(); ColId++) { DeviceBufferRef TileBuffer = (*TilesBuffers)[RowId][ColId]; BlobPtr Tile = std::make_shared<Blob>(TileBuffer); Tiles[RowId][ColId] = BlobRef(Tile); } } /// Clear the pointer TilesBuffers->Clear(); delete TilesBuffers; return std::make_shared<BufferResult>(); })
```

<a id="sym-821762"></a>

## TiledBlob::TileBuffer::__anonef2838db0802

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 826 · function

```
TiledBlob::TileBuffer::__anonef2838db0802(DeviceBufferRef)
```

Лямбда AST · строки 826–842

```
825 Захват лямбды — [Buffer, &Tiles, TilesBuffers]
827 Цикл — for (size_t RowId = 0; RowId < Tiles.Rows(); RowId++)
829   Цикл — for (size_t ColId = 0; ColId < Tiles.Cols(); ColId++)
831     Объявляет — DeviceBufferRef TileBuffer = (*TilesBuffers)[RowId][ColId];
832     Объявляет — BlobPtr Tile = std::make_shared<Blob>(TileBuffer);
833     Записывает в Tiles[RowId][ColId] значение BlobRef(Tile)
838 Вызывает TilesBuffers->Clear()
839 Операция — delete TilesBuffers
841 Возвращает std::make_shared<BufferResult>()
```

<a id="sym-821763"></a>

## TiledBlob::Flush

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 845 · function

```
AsyncBufferResultPtr TiledBlob::Flush(const ResourceBindInfo & BindInfo)
```

AST · строки 845–872

```
847 Если (!Tiles.Rows() || !Tiles.Cols())
849   Объявляет — int32 NumRows = BindInfo.NumTilesX;
850   Объявляет — int32 NumCols = BindInfo.NumTilesY;
852   Вызывает check(NumRows > 0 && NumCols > 0)
853   Вызывает check(Buffer)
855   Вызывает Tiles.Resize(NumRows, NumCols)
858 Записывает в bReady значение false
860 Возвращает Blob::Flush(BindInfo) .then([this](BufferResultPtr Result) { return TiledBlob::TileBuffer(Buffer, Tiles); }) .then([this](BufferResultPtr Result) { /// Clear the Buffer here. We've now read back from this now Buffer.reset(); ResetBuffer(); return Result; })
```

<a id="sym-821764"></a>

## TiledBlob::Flush::__anonef2838db0902

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 862 · function

```
TiledBlob::Flush::__anonef2838db0902(BufferResultPtr Result)
```

Лямбда AST · строки 862–864

```
861 Захват лямбды — [this]
863 Возвращает TiledBlob::TileBuffer(Buffer, Tiles)
```

<a id="sym-821765"></a>

## TiledBlob::Flush::__anonef2838db0a02

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 866 · function

```
TiledBlob::Flush::__anonef2838db0a02(BufferResultPtr Result)
```

Лямбда AST · строки 866–871

```
865 Захват лямбды — [this]
868 Вызывает Buffer.reset()
869 Вызывает ResetBuffer()
870 Возвращает Result
```

<a id="sym-821766"></a>

## TiledBlob::IsValid

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 874 · function

```
bool TiledBlob::IsValid() const
```

AST · строки 874–892

```
877 Если (Buffer)
878   Возвращает Buffer->IsValid()
881 Объявляет — bool Valid = true;
883 Цикл — for (size_t RowId = 0; RowId < Rows() && Valid; RowId++)
885   Цикл — for (size_t ColId = 0; ColId < Cols() && Valid; ColId++)
887     Обновляет Valid операцией &= с Tiles[RowId][ColId] && Tiles[RowId][ColId]->IsValid()
891 Возвращает Valid
```

<a id="sym-821767"></a>

## TiledBlob::IsNull

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 894 · function

```
bool TiledBlob::IsNull() const
```

AST · строки 894–897

```
896 Возвращает !IsValid()
```

<a id="sym-821768"></a>

## TiledBlob::DisplayName

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 899 · function

```
FString TiledBlob::DisplayName() const
```

AST · строки 899–902

```
901 Возвращает Desc.Name
```

<a id="sym-821769"></a>

## TiledBlob::AddLinkedBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 904 · function

```
void TiledBlob::AddLinkedBlob(BlobPtr LinkedBlob)
```

AST · строки 904–909

```
906 Вызывает check(IsInGameThread())
907 Вызывает check(LinkedBlob->IsTiled())
908 Вызывает Blob::AddLinkedBlob(LinkedBlob)
```

<a id="sym-821770"></a>

## TiledBlob::CanCalculateHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 911 · function

```
bool TiledBlob::CanCalculateHash() const
```

AST · строки 911–931

```
913 Вызывает check(IsInGameThread())
915 Цикл — for (size_t RowId = 0; RowId < Tiles.Rows(); RowId++)
917   Цикл — for (size_t ColId = 0; ColId < Tiles.Cols(); ColId++)
919     Вызывает check(Tiles[RowId][ColId])
921     Объявляет — BlobPtr TileBlob = Tiles[RowId][ColId];
922     Объявляет — DeviceBufferRef TileBuffer = TileBlob->GetBufferRef();
923     Объявляет — CHashPtr TileHash = TileBuffer->Hash();
925     Если (!TileHash || !TileHash->IsFinal() || !TileBlob->CanCalculateHash())
926       Возвращает false
930 Возвращает true
```

<a id="sym-821771"></a>

## TiledBlob::SetMinMax

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 933 · function

```
void TiledBlob::SetMinMax(BlobPtr MinMax_)
```

AST · строки 933–939

```
936 Вызывает check(MinMax_->IsTiled())
938 Записывает в MinMax значение MinMax_
```

<a id="sym-821772"></a>

## TiledBlob::SetLODLevel

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 941 · function

```
void TiledBlob::SetLODLevel(int32 Level,BlobPtr Blob_,BlobPtrW LODParent_,BlobPtrW LODSource_,bool AddToBlobber)
```

AST · строки 941–1006

```
943 Вызывает check(Blob_->IsTiled())
944 Вызывает check(!LODParent_.expired())
945 Вызывает check(!LODSource_.expired())
946 Вызывает check(IsInGameThread())
948 Записывает в LODParent значение LODParent_
949 Записывает в LODSource значение LODSource_
951 Объявляет — TiledBlobPtr BlobObj = std::static_pointer_cast<TiledBlob>(Blob_);
954 Вызывает check(Rows() == BlobObj->Rows())
955 Вызывает check(Cols() == BlobObj->Cols())
957 Записывает в BlobObj->bIsLODLevel значение true
959 Объявляет — std::vector<std::decay_t<AsyncBlobResultPtr>, std::allocator<std::decay_t<AsyncBlobResultPtr>>> Promises;
961 Вызывает Promises.emplace_back(OnFinalise())
962 Вызывает Promises.emplace_back(BlobObj->OnFinalise())
964 Если (LODLevels.empty())
968   Объявляет — const int32 NumLevels = TextureHelper::CalcNumMipLevels(std::max(GetWidth(), GetHeight())) - 1;
970   Если (NumLevels > 0)
971     Вызывает LODLevels.resize(NumLevels)
974 Вызывает check(Level > 0 && Level <= static_cast<int32>(LODLevels.size()))
976 Записывает в LODLevels[Level - 1] значение BlobObj
977 Объявляет — BlobPtr SelfPtr = shared_from_this();
978 Объявляет — TiledBlobPtr Self = std::static_pointer_cast<TiledBlob>(SelfPtr);
980 Цикл — for (int32 li = 0; li < Level - 1; li++)
982   Объявляет — BlobPtr lodLevel = LODLevels[li].lock();
984   Если (lodLevel)
986     Вызывает lodLevel->SetLODLevel(Level - li - 1, BlobObj, Self, LODSource_, AddToBlobber)
990 Вызывает cti::when_all(Promises.begin(), Promises.end()).then([this, BlobObj, Self, Level, LODParent_, LODSource_, AddToBlobber]() mutable { Util::OnGameThread([this, BlobObj, Self, Level, LODParent_, LODSource_, AddToBlobber]() { for (size_t RowId = 0; RowId < Rows(); RowId++) { for (size_t ColId = 0; ColId < Cols(); ColId++) { BlobRef mipBlobXY = BlobObj->GetTile(RowId, ColId); BlobRef baseBlobXY = Self->GetTile(RowId, ColId); baseBlobXY->SetLODLevel(Level, mipBlobXY.get(), LODParent_, LODSource_, AddToBlobber); } } }); })
```

<a id="sym-821773"></a>

## TiledBlob::SetLODLevel::__anonef2838db0b02

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 991 · function

```
TiledBlob::SetLODLevel::__anonef2838db0b02()
```

Лямбда AST · строки 991–1005

```
990 Захват лямбды — [this, BlobObj, Self, Level, LODParent_, LODSource_, AddToBlobber]
992 Вызывает Util::OnGameThread([this, BlobObj, Self, Level, LODParent_, LODSource_, AddToBlobber]() { for (size_t RowId = 0; RowId < Rows(); RowId++) { for (size_t ColId = 0; ColId < Cols(); ColId++) { BlobRef mipBlobXY = BlobObj->GetTile(RowId, ColId); BlobRef baseBlobXY = Self->GetTile(RowId, ColId); baseBlobXY->SetLODLevel(Level, mipBlobXY.get(), LODParent_, LODSource_, AddToBlobber); } } })
```

<a id="sym-821774"></a>

## TiledBlob::SetLODLevel::__anonef2838db0b02::__anonef2838db0c02

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 993 · function

```
TiledBlob::SetLODLevel::__anonef2838db0b02::__anonef2838db0c02()
```

Лямбда AST · строки 993–1004

```
992 Захват лямбды — [this, BlobObj, Self, Level, LODParent_, LODSource_, AddToBlobber]
994 Цикл — for (size_t RowId = 0; RowId < Rows(); RowId++)
996   Цикл — for (size_t ColId = 0; ColId < Cols(); ColId++)
998     Объявляет — BlobRef mipBlobXY = BlobObj->GetTile(RowId, ColId);
999     Объявляет — BlobRef baseBlobXY = Self->GetTile(RowId, ColId);
1001     Вызывает baseBlobXY->SetLODLevel(Level, mipBlobXY.get(), LODParent_, LODSource_, AddToBlobber)
```

<a id="sym-821775"></a>

## TiledBlob::FinaliseNow

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1008 · function

```
void TiledBlob::FinaliseNow(bool bNoCalcHash,CHashPtr FixedHash)
```

AST · строки 1008–1030

```
1010 Вызывает check(IsInGameThread())
1012 Вызывает UE_LOGF(LogJob, Verbose, "Finalised tiled BlobObj: %ls", *Desc.Name)
1015 Цикл — for (int32 RowId = 0; RowId < Tiles.Rows(); RowId++)
1017   Цикл — for (int32 ColId = 0; ColId < Tiles.Cols(); ColId++)
1019     Вызывает check(Tiles[RowId][ColId])
1020     Объявляет — BlobPtr Tile = Tiles[RowId][ColId];
1021     Вызывает Tile->FinaliseNow(bNoCalcHash, nullptr)
1025 Если (SingleBlob)
1026   Вызывает SingleBlob->FinaliseNow(bNoCalcHash, nullptr)
1028 Записывает в bIsFinalised значение true
1029 Записывает в FinaliseTS значение FDateTime::Now()
```

<a id="sym-821776"></a>

## TiledBlob_Promise::TiledBlob_Promise

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1033 · function

```
TiledBlob_Promise::TiledBlob_Promise(TiledBlobPtr Source)
```

AST · строки 1033–1035

```
1033 Инициализирует — : TiledBlob(Source->GetDescriptor(), Source->GetTiles())
1034 Пустое тело функции.
```

<a id="sym-821777"></a>

## TiledBlob_Promise::TiledBlob_Promise

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1037 · function

```
TiledBlob_Promise::TiledBlob_Promise(DeviceBufferRef Buffer)
```

AST · строки 1037–1039

```
1037 Инициализирует — : TiledBlob(Buffer)
1038 Пустое тело функции.
```

<a id="sym-821778"></a>

## TiledBlob_Promise::TiledBlob_Promise

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1041 · function

```
TiledBlob_Promise::TiledBlob_Promise(const BufferDescriptor & Desc,size_t NumRows,size_t NumCols,CHashPtr Hash)
```

AST · строки 1041–1043

```
1041 Инициализирует — : TiledBlob(Desc, NumRows, NumCols, Hash)
1042 Пустое тело функции.
```

<a id="sym-821779"></a>

## TiledBlob_Promise::~TiledBlob_Promise

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1045 · function

```
TiledBlob_Promise::~TiledBlob_Promise()
```

AST · строки 1045–1047

```
1046 Пустое тело функции.
```

<a id="sym-821780"></a>

## TiledBlob_Promise::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1049 · function

```
AsyncBufferResultPtr TiledBlob_Promise::Bind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

AST · строки 1049–1053

```
1051 Вызывает check(IsInGameThread())
1052 Возвращает TiledBlob::Bind(Transform, BindInfo)
```

<a id="sym-821781"></a>

## TiledBlob_Promise::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1055 · function

```
AsyncBufferResultPtr TiledBlob_Promise::Unbind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

AST · строки 1055–1062

```
1057 Вызывает check(IsInGameThread())
1060 Вызывает check(!bTiledTarget || IsValid())
1061 Возвращает TiledBlob::Unbind(Transform, BindInfo)
```

<a id="sym-821782"></a>

## TiledBlob_Promise::AddLinkedBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1064 · function

```
void TiledBlob_Promise::AddLinkedBlob(BlobPtr LinkedBlob)
```

AST · строки 1064–1091

```
1066 Вызывает check(IsInGameThread())
1067 Вызывает check(LinkedBlob->IsTiled())
1069 Объявляет — TiledBlobPtr TiledLinkedBlob = std::static_pointer_cast<TiledBlob>(LinkedBlob);
1072 Если (TiledLinkedBlob->Rows() != Rows() || TiledLinkedBlob->Cols() != Cols())
1073   Завершает вызов без значения
1079 Если (IsFinalised())
1081   Вызывает TiledLinkedBlob->FinaliseFrom(this)
1084 Если (TiledLinkedBlob->IsPromise())
1086   Объявляет — TiledBlob_PromisePtr TiledPromiseLinkedBlob = std::static_pointer_cast<TiledBlob_Promise>(LinkedBlob);
1087   Записывает в TiledPromiseLinkedBlob->CachedBlob значение std::static_pointer_cast<TiledBlob_Promise>(shared_from_this())
1090 Вызывает TiledBlob::AddLinkedBlob(LinkedBlob)
```

<a id="sym-821783"></a>

## TiledBlob_Promise::FinaliseNow

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1093 · function

```
void TiledBlob_Promise::FinaliseNow(bool bNoCalcHash,CHashPtr FixedHash)
```

AST · строки 1093–1104

```
1095 Вызывает check(IsInGameThread())
1097 Вызывает UE_LOGF(LogJob, Verbose, "Finalised promised BlobObj: %ls", *Desc.Name)
1098 Вызывает TiledBlob::FinaliseNow(bNoCalcHash, FixedHash)
1101 Вызывает NotifyCallbacks()
1103 Вызывает UpdateLinkedBlobs(true)
```

<a id="sym-821784"></a>

## TiledBlob_Promise::FinaliseFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1106 · function

```
void TiledBlob_Promise::FinaliseFrom(TiledBlobPtr RHS)
```

AST · строки 1106–1109

```
1108 Вызывает FinaliseFrom(std::static_pointer_cast<Blob>(RHS).get())
```

<a id="sym-821785"></a>

## TiledBlob_Promise::FinaliseFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1111 · function

```
void TiledBlob_Promise::FinaliseFrom(Blob * RHS)
```

AST · строки 1111–1123

```
1113 Вызывает check(RHS->IsTiled())
1114 Объявляет — TiledBlob* RHSTiled = static_cast<TiledBlob*>(RHS);
1116 Если (RHSTiled->IsPromise())
1118   Объявляет — TiledBlob_Promise* RHSTiledPromise = static_cast<TiledBlob_Promise*>(RHS);
1119   Записывает в bMakeSingleBlob значение RHSTiledPromise->bMakeSingleBlob
1122 Вызывает TiledBlob::FinaliseFrom(RHS)
```

<a id="sym-821786"></a>

## TiledBlob_Promise::Finalise

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1125 · function

```
AsyncBufferResultPtr TiledBlob_Promise::Finalise(bool bNoCalcHash,CHashPtr FixedHash)
```

AST · строки 1125–1199

```
1127 Вызывает check(IsInGameThread())
1129 Если (bIsFinalised)
1130   Возвращает cti::make_ready_continuable<BufferResultPtr>(std::make_shared<BufferResult>())
1133 Вызывает check(!bIsFinalised)
1134 Записывает в bIsFinalised значение true
1135 Записывает в FinaliseTS значение FDateTime::Now()
1138 Если (bTiledTarget || bMakeSingleBlob)
1141   Если (!bMakeSingleBlob)
1143     Вызывает FinaliseNow(bNoCalcHash, FixedHash)
1144     Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
1148   Возвращает MakeSingleBlob() .then([this, bNoCalcHash, FixedHash](BufferResultPtr SingleBuffer) { if (bMakeSingleBlob) FinaliseNow(bNoCalcHash, FixedHash); return SingleBuffer; })
1158 Вызывает check(!bMakeSingleBlob && Desc.Width >= Tiles.Rows() && Desc.Height >= Tiles.Cols())
1161 Возвращает TiledBlob::TileBuffer(Buffer, Tiles) .then([this, bNoCalcHash, FixedHash](BufferResultPtr Result) mutable { T_Tiles<CHashPtr> TileHashes(Tiles.Rows(), Tiles.Cols()); for (int32 RowId = 0; RowId < Tiles.Rows(); RowId++) { for (int32 ColId = 0; ColId < Tiles.Cols(); ColId++) { check(Tiles[RowId][ColId]); BlobPtr Tile = Tiles[RowId][ColId]; if (!bNoCalcHash) Tile->CalcHash(); else { CHashPtr TileHash = Tile->Hash(); check(TileHash); TileHashes[RowId][ColId] = TileHash; } } } CHashPtr FullHash = CHash::ConstructFromSources(TileHashes.Tiles()); /// Clear the Buffer here. We don't need it anymore ResetBuffer(); /// Reset this back bTiledTarget = true; /// Tiled blobs always recalculate their has to match those of the children FinaliseNow(true, FullHash); return Result; })
```

<a id="sym-821787"></a>

## TiledBlob_Promise::Finalise::__anonef2838db0d02

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1149 · function

```
TiledBlob_Promise::Finalise::__anonef2838db0d02(BufferResultPtr SingleBuffer)
```

Лямбда AST · строки 1149–1154

```
1149 Захват лямбды — [this, bNoCalcHash, FixedHash]
1150 Если (bMakeSingleBlob)
1151   Вызывает FinaliseNow(bNoCalcHash, FixedHash)
1153 Возвращает SingleBuffer
```

<a id="sym-821788"></a>

## TiledBlob_Promise::Finalise::__anonef2838db0e02

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1163 · function

```
TiledBlob_Promise::Finalise::__anonef2838db0e02(BufferResultPtr Result)
```

Лямбда AST · строки 1163–1197

```
1162 Захват лямбды — [this, bNoCalcHash, FixedHash]
1164 Объявляет — T_Tiles<CHashPtr> TileHashes(Tiles.Rows(), Tiles.Cols());
1166 Цикл — for (int32 RowId = 0; RowId < Tiles.Rows(); RowId++)
1168   Цикл — for (int32 ColId = 0; ColId < Tiles.Cols(); ColId++)
1170     Вызывает check(Tiles[RowId][ColId])
1172     Объявляет — BlobPtr Tile = Tiles[RowId][ColId];
1173     Если (!bNoCalcHash)
1174       Вызывает Tile->CalcHash()
1175     Иначе
1177       Объявляет — CHashPtr TileHash = Tile->Hash();
1178       Вызывает check(TileHash)
1180       Записывает в TileHashes[RowId][ColId] значение TileHash
1185 Объявляет — CHashPtr FullHash = CHash::ConstructFromSources(TileHashes.Tiles());
1188 Вызывает ResetBuffer()
1191 Записывает в bTiledTarget значение true
1194 Вызывает FinaliseNow(true, FullHash)
1196 Возвращает Result
```

<a id="sym-821789"></a>

## TiledBlob_Promise::OnFinaliseInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1201 · function

```
void TiledBlob_Promise::OnFinaliseInternal(BlobReadyCallback Callback) const
```

AST · строки 1201–1214

```
1203 Вызывает check(IsInGameThread())
1206 Если (bIsFinalised)
1208   Вызывает Callback(this)
1209   Завершает вызов без значения
1213 Вызывает Callbacks.push_back(std::move(Callback))
```

<a id="sym-821790"></a>

## TiledBlob_Promise::SetTile

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1216 · function

```
void TiledBlob_Promise::SetTile(int32 RowId,int32 ColId,BlobRef InTile)
```

AST · строки 1216–1233

```
1218 Вызывает check(IsValidTileIndex(RowId, ColId))
1219 Вызывает check(!InTile.expired())
1221 Объявляет — BlobPtr Tile = InTile.lock();
1224 Вызывает check(!Tile->IsTiled())
1226 Вызывает TiledBlob::SetTile(RowId, ColId, InTile)
1228 Если (bMakeSingleBlob && Rows() == 1 && Cols() == 1)
1229   Записывает в Buffer значение Tile->GetBufferRef()
1232 Записывает в HashValue значение nullptr
```

<a id="sym-821791"></a>

## TiledBlob_Promise::MakeSingleBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1235 · function

```
AsyncBufferResultPtr TiledBlob_Promise::MakeSingleBlob()
```

AST · строки 1235–1257

```
1237 Если (!CachedBlob.expired())
1239   Возвращает CachedBlob.lock()->MakeSingleBlob()
1243 Если (bIsFinalised)
1244   Возвращает TiledBlob::MakeSingleBlob()
1247 Записывает в bMakeSingleBlob значение true
1250 Вызывает Tiles.Clear()
1251 Вызывает Tiles.Resize(1, 1)
1253 Записывает в SingleBlob значение std::make_shared<Blob>(Buffer)
1254 Вызывает TiledBlob::SetTile(0, 0, SingleBlob)
1256 Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
```

<a id="sym-821792"></a>

## TiledBlob_Promise::Flush

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1259 · function

```
AsyncBufferResultPtr TiledBlob_Promise::Flush(const ResourceBindInfo & BindInfo)
```

AST · строки 1259–1265

```
1261 Если (((Tiles.Rows() && Tiles.Cols()) || !Buffer) && bTiledTarget)
1262   Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
1264 Возвращает TiledBlob::Flush(BindInfo)
```

<a id="sym-821793"></a>

## TiledBlob_Promise::operator =

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1267 · function

```
TiledBlob_Promise & TiledBlob_Promise::operator =(const TiledBlob & RHS)
```

Границы Ctags · строки 1267–1271

```
1269 Вызывает TiledBlob::operator = (RHS)
1270 Возвращает *this
```

<a id="sym-821794"></a>

## TiledBlob_Promise::operator =

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1273 · function

```
TiledBlob_Promise & TiledBlob_Promise::operator =(const TiledBlob_Promise & RHS)
```

Границы Ctags · строки 1273–1278

```
1275 Вызывает TiledBlob::operator = (RHS)
1276 Записывает в bMakeSingleBlob значение RHS.bMakeSingleBlob
1277 Возвращает *this
```

<a id="sym-821795"></a>

## TiledBlob_Promise::CopyResolveLateBound

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1280 · function

```
void TiledBlob_Promise::CopyResolveLateBound(BlobPtr RHS_)
```

AST · строки 1280–1295

```
1282 Вызывает check(RHS_ != nullptr)
1284 Если (RHS_->IsTiled() && RHS_->IsPromise())
1285   Записывает в *this значение *static_cast<TiledBlob_Promise*>(RHS_.get())
1286 Иначе
1286   Если (RHS_->IsTiled())
1287     Вызывает TiledBlob::CopyResolveLateBound(RHS_)
1288   Иначе
1290     Вызывает TiledBlob::CopyResolveLateBound(RHS_)
1291     Записывает в bMakeSingleBlob значение true
1294 Вызывает NotifyCallbacks()
```

<a id="sym-821796"></a>

## TiledBlob_Promise::NotifyCallbacks

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1297 · function

```
void TiledBlob_Promise::NotifyCallbacks()
```

AST · строки 1297–1306

```
1299 Вызывает check(IsInGameThread())
1302 Перебор — for (BlobReadyCallback& Callback : Callbacks)
1303   Вызывает Callback(this)
1305 Вызывает Callbacks.clear()
```

<a id="sym-821797"></a>

## TiledBlob_Promise::ResetForReplay

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.cpp, строка 1308 · function

```
void TiledBlob_Promise::ResetForReplay()
```

AST · строки 1308–1312

```
1310 Записывает в bIsFinalised значение false
1311 Операция — ++ReplayCount
```

<a id="sym-821798"></a>

## TiledBlob::CalcHashNow

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 33 · prototype

```
UE_API void TiledBlob::CalcHashNow() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821750)

<a id="sym-821799"></a>

## TiledBlob::ResetBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 34 · prototype

```
UE_API void TiledBlob::ResetBuffer()
```

[Разбор связанной реализации](symbols-0822.md#sym-821756)

<a id="sym-821800"></a>

## TiledBlob::TouchTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 36 · prototype

```
UE_API void TiledBlob::TouchTiles(uint64 BatchId)
```

[Разбор связанной реализации](symbols-0822.md#sym-821745)

<a id="sym-821801"></a>

## TiledBlob::Touch

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 37 · prototype

```
UE_API void TiledBlob::Touch(uint64 BatchId)
```

[Разбор связанной реализации](symbols-0822.md#sym-821746)

<a id="sym-821802"></a>

## TiledBlob::MakeSingleBlob_Internal

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 38 · prototype

```
UE_API void TiledBlob::MakeSingleBlob_Internal()
```

[Разбор связанной реализации](symbols-0822.md#sym-821740)

<a id="sym-821803"></a>

## TiledBlob::operator =

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 39 · prototype

```
UE_API TiledBlob & TiledBlob::operator =(const TiledBlob & RHS)
```

[Разбор связанной реализации](symbols-0822.md#sym-821735)

<a id="sym-821804"></a>

## TiledBlob::SetHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 40 · prototype

```
UE_API void TiledBlob::SetHash(CHashPtr Hash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821749)

<a id="sym-821805"></a>

## TiledBlob::AddLinkedBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 42 · prototype

```
UE_API void TiledBlob::AddLinkedBlob(BlobPtr LinkedBlob)
```

[Разбор связанной реализации](symbols-0822.md#sym-821769)

<a id="sym-821806"></a>

## TiledBlob::FinaliseFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 43 · prototype

```
UE_API void TiledBlob::FinaliseFrom(Blob * RHS)
```

[Разбор связанной реализации](symbols-0822.md#sym-821730)

<a id="sym-821807"></a>

## TiledBlob::TileBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 46 · prototype

```
UE_API AsyncBufferResultPtr TiledBlob::TileBuffer(DeviceBufferRef Buffer,BlobPtrTiles & Tiles)
```

[Разбор связанной реализации](symbols-0822.md#sym-821761)

<a id="sym-821808"></a>

## TiledBlob::CombineTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 47 · prototype

```
UE_API AsyncBufferResultPtr TiledBlob::CombineTiles(bool bTouch,bool bIsArray,uint64 BatchId=0)
```

[Разбор связанной реализации](symbols-0822.md#sym-821743)

<a id="sym-821809"></a>

## TiledBlob::TiledBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 49 · prototype

```
UE_API TiledBlob::TiledBlob(const BufferDescriptor & Desc,const BlobPtrTiles & Tiles)
```

[Разбор связанной реализации](symbols-0822.md#sym-821723)

<a id="sym-821810"></a>

## TiledBlob::TiledBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 52 · prototype

```
UE_API TiledBlob::TiledBlob(const BufferDescriptor & Desc,size_t NumTilesX,size_t NumTilesY,CHashPtr HashValue)
```

[Разбор связанной реализации](symbols-0822.md#sym-821727)

<a id="sym-821811"></a>

## TiledBlob::TiledBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 53 · prototype

```
UE_API TiledBlob::TiledBlob(DeviceBufferRef Buffer)
```

[Разбор связанной реализации](symbols-0822.md#sym-821726)

<a id="sym-821812"></a>

## TiledBlob::TiledBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 54 · prototype

```
UE_API TiledBlob::TiledBlob(BlobRef BlobObj)
```

[Разбор связанной реализации](symbols-0822.md#sym-821725)

<a id="sym-821813"></a>

## TiledBlob::~TiledBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 55 · prototype

```
UE_API TiledBlob::~TiledBlob()
```

[Разбор связанной реализации](symbols-0822.md#sym-821728)

<a id="sym-821814"></a>

## TiledBlob::InitFromTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 57 · prototype

```
UE_API std::shared_ptr<TiledBlob> TiledBlob::InitFromTiles(const BufferDescriptor & Desc,BlobPtrTiles & Tiles)
```

[Разбор связанной реализации](symbols-0822.md#sym-821724)

<a id="sym-821815"></a>

## TiledBlob::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 59 · prototype

```
UE_API AsyncBufferResultPtr TiledBlob::Bind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0822.md#sym-821754)

<a id="sym-821816"></a>

## TiledBlob::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 60 · prototype

```
UE_API AsyncBufferResultPtr TiledBlob::Unbind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0822.md#sym-821759)

<a id="sym-821817"></a>

## TiledBlob::IsValid

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 62 · prototype

```
UE_API bool TiledBlob::IsValid() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821766)

<a id="sym-821818"></a>

## TiledBlob::IsNull

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 63 · prototype

```
UE_API bool TiledBlob::IsNull() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821767)

<a id="sym-821819"></a>

## TiledBlob::CalcHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 64 · prototype

```
UE_API AscynCHashPtr TiledBlob::CalcHash()
```

[Разбор связанной реализации](symbols-0822.md#sym-821747)

<a id="sym-821820"></a>

## TiledBlob::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 66 · prototype

```
UE_API CHashPtr TiledBlob::Hash() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821751)

<a id="sym-821821"></a>

## TiledBlob::Flush

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 67 · prototype

```
UE_API AsyncBufferResultPtr TiledBlob::Flush(const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0822.md#sym-821763)

<a id="sym-821822"></a>

## TiledBlob::PrepareForWrite

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 68 · prototype

```
UE_API AsyncPrepareResult TiledBlob::PrepareForWrite(const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0822.md#sym-821757)

<a id="sym-821823"></a>

## TiledBlob::DisplayName

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 69 · prototype

```
UE_API FString TiledBlob::DisplayName() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821768)

<a id="sym-821824"></a>

## TiledBlob::IsTiled

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 70 · function

```
bool TiledBlob::IsTiled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-821825"></a>

## TiledBlob::CanCalculateHash

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 71 · prototype

```
UE_API bool TiledBlob::CanCalculateHash() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821770)

<a id="sym-821826"></a>

## TiledBlob::SetTile

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 72 · prototype

```
UE_API void TiledBlob::SetTile(int32 X,int32 Y,BlobRef Tile)
```

[Разбор связанной реализации](symbols-0822.md#sym-821734)

<a id="sym-821827"></a>

## TiledBlob::SetTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 73 · prototype

```
UE_API void TiledBlob::SetTiles(const BlobPtrTiles & InTiles)
```

[Разбор связанной реализации](symbols-0822.md#sym-821733)

<a id="sym-821828"></a>

## TiledBlob::Name

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 75 · function

```
FString & TiledBlob::Name()
```

Границы Ctags · строки 75–75

```
75 Возвращает Desc.Name
```

<a id="sym-821829"></a>

## TiledBlob::Name

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 76 · function

```
const FString & TiledBlob::Name() const
```

Границы Ctags · строки 76–76

```
76 Возвращает Desc.Name
```

<a id="sym-821830"></a>

## TiledBlob::GetDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 77 · function

```
const BufferDescriptor & TiledBlob::GetDescriptor() const
```

Границы Ctags · строки 77–77

```
77 Возвращает Desc
```

<a id="sym-821831"></a>

## TiledBlob::MakeSingleBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 79 · prototype

```
UE_API AsyncBufferResultPtr TiledBlob::MakeSingleBlob()
```

[Разбор связанной реализации](symbols-0822.md#sym-821741)

<a id="sym-821832"></a>

## TiledBlob::TransferTo

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 81 · prototype

```
UE_API AsyncDeviceBufferRef TiledBlob::TransferTo(Device * Target)
```

[Разбор связанной реализации](symbols-0822.md#sym-821752)

<a id="sym-821833"></a>

## TiledBlob::GetBufferRef

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 82 · prototype

```
UE_API DeviceBufferRef TiledBlob::GetBufferRef() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821739)

<a id="sym-821834"></a>

## TiledBlob::ResolveLateBound

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 84 · prototype

```
UE_API void TiledBlob::ResolveLateBound(BlobPtr Ref)
```

[Разбор связанной реализации](symbols-0822.md#sym-821737)

<a id="sym-821835"></a>

## TiledBlob::ResolveLateBound

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 85 · prototype

```
UE_API void TiledBlob::ResolveLateBound(const BufferDescriptor & Desc,bool bOverrideExisting=false)
```

[Разбор связанной реализации](symbols-0822.md#sym-821736)

<a id="sym-821836"></a>

## TiledBlob::CopyResolveLateBound

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 86 · prototype

```
UE_API void TiledBlob::CopyResolveLateBound(BlobPtr RHS)
```

[Разбор связанной реализации](symbols-0822.md#sym-821738)

<a id="sym-821837"></a>

## TiledBlob::SetTransient

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 87 · prototype

```
UE_API void TiledBlob::SetTransient()
```

[Разбор связанной реализации](symbols-0822.md#sym-821731)

<a id="sym-821838"></a>

## TiledBlob::FinaliseNow

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 88 · prototype

```
UE_API void TiledBlob::FinaliseNow(bool bNoCalcHash,CHashPtr FixedHash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821775)

<a id="sym-821839"></a>

## TiledBlob::SetMinMax

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 93 · prototype

```
UE_API void TiledBlob::SetMinMax(BlobPtr MinMax_)
```

[Разбор связанной реализации](symbols-0822.md#sym-821771)

Комментарий исходника

```

Min/Max related
```

<a id="sym-821840"></a>

## TiledBlob::SetLODLevel

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 98 · prototype

```
UE_API void TiledBlob::SetLODLevel(int32 Level_,BlobPtr BlobObj,BlobPtrW LODParent_,BlobPtrW LODSource_,bool AddToBlobber)
```

[Разбор связанной реализации](symbols-0822.md#sym-821772)

Комментарий исходника

```

LOD/MipMaps related
```

<a id="sym-821841"></a>

## TiledBlob::HasBlobAsTile

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 104 · prototype

```
UE_API bool TiledBlob::HasBlobAsTile(Blob * BlobObj) const
```

[Разбор связанной реализации](symbols-0822.md#sym-821732)

<a id="sym-821842"></a>

## TiledBlob::AsTiledBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 115 · prototype

```
UE_API std::shared_ptr<TiledBlob> TiledBlob::AsTiledBlob(BlobPtr BlobObj)
```

Комментарий исходника

```
Takes a BlobObj and returns a TiledBlob. If the passed BlobObj is already tiled, then
it does nothing. Otherwise it creates a new TiledBlob with 1x1 tile that contains
the passed BlobObj.
Just a simple helper function, used in places that always require a TiledBlob.
```

<a id="sym-821843"></a>

## TiledBlob::Rows

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 120 · function

```
size_t TiledBlob::Rows() const
```

Возвращает результат Tiles.Rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает Tiles.Rows()
```

<a id="sym-821844"></a>

## TiledBlob::Cols

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 121 · function

```
size_t TiledBlob::Cols() const
```

Возвращает результат Tiles.Cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает Tiles.Cols()
```

<a id="sym-821845"></a>

## TiledBlob::GetTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 122 · function

```
const BlobPtrTiles & TiledBlob::GetTiles() const
```

Границы Ctags · строки 122–122

```
122 Возвращает Tiles
```

<a id="sym-821846"></a>

## TiledBlob::GetWidth

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 123 · function

```
uint32 TiledBlob::GetWidth() const
```

AST · строки 123–123

```
123 Возвращает Desc.Width
```

<a id="sym-821847"></a>

## TiledBlob::GetHeight

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 124 · function

```
uint32 TiledBlob::GetHeight() const
```

AST · строки 124–124

```
124 Возвращает Desc.Height
```

<a id="sym-821848"></a>

## TiledBlob::TiledTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 125 · function

```
bool TiledBlob::TiledTarget() const
```

AST · строки 125–125

```
125 Возвращает bTiledTarget
```

<a id="sym-821849"></a>

## TiledBlob::TiledTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 126 · function

```
bool & TiledBlob::TiledTarget()
```

Границы Ctags · строки 126–126

```
126 Возвращает bTiledTarget
```

<a id="sym-821850"></a>

## TiledBlob::IsWellDefined

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 127 · function

```
bool TiledBlob::IsWellDefined()
```

AST · строки 127–127

```
127 Возвращает !IsLateBound() && GetWidth() > 0 && GetHeight() > 0
```

<a id="sym-821851"></a>

## TiledBlob::IsValidTileIndex

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 128 · function

```
bool TiledBlob::IsValidTileIndex(int32 RowId,int32 ColId) const
```

AST · строки 128–131

```
130 Возвращает RowId < static_cast<int32>(Tiles.Rows()) && ColId < static_cast<int32>(Tiles.Cols())
```

<a id="sym-821852"></a>

## TiledBlob::GetTile

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 133 · function

```
BlobRef TiledBlob::GetTile(int32 RowId,int32 ColId) const
```

AST · строки 133–140

```
135 Если (Tiles.Rows() == 1 && Tiles.Cols() == 1)
136   Возвращает BlobRef(Tiles[0][0], false)
138 Вызывает check(IsValidTileIndex(RowId, ColId))
139 Возвращает BlobRef(Tiles[RowId][ColId], false)
```

<a id="sym-821853"></a>

## TiledBlob::GetSingleBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 141 · function

```
BlobPtr TiledBlob::GetSingleBlob() const
```

AST · строки 141–141

```
141 Возвращает SingleBlob
```

<a id="sym-821854"></a>

## TiledBlob::Job

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 143 · function

```
JobPtrW TiledBlob::Job() const
```

AST · строки 143–143

```
143 Возвращает JobObj
```

<a id="sym-821855"></a>

## TiledBlob::Job

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 144 · function

```
JobPtrW & TiledBlob::Job()
```

Границы Ctags · строки 144–144

```
144 Возвращает JobObj
```

<a id="sym-821856"></a>

## TiledBlob_Promise::OnFinaliseInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 166 · prototype

```
UE_API void TiledBlob_Promise::OnFinaliseInternal(BlobReadyCallback Callback) const
```

[Разбор связанной реализации](symbols-0822.md#sym-821789)

<a id="sym-821857"></a>

## TiledBlob_Promise::operator =

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 167 · prototype

```
UE_API TiledBlob_Promise & TiledBlob_Promise::operator =(const TiledBlob_Promise & RHS)
```

[Разбор связанной реализации](symbols-0822.md#sym-821794)

<a id="sym-821858"></a>

## TiledBlob_Promise::operator =

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 168 · prototype

```
UE_API TiledBlob_Promise & TiledBlob_Promise::operator =(const TiledBlob & RHS)
```

[Разбор связанной реализации](symbols-0822.md#sym-821793)

<a id="sym-821859"></a>

## TiledBlob_Promise::NotifyCallbacks

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 169 · prototype

```
UE_API void TiledBlob_Promise::NotifyCallbacks()
```

[Разбор связанной реализации](symbols-0822.md#sym-821796)

<a id="sym-821860"></a>

## TiledBlob_Promise::AddLinkedBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 171 · prototype

```
UE_API void TiledBlob_Promise::AddLinkedBlob(BlobPtr LinkedBlob)
```

[Разбор связанной реализации](symbols-0822.md#sym-821782)

<a id="sym-821861"></a>

## TiledBlob_Promise::FinaliseFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 172 · prototype

```
UE_API void TiledBlob_Promise::FinaliseFrom(Blob * RHS)
```

[Разбор связанной реализации](symbols-0822.md#sym-821785)

<a id="sym-821862"></a>

## TiledBlob_Promise::TiledBlob_Promise

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 175 · prototype

```
UE_API TiledBlob_Promise::TiledBlob_Promise(TiledBlobPtr Source)
```

[Разбор связанной реализации](symbols-0822.md#sym-821776)

<a id="sym-821863"></a>

## TiledBlob_Promise::TiledBlob_Promise

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 176 · prototype

```
UE_API TiledBlob_Promise::TiledBlob_Promise(const BufferDescriptor & Desc,size_t NumTilesX,size_t NumTilesY,CHashPtr HashValue)
```

[Разбор связанной реализации](symbols-0822.md#sym-821778)

<a id="sym-821864"></a>

## TiledBlob_Promise::TiledBlob_Promise

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 177 · prototype

```
UE_API TiledBlob_Promise::TiledBlob_Promise(DeviceBufferRef Buffer)
```

[Разбор связанной реализации](symbols-0822.md#sym-821777)

<a id="sym-821865"></a>

## TiledBlob_Promise::~TiledBlob_Promise

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 178 · prototype

```
UE_API TiledBlob_Promise::~TiledBlob_Promise()
```

[Разбор связанной реализации](symbols-0822.md#sym-821779)

<a id="sym-821866"></a>

## TiledBlob_Promise::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 180 · prototype

```
UE_API AsyncBufferResultPtr TiledBlob_Promise::Bind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0822.md#sym-821780)

<a id="sym-821867"></a>

## TiledBlob_Promise::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 181 · prototype

```
UE_API AsyncBufferResultPtr TiledBlob_Promise::Unbind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0822.md#sym-821781)

<a id="sym-821868"></a>

## TiledBlob_Promise::Flush

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 182 · prototype

```
UE_API AsyncBufferResultPtr TiledBlob_Promise::Flush(const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0822.md#sym-821792)

<a id="sym-821869"></a>

## TiledBlob_Promise::IsFinalised

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 183 · function

```
bool TiledBlob_Promise::IsFinalised() const
```

AST · строки 183–183

```
183 Возвращает bIsFinalised
```

<a id="sym-821870"></a>

## TiledBlob_Promise::SetTile

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 184 · prototype

```
UE_API void TiledBlob_Promise::SetTile(int32 RowId,int32 ColId,BlobRef Tile)
```

[Разбор связанной реализации](symbols-0822.md#sym-821790)

<a id="sym-821871"></a>

## TiledBlob_Promise::MakeSingleBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 185 · prototype

```
UE_API AsyncBufferResultPtr TiledBlob_Promise::MakeSingleBlob()
```

[Разбор связанной реализации](symbols-0822.md#sym-821791)

<a id="sym-821872"></a>

## TiledBlob_Promise::CopyResolveLateBound

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 186 · prototype

```
UE_API void TiledBlob_Promise::CopyResolveLateBound(BlobPtr RHS)
```

[Разбор связанной реализации](symbols-0822.md#sym-821795)

<a id="sym-821873"></a>

## TiledBlob_Promise::IsPromise

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 187 · function

```
bool TiledBlob_Promise::IsPromise() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 187–187

```
187 Возвращает true
```

<a id="sym-821874"></a>

## TiledBlob_Promise::FinaliseNow

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 189 · prototype

```
UE_API void TiledBlob_Promise::FinaliseNow(bool bNoCalcHash,CHashPtr FixedHash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821783)

<a id="sym-821875"></a>

## TiledBlob_Promise::Finalise

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 190 · prototype

```
UE_API AsyncBufferResultPtr TiledBlob_Promise::Finalise(bool bNoCalcHash,CHashPtr FixedHash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821786)

<a id="sym-821876"></a>

## TiledBlob_Promise::FinaliseFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 191 · prototype

```
UE_API void TiledBlob_Promise::FinaliseFrom(TiledBlobPtr RHS)
```

[Разбор связанной реализации](symbols-0822.md#sym-821784)

<a id="sym-821877"></a>

## TiledBlob_Promise::ResetForReplay

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 193 · prototype

```
UE_API void TiledBlob_Promise::ResetForReplay()
```

[Разбор связанной реализации](symbols-0822.md#sym-821797)

<a id="sym-821878"></a>

## TiledBlob_Promise::IsSingleBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Data/TiledBlob.h, строка 196 · function

```
bool TiledBlob_Promise::IsSingleBlob() const
```

AST · строки 196–196

```
196 Возвращает bMakeSingleBlob
```

<a id="sym-821879"></a>

## Device_CL::Device_CL

Plugins/TextureGraph/Source/TextureGraphEngine/Device/CL/Device_CL.cpp, строка 4 · function

```
Device_CL::Device_CL()
```

AST · строки 4–6

```
5 Пустое тело функции.
```

<a id="sym-821880"></a>

## Device_CL::~Device_CL

Plugins/TextureGraph/Source/TextureGraphEngine/Device/CL/Device_CL.cpp, строка 8 · function

```
Device_CL::~Device_CL()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-821881"></a>

## Device_CL::Device_CL

Plugins/TextureGraph/Source/TextureGraphEngine/Device/CL/Device_CL.h, строка 14 · prototype

```
UE_API Device_CL::Device_CL()
```

[Разбор связанной реализации](symbols-0822.md#sym-821879)

<a id="sym-821882"></a>

## Device_CL::~Device_CL

Plugins/TextureGraph/Source/TextureGraphEngine/Device/CL/Device_CL.h, строка 15 · prototype

```
UE_API Device_CL::~Device_CL()
```

[Разбор связанной реализации](symbols-0822.md#sym-821880)

<a id="sym-821883"></a>

## Device_CL::Name

Plugins/TextureGraph/Source/TextureGraphEngine/Device/CL/Device_CL.h, строка 17 · function

```
const char * Device_CL::Name() const
```

AST · строки 17–17

```
17 Возвращает "Device_CL"
```

<a id="sym-821884"></a>

## Device_CL::Get

Plugins/TextureGraph/Source/TextureGraphEngine/Device/CL/Device_CL.h, строка 22 · prototype

```
UE_API Device_CL * Device_CL::Get()
```

Комментарий исходника

```

Static functions
```

<a id="sym-821885"></a>

## DEFINE_LOG_CATEGORY

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogDevice)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-821886"></a>

## DeviceNativeTask_CompareStrong::operator ()

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 28 · function

```
bool DeviceNativeTask_CompareStrong::operator ()(const std::shared_ptr<DeviceNativeTask> & LHS,const std::shared_ptr<DeviceNativeTask> & RHS)
```

AST · строки 28–34

```
30 Если (!LHS || !RHS)
31   Возвращает false
33 Возвращает !LHS->IsHigherPriorityThan(*RHS.get())
```

<a id="sym-821887"></a>

## DeviceNativeTask_CompareWeak::operator ()

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 36 · function

```
bool DeviceNativeTask_CompareWeak::operator ()(const std::weak_ptr<DeviceNativeTask> & InLHS,const std::weak_ptr<DeviceNativeTask> & InRHS)
```

AST · строки 36–45

```
38 Объявляет — auto LHS = InLHS.lock();
39 Объявляет — auto RHS = InRHS.lock();
41 Если (!LHS || !RHS)
42   Возвращает false
44 Возвращает DeviceNativeTask_CompareStrong()(LHS, RHS)
```

<a id="sym-821888"></a>

## Device::DeviceType_Names

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 47 · function

```
FString Device::DeviceType_Names(DeviceType DevType)
```

AST · строки 47–60

```
49 Объявляет — static const FString names[] = { "Device_FX", "Device_OpenCL", "Device_Mem", "Device_MemCompressed", "Device_Disk", "Device_Remote", "Device_Null" };
59 Возвращает names[(uint32)DevType]
```

<a id="sym-821889"></a>

## Device::WaitForQueuedTasks

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 62 · function

```
AsyncBool Device::WaitForQueuedTasks(ENamedThreads::Type ReturnThread)
```

AST · строки 62–86

```
64 Если (NativeTasks.size() == 0)
65   Возвращает cti::make_ready_continuable(true)
67 Объявляет — auto Tasks = NativeTasks.to_vector();
69 Объявляет — std::vector<cti::continuable<int32>> Promises;
71 Перебор — for (auto Task : NativeTasks.to_vector())
74   Вызывает Promises.push_back(Task->WaitAsync())
77 Возвращает cti::when_all(Promises.begin(), Promises.end()) .then([=](std::vector<int32> results) { return PromiseUtil::OnGameThread(); }) .then([=](int32) { return true; })
```

<a id="sym-821890"></a>

## Device::WaitForQueuedTasks::__anon18a330d00102

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 79 · function

```
Device::WaitForQueuedTasks::__anon18a330d00102(std::vector<int32> results)
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [=]
80 Возвращает PromiseUtil::OnGameThread()
```

<a id="sym-821891"></a>

## Device::WaitForQueuedTasks::__anon18a330d00202

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 83 · function

```
Device::WaitForQueuedTasks::__anon18a330d00202(int32)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [=]
84 Возвращает true
```

<a id="sym-821892"></a>

## Device::Device

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 88 · function

```
Device::Device(DeviceType InType,DeviceBuffer * InBufferFactory)
```

AST · строки 88–97

```
89 Инициализирует — : Type(InType) , BufferFactory(InBufferFactory)
92 Записывает в ObserverSource значение std::make_shared<DeviceObserverSource>()
95 Вызывает GCTargets.reserve(1024)
96 Записывает в TimeStatsPrinted значение Util::Time()
```

<a id="sym-821893"></a>

## Device::~Device

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 99 · function

```
Device::~Device()
```

AST · строки 99–105

```
101 Вызывает Device::UpdateAwaitingCollection()
103 Операция — delete BufferFactory
104 Записывает в BufferFactory значение nullptr
```

<a id="sym-821894"></a>

## Device::CallDeviceUpdate

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 107 · function

```
void Device::CallDeviceUpdate()
```

AST · строки 107–110

```
109 Вызывает E_ResourceUpdate().Broadcast()
```

<a id="sym-821895"></a>

## Device::CanFree

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 112 · function

```
bool Device::CanFree() const
```

AST · строки 112–115

```
114 Возвращает NativePreExecWait.empty() && NativePreExec.empty()
```

<a id="sym-821896"></a>

## Device::Free

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 117 · function

```
void Device::Free()
```

AST · строки 117–164

```
119 Объявляет — const bool bEngineShutdown = TextureGraphEngine::IsDestroying();
122 Вызывает Terminate()
125 Если (!bEngineShutdown)
127   Вызывает check(NativePreExecWait.empty())
128   Вызывает check(NativePreExec.empty())
129   Вызывает check(NativeExec.empty())
130   Вызывает check(NativePostExec.empty())
132 Иначе
134   Объявляет — auto Drain = [this](auto& Q) { auto v = Q.to_vector_and_clear(); for (auto& w : v) if (auto t = w.lock()) MarkTaskFinished(t, /*bRemoveFromOwnerQueue=*/true); return v.size(); };
143   Объявляет — size_t Drained = 0;
144   Обновляет Drained операцией += с Drain(NativePreExecWait)
145   Обновляет Drained операцией += с Drain(NativePreExec)
146   Обновляет Drained операцией += с Drain(NativeExec)
147   Обновляет Drained операцией += с Drain(NativePostExec)
148   Обновляет Drained операцией += с Drain(NonAsyncPostExecQueue)
149   Вызывает NativeTasks.clear()
151   Вызывает UE_LOGF(LogDevice, Display, "[%ls] Shutdown drained %llu native tasks (expected on fast exit)", *Name(), (unsigned long long)Drained)
157 Объявляет — FScopeLock Lock(Cache.GetMutex());
158 Вызывает Cache.GetCache().Empty()
160 Вызывает GarbageCollect()
162 Записывает в BufferFactory значение nullptr
163 Вызывает E_ResourceUpdate().Broadcast()
```

<a id="sym-821897"></a>

## Device::Free::__anon18a330d00302

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 135 · function

```
Device::Free::__anon18a330d00302(auto& Q)
```

Лямбда AST · строки 135–141

```
134 Захват лямбды — [this]
136 Объявляет — auto v = Q.to_vector_and_clear();
137 Перебор — for (auto& w : v)
138   Если (auto t = w.lock())
139     Вызывает MarkTaskFinished(t, /*bRemoveFromOwnerQueue=*/true)
140 Возвращает v.size()
```

<a id="sym-821898"></a>

## Device::Terminate

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 166 · function

```
void Device::Terminate()
```

AST · строки 166–189

```
168 Записывает в ShouldTerminate значение true
171 Если (CurrentWaitTask)
172   Вызывает CurrentWaitTask->Terminate()
175 Вызывает NativePreExecWait.add(DeviceNativeTaskPtrW())
176 Вызывает NativeExec.add(DeviceNativeTaskPtrW())
177 Вызывает NativePostExec.add(DeviceNativeTaskPtrW())
179 Объявляет — auto JoinAndReset = [](std::unique_ptr<std::thread>& T) { if (T && T->joinable()) T->join(); T.reset(); };
186 Вызывает JoinAndReset(PreExecThread)
187 Вызывает JoinAndReset(ExecThread)
188 Вызывает JoinAndReset(PostExecThread)
```

<a id="sym-821899"></a>

## Device::Terminate::__anon18a330d00402

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 180 · function

```
Device::Terminate::__anon18a330d00402(std::unique_ptr<std::thread>& T)
```

Лямбда AST · строки 180–184

```
179 Захват лямбды — []
181 Если (T && T->joinable())
182   Вызывает T->join()
183 Вызывает T.reset()
```

<a id="sym-821900"></a>

## Device::CreateCompatible_Copy

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 191 · function

```
DeviceBufferRef Device::CreateCompatible_Copy(DeviceBufferRef Source)
```

AST · строки 191–212

```
193 Вызывает check(Source)
197 Объявляет — CHashPtr SourceHash = Source->Hash();
199 Если (SourceHash && SourceHash->IsFinal())
201   Объявляет — DeviceBufferRef ExistingBuffer = Find(SourceHash->Value(), true);
202   Если (ExistingBuffer)
203     Возвращает ExistingBuffer
206 Объявляет — RawBufferPtr Raw = Source->Raw_Now();
207 Вызывает check(Raw)
210 Объявляет — DeviceBufferRef NativeBuffer = Create(Raw);
211 Возвращает NativeBuffer
```

<a id="sym-821901"></a>

## Device::Transfer

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 214 · function

```
AsyncDeviceBufferRef Device::Transfer(DeviceBufferRef Source)
```

AST · строки 214–255

```
216 Вызывает check(Source && Source->IsValid())
218 Объявляет — CHashPtr SourceHash = Source->Hash();
220 Если (SourceHash && SourceHash->IsFinal())
222   Объявляет — DeviceBufferRef ExistingBuffer = Find(SourceHash->Value(), true);
223   Если (ExistingBuffer)
224     Возвращает cti::make_ready_continuable(ExistingBuffer)
227 Объявляет — const BufferDescriptor& sourceDesc = Source->Descriptor();
230 Объявляет — DeviceBufferRef NativeBuffer = Create(sourceDesc, SourceHash);
233 Записывает в *NativeBuffer.get() значение *Source.get()
236 Записывает в NativeBuffer->OwnerDevice значение this
238 Возвращает NativeBuffer->TransferFrom(Source) .then([this, NativeBuffer](BufferResultPtr) mutable { /// Ok we have a successful transfer ... add it to the cache /// Over here we just Touch the Buffer so that it updates its /// access information, to prevent immediate collection NativeBuffer->UpdateAccessInfo(); return AddInternal(NativeBuffer); }) .fail([this, NativeBuffer](std::exception_ptr) { /// Transfer has failed ... now we send an error back ... /// NativeBuffer should drop automatically return DeviceBufferRef(); })
```

<a id="sym-821902"></a>

## Device::Transfer::__anon18a330d00502

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 240 · function

```
Device::Transfer::__anon18a330d00502(BufferResultPtr)
```

Лямбда AST · строки 240–248

```
239 Захват лямбды — [this, NativeBuffer]
245 Вызывает NativeBuffer->UpdateAccessInfo()
247 Возвращает AddInternal(NativeBuffer)
```

<a id="sym-821903"></a>

## Device::Transfer::__anon18a330d00602

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 250 · function

```
Device::Transfer::__anon18a330d00602(std::exception_ptr)
```

Лямбда AST · строки 250–254

```
249 Захват лямбды — [this, NativeBuffer]
253 Возвращает DeviceBufferRef()
```

<a id="sym-821904"></a>

## Device::AddNewRef_Internal

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 257 · function

```
DeviceBufferRef Device::AddNewRef_Internal(DeviceBuffer * Buffer)
```

AST · строки 257–262

```
259 Вызывает check(this != Device_Null::Get())
260 Объявляет — DeviceBufferRef BufferRef = DeviceBufferRef(DeviceBufferPtr(Buffer));
261 Возвращает AddInternal(BufferRef)
```

<a id="sym-821905"></a>

## Device::TransferAborted

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 264 · function

```
void Device::TransferAborted(DeviceBufferRef Buffer)
```

Передаёт управление AddInternal с аргументами Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает AddInternal(Buffer)
```

<a id="sym-821906"></a>

## Device::ClearCache

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 269 · function

```
void Device::ClearCache()
```

AST · строки 269–287

```
271 Вызывает check(IsInGameThread())
272 Вызывает check(TextureGraphEngine::IsTestMode())
275 Вызывает check(NativePreExecWait.empty())
276 Вызывает check(NativePreExec.empty())
277 Вызывает check(NativeExec.empty())
278 Вызывает check(NativePostExec.empty())
280 Вызывает UpdateAwaitingCollection()
281 Вызывает GarbageCollect()
283 Вызывает Cache.GetCache().Empty(10000)
285 Вызывает AwaitingCollection.clear()
286 Вызывает GCTargets.clear()
```

<a id="sym-821907"></a>

## Device::AddInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 289 · function

```
DeviceBufferRef Device::AddInternal(DeviceBufferRef & Buffer)
```

AST · строки 289–331

```
291 Объявляет — CHashPtr Hash = Buffer->Hash(false);
294 Если (Buffer->IsTransient() || !Buffer->IsValid() || Buffer->IsNull() || !Hash || !Hash->IsFinal())
299   Возвращает Buffer
301 Вызывает check(this != Device_Null::Get())
303 Объявляет — FScopeLock Lock(Cache.GetMutex());
305 Вызывает check(Hash && Hash->IsFinal())
307 Объявляет — DeviceBufferRef Cached = Find(Hash->Value(), false);
310 Если (Cached)
313   Вызывает UE_LOGF(LogDevice, Log, "DeviceBuffer with Hash: %llu already exists [0x%llx] [Will replace: 0x%llx]", Hash->Value(), Cached.get(), Buffer.get())
314   Записывает в Buffer значение Cached
316   Возвращает Cached
319 Обновляет MemUsed операцией += с Buffer->MemSize()
320 Обновляет MemUsedNative операцией += с Buffer->DeviceNative_MemSize()
324 Объявляет — DeviceBufferPtr BufferRef = Buffer;
325 Если (TextureGraphEngine::GetBlobber()->IsCacheEnabled())
326   Вызывает Cache.Insert(Hash->Value(), BufferRef)
327 Вызывает UE_LOGF(LogDevice, VeryVerbose, "Device count: %d", Cache.GetCache().Num())
330 Возвращает Buffer
```

<a id="sym-821908"></a>

## Device::Find

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 333 · function

```
DeviceBufferRef Device::Find(HashType Hash,bool Touch)
```

AST · строки 333–344

```
335 Объявляет — FScopeLock Lock(Cache.GetMutex());
337 Объявляет — const DeviceBufferPtrW* Buffer = Cache.Find(Hash, Touch);
340 Если (!Buffer)
341   Возвращает DeviceBufferRef()
343 Возвращает DeviceBufferRef(Buffer->lock())
```

<a id="sym-821909"></a>

## Device::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 346 · function

```
DeviceBufferRef Device::Create(RawBufferPtr Raw)
```

AST · строки 346–357

```
348 Вызывает check(BufferFactory)
349 Вызывает check(Raw->Hash() && Raw->Hash()->IsFinal())
351 Объявляет — DeviceBuffer* Buffer = BufferFactory->CreateFromRaw(Raw);
353 Вызывает check(Buffer != nullptr)
354 Вызывает check(Buffer->Hash() && Buffer->Hash()->IsFinal())
356 Возвращает AddNewRef_Internal(Buffer)
```

<a id="sym-821910"></a>

## Device::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 359 · function

```
DeviceBufferRef Device::Create(BufferDescriptor Desc,CHashPtr Hash)
```

AST · строки 359–377

```
361 Вызывает check(BufferFactory)
363 Если (!Hash)
364   Записывает в Hash значение std::make_shared<CHash>(DataUtil::GNullHash, false)
370 Объявляет — DeviceBuffer* Buffer = BufferFactory->CreateFromDesc(Desc, Hash);
371 Вызывает check(Buffer != nullptr)
376 Возвращает DeviceBufferRef(DeviceBufferPtr(Buffer))
```

<a id="sym-821911"></a>

## Device::Touch

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 379 · function

```
void Device::Touch(HashType Hash)
```

Передаёт управление Cache.TouchThreadSafe с аргументами Hash. Сам вызов записан как отдельная инструкция.

AST · строки 379–382

```
381 Вызывает Cache.TouchThreadSafe(Hash)
```

<a id="sym-821912"></a>

## Device::UpdateAwaitingCollection

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 384 · function

```
void Device::UpdateAwaitingCollection()
```

AST · строки 384–403

```
386 Если (TextureGraphEngine::IsDestroying())
387   Завершает вызов без значения
389 Объявляет — std::unique_lock<std::mutex> Lock(AwaitingCollectionMutex);
391 Если (TextureGraphEngine::IsDestroying())
393   Перебор — for (DeviceBuffer* Buffer : AwaitingCollection)
394     Операция — delete Buffer
396 Иначе
398   Перебор — for (DeviceBuffer* Buffer : AwaitingCollection)
399     Вызывает Buffer->GetOwnerDevice()->Collect(Buffer)
402 Вызывает AwaitingCollection.clear()
```

<a id="sym-821913"></a>

## Device::CollectBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 405 · function

```
void Device::CollectBuffer(DeviceBuffer * Buffer)
```

AST · строки 405–423

```
407 Если (!Buffer)
408   Завершает вызов без значения
411 Если (!TextureGraphEngine::IsDestroying() && !Buffer->IsNull())
413   Если (Buffer->GetOwnerDevice())
415     Объявляет — Device* Dev = Buffer->GetOwnerDevice();
416     Вызывает Dev->AwaitingCollection.push_back(Buffer)
418   Иначе
419     Операция — delete Buffer
421 Иначе
422   Операция — delete Buffer
```

<a id="sym-821914"></a>

## Device::Collect

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 425 · function

```
void Device::Collect(DeviceBuffer * Buffer)
```

AST · строки 425–484

```
430 Объявляет — FScopeLock Lock(&GCTargetsLock);
432 Объявляет — CHashPtr Hash = Buffer->Hash();
434 Вызывает check(Buffer->IsValid())
437 Вызывает check(std::find(GCTargets.begin(), GCTargets.end(), Buffer) == GCTargets.end())
440 Если (!Hash || !Hash->IsFinal())
442   Вызывает GCTargets.push_back(Buffer)
443   Завершает вызов без значения
447 Вызывает Cache.RemoveThreadSafe(Hash->Value())
450 Объявляет — DeviceTransferServicePtr TransferSvc = TextureGraphEngine::GetScheduler()->GetDeviceTransferService().lock();
451 Если (TransferSvc)
453   Вызывает TransferSvc->AbortTransfer(Hash->Value())
456 Объявляет — BlobRef blob = TextureGraphEngine::GetBlobber()->Find(Hash->Value());
459 Вызывает check(!blob || blob->GetBufferRef().get() != Buffer)
461 Объявляет — DeviceBufferRef Cached = Find(Hash->Value(), false);
463 Если (!Cached)
465   Вызывает GCTargets.push_back(Buffer)
466   Завершает вызов без значения
469 Если (Cached.get() == Buffer)
471   Объявляет — FScopeLock CacheLock(Cache.GetMutex());
474   Вызывает Cache.GetCache().Remove(Hash->Value())
477   Вызывает check(std::find(GCTargets.begin(), GCTargets.end(), Buffer) == GCTargets.end())
480   Вызывает GCTargets.push_back(Cached.get())
482 Иначе
483   Вызывает GCTargets.push_back(Buffer)
```

<a id="sym-821915"></a>

## Device::RemoveInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 486 · function

```
void Device::RemoveInternal(DeviceBuffer * Buffer)
```

AST · строки 486–504

```
488 Вызывает check(IsInGameThread())
490 Объявляет — HashType Hash = Buffer->Hash()->Value();
498 Вызывает Buffer->MarkForCollection()
499 Вызывает Buffer->ReleaseNative()
501 Вызывает UE_LOGF(LogDevice, VeryVerbose, "Deleting DeviceBuffer Ptr: 0x%p", Buffer)
503 Операция — delete Buffer
```

<a id="sym-821916"></a>

## Device::GetMaxMemory

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 506 · function

```
size_t Device::GetMaxMemory() const
```

AST · строки 506–509

```
508 Возвращает MaxMemory
```

<a id="sym-821917"></a>

## Device::GetMaxThreads

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 511 · function

```
size_t Device::GetMaxThreads() const
```

AST · строки 511–514

```
513 Возвращает MaxThreads
```

<a id="sym-821918"></a>

## Device::Use

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 516 · function

```
cti::continuable<int32> Device::Use() const
```

AST · строки 516–519

```
518 Возвращает cti::make_ready_continuable<int32>(0)
```

<a id="sym-821919"></a>

## Device::GarbageCollect

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 521 · function

```
void Device::GarbageCollect()
```

AST · строки 521–537

```
523 Вызывает check(IsInGameThread())
525 Объявляет — FScopeLock Lock(&GCTargetsLock);
527 Цикл — for (size_t gci = 0; gci < GCTargets.size(); gci++)
528   Вызывает RemoveInternal(GCTargets[gci])
530 Вызывает GCTargets.clear()
534 Объявляет — FScopeLock TaskLock(&NativeTaskLock);
535 Вызывает FinishedNativeTasks.clear()
```

<a id="sym-821920"></a>

## Device::UpdateIdle

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 539 · function

```
AsyncJobResultPtr Device::UpdateIdle()
```

Возвращает результат UpdateDeviceTransfers без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–542

```
541 Возвращает UpdateDeviceTransfers()
```

<a id="sym-821921"></a>

## Device::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 544 · function

```
void Device::Update(float dt)
```

AST · строки 544–571

```
546 Вызывает UpdateAwaitingCollection()
548 Вызывает GarbageCollect()
550 Объявляет — double now = Util::Time();
552 Если (ShouldPrintStats)
554   Объявляет — double statsDelta = now - TimeStatsPrinted;
556   Если (statsDelta > PrintStatsInterval)
557     Вызывает PrintStats()
563 Если (!ExecThread && NativeTasks.size())
565   Вызывает PreExecThreadFunc()
566   Вызывает ExecThreadFunc()
567   Вызывает PostExecThreadFunc()
570 Вызывает UpdateNonAsync()
```

<a id="sym-821922"></a>

## Device::ShouldCollect

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 573 · function

```
bool Device::ShouldCollect(double TimeNow,DeviceBuffer * Buffer)
```

AST · строки 573–603

```
575 Объявляет — float consumption = (float)Cache.GetCache().Num() / (float)Cache.GetCache().Max();
578 Если (consumption < MinCacheConsumptionBeforeCollection)
579   Возвращает false
581 Если (consumption > MaxCacheConsumptionBeforeCollection)
582   Возвращает true
585 Объявляет — CHashPtr Hash = Buffer->Hash(false);
586 Если (!Hash || !Hash->IsFinal())
587   Возвращает false
590 Если (!Buffer->HasRaw())
591   Возвращает false
593 Объявляет — const AccessInfo& BufferAccessInfo = Buffer->GetAccessInfo();
594 Объявляет — uint64 batchDelta = JobBatch::CurrentBatchId() - BufferAccessInfo.BatchId;
596 Если (batchDelta >= MaxBatchDeltaDefault)
598   Объявляет — double durationSinceAccess = TimeNow - BufferAccessInfo.Timestamp;
599   Возвращает TimeNow > MinLastUsageDuration
602 Возвращает false
```

<a id="sym-821923"></a>

## Device::UpdateDeviceTransfers

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 605 · function

```
AsyncJobResultPtr Device::UpdateDeviceTransfers()
```

AST · строки 605–711

```
607 Объявляет — std::vector<AsyncDeviceBufferRef> Promises;
611 Объявляет — FScopeLock Lock(Cache.GetMutex());
613 Объявляет — bool DidRemove = true;
614 Объявляет — double TimeNow = Util::Time();
615 Объявляет — DeviceTransferServicePtr TransferSvc = TextureGraphEngine::GetScheduler()->GetDeviceTransferService().lock();
616 Объявляет — FString DeviceName = Name();
618 Объявляет — auto& LRU = Cache.GetCache();
619 Объявляет — auto Iter = LRU.begin();
621 Цикл с условием — while (DidRemove && Iter != LRU.end())
623   Объявляет — auto& Item = *Iter;
624   Объявляет — std::shared_ptr<DeviceBuffer> Buffer = Item.lock();
625   Объявляет — bool bShouldCollect = false;
628   Если (Buffer)
630     Записывает в DidRemove значение ShouldCollect(TimeNow, Buffer.get())
632     Если (DidRemove)
634       Объявляет — HashType BufferHash = Buffer->Hash()->Value();
635       Объявляет — Device* NextDevice = Buffer->GetDowngradeDevice();
637       Если (NextDevice)
639         Если (NextDevice != Device_Null::Get())
641           Объявляет — FString nextDeviceName = NextDevice->Name();
642           Вызывает UE_LOGF(LogDevice, Log, "Transfer Buffer: %ls [%ls => %ls]", *Buffer->GetName(), *DeviceName, *nextDeviceName)
644           Объявляет — BlobRef BlobObj = TextureGraphEngine::GetBlobber()->Find(BufferHash);
647           Если (BlobObj)
651             Вызывает Promises.emplace_back(BlobObj->TransferTo(NextDevice))
652             Записывает в bShouldCollect значение false
654           Иначе
655             Записывает в bShouldCollect значение true
657         Иначе
658           Записывает в bShouldCollect значение true
660       Иначе
663         Если (Buffer->IsPersistent())
665           Вызывает LRU.FindAndTouch(BufferHash)
669           Записывает в DidRemove значение false
671         Иначе
672           Записывает в bShouldCollect значение true
678       Если (DidRemove)
679         Вызывает LRU.RemoveLeastRecent()
681       Записывает в Iter значение LRU.begin()
684   Иначе
688     Записывает в bShouldCollect значение true
689     Вызывает LRU.RemoveLeastRecent()
690     Записывает в Iter значение LRU.begin()
693   Если (bShouldCollect && Buffer)
696     Вызывает TextureGraphEngine::GetBlobber()->Remove(Buffer->Hash()->Value())
701 Если (!Promises.empty())
704   Возвращает cti::when_all(Promises.begin(), Promises.end()).then([this](std::vector<DeviceBufferRef> results) { return cti::make_ready_continuable(std::make_shared<JobResult>()); })
710 Возвращает cti::make_ready_continuable(std::make_shared<JobResult>())
```

<a id="sym-821924"></a>

## Device::UpdateDeviceTransfers::__anon18a330d00702

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 705 · function

```
Device::UpdateDeviceTransfers::__anon18a330d00702(std::vector<DeviceBufferRef> results)
```

Лямбда AST · строки 705–707

```
704 Захват лямбды — [this]
706 Возвращает cti::make_ready_continuable(std::make_shared<JobResult>())
```

<a id="sym-821925"></a>

## Device::CombineFromTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 713 · function

```
AsyncDeviceBufferRef Device::CombineFromTiles(const CombineSplitArgs & CombineArgs)
```

AST · строки 713–748

```
715 Объявляет — const T_Tiles<DeviceBufferRef>& Tiles = CombineArgs.Tiles;
716 Объявляет — auto Buffer = CombineArgs.Buffer;
718 Вызывает check(Tiles.Rows() > 1 && Tiles.Cols() > 1)
720 Объявляет — RawBufferPtrTiles RawTiles(Tiles.Rows(), Tiles.Cols());
721 Объявляет — T_Tiles<CHashPtr> Hashes(Tiles.Rows(), Tiles.Cols());
723 Цикл — for (size_t RowId = 0; RowId < Tiles.Rows(); RowId++)
725   Цикл — for (size_t ColId = 0; ColId < Tiles.Cols(); ColId++)
727     Объявляет — RawBufferPtr TileRawBuffer = Tiles[RowId][ColId]->Raw_Now();
728     Вызывает check(TileRawBuffer)
729     Записывает в RawTiles[RowId][ColId] значение TileRawBuffer
731     Объявляет — CHashPtr TileHash = Tiles[RowId][ColId]->Hash();
733     Если (TileHash == 0)
734       Записывает в TileHash значение TileRawBuffer->Hash()
736     Записывает в Hashes[RowId][ColId] значение TileHash
740 Объявляет — CHashPtr Hash = CHash::ConstructFromSources(Hashes.Tiles());
743 Объявляет — RawBufferPtr Raw = TextureHelper::CombineRaw_Tiles(RawTiles, Hash, Buffer->IsTransient());
745 Вызывает Buffer->UpdateRaw(Raw)
747 Возвращает cti::make_ready_continuable(Buffer)
```

<a id="sym-821926"></a>

## Device::SplitToTiles_Generic

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 750 · function

```
AsyncDeviceBufferRef Device::SplitToTiles_Generic(const CombineSplitArgs & SplitArgs)
```

AST · строки 750–789

```
752 Объявляет — const T_Tiles<DeviceBufferRef>& Tiles = SplitArgs.Tiles;
753 Объявляет — auto Buffer = SplitArgs.Buffer;
755 Объявляет — RawBufferPtrTiles RawTileBuffers(0, 0);
756 Объявляет — RawBufferPtr Raw = Buffer->Raw_Now();
757 Вызывает check(Raw)
759 Объявляет — int32 TileWidth = Raw->Width() / Tiles.Cols();
760 Объявляет — int32 TileHeight = Raw->Height() / Tiles.Rows();
762 Вызывает check(TileWidth > 0)
763 Вызывает check(TileHeight > 0)
765 Вызывает TextureHelper::RawFromMem_Tiled(Raw->GetData(), Raw->GetLength(), Raw->GetDescriptor(), (size_t)TileWidth, (size_t)TileHeight, RawTileBuffers)
767 Вызывает check(RawTileBuffers.Rows() == Tiles.Rows())
768 Вызывает check(RawTileBuffers.Cols() == Tiles.Cols())
770 Объявляет — std::vector<AsyncBufferResultPtr> Promises;
771 Цикл — for (int32 RowId = 0; RowId < Tiles.Rows(); RowId++)
773   Цикл — for (int32 ColId = 0; ColId < Tiles.Cols(); ColId++)
775     Объявляет — DeviceBufferRef Tile = Tiles[RowId][ColId];
776     Объявляет — RawBufferPtr RawTile = RawTileBuffers[RowId][ColId];
777     Вызывает check(RawTile)
779     Объявляет — AsyncBufferResultPtr TilePromise = Tile->UpdateRaw(RawTile);
780     Вызывает Promises.push_back(std::move(TilePromise))
784 Возвращает cti::when_all(Promises.begin(), Promises.end()).then([Buffer]() mutable { UE_LOGF(LogDevice, Log, "SplitTiles_Generic Tile updates finished!"); return Buffer; })
```

<a id="sym-821927"></a>

## Device::SplitToTiles_Generic::__anon18a330d00802

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 785 · function

```
Device::SplitToTiles_Generic::__anon18a330d00802()
```

Лямбда AST · строки 785–788

```
784 Захват лямбды — [Buffer]
786 Вызывает UE_LOGF(LogDevice, Log, "SplitTiles_Generic Tile updates finished!")
787 Возвращает Buffer
```

<a id="sym-821928"></a>

## Device::SplitToTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 791 · function

```
AsyncDeviceBufferRef Device::SplitToTiles(const CombineSplitArgs & SplitArgs)
```

Возвращает результат Device::SplitToTiles_Generic с аргументами SplitArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 791–794

```
793 Возвращает Device::SplitToTiles_Generic(SplitArgs)
```

<a id="sym-821929"></a>

## Device::MarkTaskFinished

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 796 · function

```
void Device::MarkTaskFinished(DeviceNativeTaskPtr & Task,bool bRemoveFromOwnerQueue)
```

AST · строки 796–819

```
800 Объявляет — FScopeLock Lock(&NativeTaskLock);
803 Вызывает FinishedNativeTasks.push_back(Task)
805 Если (bRemoveFromOwnerQueue)
807   Вызывает NativeTasks.remove(Task)
817 Записывает в Task значение nullptr
```

<a id="sym-821930"></a>

## Device::UpdateNonAsyncPostExec

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 821 · function

```
void Device::UpdateNonAsyncPostExec()
```

AST · строки 821–833

```
823 Вызывает check(IsInGameThread())
824 Объявляет — DeviceNativeTaskPtrWVec Tasks = NonAsyncPostExecQueue.to_vector_and_clear();
826 Перебор — for (DeviceNativeTaskPtrW& TaskW : Tasks)
828   Объявляет — DeviceNativeTaskPtr Task = TaskW.lock();
829   Вызывает check(Task)
830   Вызывает Task->PostExec()
831   Вызывает MarkTaskFinished(Task, true)
```

<a id="sym-821931"></a>

## Device::UpdateNonAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 835 · function

```
void Device::UpdateNonAsync()
```

AST · строки 835–839

```
837 Вызывает UpdatePreExec()
838 Вызывает UpdateNonAsyncPostExec()
```

<a id="sym-821932"></a>

## Device::UpdatePreExec

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 841 · function

```
void Device::UpdatePreExec()
```

AST · строки 841–865

```
843 Объявляет — DeviceNativeTaskPtrWVec Tasks = NativePreExec.to_vector_and_clear();
845 Если (!Tasks.empty())
849   Перебор — for (DeviceNativeTaskPtrW& TaskW : Tasks)
851     Объявляет — DeviceNativeTaskPtr Task = TaskW.lock();
852     Вызывает check(Task)
855     Вызывает Task->PreExecAsync(ENamedThreads::GameThread, ENamedThreads::AnyThread) .then([this, Task](int32 Result) mutable { if (Result == 0 && !Task->IsDone()) NativeExec.add(Task); else MarkTaskFinished(Task, true); })
```

<a id="sym-821933"></a>

## Device::UpdatePreExec::__anon18a330d00902

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 857 · function

```
Device::UpdatePreExec::__anon18a330d00902(int32 Result)
```

Лямбда AST · строки 857–862

```
856 Захват лямбды — [this, Task]
858 Если (Result == 0 && !Task->IsDone())
859   Вызывает NativeExec.add(Task)
860 Иначе
861   Вызывает MarkTaskFinished(Task, true)
```

<a id="sym-821934"></a>

## Device::PreExecThreadFunc

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 867 · function

```
void Device::PreExecThreadFunc()
```

AST с фрагментами · строки 867–906

```
869 Вызывает check(!PreExecThread)
871 Если (PreExecThread != nullptr)
872   Завершает вызов без значения
874 Записывает в PreExecThread значение std::make_unique<std::thread>([this]() { if (PreExecThread) PreExecThreadId = (size_t)PreExecThread->native_handle(); ///Util::GetCurrentThreadId(); while (!ShouldTerminate) { auto Task = NativePreExecWait.waitNext().lock(); if (Task) { UE_LOGF(LogDevice, VeryVerbose, "PreExec - %ls", *Task->GetDebugName()); CurrentWaitTask = Task; ON_SCOPE_EXIT { CurrentWaitTask = nullptr; // always cleared, even on continue/throw }; Task->Wait(); if (Task->IsTerminated()) { // Drop gracefully and finalize bookkeeping MarkTaskFinished(Task, /*bRemoveFromOwnerQueue=*/true); continue; } NativePreExec.add(Task); } } })
```

<a id="sym-821935"></a>

## Device::PreExecThreadFunc::__anon18a330d00a02

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 875 · function

```
Device::PreExecThreadFunc::__anon18a330d00a02()
```

Лямбда AST с фрагментами · строки 875–905

```
874 Захват лямбды — [this]
876 Если (PreExecThread)
877   Записывает в PreExecThreadId значение (size_t)PreExecThread->native_handle()
879 Цикл с условием — while (!ShouldTerminate)
881   Объявляет — auto Task = NativePreExecWait.waitNext().lock();
883   Если (Task)
885     Вызывает UE_LOGF(LogDevice, VeryVerbose, "PreExec - %ls", *Task->GetDebugName())
887     Записывает в CurrentWaitTask значение Task
888     Операция — ON_SCOPE_EXIT { CurrentWaitTask = nullptr; // always cleared, even on continue/throw }
893     Вызывает Task->Wait()
895     Если (Task->IsTerminated())
898       Вызывает MarkTaskFinished(Task, /*bRemoveFromOwnerQueue=*/true)
899       Переходит к следующей итерации — continue;
902     Вызывает NativePreExec.add(Task)
```

<a id="sym-821936"></a>

## Device::ExecThreadFunc

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 908 · function

```
void Device::ExecThreadFunc()
```

AST · строки 908–983

```
910 Вызывает check(!ExecThread)
912 Если (ExecThread != nullptr)
913   Завершает вызов без значения
915 Записывает в ExecThread значение std::make_unique<std::thread>([this]() { if (ExecThread) ExecThreadId = (size_t)ExecThread->native_handle(); ///Util::GetCurrentThreadId(); while (!ShouldTerminate) { /// Just wait for at least one Task to become available auto Task = NativeExec.waitNext().lock(); if (Task) { UE_LOGF(LogDevice, VeryVerbose, "Exec - %ls", *Task->GetDebugName()); /// If the Task is not async, then it needs to exec in the ExecThreadType background UE thread. /// Otherwise we can just run it in the current thread. if (!Task->IsAsync()) { Util::OnThread(ExecThreadType, [this, Task]() mutable { Task->Exec(); /// Only add if its not an exec only Task if (!Task->IsExecOnly() && !Task->IsDone()) { if (Task->IsAsync()) NativePostExec.add(Task); else NonAsyncPostExecQueue.add(Task); } else MarkTaskFinished(Task, true); }); } else { /// Just run it right here Task->ExecAsync(ENamedThreads::AnyThread, ENamedThreads::AnyThread) .then([this, Task](int32) mutable { UE_LOGF(LogDevice, VeryVerbose, "[%llu] END - Device::ExecAsync Task: %ls [SUCCESS]", Task->GetTaskId(), *Task->GetName()); if (!Task->IsDone()) { if (Task->IsAsync()) NativePostExec.add(Task); else NonAsyncPostExecQueue.add(Task); } else MarkTaskFinished(Task, true); }) .fail([this, Task](std::exception_ptr e) mutable { UE_LOGF(LogDevice, VeryVerbose, "[%llu] END - Device::ExecAsync Task: %ls [FAIL]", Task->GetTaskId(), *Task->GetName()); if (!Task->IsDone()) { if (Task->IsAsync()) NativePostExec.add(Task); else NonAsyncPostExecQueue.add(Task); } else MarkTaskFinished(Task, true); }); } } } })
```

<a id="sym-821937"></a>

## Device::ExecThreadFunc::__anon18a330d00b02

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 916 · function

```
Device::ExecThreadFunc::__anon18a330d00b02()
```

Лямбда AST · строки 916–982

```
915 Захват лямбды — [this]
917 Если (ExecThread)
918   Записывает в ExecThreadId значение (size_t)ExecThread->native_handle()
920 Цикл с условием — while (!ShouldTerminate)
923   Объявляет — auto Task = NativeExec.waitNext().lock();
925   Если (Task)
927     Вызывает UE_LOGF(LogDevice, VeryVerbose, "Exec - %ls", *Task->GetDebugName())
931     Если (!Task->IsAsync())
933       Вызывает Util::OnThread(ExecThreadType, [this, Task]() mutable { Task->Exec(); /// Only add if its not an exec only Task if (!Task->IsExecOnly() && !Task->IsDone()) { if (Task->IsAsync()) NativePostExec.add(Task); else NonAsyncPostExecQueue.add(Task); } else MarkTaskFinished(Task, true); })
949     Иначе
952       Вызывает Task->ExecAsync(ENamedThreads::AnyThread, ENamedThreads::AnyThread) .then([this, Task](int32) mutable { UE_LOGF(LogDevice, VeryVerbose, "[%llu] END - Device::ExecAsync Task: %ls [SUCCESS]", Task->GetTaskId(), *Task->GetName()); if (!Task->IsDone()) { if (Task->IsAsync()) NativePostExec.add(Task); else NonAsyncPostExecQueue.add(Task); } else MarkTaskFinished(Task, true); }) .fail([this, Task](std::exception_ptr e) mutable { UE_LOGF(LogDevice, VeryVerbose, "[%llu] END - Device::ExecAsync Task: %ls [FAIL]", Task->GetTaskId(), *Task->GetName()); if (!Task->IsDone()) { if (Task->IsAsync()) NativePostExec.add(Task); else NonAsyncPostExecQueue.add(Task); } else MarkTaskFinished(Task, true); })
```

<a id="sym-821938"></a>

## Device::ExecThreadFunc::__anon18a330d00b02::__anon18a330d00c02

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 934 · function

```
Device::ExecThreadFunc::__anon18a330d00b02::__anon18a330d00c02()
```

Лямбда AST · строки 934–947

```
933 Захват лямбды — [this, Task]
935 Вызывает Task->Exec()
938 Если (!Task->IsExecOnly() && !Task->IsDone())
940   Если (Task->IsAsync())
941     Вызывает NativePostExec.add(Task)
942   Иначе
943     Вызывает NonAsyncPostExecQueue.add(Task)
945 Иначе
946   Вызывает MarkTaskFinished(Task, true)
```

<a id="sym-821939"></a>

## Device::ExecThreadFunc::__anon18a330d00b02::__anon18a330d00d02

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 954 · function

```
Device::ExecThreadFunc::__anon18a330d00b02::__anon18a330d00d02(int32)
```

Лямбда AST · строки 954–965

```
953 Захват лямбды — [this, Task]
955 Вызывает UE_LOGF(LogDevice, VeryVerbose, "[%llu] END - Device::ExecAsync Task: %ls [SUCCESS]", Task->GetTaskId(), *Task->GetName())
956 Если (!Task->IsDone())
958   Если (Task->IsAsync())
959     Вызывает NativePostExec.add(Task)
960   Иначе
961     Вызывает NonAsyncPostExecQueue.add(Task)
963 Иначе
964   Вызывает MarkTaskFinished(Task, true)
```

<a id="sym-821940"></a>

## Device::ExecThreadFunc::__anon18a330d00b02::__anon18a330d00e02

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 967 · function

```
Device::ExecThreadFunc::__anon18a330d00b02::__anon18a330d00e02(std::exception_ptr e)
```

Лямбда AST · строки 967–978

```
966 Захват лямбды — [this, Task]
968 Вызывает UE_LOGF(LogDevice, VeryVerbose, "[%llu] END - Device::ExecAsync Task: %ls [FAIL]", Task->GetTaskId(), *Task->GetName())
969 Если (!Task->IsDone())
971   Если (Task->IsAsync())
972     Вызывает NativePostExec.add(Task)
973   Иначе
974     Вызывает NonAsyncPostExecQueue.add(Task)
976 Иначе
977   Вызывает MarkTaskFinished(Task, true)
```

<a id="sym-821941"></a>

## Device::PostExecThreadFunc

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 985 · function

```
void Device::PostExecThreadFunc()
```

AST · строки 985–1019

```
987 Вызывает check(!PostExecThread)
989 Если (PostExecThread != nullptr)
990   Завершает вызов без значения
992 Записывает в PostExecThread значение std::make_unique<std::thread>([this]() { if (PostExecThread) PostExecThreadId = (size_t)PostExecThread->native_handle(); ///Util::GetCurrentThreadId(); while (!ShouldTerminate) { NativePostExec.wait(); DeviceNativeTaskPtrWVec Tasks = NativePostExec.to_vector_and_clear(); UE_LOGF(LogDevice, VeryVerbose, "[%ls] PostExec Task list: %d", *Name(), (int32)Tasks.size()); for (DeviceNativeTaskPtrW& taskW : Tasks) { DeviceNativeTaskPtr Task = taskW.lock(); if (Task) { UE_LOGF(LogDevice, Log, "PostExec - %ls", *Task->GetDebugName()); Task->PostExec(); MarkTaskFinished(Task, true); } } } })
```

<a id="sym-821942"></a>

## Device::PostExecThreadFunc::__anon18a330d00f02

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 993 · function

```
Device::PostExecThreadFunc::__anon18a330d00f02()
```

Лямбда AST · строки 993–1018

```
992 Захват лямбды — [this]
994 Если (PostExecThread)
995   Записывает в PostExecThreadId значение (size_t)PostExecThread->native_handle()
997 Цикл с условием — while (!ShouldTerminate)
999   Вызывает NativePostExec.wait()
1001   Объявляет — DeviceNativeTaskPtrWVec Tasks = NativePostExec.to_vector_and_clear();
1003   Вызывает UE_LOGF(LogDevice, VeryVerbose, "[%ls] PostExec Task list: %d", *Name(), (int32)Tasks.size())
1005   Перебор — for (DeviceNativeTaskPtrW& taskW : Tasks)
1007     Объявляет — DeviceNativeTaskPtr Task = taskW.lock();
1009     Если (Task)
1011       Вызывает UE_LOGF(LogDevice, Log, "PostExec - %ls", *Task->GetDebugName())
1013       Вызывает Task->PostExec()
1014       Вызывает MarkTaskFinished(Task, true)
```

<a id="sym-821943"></a>

## Device::UpdateNative

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 1021 · function

```
void Device::UpdateNative()
```

AST · строки 1021–1023

```
1022 Пустое тело функции.
```

<a id="sym-821944"></a>

## Device::AddNativeTask

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 1027 · function

```
void Device::AddNativeTask(DeviceNativeTaskPtr Task)
```

AST · строки 1027–1075

```
1029 Если (ShouldTerminate || TextureGraphEngine::IsDestroying())
1032   Вызывает MarkTaskFinished(Task, /*bRemoveFromOwnerQueue=*/true)
1033   Завершает вызов без значения
1037 Вызывает check(!Task->IsDone())
1040 Вызывает NativeTasks.add(Task)
1045 Если (!Task->IsExecOnly())
1048   Ветка препроцессора — #if (DEVICE_NATIVE_TASKS_CHECK_DEPENDENCY_PRESENT == 1)
1049     Объявляет — const DeviceNativeTaskPtrVec& prev = Task->Prev();
1050     Вызывает NativePreExecWait.lock()
1051     Объявляет — auto& v = NativePreExecWait.accessInnerVector_Unsafe();
1053     Перебор — for (DeviceNativeTaskPtr p : prev)
1055       Объявляет — bool found = false;
1056       Цикл — for (auto iter = v.begin(); iter != v.end() && !found; iter++)
1058         Если ((*iter).lock() == p)
1059           Записывает в found значение true
1062       Вызывает check(found)
1064     Вызывает NativePreExecWait.unlock()
1066   Вызывает NativePreExecWait.add(Task)
1068 Иначе
1069   Вызывает NativeExec.add(Task)
```

<a id="sym-821945"></a>

## Device::PrintStats

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 1077 · function

```
void Device::PrintStats()
```

AST · строки 1077–1126

```
1079 Записывает в TimeStatsPrinted значение Util::Time()
1081 Объявляет — FScopeLock Lock(Cache.GetMutex());
1083 Объявляет — auto& LRU = Cache.GetCache();
1084 Объявляет — size_t NumObjects = LRU.Num();
1087 Если (!NumObjects)
1088   Завершает вызов без значения
1090 Объявляет — size_t NumNativeObjects = 0;
1091 Объявляет — size_t MemUsage = 0;
1092 Объявляет — size_t NativeMemUsage = 0;
1094 Перебор — for (auto ItemW : LRU)
1096   Объявляет — auto Item = ItemW.lock();
1098   Если (Item)
1100     Объявляет — size_t ItemMemSize = Item->MemSize();
1101     Объявляет — size_t ItemNativeMemSize = Item->DeviceNative_MemSize();
1103     Обновляет MemUsage операцией += с ItemMemSize
1105     Если (ItemNativeMemSize)
1107       Обновляет NativeMemUsage операцией += с ItemNativeMemSize
1108       Операция — NumNativeObjects++
1113 Объявляет — static const float MBConv = 1024.0f * 1024.0f;
1114 Объявляет — float MemUsageMB = (float)MemUsage / MBConv;
1115 Объявляет — float NativeMemUsageMB = (float)NativeMemUsage / MBConv;
1117 Объявляет — FString DeviceName = Name();
1119 Вызывает UE_LOGF(LogDevice, Log, "===== BEGIN Device: %ls STATS =====", *DeviceName)
1120 Вызывает UE_LOGF(LogDevice, Log, "Total Objects     : %llu", NumObjects)
1121 Вызывает UE_LOGF(LogDevice, Log, "Native Objects    : %llu", NumNativeObjects)
1122 Вызывает UE_LOGF(LogDevice, Log, "Raw Mem Usage     : %0.2f MB", MemUsageMB)
1123 Вызывает UE_LOGF(LogDevice, Log, "Native Mem Usage  : %0.2f MB", NativeMemUsageMB)
1125 Вызывает UE_LOGF(LogDevice, Log, "===== END Device  : %ls STATS =====", *DeviceName)
```

<a id="sym-821946"></a>

## Device::TraverseBufferCache

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 1128 · function

```
uint32 Device::TraverseBufferCache(Visitor visitor)
```

AST · строки 1128–1149

```
1130 Объявляет — FScopeLock Lock(Cache.GetMutex());
1132 Объявляет — auto& LRU = Cache.GetCache();
1133 Если (!LRU.Num())
1134   Возвращает 0
1136 Объявляет — uint32 index = 0;
1137 Перебор — for (auto item_ : LRU)
1139   Объявляет — auto item = item_.lock();
1141   Если (item)
1143     Вызывает visitor(item, index)
1145   Операция — ++index
1148 Возвращает index
```

<a id="sym-821947"></a>

## Device::RegisterObserverSource

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 1151 · function

```
void Device::RegisterObserverSource(const DeviceObserverSourcePtr & observerSource)
```

AST · строки 1151–1161

```
1153 Если (observerSource)
1155   Записывает в ObserverSource значение observerSource
1157 Иначе
1159   Записывает в ObserverSource значение std::make_shared<DeviceObserverSource>()
```

<a id="sym-821948"></a>

## DeviceObserverSource::AddBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 1163 · function

```
void DeviceObserverSource::AddBuffer(const DeviceBuffer * Buffer,HashType Hash,const BufferDescriptor & Desc)
```

AST · строки 1163–1168

```
1165 Объявляет — HashNDesc HashDesc = { (uint64)Buffer, Hash, Desc };
1166 Объявляет — FScopeLock observerLock(&ObserverLock);
1167 Вызывает AddedBufferStack.emplace_back(HashDesc)
```

<a id="sym-821949"></a>

## DeviceObserverSource::RemoveBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 1171 · function

```
void DeviceObserverSource::RemoveBuffer(const DeviceBuffer * Buffer,HashType Hash,HashType PrevHash)
```

AST · строки 1171–1177

```
1173 Объявляет — FScopeLock Lock(&ObserverLock);
1174 Вызывает RemovedBufferStack.emplace_back((uint64)Buffer)
1175 Вызывает RemovedBufferStack.emplace_back(Hash)
1176 Вызывает RemovedBufferStack.emplace_back(PrevHash)
```

<a id="sym-821950"></a>

## DeviceObserverSource::Broadcast

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.cpp, строка 1179 · function

```
void DeviceObserverSource::Broadcast()
```

AST · строки 1179–1196

```
1181 Объявляет — HashNDescArray AddedBuffers;
1182 Объявляет — HashArray RemovedBuffers;
1184 Объявляет — FScopeLock observerLock(&ObserverLock);
1185 Записывает в AddedBuffers значение std::move(AddedBufferStack)
1186 Записывает в RemovedBuffers значение std::move(RemovedBufferStack)
1187 Вызывает AddedBufferStack.clear()
1188 Вызывает RemovedBufferStack.clear()
1191 Если (AddedBuffers.size() || RemovedBuffers.size())
1193   Вызывает DeviceBuffersUpdated(std::move(AddedBuffers), std::move(RemovedBuffers))
1194   Операция — Version++
```

<a id="sym-821951"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 34 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDevice,Log,Verbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-821952"></a>

## Device::DECLARE_EVENT

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 56 · prototype

```
Device::DECLARE_EVENT(Device,Event_ResourceUpdate)
```

Явное объявление · строки 56–56

```
Объявляет событие. Аргументы объявления — (Device,Event_ResourceUpdate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-821953"></a>

## Device::DeviceType_Names

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 60 · prototype

```
UE_API FString Device::DeviceType_Names(DeviceType DevType)
```

[Разбор связанной реализации](symbols-0822.md#sym-821888)

<a id="sym-821954"></a>

## Device::UpdateAwaitingCollection

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 139 · prototype

```
UE_API void Device::UpdateAwaitingCollection()
```

[Разбор связанной реализации](symbols-0822.md#sym-821912)

<a id="sym-821955"></a>

## Device::UpdateNonAsyncPostExec

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 140 · prototype

```
UE_API void Device::UpdateNonAsyncPostExec()
```

[Разбор связанной реализации](symbols-0822.md#sym-821930)

<a id="sym-821956"></a>

## Device::UpdateNonAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 141 · prototype

```
UE_API void Device::UpdateNonAsync()
```

[Разбор связанной реализации](symbols-0822.md#sym-821931)

<a id="sym-821957"></a>

## Device::Device

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 143 · prototype

```
UE_API Device::Device(DeviceType InType,DeviceBuffer * InBufferFactory)
```

[Разбор связанной реализации](symbols-0822.md#sym-821892)

<a id="sym-821958"></a>

## Device::~Device

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 144 · prototype

```
UE_API Device::~Device()
```

[Разбор связанной реализации](symbols-0822.md#sym-821893)

<a id="sym-821959"></a>

## Device::WaitForQueuedTasks

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 149 · prototype

```
UE_API AsyncBool Device::WaitForQueuedTasks(ENamedThreads::Type ReturnThread=ENamedThreads::UnusedAnchor)
```

[Разбор связанной реализации](symbols-0822.md#sym-821889)

Комментарий исходника

```
Method to wait for all the queued tasks.
Can be extremely slow and should not
be used outside of tests
```

<a id="sym-821960"></a>

## Device::CallDeviceUpdate

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 150 · prototype

```
UE_API void Device::CallDeviceUpdate()
```

[Разбор связанной реализации](symbols-0822.md#sym-821894)

<a id="sym-821961"></a>

## Device::GarbageCollect

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 151 · prototype

```
UE_API void Device::GarbageCollect()
```

[Разбор связанной реализации](symbols-0822.md#sym-821919)

<a id="sym-821962"></a>

## Device::UpdatePreExec

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 153 · prototype

```
UE_API void Device::UpdatePreExec()
```

[Разбор связанной реализации](symbols-0822.md#sym-821932)

<a id="sym-821963"></a>

## Device::ShouldCollect

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 155 · prototype

```
UE_API bool Device::ShouldCollect(double TimeNow,DeviceBuffer * Buffer)
```

[Разбор связанной реализации](symbols-0822.md#sym-821922)

<a id="sym-821964"></a>

## Device::UpdateDeviceTransfers

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 156 · prototype

```
UE_API AsyncJobResultPtr Device::UpdateDeviceTransfers()
```

[Разбор связанной реализации](symbols-0822.md#sym-821923)

<a id="sym-821965"></a>

## Device::CollectBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 160 · prototype

```
UE_API void Device::CollectBuffer(DeviceBuffer * Buffer)
```

[Разбор связанной реализации](symbols-0822.md#sym-821913)

<a id="sym-821966"></a>

## Device::Collect

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 163 · prototype

```
UE_API void Device::Collect(DeviceBuffer * Buffer)
```

[Разбор связанной реализации](symbols-0822.md#sym-821914)

<a id="sym-821967"></a>

## Device::AddNewRef_Internal

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 165 · prototype

```
UE_API DeviceBufferRef Device::AddNewRef_Internal(DeviceBuffer * Buffer)
```

[Разбор связанной реализации](symbols-0822.md#sym-821904)

<a id="sym-821968"></a>

## Device::AddInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 166 · prototype

```
UE_API DeviceBufferRef Device::AddInternal(DeviceBufferRef & Buffer)
```

[Разбор связанной реализации](symbols-0822.md#sym-821907)

<a id="sym-821969"></a>

## Device::RemoveInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 167 · prototype

```
UE_API void Device::RemoveInternal(DeviceBuffer * Buffer)
```

[Разбор связанной реализации](symbols-0822.md#sym-821915)

<a id="sym-821970"></a>

## Device::Touch

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 168 · prototype

```
UE_API void Device::Touch(HashType Hash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821911)

<a id="sym-821971"></a>

## Device::PrintStats

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 169 · prototype

```
UE_API void Device::PrintStats()
```

[Разбор связанной реализации](symbols-0822.md#sym-821945)

<a id="sym-821972"></a>

## Device::Terminate

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 171 · prototype

```
UE_API void Device::Terminate()
```

[Разбор связанной реализации](symbols-0822.md#sym-821898)

<a id="sym-821973"></a>

## Device::UpdateNative

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 173 · prototype

```
UE_API void Device::UpdateNative()
```

[Разбор связанной реализации](symbols-0822.md#sym-821943)

<a id="sym-821974"></a>

## Device::PreExecThreadFunc

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 174 · prototype

```
UE_API void Device::PreExecThreadFunc()
```

[Разбор связанной реализации](symbols-0822.md#sym-821934)

<a id="sym-821975"></a>

## Device::ExecThreadFunc

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 175 · prototype

```
UE_API void Device::ExecThreadFunc()
```

[Разбор связанной реализации](symbols-0822.md#sym-821936)

<a id="sym-821976"></a>

## Device::PostExecThreadFunc

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 176 · prototype

```
UE_API void Device::PostExecThreadFunc()
```

[Разбор связанной реализации](symbols-0822.md#sym-821941)

<a id="sym-821977"></a>

## Device::MarkTaskFinished

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 177 · prototype

```
UE_API void Device::MarkTaskFinished(DeviceNativeTaskPtr & Task,bool bRemoveFromOwnerQueue)
```

[Разбор связанной реализации](symbols-0822.md#sym-821929)

<a id="sym-821978"></a>

## Device::Free

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 190 · prototype

```
UE_API void Device::Free()
```

[Разбор связанной реализации](symbols-0822.md#sym-821896)

<a id="sym-821979"></a>

## Device::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 193 · prototype

```
UE_API DeviceBufferRef Device::Create(RawBufferPtr Raw)
```

[Разбор связанной реализации](symbols-0822.md#sym-821909)

<a id="sym-821980"></a>

## Device::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 194 · prototype

```
UE_API DeviceBufferRef Device::Create(BufferDescriptor Desc,CHashPtr Hash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821910)

<a id="sym-821981"></a>

## Device::CombineFromTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 196 · prototype

```
UE_API AsyncDeviceBufferRef Device::CombineFromTiles(const CombineSplitArgs & CombineArgs)
```

[Разбор связанной реализации](symbols-0822.md#sym-821925)

<a id="sym-821982"></a>

## Device::SplitToTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 197 · prototype

```
UE_API AsyncDeviceBufferRef Device::SplitToTiles(const CombineSplitArgs & SplitArgs)
```

[Разбор связанной реализации](symbols-0822.md#sym-821928)

<a id="sym-821983"></a>

## Device::Use

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 201 · prototype

```
UE_API cti::continuable<int32> Device::Use() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821918)

Комментарий исходника

```
Acquire the device for use
```

<a id="sym-821984"></a>

## Device::GetMaxMemory

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 203 · prototype

```
UE_API size_t Device::GetMaxMemory() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821916)

<a id="sym-821985"></a>

## Device::GetMaxThreads

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 204 · prototype

```
UE_API size_t Device::GetMaxThreads() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821917)

<a id="sym-821986"></a>

## Device::CreateCompatible_Copy

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 206 · prototype

```
UE_API DeviceBufferRef Device::CreateCompatible_Copy(DeviceBufferRef source)
```

[Разбор связанной реализации](symbols-0822.md#sym-821900)

<a id="sym-821987"></a>

## Device::Transfer

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 207 · prototype

```
UE_API AsyncDeviceBufferRef Device::Transfer(DeviceBufferRef source)
```

[Разбор связанной реализации](symbols-0822.md#sym-821901)

<a id="sym-821988"></a>

## Device::Find

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 208 · prototype

```
UE_API DeviceBufferRef Device::Find(HashType Hash,bool Touch)
```

[Разбор связанной реализации](symbols-0822.md#sym-821908)

<a id="sym-821989"></a>

## Device::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 209 · prototype

```
UE_API void Device::Update(float dt)
```

[Разбор связанной реализации](symbols-0822.md#sym-821921)

<a id="sym-821990"></a>

## Device::UpdateIdle

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 210 · prototype

```
UE_API AsyncJobResultPtr Device::UpdateIdle()
```

[Разбор связанной реализации](symbols-0822.md#sym-821920)

<a id="sym-821991"></a>

## Device::Name

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 212 · function

```
FString Device::Name() const
```

AST · строки 212–212

```
212 Возвращает "Generic"
```

<a id="sym-821992"></a>

## Device::AddNativeTask

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 215 · prototype

```
UE_API void Device::AddNativeTask(DeviceNativeTaskPtr Task)
```

[Разбор связанной реализации](symbols-0822.md#sym-821944)

Комментарий исходника

```
Adds a new task to the _nativeTasks vector. Thread-safe
```

<a id="sym-821993"></a>

## Device::TransferAborted

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 217 · prototype

```
UE_API void Device::TransferAborted(DeviceBufferRef Buffer)
```

[Разбор связанной реализации](symbols-0822.md#sym-821905)

<a id="sym-821994"></a>

## Device::TraverseBufferCache

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 220 · prototype

```
UE_API uint32 Device::TraverseBufferCache(Visitor visitor)
```

[Разбор связанной реализации](symbols-0822.md#sym-821946)

<a id="sym-821995"></a>

## Device::RegisterObserverSource

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 222 · prototype

```
UE_API void Device::RegisterObserverSource(const DeviceObserverSourcePtr & observerSource)
```

[Разбор связанной реализации](symbols-0822.md#sym-821947)

<a id="sym-821996"></a>

## Device::CanFree

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 223 · prototype

```
UE_API bool Device::CanFree() const
```

[Разбор связанной реализации](symbols-0822.md#sym-821895)

<a id="sym-821997"></a>

## Device::ClearCache

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 224 · prototype

```
UE_API void Device::ClearCache()
```

[Разбор связанной реализации](symbols-0822.md#sym-821906)

<a id="sym-821998"></a>

## Device::IsMultithreaded

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 229 · function

```
bool Device::IsMultithreaded() const
```

AST · строки 229–229

```
229 Возвращает GetMaxThreads() > 1
```

<a id="sym-821999"></a>

## Device::GetShouldPrintStats

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 230 · function

```
bool Device::GetShouldPrintStats() const
```

AST · строки 230–230

```
230 Возвращает ShouldPrintStats
```

<a id="sym-822000"></a>

## Device::SetShouldPrintStats

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 231 · function

```
void Device::SetShouldPrintStats(bool Value)
```

Выполняет присваивание ShouldPrintStats из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 231–231

```
231 Записывает в ShouldPrintStats значение Value
```

