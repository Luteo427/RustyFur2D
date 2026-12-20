# Записи 1866001–1867000

[По модулям](README.md) · [Предыдущий том](symbols-1866.md) · [Следующий том](symbols-1868.md)

<a id="sym-1866001"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsFVarAllSmooth

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1111 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsFVarAllSmooth()
```

AST · строки 1111–1116

```
1112 Цикл — for (int i = 0; i < GetMesh()->GetFVarCount(); ++i)
1113   Если (!IsFVarSmooth(i))
1113     Возвращает false
1115 Возвращает true
```

<a id="sym-1866002"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsFVarDart

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1120 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsFVarDart(int datum)
```

AST · строки 1120–1122

```
1121 Возвращает (GetFVarMask(datum) == k_Dart)
```

<a id="sym-1866003"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsFVarCorner

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1126 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsFVarCorner(int datum)
```

AST · строки 1126–1158

```
1129 Если (IsFVarDart(datum))
1129   Возвращает true
1133 Объявляет — HbrHalfedge<T>* start = GetIncidentEdge(), *edge, *nextedge;
1134 Записывает в edge значение start
1135 Объявляет — bool lastedgewassharp = false;
1136 Цикл с условием — while (edge)
1137   Если (edge->GetFVarSharpness(datum))
1138     Если (lastedgewassharp)
1139       Возвращает true
1140     Иначе
1141       Записывает в lastedgewassharp значение true
1143   Иначе
1144     Записывает в lastedgewassharp значение false
1146   Записывает в nextedge значение GetNextEdge(edge)
1147   Если (nextedge == start)
1148     Возвращает start->GetFVarSharpness(datum) && lastedgewassharp
1149   Иначе
1149     Если (!nextedge)
1151       Записывает в edge значение edge->GetPrev()
1152       Возвращает edge->GetFVarSharpness(datum) && lastedgewassharp
1153     Иначе
1154       Записывает в edge значение nextedge
1157 Возвращает false
```

<a id="sym-1866004"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1162 · function

```
unsigned char OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetMask(bool next)
```

AST · строки 1162–1230

```
1164 Если (validmask)
1165   Возвращает (unsigned char)(next ? mask1 : mask0)
1168 Записывает в mask0 значение mask1 = 0
1171 Если (sharpness > k_Smooth && sharpness < k_InfinitelySharp)
1172   Записывает в volatil значение 1
1176 Если (IsSharp(false))
1177   Обновляет mask0 операцией += с k_Corner
1179 Если (IsSharp(true))
1180   Обновляет mask1 операцией += с k_Corner
1184 Объявляет — HbrHalfedge<T>* start = GetIncidentEdge(), *edge, *nextedge;
1185 Записывает в edge значение start
1186 Цикл с условием — while (edge)
1187   Объявляет — float esharp = edge->GetSharpness();
1189   Если (edge->IsSharp(false))
1190     Если (mask0 < k_Corner)
1191       Операция — mask0++
1194   Если (edge->IsSharp(true))
1195     Если (mask1 < k_Corner)
1196       Операция — mask1++
1200   Если (esharp > HbrHalfedge<T>::k_Smooth && esharp < HbrHalfedge<T>::k_InfinitelySharp)
1201     Записывает в volatil значение 1
1203   Записывает в nextedge значение GetNextEdge(edge)
1204   Если (nextedge == start)
1205     Выходит из ближайшего цикла или switch — break;
1206   Иначе
1206     Если (!nextedge)
1208       Записывает в edge значение edge->GetPrev()
1209       Записывает в esharp значение edge->GetSharpness()
1210       Если (edge->IsSharp(false))
1211         Если (mask0 < k_Corner)
1212           Операция — mask0++
1215       Если (edge->IsSharp(true))
1216         Если (mask1 < k_Corner)
1217           Операция — mask1++
1220       Если (esharp > HbrHalfedge<T>::k_Smooth && esharp < HbrHalfedge<T>::k_InfinitelySharp)
1221         Записывает в volatil значение 1
1223       Выходит из ближайшего цикла или switch — break;
1224     Иначе
1225       Записывает в edge значение nextedge
1228 Записывает в validmask значение 1
1229 Возвращает (unsigned char)(next ? mask1 : mask0)
```

<a id="sym-1866005"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetFVarMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1234 · function

```
unsigned char OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetFVarMask(int datum)
```

AST · строки 1234–1273

```
1236 Объявляет — unsigned char mask = 0;
1240 Если (IsSharp(false))
1241   Обновляет mask операцией += с k_Corner
1245 Объявляет — HbrHalfedge<T>* start = GetIncidentEdge(), *edge, *nextedge;
1246 Записывает в edge значение start
1247 Цикл с условием — while (edge)
1248   Если (edge->GetFVarSharpness(datum))
1249     Если (mask < k_Corner)
1250       Операция — mask++
1251     Иначе
1253       Выходит из ближайшего цикла или switch — break;
1256   Записывает в nextedge значение GetNextEdge(edge)
1257   Если (nextedge == start)
1258     Выходит из ближайшего цикла или switch — break;
1259   Иначе
1259     Если (!nextedge)
1261       Записывает в edge значение edge->GetPrev()
1262       Если (edge->GetFVarSharpness(datum))
1263         Если (mask < k_Corner)
1264           Операция — mask++
1267       Выходит из ближайшего цикла или switch — break;
1268     Иначе
1269       Записывает в edge значение nextedge
1272 Возвращает mask
```

<a id="sym-1866006"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetFractionalMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1277 · function

```
float OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetFractionalMask() const
```

AST · строки 1277–1309

```
1278 Объявляет — float mask = 0;
1279 Объявляет — float n = 0;
1281 Если (sharpness > k_Smooth && sharpness < k_Dart)
1282   Обновляет mask операцией += с sharpness
1282   Операция — ++n
1286 Объявляет — HbrHalfedge<T>* start = GetIncidentEdge(), *edge, *next;
1287 Записывает в edge значение start
1288 Цикл с условием — while (edge)
1289   Объявляет — float esharp = edge->GetSharpness();
1290   Если (esharp > HbrHalfedge<T>::k_Smooth && esharp < HbrHalfedge<T>::k_Sharp)
1291     Обновляет mask операцией += с esharp
1291     Операция — ++n
1293   Записывает в next значение GetNextEdge(edge)
1294   Если (next == start)
1295     Выходит из ближайшего цикла или switch — break;
1296   Иначе
1296     Если (!next)
1298       Записывает в esharp значение edge->GetPrev()->GetSharpness()
1299       Если (esharp > HbrHalfedge<T>::k_Smooth && esharp < HbrHalfedge<T>::k_Sharp)
1300         Обновляет mask операцией += с esharp
1300         Операция — ++n
1302       Выходит из ближайшего цикла или switch — break;
1303     Иначе
1304       Записывает в edge значение next
1307 Вызывает assert (n > 0.0f && mask < n)
1308 Возвращает (mask / n)
```

<a id="sym-1866007"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetSurroundingEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1314 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetSurroundingEdges(OutputIterator edges) const
```

AST · строки 1314–1330

```
1315 Объявляет — HbrHalfedge<T>* start = GetIncidentEdge(), *edge, *next;
1316 Записывает в edge значение start
1317 Цикл с условием — while (edge)
1318   Записывает в *edges++ значение edge
1319   Записывает в next значение GetNextEdge(edge)
1320   Если (next == start)
1321     Выходит из ближайшего цикла или switch — break;
1322   Иначе
1322     Если (!next)
1324       Записывает в *edges++ значение edge->GetPrev()
1325       Выходит из ближайшего цикла или switch — break;
1326     Иначе
1327       Записывает в edge значение next
```

<a id="sym-1866008"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::ApplyOperatorSurroundingEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1334 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::ApplyOperatorSurroundingEdges(HbrHalfedgeOperator<T> & op) const
```

AST · строки 1334–1349

```
1335 Объявляет — HbrHalfedge<T>* start = GetIncidentEdge(), *edge, *next;
1336 Записывает в edge значение start
1337 Цикл с условием — while (edge)
1338   Вызывает op(*edge)
1339   Записывает в next значение GetNextEdge(edge)
1340   Если (next == start)
1341     Выходит из ближайшего цикла или switch — break;
1342   Иначе
1342     Если (!next)
1343       Вызывает op(*edge->GetPrev())
1344       Выходит из ближайшего цикла или switch — break;
1345     Иначе
1346       Записывает в edge значение next
```

<a id="sym-1866009"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetSurroundingVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1354 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetSurroundingVertices(OutputIterator vertices) const
```

AST · строки 1354–1373

```
1355 Объявляет — HbrMesh<T>* mesh = GetMesh();
1356 Объявляет — HbrHalfedge<T>* start = GetIncidentEdge(), *edge, *next;
1357 Записывает в edge значение start
1358 Цикл с условием — while (edge)
1359   Записывает в *vertices++ значение edge->GetDestVertex(mesh)
1360   Записывает в next значение GetNextEdge(edge)
1361   Если (next == start)
1362     Выходит из ближайшего цикла или switch — break;
1363   Иначе
1363     Если (!next)
1367       Записывает в *vertices++ значение edge->GetPrev()->GetOrgVertex(mesh)
1368       Выходит из ближайшего цикла или switch — break;
1369     Иначе
1370       Записывает в edge значение next
```

<a id="sym-1866010"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::ApplyOperatorSurroundingVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1377 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::ApplyOperatorSurroundingVertices(HbrVertexOperator<T> & op) const
```

AST · строки 1377–1392

```
1378 Объявляет — HbrMesh<T>* mesh = GetMesh();
1379 Объявляет — HbrHalfedge<T>* start = GetIncidentEdge(), *edge, *next;
1380 Записывает в edge значение start
1381 Цикл с условием — while (edge)
1382   Вызывает op(*edge->GetDestVertex(mesh))
1383   Записывает в next значение GetNextEdge(edge)
1384   Если (next == start)
1384     Завершает вызов без значения
1385   Иначе
1385     Если (!next)
1386       Вызывает op(*edge->GetPrev()->GetOrgVertex(mesh))
1387       Завершает вызов без значения
1388     Иначе
1389       Записывает в edge значение next
```

<a id="sym-1866011"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::ApplyOperatorSurroundingFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1396 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::ApplyOperatorSurroundingFaces(HbrFaceOperator<T> & op) const
```

AST · строки 1396–1404

```
1397 Объявляет — HbrHalfedge<T>* start = GetIncidentEdge(), *edge;
1398 Записывает в edge значение start
1399 Цикл с условием — while (edge)
1400   Вызывает op(*edge->GetLeftFace())
1401   Записывает в edge значение GetNextEdge(edge)
1402   Если (edge == start)
1402     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1866012"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1408 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::Subdivide()
```

AST · строки 1408–1415

```
1409 Объявляет — HbrMesh<T>* mesh = GetMesh();
1410 Если (vchild != -1)
1410   Возвращает mesh->GetVertex(vchild)
1411 Объявляет — HbrVertex<T>* vchildVert = mesh->GetSubdivision()->Subdivide(mesh, this);
1412 Записывает в vchild значение vchildVert->GetID()
1413 Вызывает vchildVert->SetParent(this)
1414 Возвращает vchildVert
```

<a id="sym-1866013"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::Refine

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1419 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::Refine()
```

AST · строки 1419–1422

```
1420 Объявляет — HbrMesh<T>* mesh = GetMesh();
1421 Вызывает mesh->GetSubdivision()->RefineAtVertex(mesh, this)
```

<a id="sym-1866014"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GuaranteeNeighbors

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1426 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GuaranteeNeighbors()
```

AST · строки 1426–1454

```
1427 Если (!neighborsguaranteed)
1428   Объявляет — HbrMesh<T>* mesh = GetMesh();
1429   Вызывает mesh->GetSubdivision()->GuaranteeNeighbors(mesh, this)
1430   Записывает в neighborsguaranteed значение 1
1436   Если (hasvertexedit && !editsapplied)
1437     Объявляет — HbrHalfedge<T>* start = GetIncidentEdge(), *edge;
1438     Записывает в edge значение start
1439     Цикл с условием — while (edge)
1440       Объявляет — HbrFace<T>* face = edge->GetLeftFace();
1441       Если (HbrHierarchicalEdit<T>** edits = face->GetHierarchicalEdits())
1442         Цикл с условием — while (HbrHierarchicalEdit<T>* edit = *edits)
1443           Если (!edit->IsRelevantToFace(face))
1443             Выходит из ближайшего цикла или switch — break;
1444           Вызывает edit->ApplyEditToVertex(face, this)
1445           Операция — edits++
1448       Записывает в edge значение GetNextEdge(edge)
1449       Если (edge == start)
1449         Выходит из ближайшего цикла или switch — break;
1451     Записывает в editsapplied значение 1
```

<a id="sym-1866015"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetMemStats

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1458 · function

```
unsigned long OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetMemStats() const
```

Возвращает результат sizeof с аргументами HbrVertex<T>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1458–1460

```
1459 Возвращает sizeof(HbrVertex<T>)
```

<a id="sym-1866016"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::splitSingular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1465 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::splitSingular()
```

AST · строки 1465–1520

```
1466 Объявляет — HbrMesh<T>* mesh = GetMesh();
1467 Объявляет — HbrHalfedge<T>* e;
1468 Объявляет — HbrHalfedge<T>** incidentEdges = (nIncidentEdges > 1) ? incident.edges : &incident.edge;
1472 Объявляет — std::vector<HbrHalfedge<T>*> edges;
1473 Цикл — for (int i = 1; i < nIncidentEdges; ++i)
1476   Объявляет — HbrVertex<T>* w = mesh->NewVertex();
1477   Вызывает w->GetData().AddWithWeight(GetData(), 1.0)
1478   Вызывает w->SetSharpness(GetSharpness())
1482   Объявляет — HbrHalfedge<T>* start = incidentEdges[i];
1483   Записывает в e значение start
1484   Вызывает edges.clear()
1485   Тело цикла — do
1486     Вызывает edges.push_back(e)
1487     Записывает в e значение GetNextEdge(e)
1485   Условие продолжения — (e && e != start)
1490   Цикл — for (typename std::vector<HbrHalfedge<T>*>::iterator ei = edges.begin(); ei != edges.end(); ++ei)
1491     Записывает в e значение *ei
1492     Если (e->GetOpposite())
1493       Объявляет — HbrHalfedge<T>* next = e->GetOpposite()->GetNext();
1494       Если (next->GetOrgVertex() == this)
1495         Операция — references--
1496         Вызывает next->SetOrgVertex(w)
1497         Вызывает w->AddIncidentEdge(next)
1502     Если (e->GetOrgVertex() == this)
1503       Операция — references--
1504       Вызывает e->SetOrgVertex(w)
1505       Вызывает w->AddIncidentEdge(e)
1508   Вызывает w->Finish()
1509   Ветка препроцессора — #ifdef HBR_ADAPTIVE
1510     Вызывает mesh->addSplitVertex(w->GetID(), this->GetID())
1514 Записывает в e значение incidentEdges[0]
1515 Если (nIncidentEdges > 1)
1516   Операция — delete[] incidentEdges
1518 Записывает в nIncidentEdges значение 1
1519 Записывает в incident.edge значение e
```

<a id="sym-1866017"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::operator <<

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1524 · function

```
std::ostream & OpenSubdiv::OPENSUBDIV_VERSION::operator <<(std::ostream & out,const HbrVertex<T> & vertex)
```

AST · строки 1524–1526

```
1525 Возвращает out << "vertex " << vertex.GetID()
```

<a id="sym-1866018"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexOperator::operator () 

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1531 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexOperator::operator () (HbrVertex<T> & vertex)
```

Явное объявление · строки 1531–1531

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1866019"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexOperator::~HbrVertexOperator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1532 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexOperator::~HbrVertexOperator()
```

AST · строки 1532–1532

```
1532 Пустое тело функции.
```

<a id="sym-1866020"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::operator <<

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 22 · function

```
std::ostream & OpenSubdiv::OPENSUBDIV_VERSION::operator <<(std::ostream & out,const HbrVertexEdit<T> & path)
```

Границы Ctags · строки 22–28

```
23 Операция — out << "vertex path = (" << path.faceid << ' '
24 Цикл — for (int i = 0; i < path.nsubfaces; ++i)
25   Операция — out << static_cast<int>(path.subfaces[i]) << ' '
27 Возвращает out << static_cast<int>(path.vertexid) << "), edit = (" << path.edit[0] << ',' << path.edit[1] << ',' << path.edit[2] << ')'
```

<a id="sym-1866021"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::HbrVertexEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 35 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::HbrVertexEdit(int _faceid,int _nsubfaces,unsigned char * _subfaces,unsigned char _vertexid,int _index,int _width,bool _isP,typename HbrHierarchicalEdit<T>::Operation _op,float * _edit)
```

AST · строки 35–39

```
36 Инициализирует — : HbrHierarchicalEdit<T>(_faceid, _nsubfaces, _subfaces), vertexid(_vertexid), index(_index), width(_width), isP(_isP), op(_op)
37 Записывает в edit значение new float[width]
38 Вызывает memcpy(edit, _edit, width * sizeof(float))
```

<a id="sym-1866022"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::HbrVertexEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 41 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::HbrVertexEdit(int _faceid,int _nsubfaces,int * _subfaces,int _vertexid,int _index,int _width,bool _isP,typename HbrHierarchicalEdit<T>::Operation _op,float * _edit)
```

AST · строки 41–45

```
42 Инициализирует — : HbrHierarchicalEdit<T>(_faceid, _nsubfaces, _subfaces), vertexid(static_cast<unsigned char>(_vertexid)), index(_index), width(_width), isP(_isP), op(_op)
43 Записывает в edit значение new float[width]
44 Вызывает memcpy(edit, _edit, width * sizeof(float))
```

<a id="sym-1866023"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::~HbrVertexEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 47 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::~HbrVertexEdit()
```

AST · строки 47–49

```
48 Операция — delete[] edit
```

<a id="sym-1866024"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::GetVertexID

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 52 · function

```
unsigned char OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::GetVertexID() const
```

AST · строки 52–52

```
52 Возвращает vertexid
```

<a id="sym-1866025"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::GetIndex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 57 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::GetIndex() const
```

AST · строки 57–57

```
57 Возвращает index
```

<a id="sym-1866026"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::GetWidth

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 60 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::GetWidth() const
```

AST · строки 60–60

```
60 Возвращает width
```

<a id="sym-1866027"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::GetEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 63 · function

```
const float * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::GetEdit() const
```

AST · строки 63–63

```
63 Возвращает edit
```

<a id="sym-1866028"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::GetOperation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 66 · function

```
HbrHierarchicalEdit<T>::Operation OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::GetOperation() const
```

AST · строки 66–66

```
66 Возвращает op
```

<a id="sym-1866029"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::ApplyEditToFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 68 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::ApplyEditToFace(HbrFace<T> * face)
```

AST · строки 68–77

```
69 Если (HbrHierarchicalEdit<T>::GetNSubfaces() == face->GetDepth())
72   Вызывает face->GetVertex(vertexid)->SetVertexEdit()
76 Вызывает face->MarkVertexEdits()
```

<a id="sym-1866030"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::ApplyEditToVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 79 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::ApplyEditToVertex(HbrFace<T> * face,HbrVertex<T> * vertex)
```

AST · строки 79–84

```
80 Если (HbrHierarchicalEdit<T>::GetNSubfaces() == face->GetDepth() && face->GetVertex(vertexid) == vertex)
82   Вызывает vertex->GetData().ApplyVertexEdit(*const_cast<const HbrVertexEdit<T>*>(this))
```

<a id="sym-1866031"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::ApplyToBound

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 87 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertexEdit::ApplyToBound(struct bbox & bbox,RtMatrix * mx) const
```

AST · строки 87–109

```
88 Если (isP)
89   Объявляет — struct xyz p = *(struct xyz*)edit;
90   Если (mx)
91     Вызывает MxTransformByMatrix(&p, &p, *mx, 1)
92   Если (op == HbrHierarchicalEdit<T>::Set)
93     Записывает в bbox.min.x значение std::min(bbox.min.x, p.x)
94     Записывает в bbox.min.y значение std::min(bbox.min.y, p.y)
95     Записывает в bbox.min.z значение std::min(bbox.min.z, p.z)
96     Записывает в bbox.max.x значение std::max(bbox.max.x, p.x)
97     Записывает в bbox.max.y значение std::max(bbox.max.y, p.y)
98     Записывает в bbox.max.z значение std::max(bbox.max.z, p.z)
99   Иначе
99     Если (op == HbrHierarchicalEdit<T>::Add || op == HbrHierarchicalEdit<T>::Subtract)
101       Обновляет bbox.min.x операцией -= с fabsf(p.x)
102       Обновляет bbox.min.y операцией -= с fabsf(p.y)
103       Обновляет bbox.min.z операцией -= с fabsf(p.z)
104       Обновляет bbox.max.x операцией += с fabsf(p.x)
105       Обновляет bbox.max.y операцией += с fabsf(p.y)
106       Обновляет bbox.max.z операцией += с fabsf(p.z)
```

<a id="sym-1866032"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::HbrMovingVertexEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 126 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::HbrMovingVertexEdit(int _faceid,int _nsubfaces,unsigned char * _subfaces,unsigned char _vertexid,int _index,int _width,bool _isP,typename HbrHierarchicalEdit<T>::Operation _op,float * _edit)
```

AST · строки 126–130

```
127 Инициализирует — : HbrHierarchicalEdit<T>(_faceid, _nsubfaces, _subfaces), vertexid(_vertexid), index(_index), width(_width), isP(_isP), op(_op)
128 Записывает в edit значение new float[width * 2]
129 Вызывает memcpy(edit, _edit, 2 * width * sizeof(float))
```

<a id="sym-1866033"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::HbrMovingVertexEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 132 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::HbrMovingVertexEdit(int _faceid,int _nsubfaces,int * _subfaces,int _vertexid,int _index,int _width,bool _isP,typename HbrHierarchicalEdit<T>::Operation _op,float * _edit)
```

AST · строки 132–136

```
133 Инициализирует — : HbrHierarchicalEdit<T>(_faceid, _nsubfaces, _subfaces), vertexid(_vertexid), index(_index), width(_width), isP(_isP), op(_op)
134 Записывает в edit значение new float[width * 2]
135 Вызывает memcpy(edit, _edit, 2 * width * sizeof(float))
```

<a id="sym-1866034"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::~HbrMovingVertexEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 138 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::~HbrMovingVertexEdit()
```

AST · строки 138–140

```
139 Операция — delete[] edit
```

<a id="sym-1866035"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::GetVertexID

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 143 · function

```
unsigned char OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::GetVertexID() const
```

AST · строки 143–143

```
143 Возвращает vertexid
```

<a id="sym-1866036"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::GetIndex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 148 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::GetIndex() const
```

AST · строки 148–148

```
148 Возвращает index
```

<a id="sym-1866037"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::GetWidth

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 151 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::GetWidth() const
```

AST · строки 151–151

```
151 Возвращает width
```

<a id="sym-1866038"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::GetEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 154 · function

```
const float * OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::GetEdit() const
```

AST · строки 154–154

```
154 Возвращает edit
```

<a id="sym-1866039"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::GetOperation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 157 · function

```
HbrHierarchicalEdit<T>::Operation OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::GetOperation() const
```

AST · строки 157–157

```
157 Возвращает op
```

<a id="sym-1866040"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::ApplyEditToFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 159 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::ApplyEditToFace(HbrFace<T> * face)
```

AST · строки 159–168

```
160 Если (HbrHierarchicalEdit<T>::GetNSubfaces() == face->GetDepth())
163   Вызывает face->GetVertex(vertexid)->SetVertexEdit()
167 Вызывает face->MarkVertexEdits()
```

<a id="sym-1866041"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::ApplyEditToVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 170 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::ApplyEditToVertex(HbrFace<T> * face,HbrVertex<T> * vertex)
```

AST · строки 170–175

```
171 Если (HbrHierarchicalEdit<T>::GetNSubfaces() == face->GetDepth() && face->GetVertex(vertexid) == vertex)
173   Вызывает vertex->GetData().ApplyMovingVertexEdit(*const_cast<const HbrMovingVertexEdit<T>*>(this))
```

<a id="sym-1866042"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::ApplyToBound

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertexEdit.h, строка 178 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMovingVertexEdit::ApplyToBound(struct bbox & bbox,RtMatrix * mx) const
```

AST · строки 178–206

```
179 Если (isP)
180   Объявляет — struct xyz p1 = *(struct xyz*)edit;
181   Объявляет — struct xyz p2 = *(struct xyz*)&edit[3];
182   Если (mx)
183     Вызывает MxTransformByMatrix(&p1, &p1, *mx, 1)
184     Вызывает MxTransformByMatrix(&p2, &p2, *mx, 1)
186   Если (op == HbrVertexEdit<T>::Set)
187     Записывает в bbox.min.x значение std::min(std::min(bbox.min.x, p1.x), p2.x)
188     Записывает в bbox.min.y значение std::min(std::min(bbox.min.y, p1.y), p2.y)
189     Записывает в bbox.min.z значение std::min(std::min(bbox.min.z, p1.z), p2.z)
190     Записывает в bbox.max.x значение std::max(std::max(bbox.max.x, p1.x), p2.x)
191     Записывает в bbox.max.y значение std::max(std::max(bbox.max.y, p1.y), p2.y)
192     Записывает в bbox.max.z значение std::max(std::max(bbox.max.z, p1.z), p2.z)
193   Иначе
193     Если (op == HbrVertexEdit<T>::Add || op == HbrVertexEdit<T>::Subtract)
195       Объявляет — float maxx = std::max(fabsf(p1.x), fabsf(p2.x));
196       Объявляет — float maxy = std::max(fabsf(p1.y), fabsf(p2.y));
197       Объявляет — float maxz = std::max(fabsf(p1.z), fabsf(p2.z));
198       Обновляет bbox.min.x операцией -= с maxx
199       Обновляет bbox.min.y операцией -= с maxy
200       Обновляет bbox.min.z операцией -= с maxz
201       Обновляет bbox.max.x операцией += с maxx
202       Обновляет bbox.max.y операцией += с maxy
203       Обновляет bbox.max.z операцией += с maxz
```

<a id="sym-1866043"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::BufferDescriptor::BufferDescriptor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/bufferDescriptor.h, строка 47 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::BufferDescriptor::BufferDescriptor()
```

AST · строки 47–47

```
47 Инициализирует — : offset(0), length(0), stride(0)
47 Пустое тело функции.
```

<a id="sym-1866044"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::BufferDescriptor::BufferDescriptor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/bufferDescriptor.h, строка 50 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::BufferDescriptor::BufferDescriptor(int o,int l,int s)
```

AST · строки 50–50

```
50 Инициализирует — : offset(o), length(l), stride(s)
50 Пустое тело функции.
```

<a id="sym-1866045"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::BufferDescriptor::GetLocalOffset

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/bufferDescriptor.h, строка 53 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::BufferDescriptor::GetLocalOffset() const
```

AST · строки 53–55

```
54 Возвращает stride > 0 ? offset % stride : 0
```

<a id="sym-1866046"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::BufferDescriptor::IsValid

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/bufferDescriptor.h, строка 58 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::BufferDescriptor::IsValid() const
```

AST · строки 58–61

```
59 Возвращает ((length > 0) && (length <= stride - GetLocalOffset()))
```

<a id="sym-1866047"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::BufferDescriptor::Reset

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/bufferDescriptor.h, строка 64 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::BufferDescriptor::Reset()
```

AST · строки 64–66

```
65 Записывает в offset значение length = stride = 0
```

<a id="sym-1866048"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::BufferDescriptor::operator ==

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/bufferDescriptor.h, строка 69 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::BufferDescriptor::operator ==(BufferDescriptor const & other) const
```

AST · строки 69–73

```
70 Возвращает (offset == other.offset && length == other.length && stride == other.stride)
```

<a id="sym-1866049"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::BufferDescriptor::operator !=

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/bufferDescriptor.h, строка 76 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::BufferDescriptor::operator !=(BufferDescriptor const & other) const
```

AST с фрагментами · строки 76–78

```
77 Возвращает !(this->operator==(other))
```

<a id="sym-1866050"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuEvaluator.h, строка 55 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,STENCIL_TABLE const * stencilTable,const CpuEvaluator * instance=NULL,void * deviceContext=NULL)
```

AST · строки 55–76

```
62 Операция — (void)instance
63 Операция — (void)deviceContext
65 Если (stencilTable->GetNumStencils() == 0)
66   Возвращает false
68 Возвращает EvalStencils(srcBuffer->BindCpuBuffer(), srcDesc, dstBuffer->BindCpuBuffer(), dstDesc, &stencilTable->GetSizes()[0], &stencilTable->GetOffsets()[0], &stencilTable->GetControlIndices()[0], &stencilTable->GetWeights()[0], /*start = */ 0, /*end = */ stencilTable->GetNumStencils())
```

<a id="sym-1866051"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuEvaluator.h, строка 104 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalStencils(const float * src,BufferDescriptor const & srcDesc,float * dst,BufferDescriptor const & dstDesc,const int * sizes,const int * offsets,const int * indices,const float * weights,int start,int end)
```

Комментарий исходника

```
\brief Static eval stencils function which takes raw CPU pointers for
input and output.

@param src            Input primvar pointer. An offset of srcDesc
will be applied internally (i.e. the pointer
should not include the offset)

@param srcDesc        vertex buffer descriptor for the input buffer

@param dst            Output primvar pointer. An offset of dstDesc
will be applied internally.

@param dstDesc        vertex buffer descriptor for the output buffer

@param sizes          pointer to the sizes buffer of the stencil table

@param offsets        pointer to the offsets buffer of the stencil table

@param indices        pointer to the indices buffer of the stencil table

@param weights        pointer to the weights buffer of the stencil table

@param start          start index of stencil table

@param end            end index of stencil table
```

<a id="sym-1866052"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuEvaluator.h, строка 151 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,STENCIL_TABLE const * stencilTable,const CpuEvaluator * instance=NULL,void * deviceContext=NULL)
```

AST · строки 151–175

```
160 Операция — (void)instance
161 Операция — (void)deviceContext
163 Возвращает EvalStencils(srcBuffer->BindCpuBuffer(), srcDesc, dstBuffer->BindCpuBuffer(), dstDesc, duBuffer->BindCpuBuffer(), duDesc, dvBuffer->BindCpuBuffer(), dvDesc, &stencilTable->GetSizes()[0], &stencilTable->GetOffsets()[0], &stencilTable->GetControlIndices()[0], &stencilTable->GetWeights()[0], &stencilTable->GetDuWeights()[0], &stencilTable->GetDvWeights()[0], /*start = */ 0, /*end = */ stencilTable->GetNumStencils())
```

<a id="sym-1866053"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuEvaluator.h, строка 217 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalStencils(const float * src,BufferDescriptor const & srcDesc,float * dst,BufferDescriptor const & dstDesc,float * du,BufferDescriptor const & duDesc,float * dv,BufferDescriptor const & dvDesc,const int * sizes,const int * offsets,const int * indices,const float * weights,const float * duWeights,const float * dvWeights,int start,int end)
```

Комментарий исходника

```
\brief Static eval stencils function with derivatives, which takes
raw CPU pointers for input and output.

@param src            Input primvar pointer. An offset of srcDesc
will be applied internally (i.e. the pointer
should not include the offset)

@param srcDesc        vertex buffer descriptor for the input buffer

@param dst            Output primvar pointer. An offset of dstDesc
will be applied internally.

@param dstDesc        vertex buffer descriptor for the output buffer

@param du             Output pointer derivative wrt u. An offset of
duDesc will be applied internally.

@param duDesc         vertex buffer descriptor for the duBuffer

@param dv             Output pointer derivative wrt v. An offset of
dvDesc will be applied internally.

@param dvDesc         vertex buffer descriptor for the dvBuffer

@param sizes          pointer to the sizes buffer of the stencil table

@param offsets        pointer to the offsets buffer of the stencil table

@param indices        pointer to the indices buffer of the stencil table

@param weights        pointer to the weights buffer of the stencil table

@param duWeights      pointer to the du-weights buffer of the stencil table

@param dvWeights      pointer to the dv-weights buffer of the stencil table

@param start          start index of stencil table

@param end            end index of stencil table
```

<a id="sym-1866054"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuEvaluator.h, строка 286 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,STENCIL_TABLE const * stencilTable,const CpuEvaluator * instance=NULL,void * deviceContext=NULL)
```

AST · строки 286–319

```
298 Операция — (void)instance
299 Операция — (void)deviceContext
301 Возвращает EvalStencils(srcBuffer->BindCpuBuffer(), srcDesc, dstBuffer->BindCpuBuffer(), dstDesc, duBuffer->BindCpuBuffer(), duDesc, dvBuffer->BindCpuBuffer(), dvDesc, duuBuffer->BindCpuBuffer(), duuDesc, duvBuffer->BindCpuBuffer(), duvDesc, dvvBuffer->BindCpuBuffer(), dvvDesc, &stencilTable->GetSizes()[0], &stencilTable->GetOffsets()[0], &stencilTable->GetControlIndices()[0], &stencilTable->GetWeights()[0], &stencilTable->GetDuWeights()[0], &stencilTable->GetDvWeights()[0], &stencilTable->GetDuuWeights()[0], &stencilTable->GetDuvWeights()[0], &stencilTable->GetDvvWeights()[0], /*start = */ 0, /*end = */ stencilTable->GetNumStencils())
```

<a id="sym-1866055"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuEvaluator.h, строка 382 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalStencils(const float * src,BufferDescriptor const & srcDesc,float * dst,BufferDescriptor const & dstDesc,float * du,BufferDescriptor const & duDesc,float * dv,BufferDescriptor const & dvDesc,float * duu,BufferDescriptor const & duuDesc,float * duv,BufferDescriptor const & duvDesc,float * dvv,BufferDescriptor const & dvvDesc,const int * sizes,const int * offsets,const int * indices,const float * weights,const float * duWeights,const float * dvWeights,const float * duuWeights,const float * duvWeights,const float * dvvWeights,int start,int end)
```

Комментарий исходника

```
\brief Static eval stencils function with derivatives, which takes
raw CPU pointers for input and output.

@param src            Input primvar pointer. An offset of srcDesc
will be applied internally (i.e. the pointer
should not include the offset)

@param srcDesc        vertex buffer descriptor for the input buffer

@param dst            Output primvar pointer. An offset of dstDesc
will be applied internally.

@param dstDesc        vertex buffer descriptor for the output buffer

@param du             Output pointer derivative wrt u. An offset of
duDesc will be applied internally.

@param duDesc         vertex buffer descriptor for the duBuffer

@param dv             Output pointer derivative wrt v. An offset of
dvDesc will be applied internally.

@param dvDesc         vertex buffer descriptor for the dvBuffer

@param duu            Output pointer 2nd derivative wrt u. An offset of
duuDesc will be applied internally.

@param duuDesc        vertex buffer descriptor for the duuBuffer

@param duv            Output pointer 2nd derivative wrt u and v. An offset of
duvDesc will be applied internally.

@param duvDesc        vertex buffer descriptor for the duvBuffer

@param dvv            Output pointer 2nd derivative wrt v. An offset of
dvvDesc will be applied internally.

@param dvvDesc        vertex buffer descriptor for the dvvBuffer

@param sizes          pointer to the sizes buffer of the stencil table

@param offsets        pointer to the offsets buffer of the stencil table

@param indices        pointer to the indices buffer of the stencil table

@param weights        pointer to the weights buffer of the stencil table

@param duWeights      pointer to the du-weights buffer of the stencil table

@param dvWeights      pointer to the dv-weights buffer of the stencil table

@param duuWeights     pointer to the duu-weights buffer of the stencil table

@param duvWeights     pointer to the duv-weights buffer of the stencil table

@param dvvWeights     pointer to the dvv-weights buffer of the stencil table

@param start          start index of stencil table

@param end            end index of stencil table
```

<a id="sym-1866056"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuEvaluator.h, строка 437 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,CpuEvaluator const * instance=NULL,void * deviceContext=NULL)
```

AST · строки 437–456

```
446 Операция — (void)instance
447 Операция — (void)deviceContext
449 Возвращает EvalPatches(srcBuffer->BindCpuBuffer(), srcDesc, dstBuffer->BindCpuBuffer(), dstDesc, numPatchCoords, (const PatchCoord*)patchCoords->BindCpuBuffer(), patchTable->GetPatchArrayBuffer(), patchTable->GetPatchIndexBuffer(), patchTable->GetPatchParamBuffer())
```

<a id="sym-1866057"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuEvaluator.h, строка 500 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,CpuEvaluator const * instance=NULL,void * deviceContext=NULL)
```

AST · строки 500–528

```
511 Операция — (void)instance
512 Операция — (void)deviceContext
519 Возвращает EvalPatches(srcBuffer->BindCpuBuffer(), srcDesc, dstBuffer->BindCpuBuffer(), dstDesc, duBuffer->BindCpuBuffer(), duDesc, dvBuffer->BindCpuBuffer(), dvDesc, numPatchCoords, (const PatchCoord*)patchCoords->BindCpuBuffer(), patchTable->GetPatchArrayBuffer(), patchTable->GetPatchIndexBuffer(), patchTable->GetPatchParamBuffer())
```

<a id="sym-1866058"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuEvaluator.h, строка 590 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,CpuEvaluator const * instance=NULL,void * deviceContext=NULL)
```

AST · строки 590–624

```
604 Операция — (void)instance
605 Операция — (void)deviceContext
612 Возвращает EvalPatches(srcBuffer->BindCpuBuffer(), srcDesc, dstBuffer->BindCpuBuffer(), dstDesc, duBuffer->BindCpuBuffer(), duDesc, dvBuffer->BindCpuBuffer(), dvDesc, duuBuffer->BindCpuBuffer(), duuDesc, duvBuffer->BindCpuBuffer(), duvDesc, dvvBuffer->BindCpuBuffer(), dvvDesc, numPatchCoords, (const PatchCoord*)patchCoords->BindCpuBuffer(), patchTable->GetPatchArrayBuffer(), patchTable->GetPatchIndexBuffer(), patchTable->GetPatchParamBuffer())
```

<a id="sym-1866059"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuEvaluator.h, строка 653 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatches(const float * src,BufferDescriptor const & srcDesc,float * dst,BufferDescriptor const & dstDesc,int numPatchCoords,const PatchCoord * patchCoords,const PatchArray * patchArrays,const int * patchIndexBuffer,const PatchParam * patchParamBuffer)
```

Комментарий исходника

```
\brief Static limit eval function. It takes an array of PatchCoord
and evaluate limit values on given PatchTable.

@param src              Input primvar pointer. An offset of srcDesc
will be applied internally (i.e. the pointer
should not include the offset)

@param srcDesc          vertex buffer descriptor for the input buffer

@param dst              Output primvar pointer. An offset of dstDesc
will be applied internally.

@param dstDesc          vertex buffer descriptor for the output buffer

@param numPatchCoords   number of patchCoords.

@param patchCoords      array of locations to be evaluated.

@param patchArrays      an array of Osd::PatchArray struct
indexed by PatchCoord::arrayIndex

@param patchIndexBuffer an array of patch indices
indexed by PatchCoord::vertIndex

@param patchParamBuffer an array of Osd::PatchParam struct
indexed by PatchCoord::patchIndex
```

<a id="sym-1866060"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuEvaluator.h, строка 699 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatches(const float * src,BufferDescriptor const & srcDesc,float * dst,BufferDescriptor const & dstDesc,float * du,BufferDescriptor const & duDesc,float * dv,BufferDescriptor const & dvDesc,int numPatchCoords,PatchCoord const * patchCoords,PatchArray const * patchArrays,const int * patchIndexBuffer,PatchParam const * patchParamBuffer)
```

Комментарий исходника

```
\brief Static limit eval function. It takes an array of PatchCoord
and evaluate limit values on given PatchTable.

@param src              Input primvar pointer. An offset of srcDesc
will be applied internally (i.e. the pointer
should not include the offset)

@param srcDesc          vertex buffer descriptor for the input buffer

@param dst              Output primvar pointer. An offset of dstDesc
will be applied internally.

@param dstDesc          vertex buffer descriptor for the output buffer

@param du               Output pointer derivative wrt u. An offset of
duDesc will be applied internally.

@param duDesc           vertex buffer descriptor for the duBuffer

@param dv               Output pointer derivative wrt v. An offset of
dvDesc will be applied internally.

@param dvDesc           vertex buffer descriptor for the dvBuffer

@param numPatchCoords   number of patchCoords.

@param patchCoords      array of locations to be evaluated.

@param patchArrays      an array of Osd::PatchArray struct
indexed by PatchCoord::arrayIndex

@param patchIndexBuffer an array of patch indices
indexed by PatchCoord::vertIndex

@param patchParamBuffer an array of Osd::PatchParam struct
indexed by PatchCoord::patchIndex
```

<a id="sym-1866061"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuEvaluator.h, строка 762 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatches(const float * src,BufferDescriptor const & srcDesc,float * dst,BufferDescriptor const & dstDesc,float * du,BufferDescriptor const & duDesc,float * dv,BufferDescriptor const & dvDesc,float * duu,BufferDescriptor const & duuDesc,float * duv,BufferDescriptor const & duvDesc,float * dvv,BufferDescriptor const & dvvDesc,int numPatchCoords,PatchCoord const * patchCoords,PatchArray const * patchArrays,const int * patchIndexBuffer,PatchParam const * patchParamBuffer)
```

Комментарий исходника

```
\brief Static limit eval function. It takes an array of PatchCoord
and evaluate limit values on given PatchTable.

@param src              Input primvar pointer. An offset of srcDesc
will be applied internally (i.e. the pointer
should not include the offset)

@param srcDesc          vertex buffer descriptor for the input buffer

@param dst              Output primvar pointer. An offset of dstDesc
will be applied internally.

@param dstDesc          vertex buffer descriptor for the output buffer

@param du               Output pointer derivative wrt u. An offset of
duDesc will be applied internally.

@param duDesc           vertex buffer descriptor for the duBuffer

@param dv               Output pointer derivative wrt v. An offset of
dvDesc will be applied internally.

@param dvDesc           vertex buffer descriptor for the dvBuffer

@param duu              Output pointer 2nd derivative wrt u. An offset of
duuDesc will be applied internally.

@param duuDesc          vertex buffer descriptor for the duuBuffer

@param duv              Output pointer 2nd derivative wrt u and v. An offset of
duvDesc will be applied internally.

@param duvDesc          vertex buffer descriptor for the duvBuffer

@param dvv              Output pointer 2nd derivative wrt v. An offset of
dvvDesc will be applied internally.

@param dvvDesc          vertex buffer descriptor for the dvvBuffer

@param numPatchCoords   number of patchCoords.

@param patchCoords      array of locations to be evaluated.

@param patchArrays      an array of Osd::PatchArray struct
indexed by PatchCoord::arrayIndex

@param patchIndexBuffer an array of patch indices
indexed by PatchCoord::vertIndex

@param patchParamBuffer an array of Osd::PatchParam struct
indexed by PatchCoord::patchIndex
```

<a id="sym-1866062"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuEvaluator.h, строка 806 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,CpuEvaluator const * instance=NULL,void * deviceContext=NULL)
```

AST · строки 806–825

```
815 Операция — (void)instance
816 Операция — (void)deviceContext
818 Возвращает EvalPatches(srcBuffer->BindCpuBuffer(), srcDesc, dstBuffer->BindCpuBuffer(), dstDesc, numPatchCoords, (const PatchCoord*)patchCoords->BindCpuBuffer(), patchTable->GetVaryingPatchArrayBuffer(), patchTable->GetVaryingPatchIndexBuffer(), patchTable->GetPatchParamBuffer())
```

<a id="sym-1866063"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuEvaluator.h, строка 869 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,CpuEvaluator const * instance=NULL,void * deviceContext=NULL)
```

AST · строки 869–892

```
880 Операция — (void)instance
881 Операция — (void)deviceContext
883 Возвращает EvalPatches(srcBuffer->BindCpuBuffer(), srcDesc, dstBuffer->BindCpuBuffer(), dstDesc, duBuffer->BindCpuBuffer(), duDesc, dvBuffer->BindCpuBuffer(), dvDesc, numPatchCoords, (const PatchCoord*)patchCoords->BindCpuBuffer(), patchTable->GetVaryingPatchArrayBuffer(), patchTable->GetVaryingPatchIndexBuffer(), patchTable->GetPatchParamBuffer())
```

<a id="sym-1866064"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuEvaluator.h, строка 954 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,CpuEvaluator const * instance=NULL,void * deviceContext=NULL)
```

AST · строки 954–983

```
968 Операция — (void)instance
969 Операция — (void)deviceContext
971 Возвращает EvalPatches(srcBuffer->BindCpuBuffer(), srcDesc, dstBuffer->BindCpuBuffer(), dstDesc, duBuffer->BindCpuBuffer(), duDesc, dvBuffer->BindCpuBuffer(), dvDesc, duuBuffer->BindCpuBuffer(), duuDesc, duvBuffer->BindCpuBuffer(), duvDesc, dvvBuffer->BindCpuBuffer(), dvvDesc, numPatchCoords, (const PatchCoord*)patchCoords->BindCpuBuffer(), patchTable->GetVaryingPatchArrayBuffer(), patchTable->GetVaryingPatchIndexBuffer(), patchTable->GetPatchParamBuffer())
```

<a id="sym-1866065"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuEvaluator.h, строка 1017 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel,CpuEvaluator const * instance=NULL,void * deviceContext=NULL)
```

AST · строки 1017–1037

```
1027 Операция — (void)instance
1028 Операция — (void)deviceContext
1030 Возвращает EvalPatches(srcBuffer->BindCpuBuffer(), srcDesc, dstBuffer->BindCpuBuffer(), dstDesc, numPatchCoords, (const PatchCoord*)patchCoords->BindCpuBuffer(), patchTable->GetFVarPatchArrayBuffer(fvarChannel), patchTable->GetFVarPatchIndexBuffer(fvarChannel), patchTable->GetFVarPatchParamBuffer(fvarChannel))
```

<a id="sym-1866066"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuEvaluator.h, строка 1083 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel,CpuEvaluator const * instance=NULL,void * deviceContext=NULL)
```

AST · строки 1083–1107

```
1095 Операция — (void)instance
1096 Операция — (void)deviceContext
1098 Возвращает EvalPatches(srcBuffer->BindCpuBuffer(), srcDesc, dstBuffer->BindCpuBuffer(), dstDesc, duBuffer->BindCpuBuffer(), duDesc, dvBuffer->BindCpuBuffer(), dvDesc, numPatchCoords, (const PatchCoord*)patchCoords->BindCpuBuffer(), patchTable->GetFVarPatchArrayBuffer(fvarChannel), patchTable->GetFVarPatchIndexBuffer(fvarChannel), patchTable->GetFVarPatchParamBuffer(fvarChannel))
```

<a id="sym-1866067"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuEvaluator.h, строка 1171 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel,CpuEvaluator const * instance=NULL,void * deviceContext=NULL)
```

AST · строки 1171–1201

```
1186 Операция — (void)instance
1187 Операция — (void)deviceContext
1189 Возвращает EvalPatches(srcBuffer->BindCpuBuffer(), srcDesc, dstBuffer->BindCpuBuffer(), dstDesc, duBuffer->BindCpuBuffer(), duDesc, dvBuffer->BindCpuBuffer(), dvDesc, duuBuffer->BindCpuBuffer(), duuDesc, duvBuffer->BindCpuBuffer(), duvDesc, dvvBuffer->BindCpuBuffer(), dvvDesc, numPatchCoords, (const PatchCoord*)patchCoords->BindCpuBuffer(), patchTable->GetFVarPatchArrayBuffer(fvarChannel), patchTable->GetFVarPatchIndexBuffer(fvarChannel), patchTable->GetFVarPatchParamBuffer(fvarChannel))
```

<a id="sym-1866068"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::Synchronize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuEvaluator.h, строка 1210 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuEvaluator::Synchronize(void *)
```

AST · строки 1210–1212

```
1210 Пустое тело функции.
```

<a id="sym-1866069"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuGLVertexBuffer::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuGLVertexBuffer.h, строка 34 · prototype

```
CpuGLVertexBuffer * OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuGLVertexBuffer::Create(int numElements,int numVertices,void * deviceContext=NULL)
```

Комментарий исходника

```
Creator. Returns NULL if error.
```

<a id="sym-1866070"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuGLVertexBuffer::~CpuGLVertexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuGLVertexBuffer.h, строка 38 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuGLVertexBuffer::~CpuGLVertexBuffer()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1866071"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuGLVertexBuffer::UpdateData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuGLVertexBuffer.h, строка 42 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuGLVertexBuffer::UpdateData(const float * src,int startVertex,int numVertices,void * deviceContext=NULL)
```

Комментарий исходника

```
This method is meant to be used in client code in order to provide
coarse vertices data to Osd.
```

<a id="sym-1866072"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuGLVertexBuffer::GetNumElements

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuGLVertexBuffer.h, строка 46 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuGLVertexBuffer::GetNumElements() const
```

Комментарий исходника

```
Returns how many elements defined in this vertex buffer.
```

<a id="sym-1866073"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuGLVertexBuffer::GetNumVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuGLVertexBuffer.h, строка 49 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuGLVertexBuffer::GetNumVertices() const
```

Комментарий исходника

```
Returns how many vertices allocated in this vertex buffer.
```

<a id="sym-1866074"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuGLVertexBuffer::BindCpuBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuGLVertexBuffer.h, строка 53 · prototype

```
float * OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuGLVertexBuffer::BindCpuBuffer()
```

Комментарий исходника

```
Returns cpu memory. GL buffer will be mapped to cpu address
if necessary.
```

<a id="sym-1866075"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuGLVertexBuffer::BindVBO

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuGLVertexBuffer.h, строка 57 · prototype

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuGLVertexBuffer::BindVBO(void * deviceContext=NULL)
```

Комментарий исходника

```
Returns the name of GL buffer object. If the buffer is mapped
to cpu address, it will be unmapped back to GL.
```

<a id="sym-1866076"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuGLVertexBuffer::CpuGLVertexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuGLVertexBuffer.h, строка 61 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuGLVertexBuffer::CpuGLVertexBuffer(int numElements,int numVertices)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1866077"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuGLVertexBuffer::allocate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuGLVertexBuffer.h, строка 64 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuGLVertexBuffer::allocate()
```

Комментарий исходника

```
Allocates VBO for this buffer. Returns true if success.
```

<a id="sym-1866078"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuPatchTable.h, строка 44 · function

```
CpuPatchTable * OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::Create(const Far::PatchTable * patchTable,void * deviceContext=NULL)
```

AST · строки 44–48

```
46 Операция — (void)deviceContext
47 Возвращает new CpuPatchTable(patchTable)
```

<a id="sym-1866079"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::CpuPatchTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuPatchTable.h, строка 50 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::CpuPatchTable(const Far::PatchTable * patchTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866080"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::~CpuPatchTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuPatchTable.h, строка 51 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::~CpuPatchTable()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1866081"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetPatchArrayBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuPatchTable.h, строка 53 · function

```
const PatchArray * OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetPatchArrayBuffer() const
```

AST · строки 53–55

```
54 Возвращает &_patchArrays[0]
```

<a id="sym-1866082"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetPatchIndexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuPatchTable.h, строка 56 · function

```
const int * OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetPatchIndexBuffer() const
```

AST · строки 56–58

```
57 Возвращает &_indexBuffer[0]
```

<a id="sym-1866083"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetPatchParamBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuPatchTable.h, строка 59 · function

```
const PatchParam * OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetPatchParamBuffer() const
```

AST · строки 59–61

```
60 Возвращает &_patchParamBuffer[0]
```

<a id="sym-1866084"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetNumPatchArrays

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuPatchTable.h, строка 63 · function

```
size_t OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetNumPatchArrays() const
```

Возвращает результат _patchArrays.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–65

```
64 Возвращает _patchArrays.size()
```

<a id="sym-1866085"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetPatchIndexSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuPatchTable.h, строка 66 · function

```
size_t OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetPatchIndexSize() const
```

Возвращает результат _indexBuffer.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–68

```
67 Возвращает _indexBuffer.size()
```

<a id="sym-1866086"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetPatchParamSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuPatchTable.h, строка 69 · function

```
size_t OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetPatchParamSize() const
```

Возвращает результат _patchParamBuffer.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–71

```
70 Возвращает _patchParamBuffer.size()
```

<a id="sym-1866087"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetVaryingPatchArrayBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuPatchTable.h, строка 73 · function

```
const PatchArray * OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetVaryingPatchArrayBuffer() const
```

AST · строки 73–78

```
74 Если (_varyingPatchArrays.empty())
75   Возвращает NULL
77 Возвращает &_varyingPatchArrays[0]
```

<a id="sym-1866088"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetVaryingPatchIndexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuPatchTable.h, строка 79 · function

```
const int * OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetVaryingPatchIndexBuffer() const
```

AST · строки 79–84

```
80 Если (_varyingIndexBuffer.empty())
81   Возвращает NULL
83 Возвращает &_varyingIndexBuffer[0]
```

<a id="sym-1866089"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetVaryingPatchIndexSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuPatchTable.h, строка 85 · function

```
size_t OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetVaryingPatchIndexSize() const
```

Возвращает результат _varyingIndexBuffer.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–87

```
86 Возвращает _varyingIndexBuffer.size()
```

<a id="sym-1866090"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetNumFVarChannels

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuPatchTable.h, строка 89 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetNumFVarChannels() const
```

AST · строки 89–91

```
90 Возвращает (int)_fvarPatchArrays.size()
```

<a id="sym-1866091"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetFVarPatchArrayBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuPatchTable.h, строка 92 · function

```
const PatchArray * OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetFVarPatchArrayBuffer(int fvarChannel=0) const
```

AST · строки 92–94

```
93 Возвращает &_fvarPatchArrays[fvarChannel][0]
```

<a id="sym-1866092"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetFVarPatchIndexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuPatchTable.h, строка 95 · function

```
const int * OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetFVarPatchIndexBuffer(int fvarChannel=0) const
```

AST · строки 95–97

```
96 Возвращает &_fvarIndexBuffers[fvarChannel][0]
```

<a id="sym-1866093"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetFVarPatchIndexSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuPatchTable.h, строка 98 · function

```
size_t OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetFVarPatchIndexSize(int fvarChannel=0) const
```

AST · строки 98–100

```
99 Возвращает _fvarIndexBuffers[fvarChannel].size()
```

<a id="sym-1866094"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetFVarPatchParamBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuPatchTable.h, строка 101 · function

```
const PatchParam * OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetFVarPatchParamBuffer(int fvarChannel=0) const
```

AST · строки 101–103

```
102 Возвращает &_fvarParamBuffers[fvarChannel][0]
```

<a id="sym-1866095"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetFVarPatchParamSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuPatchTable.h, строка 104 · function

```
size_t OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuPatchTable::GetFVarPatchParamSize(int fvarChannel=0) const
```

AST · строки 104–106

```
105 Возвращает _fvarParamBuffers[fvarChannel].size()
```

<a id="sym-1866096"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuVertexBuffer::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuVertexBuffer.h, строка 28 · prototype

```
CpuVertexBuffer * OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuVertexBuffer::Create(int numElements,int numVertices,void * deviceContext=NULL)
```

Комментарий исходника

```
Creator. Returns NULL if error.
```

<a id="sym-1866097"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuVertexBuffer::~CpuVertexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuVertexBuffer.h, строка 32 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuVertexBuffer::~CpuVertexBuffer()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1866098"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuVertexBuffer::UpdateData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuVertexBuffer.h, строка 36 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuVertexBuffer::UpdateData(const float * src,int startVertex,int numVertices,void * deviceContext=NULL)
```

Комментарий исходника

```
This method is meant to be used in client code in order to provide
coarse vertices data to Osd.
```

<a id="sym-1866099"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuVertexBuffer::GetNumElements

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuVertexBuffer.h, строка 40 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuVertexBuffer::GetNumElements() const
```

Комментарий исходника

```
Returns how many elements defined in this vertex buffer.
```

<a id="sym-1866100"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuVertexBuffer::GetNumVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuVertexBuffer.h, строка 43 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuVertexBuffer::GetNumVertices() const
```

Комментарий исходника

```
Returns how many vertices allocated in this vertex buffer.
```

<a id="sym-1866101"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuVertexBuffer::BindCpuBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuVertexBuffer.h, строка 46 · prototype

```
float * OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuVertexBuffer::BindCpuBuffer()
```

Комментарий исходника

```
Returns the address of CPU buffer
```

<a id="sym-1866102"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuVertexBuffer::CpuVertexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/cpuVertexBuffer.h, строка 50 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::CpuVertexBuffer::CpuVertexBuffer(int numElements,int numVertices)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1866103"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 37 · function

```
GLStencilTableSSBO * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::Create(Far::StencilTable const * stencilTable,void * deviceContext=NULL)
```

AST · строки 37–41

```
39 Операция — (void)deviceContext
40 Возвращает new GLStencilTableSSBO(stencilTable)
```

<a id="sym-1866104"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 42 · function

```
GLStencilTableSSBO * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::Create(Far::LimitStencilTable const * limitStencilTable,void * deviceContext=NULL)
```

AST · строки 42–47

```
45 Операция — (void)deviceContext
46 Возвращает new GLStencilTableSSBO(limitStencilTable)
```

<a id="sym-1866105"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GLStencilTableSSBO

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 49 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GLStencilTableSSBO(Far::StencilTable const * stencilTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866106"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GLStencilTableSSBO

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 50 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GLStencilTableSSBO(Far::LimitStencilTable const * limitStencilTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866107"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::~GLStencilTableSSBO

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 51 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::~GLStencilTableSSBO()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866108"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GetSizesBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 54 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GetSizesBuffer() const
```

AST · строки 54–54

```
54 Возвращает _sizes
```

<a id="sym-1866109"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GetOffsetsBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 55 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GetOffsetsBuffer() const
```

AST · строки 55–55

```
55 Возвращает _offsets
```

<a id="sym-1866110"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GetIndicesBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 56 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GetIndicesBuffer() const
```

AST · строки 56–56

```
56 Возвращает _indices
```

<a id="sym-1866111"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GetWeightsBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 57 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GetWeightsBuffer() const
```

AST · строки 57–57

```
57 Возвращает _weights
```

<a id="sym-1866112"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GetDuWeightsBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 58 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GetDuWeightsBuffer() const
```

AST · строки 58–58

```
58 Возвращает _duWeights
```

<a id="sym-1866113"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GetDvWeightsBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 59 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GetDvWeightsBuffer() const
```

AST · строки 59–59

```
59 Возвращает _dvWeights
```

<a id="sym-1866114"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GetDuuWeightsBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 60 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GetDuuWeightsBuffer() const
```

AST · строки 60–60

```
60 Возвращает _duuWeights
```

<a id="sym-1866115"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GetDuvWeightsBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 61 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GetDuvWeightsBuffer() const
```

AST · строки 61–61

```
61 Возвращает _duvWeights
```

<a id="sym-1866116"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GetDvvWeightsBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 62 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GetDvvWeightsBuffer() const
```

AST · строки 62–62

```
62 Возвращает _dvvWeights
```

<a id="sym-1866117"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GetNumStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 63 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableSSBO::GetNumStencils() const
```

AST · строки 63–63

```
63 Возвращает _numStencils
```

<a id="sym-1866118"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 85 · function

```
GLComputeEvaluator * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::Create(BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc,BufferDescriptor const & dvDesc,void * deviceContext=NULL)
```

AST · строки 85–95

```
90 Возвращает Create(srcDesc, dstDesc, duDesc, dvDesc, BufferDescriptor(), BufferDescriptor(), BufferDescriptor(), deviceContext)
```

<a id="sym-1866119"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 97 · function

```
GLComputeEvaluator * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::Create(BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc,BufferDescriptor const & dvDesc,BufferDescriptor const & duuDesc,BufferDescriptor const & duvDesc,BufferDescriptor const & dvvDesc,void * deviceContext=NULL)
```

AST · строки 97–112

```
105 Операция — (void)deviceContext
106 Объявляет — GLComputeEvaluator *instance = new GLComputeEvaluator();
107 Если (instance->Compile(srcDesc, dstDesc, duDesc, dvDesc, duuDesc, duvDesc, dvvDesc))
109   Возвращает instance
110 Операция — delete instance
111 Возвращает NULL
```

<a id="sym-1866120"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::GLComputeEvaluator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 115 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::GLComputeEvaluator()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1866121"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::~GLComputeEvaluator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 118 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::~GLComputeEvaluator()
```

Комментарий исходника

```
Destructor. note that the GL context must be made current.
```

<a id="sym-1866122"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 154 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,STENCIL_TABLE const * stencilTable,GLComputeEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 154–180

```
161 Если (instance)
162   Возвращает instance->EvalStencils(srcBuffer, srcDesc, dstBuffer, dstDesc, stencilTable)
165 Иначе
167   Операция — (void)deviceContext
168   Записывает в instance значение Create(srcDesc, dstDesc, BufferDescriptor(), BufferDescriptor())
171   Если (instance)
172     Объявляет — bool r = instance->EvalStencils(srcBuffer, srcDesc, dstBuffer, dstDesc, stencilTable);
175     Операция — delete instance
176     Возвращает r
178   Возвращает false
```

<a id="sym-1866123"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 222 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,STENCIL_TABLE const * stencilTable,GLComputeEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 222–252

```
231 Если (instance)
232   Возвращает instance->EvalStencils(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, stencilTable)
237 Иначе
239   Операция — (void)deviceContext
240   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc)
241   Если (instance)
242     Объявляет — bool r = instance->EvalStencils(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, stencilTable);
247     Операция — delete instance
248     Возвращает r
250   Возвращает false
```

<a id="sym-1866124"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 312 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,STENCIL_TABLE const * stencilTable,GLComputeEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 312–352

```
324 Если (instance)
325   Возвращает instance->EvalStencils(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, stencilTable)
333 Иначе
335   Операция — (void)deviceContext
336   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc, duuDesc, duvDesc, dvvDesc)
338   Если (instance)
339     Объявляет — bool r = instance->EvalStencils(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, stencilTable);
347     Операция — delete instance
348     Возвращает r
350   Возвращает false
```

<a id="sym-1866125"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 372 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,STENCIL_TABLE const * stencilTable) const
```

AST · строки 372–388

```
376 Возвращает EvalStencils(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, 0, BufferDescriptor(), 0, BufferDescriptor(), stencilTable->GetSizesBuffer(), stencilTable->GetOffsetsBuffer(), stencilTable->GetIndicesBuffer(), stencilTable->GetWeightsBuffer(), 0, 0, /* start = */ 0, /* end = */ stencilTable->GetNumStencils())
```

<a id="sym-1866126"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 420 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,STENCIL_TABLE const * stencilTable) const
```

AST · строки 420–438

```
426 Возвращает EvalStencils(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, duBuffer->BindVBO(), duDesc, dvBuffer->BindVBO(), dvDesc, stencilTable->GetSizesBuffer(), stencilTable->GetOffsetsBuffer(), stencilTable->GetIndicesBuffer(), stencilTable->GetWeightsBuffer(), stencilTable->GetDuWeightsBuffer(), stencilTable->GetDvWeightsBuffer(), /* start = */ 0, /* end = */ stencilTable->GetNumStencils())
```

<a id="sym-1866127"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 488 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,STENCIL_TABLE const * stencilTable) const
```

AST · строки 488–515

```
497 Возвращает EvalStencils(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, duBuffer->BindVBO(), duDesc, dvBuffer->BindVBO(), dvDesc, duuBuffer->BindVBO(), duuDesc, duvBuffer->BindVBO(), duvDesc, dvvBuffer->BindVBO(), dvvDesc, stencilTable->GetSizesBuffer(), stencilTable->GetOffsetsBuffer(), stencilTable->GetIndicesBuffer(), stencilTable->GetWeightsBuffer(), stencilTable->GetDuWeightsBuffer(), stencilTable->GetDvWeightsBuffer(), stencilTable->GetDuuWeightsBuffer(), stencilTable->GetDuvWeightsBuffer(), stencilTable->GetDvvWeightsBuffer(), /* start = */ 0, /* end = */ stencilTable->GetNumStencils())
```

<a id="sym-1866128"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 552 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalStencils(ID srcBuffer,BufferDescriptor const & srcDesc,ID dstBuffer,BufferDescriptor const & dstDesc,ID duBuffer,BufferDescriptor const & duDesc,ID dvBuffer,BufferDescriptor const & dvDesc,ID sizesBuffer,ID offsetsBuffer,ID indicesBuffer,ID weightsBuffer,ID duWeightsBuffer,ID dvWeightsBuffer,int start,int end) const
```

Комментарий исходника

```
\brief Dispatch the GLSL compute kernel on GPU asynchronously
returns false if the kernel hasn't been compiled yet.

@param srcBuffer        GL buffer of input primvar source data

@param srcDesc          vertex buffer descriptor for the srcBuffer

@param dstBuffer        GL buffer of output primvar destination data

@param dstDesc          vertex buffer descriptor for the dstBuffer

@param duBuffer         GL buffer of output derivative wrt u

@param duDesc           vertex buffer descriptor for the duBuffer

@param dvBuffer         GL buffer of output derivative wrt v

@param dvDesc           vertex buffer descriptor for the dvBuffer

@param sizesBuffer      GL buffer of the sizes in the stencil table

@param offsetsBuffer    GL buffer of the offsets in the stencil table

@param indicesBuffer    GL buffer of the indices in the stencil table

@param weightsBuffer    GL buffer of the weights in the stencil table

@param duWeightsBuffer  GL buffer of the du weights in the stencil table

@param dvWeightsBuffer  GL buffer of the dv weights in the stencil table

@param start            start index of stencil table

@param end              end index of stencil table
```

<a id="sym-1866129"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 618 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalStencils(ID srcBuffer,BufferDescriptor const & srcDesc,ID dstBuffer,BufferDescriptor const & dstDesc,ID duBuffer,BufferDescriptor const & duDesc,ID dvBuffer,BufferDescriptor const & dvDesc,ID duuBuffer,BufferDescriptor const & duuDesc,ID duvBuffer,BufferDescriptor const & duvDesc,ID dvvBuffer,BufferDescriptor const & dvvDesc,ID sizesBuffer,ID offsetsBuffer,ID indicesBuffer,ID weightsBuffer,ID duWeightsBuffer,ID dvWeightsBuffer,ID duuWeightsBuffer,ID duvWeightsBuffer,ID dvvWeightsBuffer,int start,int end) const
```

Комментарий исходника

```
\brief Dispatch the GLSL compute kernel on GPU asynchronously
returns false if the kernel hasn't been compiled yet.

@param srcBuffer        GL buffer of input primvar source data

@param srcDesc          vertex buffer descriptor for the srcBuffer

@param dstBuffer        GL buffer of output primvar destination data

@param dstDesc          vertex buffer descriptor for the dstBuffer

@param duBuffer         GL buffer of output derivative wrt u

@param duDesc           vertex buffer descriptor for the duBuffer

@param dvBuffer         GL buffer of output derivative wrt v

@param dvDesc           vertex buffer descriptor for the dvBuffer

@param duuBuffer        GL buffer of output 2nd derivative wrt u

@param duuDesc          vertex buffer descriptor for the duuBuffer

@param duvBuffer        GL buffer of output 2nd derivative wrt u and v

@param duvDesc          vertex buffer descriptor for the duvBuffer

@param dvvBuffer        GL buffer of output 2nd derivative wrt v

@param dvvDesc          vertex buffer descriptor for the dvvBuffer

@param sizesBuffer      GL buffer of the sizes in the stencil table

@param offsetsBuffer    GL buffer of the offsets in the stencil table

@param indicesBuffer    GL buffer of the indices in the stencil table

@param weightsBuffer    GL buffer of the weights in the stencil table

@param duWeightsBuffer  GL buffer of the du weights in the stencil table

@param dvWeightsBuffer  GL buffer of the dv weights in the stencil table

@param duuWeightsBuffer GL buffer of the duu weights in the stencil table

@param duvWeightsBuffer GL buffer of the duv weights in the stencil table

@param dvvWeightsBuffer GL buffer of the dvv weights in the stencil table

@param start            start index of stencil table

@param end              end index of stencil table
```

<a id="sym-1866130"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 677 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,GLComputeEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 677–707

```
686 Если (instance)
687   Возвращает instance->EvalPatches(srcBuffer, srcDesc, dstBuffer, dstDesc, numPatchCoords, patchCoords, patchTable)
691 Иначе
693   Операция — (void)deviceContext
694   Записывает в instance значение Create(srcDesc, dstDesc, BufferDescriptor(), BufferDescriptor())
697   Если (instance)
698     Объявляет — bool r = instance->EvalPatches(srcBuffer, srcDesc, dstBuffer, dstDesc, numPatchCoords, patchCoords, patchTable);
702     Операция — delete instance
703     Возвращает r
705   Возвращает false
```

<a id="sym-1866131"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 755 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,GLComputeEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 755–790

```
766 Если (instance)
767   Возвращает instance->EvalPatches(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, numPatchCoords, patchCoords, patchTable)
773 Иначе
775   Операция — (void)deviceContext
776   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc)
778   Если (instance)
779     Объявляет — bool r = instance->EvalPatches(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, numPatchCoords, patchCoords, patchTable);
785     Операция — delete instance
786     Возвращает r
788   Возвращает false
```

<a id="sym-1866132"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 856 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,GLComputeEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 856–901

```
870 Если (instance)
871   Возвращает instance->EvalPatches(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, numPatchCoords, patchCoords, patchTable)
880 Иначе
882   Операция — (void)deviceContext
883   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc, duuDesc, duvDesc, dvvDesc)
886   Если (instance)
887     Объявляет — bool r = instance->EvalPatches(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, numPatchCoords, patchCoords, patchTable);
896     Операция — delete instance
897     Возвращает r
899   Возвращает false
```

<a id="sym-1866133"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 929 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable) const
```

AST · строки 929–945

```
936 Возвращает EvalPatches(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, 0, BufferDescriptor(), 0, BufferDescriptor(), numPatchCoords, patchCoords->BindVBO(), patchTable->GetPatchArrays(), patchTable->GetPatchIndexBuffer(), patchTable->GetPatchParamBuffer())
```

<a id="sym-1866134"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 983 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable) const
```

AST · строки 983–1001

```
992 Возвращает EvalPatches(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, duBuffer->BindVBO(), duDesc, dvBuffer->BindVBO(), dvDesc, numPatchCoords, patchCoords->BindVBO(), patchTable->GetPatchArrays(), patchTable->GetPatchIndexBuffer(), patchTable->GetPatchParamBuffer())
```

<a id="sym-1866135"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 1057 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable) const
```

AST · строки 1057–1081

```
1069 Возвращает EvalPatches(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, duBuffer->BindVBO(), duDesc, dvBuffer->BindVBO(), dvDesc, duuBuffer->BindVBO(), duuDesc, duvBuffer->BindVBO(), duvDesc, dvvBuffer->BindVBO(), dvvDesc, numPatchCoords, patchCoords->BindVBO(), patchTable->GetPatchArrays(), patchTable->GetPatchIndexBuffer(), patchTable->GetPatchParamBuffer())
```

<a id="sym-1866136"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 1083 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatches(ID srcBuffer,BufferDescriptor const & srcDesc,ID dstBuffer,BufferDescriptor const & dstDesc,ID duBuffer,BufferDescriptor const & duDesc,ID dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,ID patchCoordsBuffer,const PatchArrayVector & patchArrays,ID patchIndexBuffer,ID patchParamsBuffer) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1207](symbols-1867.md#sym-1866139) · [строка 1350](symbols-1867.md#sym-1866141) · [строка 1542](symbols-1867.md#sym-1866143) · [строка 1663](symbols-1867.md#sym-1866145)

<a id="sym-1866137"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 1093 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatches(ID srcBuffer,BufferDescriptor const & srcDesc,ID dstBuffer,BufferDescriptor const & dstDesc,ID duBuffer,BufferDescriptor const & duDesc,ID dvBuffer,BufferDescriptor const & dvDesc,ID duuBuffer,BufferDescriptor const & duuDesc,ID duvBuffer,BufferDescriptor const & duvDesc,ID dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,ID patchCoordsBuffer,const PatchArrayVector & patchArrays,ID patchIndexBuffer,ID patchParamsBuffer) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1207](symbols-1867.md#sym-1866139) · [строка 1350](symbols-1867.md#sym-1866141) · [строка 1542](symbols-1867.md#sym-1866143) · [строка 1663](symbols-1867.md#sym-1866145)

<a id="sym-1866138"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 1140 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,GLComputeEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 1140–1172

```
1149 Если (instance)
1150   Возвращает instance->EvalPatchesVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, numPatchCoords, patchCoords, patchTable)
1155 Иначе
1157   Операция — (void)deviceContext
1158   Записывает в instance значение Create(srcDesc, dstDesc, BufferDescriptor(), BufferDescriptor())
1161   Если (instance)
1162     Объявляет — bool r = instance->EvalPatchesVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, numPatchCoords, patchCoords, patchTable);
1167     Операция — delete instance
1168     Возвращает r
1170   Возвращает false
```

<a id="sym-1866139"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 1200 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable) const
```

AST · строки 1200–1216

```
1207 Возвращает EvalPatches(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, 0, BufferDescriptor(), 0, BufferDescriptor(), numPatchCoords, patchCoords->BindVBO(), patchTable->GetVaryingPatchArrays(), patchTable->GetVaryingPatchIndexBuffer(), patchTable->GetPatchParamBuffer())
```

<a id="sym-1866140"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 1264 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,GLComputeEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 1264–1301

```
1275 Если (instance)
1276   Возвращает instance->EvalPatchesVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, numPatchCoords, patchCoords, patchTable)
1283 Иначе
1285   Операция — (void)deviceContext
1286   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc)
1288   Если (instance)
1289     Объявляет — bool r = instance->EvalPatchesVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, numPatchCoords, patchCoords, patchTable);
1296     Операция — delete instance
1297     Возвращает r
1299   Возвращает false
```

<a id="sym-1866141"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 1341 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable) const
```

AST · строки 1341–1359

```
1350 Возвращает EvalPatches(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, duBuffer->BindVBO(), duDesc, dvBuffer->BindVBO(), dvDesc, numPatchCoords, patchCoords->BindVBO(), patchTable->GetVaryingPatchArrays(), patchTable->GetVaryingPatchIndexBuffer(), patchTable->GetPatchParamBuffer())
```

<a id="sym-1866142"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 1425 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,GLComputeEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 1425–1472

```
1439 Если (instance)
1440   Возвращает instance->EvalPatchesVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, numPatchCoords, patchCoords, patchTable)
1450 Иначе
1452   Операция — (void)deviceContext
1453   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc, duuDesc, duvDesc, dvvDesc)
1456   Если (instance)
1457     Объявляет — bool r = instance->EvalPatchesVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, numPatchCoords, patchCoords, patchTable);
1467     Операция — delete instance
1468     Возвращает r
1470   Возвращает false
```

<a id="sym-1866143"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 1530 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable) const
```

AST · строки 1530–1554

```
1542 Возвращает EvalPatches(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, duBuffer->BindVBO(), duDesc, dvBuffer->BindVBO(), dvDesc, duuBuffer->BindVBO(), duuDesc, duvBuffer->BindVBO(), duvDesc, dvvBuffer->BindVBO(), dvvDesc, numPatchCoords, patchCoords->BindVBO(), patchTable->GetVaryingPatchArrays(), patchTable->GetVaryingPatchIndexBuffer(), patchTable->GetPatchParamBuffer())
```

<a id="sym-1866144"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 1592 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel,GLComputeEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 1592–1625

```
1602 Если (instance)
1603   Возвращает instance->EvalPatchesFaceVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, numPatchCoords, patchCoords, patchTable, fvarChannel)
1608 Иначе
1610   Операция — (void)deviceContext
1611   Записывает в instance значение Create(srcDesc, dstDesc, BufferDescriptor(), BufferDescriptor())
1614   Если (instance)
1615     Объявляет — bool r = instance->EvalPatchesFaceVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, numPatchCoords, patchCoords, patchTable, fvarChannel);
1620     Операция — delete instance
1621     Возвращает r
1623   Возвращает false
```

<a id="sym-1866145"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 1655 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel=0) const
```

AST · строки 1655–1672

```
1663 Возвращает EvalPatches(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, 0, BufferDescriptor(), 0, BufferDescriptor(), numPatchCoords, patchCoords->BindVBO(), patchTable->GetFVarPatchArrays(fvarChannel), patchTable->GetFVarPatchIndexBuffer(fvarChannel), patchTable->GetFVarPatchParamBuffer(fvarChannel))
```

<a id="sym-1866146"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 1722 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel,GLComputeEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 1722–1760

```
1734 Если (instance)
1735   Возвращает instance->EvalPatchesFaceVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, numPatchCoords, patchCoords, patchTable, fvarChannel)
1742 Иначе
1744   Операция — (void)deviceContext
1745   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc)
1747   Если (instance)
1748     Объявляет — bool r = instance->EvalPatchesFaceVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, numPatchCoords, patchCoords, patchTable, fvarChannel);
1755     Операция — delete instance
1756     Возвращает r
1758   Возвращает false
```

<a id="sym-1866147"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 1802 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel=0) const
```

AST · строки 1802–1821

```
1812 Возвращает EvalPatches(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, duBuffer->BindVBO(), duDesc, dvBuffer->BindVBO(), dvDesc, numPatchCoords, patchCoords->BindVBO(), patchTable->GetFVarPatchArrays(fvarChannel), patchTable->GetFVarPatchIndexBuffer(fvarChannel), patchTable->GetFVarPatchParamBuffer(fvarChannel))
```

<a id="sym-1866148"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 1889 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel,GLComputeEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 1889–1937

```
1904 Если (instance)
1905   Возвращает instance->EvalPatchesFaceVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, numPatchCoords, patchCoords, patchTable, fvarChannel)
1915 Иначе
1917   Операция — (void)deviceContext
1918   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc, duuDesc, duvDesc, dvvDesc)
1921   Если (instance)
1922     Объявляет — bool r = instance->EvalPatchesFaceVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, numPatchCoords, patchCoords, patchTable, fvarChannel);
1932     Операция — delete instance
1933     Возвращает r
1935   Возвращает false
```

<a id="sym-1866149"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 1997 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel=0) const
```

AST · строки 1997–2022

```
2010 Возвращает EvalPatches(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, duBuffer->BindVBO(), duDesc, dvBuffer->BindVBO(), dvDesc, duuBuffer->BindVBO(), duuDesc, duvBuffer->BindVBO(), duvDesc, dvvBuffer->BindVBO(), dvvDesc, numPatchCoords, patchCoords->BindVBO(), patchTable->GetFVarPatchArrays(fvarChannel), patchTable->GetFVarPatchIndexBuffer(fvarChannel), patchTable->GetFVarPatchParamBuffer(fvarChannel))
```

<a id="sym-1866150"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::Compile

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 2032 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::Compile(BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc=BufferDescriptor (),BufferDescriptor const & dvDesc=BufferDescriptor (),BufferDescriptor const & duuDesc=BufferDescriptor (),BufferDescriptor const & duvDesc=BufferDescriptor (),BufferDescriptor const & dvvDesc=BufferDescriptor ())
```

Комментарий исходника

```
Configure GLSL kernel. A valid GL context must be made current before
calling this function. Returns false if it fails to compile the kernel.
```

<a id="sym-1866151"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::Synchronize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 2041 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::Synchronize(void * deviceContext)
```

Комментарий исходника

```
Wait the dispatched kernel finishes.
```

<a id="sym-1866152"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::_StencilKernel::_StencilKernel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 2045 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::_StencilKernel::_StencilKernel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866153"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::_StencilKernel::~_StencilKernel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 2046 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::_StencilKernel::~_StencilKernel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866154"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::_StencilKernel::Compile

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 2047 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::_StencilKernel::Compile(BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc,BufferDescriptor const & dvDesc,BufferDescriptor const & duuDesc,BufferDescriptor const & duvDesc,BufferDescriptor const & dvvDesc,int workGroupSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866155"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::_PatchKernel::_PatchKernel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 2068 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::_PatchKernel::_PatchKernel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866156"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::_PatchKernel::~_PatchKernel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 2069 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::_PatchKernel::~_PatchKernel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866157"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::_PatchKernel::Compile

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glComputeEvaluator.h, строка 2070 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLComputeEvaluator::_PatchKernel::Compile(BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc,BufferDescriptor const & dvDesc,BufferDescriptor const & duuDesc,BufferDescriptor const & duvDesc,BufferDescriptor const & dvvDesc,int workGroupSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866158"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLLegacyGregoryPatchTable::~GLLegacyGregoryPatchTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glLegacyGregoryPatchTable.h, строка 26 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLLegacyGregoryPatchTable::~GLLegacyGregoryPatchTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866159"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLLegacyGregoryPatchTable::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glLegacyGregoryPatchTable.h, строка 28 · prototype

```
GLLegacyGregoryPatchTable * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLLegacyGregoryPatchTable::Create(Far::PatchTable const * patchTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866160"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLLegacyGregoryPatchTable::UpdateVertexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glLegacyGregoryPatchTable.h, строка 30 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLLegacyGregoryPatchTable::UpdateVertexBuffer(ID vbo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866161"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLLegacyGregoryPatchTable::GetVertexTextureBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glLegacyGregoryPatchTable.h, строка 32 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLLegacyGregoryPatchTable::GetVertexTextureBuffer() const
```

AST · строки 32–34

```
33 Возвращает _vertexTextureBuffer
```

<a id="sym-1866162"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLLegacyGregoryPatchTable::GetVertexValenceTextureBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glLegacyGregoryPatchTable.h, строка 36 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLLegacyGregoryPatchTable::GetVertexValenceTextureBuffer() const
```

AST · строки 36–38

```
37 Возвращает _vertexValenceTextureBuffer
```

<a id="sym-1866163"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLLegacyGregoryPatchTable::GetQuadOffsetsTextureBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glLegacyGregoryPatchTable.h, строка 40 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLLegacyGregoryPatchTable::GetQuadOffsetsTextureBuffer() const
```

AST · строки 40–42

```
41 Возвращает _quadOffsetsTextureBuffer
```

<a id="sym-1866164"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLLegacyGregoryPatchTable::GetQuadOffsetsBase

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glLegacyGregoryPatchTable.h, строка 44 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLLegacyGregoryPatchTable::GetQuadOffsetsBase(Far::PatchDescriptor::Type type)
```

AST · строки 44–49

```
45 Если (type == Far::PatchDescriptor::GREGORY_BOUNDARY)
46   Возвращает _quadOffsetsBase[1]
48 Возвращает _quadOffsetsBase[0]
```

<a id="sym-1866165"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLLegacyGregoryPatchTable::GLLegacyGregoryPatchTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glLegacyGregoryPatchTable.h, строка 52 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLLegacyGregoryPatchTable::GLLegacyGregoryPatchTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866166"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::~GLPatchTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glPatchTable.h, строка 32 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::~GLPatchTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866167"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glPatchTable.h, строка 34 · prototype

```
GLPatchTable * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::Create(Far::PatchTable const * farPatchTable,void * deviceContext=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866168"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetPatchArrays

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glPatchTable.h, строка 38 · function

```
PatchArrayVector const & OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetPatchArrays() const
```

Границы Ctags · строки 38–40

```
39 Возвращает _patchArrays
```

<a id="sym-1866169"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetPatchIndexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glPatchTable.h, строка 43 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetPatchIndexBuffer() const
```

AST · строки 43–45

```
44 Возвращает _patchIndexBuffer
```

<a id="sym-1866170"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetPatchParamBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glPatchTable.h, строка 48 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetPatchParamBuffer() const
```

AST · строки 48–50

```
49 Возвращает _patchParamBuffer
```

<a id="sym-1866171"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetPatchIndexTextureBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glPatchTable.h, строка 53 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetPatchIndexTextureBuffer() const
```

AST · строки 53–55

```
54 Возвращает _patchIndexTexture
```

<a id="sym-1866172"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetPatchParamTextureBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glPatchTable.h, строка 58 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetPatchParamTextureBuffer() const
```

AST · строки 58–60

```
59 Возвращает _patchParamTexture
```

<a id="sym-1866173"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetVaryingPatchArrays

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glPatchTable.h, строка 63 · function

```
PatchArrayVector const & OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetVaryingPatchArrays() const
```

Границы Ctags · строки 63–65

```
64 Возвращает _varyingPatchArrays
```

<a id="sym-1866174"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetVaryingPatchIndexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glPatchTable.h, строка 68 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetVaryingPatchIndexBuffer() const
```

AST · строки 68–70

```
69 Возвращает _varyingIndexBuffer
```

<a id="sym-1866175"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetVaryingPatchIndexTextureBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glPatchTable.h, строка 73 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetVaryingPatchIndexTextureBuffer() const
```

AST · строки 73–75

```
74 Возвращает _varyingIndexTexture
```

<a id="sym-1866176"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetNumFVarChannels

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glPatchTable.h, строка 78 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetNumFVarChannels() const
```

AST · строки 78–78

```
78 Возвращает (int)_fvarPatchArrays.size()
```

<a id="sym-1866177"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetFVarPatchArrays

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glPatchTable.h, строка 81 · function

```
PatchArrayVector const & OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetFVarPatchArrays(int fvarChannel=0) const
```

Возвращает результат индексирования _fvarPatchArrays значением fvarChannel. Проверка допустимости индекса внутри оператора [] зависит от типа _fvarPatchArrays.

Границы Ctags · строки 81–83

```
82 Возвращает _fvarPatchArrays[fvarChannel]
```

<a id="sym-1866178"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetFVarPatchIndexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glPatchTable.h, строка 86 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetFVarPatchIndexBuffer(int fvarChannel=0) const
```

Возвращает результат индексирования _fvarIndexBuffers значением fvarChannel. Проверка допустимости индекса внутри оператора [] зависит от типа _fvarIndexBuffers.

AST · строки 86–88

```
87 Возвращает _fvarIndexBuffers[fvarChannel]
```

<a id="sym-1866179"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetFVarPatchIndexTextureBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glPatchTable.h, строка 91 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetFVarPatchIndexTextureBuffer(int fvarChannel=0) const
```

Возвращает результат индексирования _fvarIndexTextures значением fvarChannel. Проверка допустимости индекса внутри оператора [] зависит от типа _fvarIndexTextures.

AST · строки 91–93

```
92 Возвращает _fvarIndexTextures[fvarChannel]
```

<a id="sym-1866180"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetFVarPatchParamBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glPatchTable.h, строка 96 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetFVarPatchParamBuffer(int fvarChannel=0) const
```

Возвращает результат индексирования _fvarParamBuffers значением fvarChannel. Проверка допустимости индекса внутри оператора [] зависит от типа _fvarParamBuffers.

AST · строки 96–98

```
97 Возвращает _fvarParamBuffers[fvarChannel]
```

<a id="sym-1866181"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetFVarPatchParamTextureBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glPatchTable.h, строка 101 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GetFVarPatchParamTextureBuffer(int fvarChannel=0) const
```

Возвращает результат индексирования _fvarParamTextures значением fvarChannel. Проверка допустимости индекса внутри оператора [] зависит от типа _fvarParamTextures.

AST · строки 101–103

```
102 Возвращает _fvarParamTextures[fvarChannel]
```

<a id="sym-1866182"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GLPatchTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glPatchTable.h, строка 106 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::GLPatchTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866183"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::allocate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glPatchTable.h, строка 109 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLPatchTable::allocate(Far::PatchTable const * farPatchTable)
```

Комментарий исходника

```
allocate buffers from patchTable
```

<a id="sym-1866184"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLVertexBuffer::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glVertexBuffer.h, строка 31 · prototype

```
GLVertexBuffer * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLVertexBuffer::Create(int numElements,int numVertices,void * deviceContext=NULL)
```

Комментарий исходника

```
Creator. Returns NULL if error.
```

<a id="sym-1866185"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLVertexBuffer::~GLVertexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glVertexBuffer.h, строка 35 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLVertexBuffer::~GLVertexBuffer()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1866186"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLVertexBuffer::UpdateData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glVertexBuffer.h, строка 39 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLVertexBuffer::UpdateData(const float * src,int startVertex,int numVertices,void * deviceContext=NULL)
```

Комментарий исходника

```
This method is meant to be used in client code in order to provide coarse
vertices data to Osd.
```

<a id="sym-1866187"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLVertexBuffer::GetNumElements

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glVertexBuffer.h, строка 43 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLVertexBuffer::GetNumElements() const
```

Комментарий исходника

```
Returns how many elements defined in this vertex buffer.
```

<a id="sym-1866188"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLVertexBuffer::GetNumVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glVertexBuffer.h, строка 46 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLVertexBuffer::GetNumVertices() const
```

Комментарий исходника

```
Returns how many vertices allocated in this vertex buffer.
```

<a id="sym-1866189"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLVertexBuffer::BindVBO

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glVertexBuffer.h, строка 49 · prototype

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLVertexBuffer::BindVBO(void * deviceContext=NULL)
```

Комментарий исходника

```
Returns the GL buffer object.
```

<a id="sym-1866190"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLVertexBuffer::GLVertexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glVertexBuffer.h, строка 53 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLVertexBuffer::GLVertexBuffer(int numElements,int numVertices)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1866191"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLVertexBuffer::allocate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glVertexBuffer.h, строка 57 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLVertexBuffer::allocate()
```

Комментарий исходника

```
Allocates VBO for this buffer.
Returns true if success.
```

<a id="sym-1866192"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 38 · function

```
GLStencilTableTBO * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::Create(Far::StencilTable const * stencilTable,void * deviceContext=NULL)
```

AST · строки 38–42

```
40 Операция — (void)deviceContext
41 Возвращает new GLStencilTableTBO(stencilTable)
```

<a id="sym-1866193"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 44 · function

```
GLStencilTableTBO * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::Create(Far::LimitStencilTable const * limitStencilTable,void * deviceContext=NULL)
```

AST · строки 44–49

```
47 Операция — (void)deviceContext
48 Возвращает new GLStencilTableTBO(limitStencilTable)
```

<a id="sym-1866194"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GLStencilTableTBO

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 51 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GLStencilTableTBO(Far::StencilTable const * stencilTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866195"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GLStencilTableTBO

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 52 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GLStencilTableTBO(Far::LimitStencilTable const * limitStencilTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866196"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::~GLStencilTableTBO

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 53 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::~GLStencilTableTBO()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866197"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GetSizesTexture

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 56 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GetSizesTexture() const
```

AST · строки 56–56

```
56 Возвращает _sizes
```

<a id="sym-1866198"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GetOffsetsTexture

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 57 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GetOffsetsTexture() const
```

AST · строки 57–57

```
57 Возвращает _offsets
```

<a id="sym-1866199"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GetIndicesTexture

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 58 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GetIndicesTexture() const
```

AST · строки 58–58

```
58 Возвращает _indices
```

<a id="sym-1866200"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GetWeightsTexture

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 59 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GetWeightsTexture() const
```

AST · строки 59–59

```
59 Возвращает _weights
```

<a id="sym-1866201"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GetDuWeightsTexture

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 60 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GetDuWeightsTexture() const
```

AST · строки 60–60

```
60 Возвращает _duWeights
```

<a id="sym-1866202"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GetDvWeightsTexture

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 61 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GetDvWeightsTexture() const
```

AST · строки 61–61

```
61 Возвращает _dvWeights
```

<a id="sym-1866203"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GetDuuWeightsTexture

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 62 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GetDuuWeightsTexture() const
```

AST · строки 62–62

```
62 Возвращает _duuWeights
```

<a id="sym-1866204"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GetDuvWeightsTexture

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 63 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GetDuvWeightsTexture() const
```

AST · строки 63–63

```
63 Возвращает _duvWeights
```

<a id="sym-1866205"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GetDvvWeightsTexture

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 64 · function

```
ID OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GetDvvWeightsTexture() const
```

AST · строки 64–64

```
64 Возвращает _dvvWeights
```

<a id="sym-1866206"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GetNumStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 65 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLStencilTableTBO::GetNumStencils() const
```

AST · строки 65–65

```
65 Возвращает _numStencils
```

<a id="sym-1866207"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 90 · function

```
GLXFBEvaluator * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::Create(BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc,BufferDescriptor const & dvDesc,DEVICE_CONTEXT deviceContext)
```

AST · строки 90–100

```
95 Объявляет — bool interleavedDerivativeBuffers = deviceContext ? deviceContext->AreInterleavedDerivativeBuffers() : false;
98 Возвращает Create(srcDesc, dstDesc, duDesc, dvDesc, interleavedDerivativeBuffers)
```

<a id="sym-1866208"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 103 · function

```
GLXFBEvaluator * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::Create(BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc,BufferDescriptor const & dvDesc,void * deviceContext)
```

AST · строки 103–110

```
108 Операция — (void)deviceContext
109 Возвращает Create(srcDesc, dstDesc, duDesc, dvDesc)
```

<a id="sym-1866209"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 112 · function

```
GLXFBEvaluator * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::Create(BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc,BufferDescriptor const & dvDesc,bool interleavedDerivativeBuffers=false)
```

AST · строки 112–122

```
117 Объявляет — GLXFBEvaluator *instance = new GLXFBEvaluator(interleavedDerivativeBuffers);
118 Если (instance->Compile(srcDesc, dstDesc, duDesc, dvDesc))
119   Возвращает instance
120 Операция — delete instance
121 Возвращает NULL
```

<a id="sym-1866210"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 126 · function

```
GLXFBEvaluator * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::Create(BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc,BufferDescriptor const & dvDesc,BufferDescriptor const & duuDesc,BufferDescriptor const & duvDesc,BufferDescriptor const & dvvDesc,DEVICE_CONTEXT deviceContext)
```

AST · строки 126–140

```
134 Объявляет — bool interleavedDerivativeBuffers = deviceContext ? deviceContext->AreInterleavedDerivativeBuffers() : false;
137 Возвращает Create(srcDesc, dstDesc, duDesc, dvDesc, duuDesc, duvDesc, dvvDesc, interleavedDerivativeBuffers)
```

<a id="sym-1866211"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 143 · function

```
GLXFBEvaluator * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::Create(BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc,BufferDescriptor const & dvDesc,BufferDescriptor const & duuDesc,BufferDescriptor const & duvDesc,BufferDescriptor const & dvvDesc,void * deviceContext)
```

AST · строки 143–154

```
151 Операция — (void)deviceContext
152 Возвращает Create(srcDesc, dstDesc, duDesc, dvDesc, duuDesc, duvDesc, dvvDesc)
```

<a id="sym-1866212"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 156 · function

```
GLXFBEvaluator * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::Create(BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc,BufferDescriptor const & dvDesc,BufferDescriptor const & duuDesc,BufferDescriptor const & duvDesc,BufferDescriptor const & dvvDesc,bool interleavedDerivativeBuffers=false)
```

AST · строки 156–170

```
164 Объявляет — GLXFBEvaluator *instance = new GLXFBEvaluator(interleavedDerivativeBuffers);
165 Если (instance->Compile(srcDesc, dstDesc, duDesc, dvDesc, duuDesc, duvDesc, dvvDesc))
167   Возвращает instance
168 Операция — delete instance
169 Возвращает NULL
```

<a id="sym-1866213"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::GLXFBEvaluator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 185 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::GLXFBEvaluator(bool interleavedDerivativeBuffers=false)
```

Комментарий исходника

```
\brief Constructor.

The transform feedback evaluator can make more sparing use of
transform feeback buffer bindings when it is known that evaluator
output buffers are shared and the corresponding buffer descriptors
are interleaved. When \a interleavedDerivativeBuffers is true
then evaluation requires that either 1st derivative outputs are
interleaved and 2nd derivative output are interleaved separately
or that both 1st derivative and 2nd derivative outputs are
interleaved together. This reduces the maximum number of required
transform feedback buffer bindings to 3 instead of 6 which is
significant, since most transform feedback implementations support
a maximum of 4 bindings.
```

<a id="sym-1866214"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::~GLXFBEvaluator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 188 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::~GLXFBEvaluator()
```

Комментарий исходника

```
Destructor. note that the GL context must be made current.
```

<a id="sym-1866215"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 224 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,STENCIL_TABLE const * stencilTable,GLXFBEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 224–250

```
231 Если (instance)
232   Возвращает instance->EvalStencils(srcBuffer, srcDesc, dstBuffer, dstDesc, stencilTable)
235 Иначе
237   Операция — (void)deviceContext
238   Записывает в instance значение Create(srcDesc, dstDesc, BufferDescriptor(), BufferDescriptor())
241   Если (instance)
242     Объявляет — bool r = instance->EvalStencils(srcBuffer, srcDesc, dstBuffer, dstDesc, stencilTable);
245     Операция — delete instance
246     Возвращает r
248   Возвращает false
```

<a id="sym-1866216"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 292 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,STENCIL_TABLE const * stencilTable,GLXFBEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 292–322

```
301 Если (instance)
302   Возвращает instance->EvalStencils(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, stencilTable)
307 Иначе
309   Операция — (void)deviceContext
310   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc)
311   Если (instance)
312     Объявляет — bool r = instance->EvalStencils(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, stencilTable);
317     Операция — delete instance
318     Возвращает r
320   Возвращает false
```

<a id="sym-1866217"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 382 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,STENCIL_TABLE const * stencilTable,GLXFBEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 382–423

```
394 Если (instance)
395   Возвращает instance->EvalStencils(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, stencilTable)
403 Иначе
405   Операция — (void)deviceContext
406   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc, duuDesc, duvDesc, dvvDesc)
409   Если (instance)
410     Объявляет — bool r = instance->EvalStencils(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, stencilTable);
418     Операция — delete instance
419     Возвращает r
421   Возвращает false
```

<a id="sym-1866218"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 443 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,STENCIL_TABLE const * stencilTable) const
```

AST · строки 443–460

```
448 Возвращает EvalStencils(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, 0, BufferDescriptor(), 0, BufferDescriptor(), stencilTable->GetSizesTexture(), stencilTable->GetOffsetsTexture(), stencilTable->GetIndicesTexture(), stencilTable->GetWeightsTexture(), 0, 0, /* start = */ 0, /* end = */ stencilTable->GetNumStencils())
```

<a id="sym-1866219"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 492 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,STENCIL_TABLE const * stencilTable) const
```

AST · строки 492–511

```
499 Возвращает EvalStencils(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, duBuffer->BindVBO(), duDesc, dvBuffer->BindVBO(), dvDesc, stencilTable->GetSizesTexture(), stencilTable->GetOffsetsTexture(), stencilTable->GetIndicesTexture(), stencilTable->GetWeightsTexture(), stencilTable->GetDuWeightsTexture(), stencilTable->GetDvWeightsTexture(), /* start = */ 0, /* end = */ stencilTable->GetNumStencils())
```

<a id="sym-1866220"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 561 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,STENCIL_TABLE const * stencilTable) const
```

AST · строки 561–589

```
571 Возвращает EvalStencils(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, duBuffer->BindVBO(), duDesc, dvBuffer->BindVBO(), dvDesc, duuBuffer->BindVBO(), duuDesc, duvBuffer->BindVBO(), duvDesc, dvvBuffer->BindVBO(), dvvDesc, stencilTable->GetSizesTexture(), stencilTable->GetOffsetsTexture(), stencilTable->GetIndicesTexture(), stencilTable->GetWeightsTexture(), stencilTable->GetDuWeightsTexture(), stencilTable->GetDvWeightsTexture(), stencilTable->GetDuuWeightsTexture(), stencilTable->GetDuvWeightsTexture(), stencilTable->GetDvvWeightsTexture(), /* start = */ 0, /* end = */ stencilTable->GetNumStencils())
```

<a id="sym-1866221"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 626 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalStencils(ID srcBuffer,BufferDescriptor const & srcDesc,ID dstBuffer,BufferDescriptor const & dstDesc,ID duBuffer,BufferDescriptor const & duDesc,ID dvBuffer,BufferDescriptor const & dvDesc,ID sizesBuffer,ID offsetsBuffer,ID indicesBuffer,ID weightsBuffer,ID duWeightsBuffer,ID dvWeightsBuffer,int start,int end) const
```

Комментарий исходника

```
\brief Dispatch the GLSL XFB kernel on on GPU asynchronously
returns false if the kernel hasn't been compiled yet.

@param srcBuffer        GL buffer of input primvar source data

@param srcDesc          vertex buffer descriptor for the srcBuffer

@param dstBuffer        GL buffer of output primvar destination data

@param dstDesc          vertex buffer descriptor for the dstBuffer

@param duBuffer         GL buffer of output derivative wrt u

@param duDesc           vertex buffer descriptor for the duBuffer

@param dvBuffer         GL buffer of output derivative wrt v

@param dvDesc           vertex buffer descriptor for the dvBuffer

@param sizesBuffer      GL buffer of the sizes in the stencil table

@param offsetsBuffer    GL buffer of the offsets in the stencil table

@param indicesBuffer    GL buffer of the indices in the stencil table

@param weightsBuffer    GL buffer of the weights in the stencil table

@param duWeightsBuffer  GL buffer of the du weights in the stencil table

@param dvWeightsBuffer  GL buffer of the dv weights in the stencil table

@param start            start index of stencil table

@param end              end index of stencil table
```

<a id="sym-1866222"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 692 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalStencils(ID srcBuffer,BufferDescriptor const & srcDesc,ID dstBuffer,BufferDescriptor const & dstDesc,ID duBuffer,BufferDescriptor const & duDesc,ID dvBuffer,BufferDescriptor const & dvDesc,ID duuBuffer,BufferDescriptor const & duuDesc,ID duvBuffer,BufferDescriptor const & duvDesc,ID dvvBuffer,BufferDescriptor const & dvvDesc,ID sizesBuffer,ID offsetsBuffer,ID indicesBuffer,ID weightsBuffer,ID duWeightsBuffer,ID dvWeightsBuffer,ID duuWeightsBuffer,ID duvWeightsBuffer,ID dvvWeightsBuffer,int start,int end) const
```

Комментарий исходника

```
\brief Dispatch the GLSL XFB kernel on on GPU asynchronously
returns false if the kernel hasn't been compiled yet.

@param srcBuffer        GL buffer of input primvar source data

@param srcDesc          vertex buffer descriptor for the srcBuffer

@param dstBuffer        GL buffer of output primvar destination data

@param dstDesc          vertex buffer descriptor for the dstBuffer

@param duBuffer         GL buffer of output derivative wrt u

@param duDesc           vertex buffer descriptor for the duBuffer

@param dvBuffer         GL buffer of output derivative wrt v

@param dvDesc           vertex buffer descriptor for the dvBuffer

@param duuBuffer        GL buffer of output 2nd derivative wrt u

@param duuDesc          vertex buffer descriptor for the duuBuffer

@param duvBuffer        GL buffer of output 2nd derivative wrt u and v

@param duvDesc          vertex buffer descriptor for the duvBuffer

@param dvvBuffer        GL buffer of output 2nd derivative wrt v

@param dvvDesc          vertex buffer descriptor for the dvvBuffer

@param sizesBuffer      GL buffer of the sizes in the stencil table

@param offsetsBuffer    GL buffer of the offsets in the stencil table

@param indicesBuffer    GL buffer of the indices in the stencil table

@param weightsBuffer    GL buffer of the weights in the stencil table

@param duWeightsBuffer  GL buffer of the du weights in the stencil table

@param dvWeightsBuffer  GL buffer of the dv weights in the stencil table

@param duuWeightsBuffer GL buffer of the duu weights in the stencil table

@param duvWeightsBuffer GL buffer of the duv weights in the stencil table

@param dvvWeightsBuffer GL buffer of the dvv weights in the stencil table

@param start            start index of stencil table

@param end              end index of stencil table
```

<a id="sym-1866223"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 751 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,GLXFBEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 751–781

```
760 Если (instance)
761   Возвращает instance->EvalPatches(srcBuffer, srcDesc, dstBuffer, dstDesc, numPatchCoords, patchCoords, patchTable)
765 Иначе
767   Операция — (void)deviceContext
768   Записывает в instance значение Create(srcDesc, dstDesc, BufferDescriptor(), BufferDescriptor())
771   Если (instance)
772     Объявляет — bool r = instance->EvalPatches(srcBuffer, srcDesc, dstBuffer, dstDesc, numPatchCoords, patchCoords, patchTable);
776     Операция — delete instance
777     Возвращает r
779   Возвращает false
```

<a id="sym-1866224"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 829 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,GLXFBEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 829–863

```
840 Если (instance)
841   Возвращает instance->EvalPatches(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, numPatchCoords, patchCoords, patchTable)
847 Иначе
849   Операция — (void)deviceContext
850   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc)
851   Если (instance)
852     Объявляет — bool r = instance->EvalPatches(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, numPatchCoords, patchCoords, patchTable);
858     Операция — delete instance
859     Возвращает r
861   Возвращает false
```

<a id="sym-1866225"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 929 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,GLXFBEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 929–974

```
943 Если (instance)
944   Возвращает instance->EvalPatches(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, numPatchCoords, patchCoords, patchTable)
953 Иначе
955   Операция — (void)deviceContext
956   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc, duuDesc, duvDesc, dvvDesc)
959   Если (instance)
960     Объявляет — bool r = instance->EvalPatches(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, numPatchCoords, patchCoords, patchTable);
969     Операция — delete instance
970     Возвращает r
972   Возвращает false
```

<a id="sym-1866226"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 1002 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable) const
```

AST · строки 1002–1018

```
1009 Возвращает EvalPatches(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, 0, BufferDescriptor(), 0, BufferDescriptor(), numPatchCoords, patchCoords->BindVBO(), patchTable->GetPatchArrays(), patchTable->GetPatchIndexTextureBuffer(), patchTable->GetPatchParamTextureBuffer())
```

<a id="sym-1866227"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 1056 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable) const
```

AST · строки 1056–1074

```
1065 Возвращает EvalPatches(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, duBuffer->BindVBO(), duDesc, dvBuffer->BindVBO(), dvDesc, numPatchCoords, patchCoords->BindVBO(), patchTable->GetPatchArrays(), patchTable->GetPatchIndexTextureBuffer(), patchTable->GetPatchParamTextureBuffer())
```

<a id="sym-1866228"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 1130 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable) const
```

AST · строки 1130–1154

```
1142 Возвращает EvalPatches(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, duBuffer->BindVBO(), duDesc, dvBuffer->BindVBO(), dvDesc, duuBuffer->BindVBO(), duuDesc, duvBuffer->BindVBO(), duvDesc, dvvBuffer->BindVBO(), dvvDesc, numPatchCoords, patchCoords->BindVBO(), patchTable->GetPatchArrays(), patchTable->GetPatchIndexTextureBuffer(), patchTable->GetPatchParamTextureBuffer())
```

<a id="sym-1866229"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 1156 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatches(ID srcBuffer,BufferDescriptor const & srcDesc,ID dstBuffer,BufferDescriptor const & dstDesc,ID duBuffer,BufferDescriptor const & duDesc,ID dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,ID patchCoordsBuffer,const PatchArrayVector & patchArrays,ID patchIndexBuffer,ID patchParamsBuffer) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1280](symbols-1867.md#sym-1866232) · [строка 1423](symbols-1867.md#sym-1866234) · [строка 1615](symbols-1867.md#sym-1866236) · [строка 1736](symbols-1867.md#sym-1866238)

<a id="sym-1866230"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 1166 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatches(ID srcBuffer,BufferDescriptor const & srcDesc,ID dstBuffer,BufferDescriptor const & dstDesc,ID duBuffer,BufferDescriptor const & duDesc,ID dvBuffer,BufferDescriptor const & dvDesc,ID duuBuffer,BufferDescriptor const & duuDesc,ID duvBuffer,BufferDescriptor const & duvDesc,ID dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,ID patchCoordsBuffer,const PatchArrayVector & patchArrays,ID patchIndexBuffer,ID patchParamsBuffer) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1280](symbols-1867.md#sym-1866232) · [строка 1423](symbols-1867.md#sym-1866234) · [строка 1615](symbols-1867.md#sym-1866236) · [строка 1736](symbols-1867.md#sym-1866238)

<a id="sym-1866231"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 1213 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,GLXFBEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 1213–1245

```
1222 Если (instance)
1223   Возвращает instance->EvalPatchesVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, numPatchCoords, patchCoords, patchTable)
1228 Иначе
1230   Операция — (void)deviceContext
1231   Записывает в instance значение Create(srcDesc, dstDesc, BufferDescriptor(), BufferDescriptor())
1234   Если (instance)
1235     Объявляет — bool r = instance->EvalPatchesVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, numPatchCoords, patchCoords, patchTable);
1240     Операция — delete instance
1241     Возвращает r
1243   Возвращает false
```

<a id="sym-1866232"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 1273 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable) const
```

AST · строки 1273–1289

```
1280 Возвращает EvalPatches(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, 0, BufferDescriptor(), 0, BufferDescriptor(), numPatchCoords, patchCoords->BindVBO(), patchTable->GetVaryingPatchArrays(), patchTable->GetVaryingPatchIndexTextureBuffer(), patchTable->GetPatchParamTextureBuffer())
```

<a id="sym-1866233"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 1337 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,GLXFBEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 1337–1374

```
1348 Если (instance)
1349   Возвращает instance->EvalPatchesVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, numPatchCoords, patchCoords, patchTable)
1356 Иначе
1358   Операция — (void)deviceContext
1359   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc)
1361   Если (instance)
1362     Объявляет — bool r = instance->EvalPatchesVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, numPatchCoords, patchCoords, patchTable);
1369     Операция — delete instance
1370     Возвращает r
1372   Возвращает false
```

<a id="sym-1866234"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 1414 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable) const
```

AST · строки 1414–1432

```
1423 Возвращает EvalPatches(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, duBuffer->BindVBO(), duDesc, dvBuffer->BindVBO(), dvDesc, numPatchCoords, patchCoords->BindVBO(), patchTable->GetVaryingPatchArrays(), patchTable->GetVaryingPatchIndexTextureBuffer(), patchTable->GetPatchParamTextureBuffer())
```

<a id="sym-1866235"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 1498 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,GLXFBEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 1498–1545

```
1512 Если (instance)
1513   Возвращает instance->EvalPatchesVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, numPatchCoords, patchCoords, patchTable)
1523 Иначе
1525   Операция — (void)deviceContext
1526   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc, duuDesc, duvDesc, dvvDesc)
1529   Если (instance)
1530     Объявляет — bool r = instance->EvalPatchesVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, numPatchCoords, patchCoords, patchTable);
1540     Операция — delete instance
1541     Возвращает r
1543   Возвращает false
```

<a id="sym-1866236"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 1603 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable) const
```

AST · строки 1603–1627

```
1615 Возвращает EvalPatches(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, duBuffer->BindVBO(), duDesc, dvBuffer->BindVBO(), dvDesc, duuBuffer->BindVBO(), duuDesc, duvBuffer->BindVBO(), duvDesc, dvvBuffer->BindVBO(), dvvDesc, numPatchCoords, patchCoords->BindVBO(), patchTable->GetVaryingPatchArrays(), patchTable->GetVaryingPatchIndexTextureBuffer(), patchTable->GetPatchParamTextureBuffer())
```

<a id="sym-1866237"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 1665 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel,GLXFBEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 1665–1698

```
1675 Если (instance)
1676   Возвращает instance->EvalPatchesFaceVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, numPatchCoords, patchCoords, patchTable, fvarChannel)
1681 Иначе
1683   Операция — (void)deviceContext
1684   Записывает в instance значение Create(srcDesc, dstDesc, BufferDescriptor(), BufferDescriptor())
1687   Если (instance)
1688     Объявляет — bool r = instance->EvalPatchesFaceVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, numPatchCoords, patchCoords, patchTable, fvarChannel);
1693     Операция — delete instance
1694     Возвращает r
1696   Возвращает false
```

<a id="sym-1866238"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 1728 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel=0) const
```

AST · строки 1728–1745

```
1736 Возвращает EvalPatches(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, 0, BufferDescriptor(), 0, BufferDescriptor(), numPatchCoords, patchCoords->BindVBO(), patchTable->GetFVarPatchArrays(fvarChannel), patchTable->GetFVarPatchIndexTextureBuffer(fvarChannel), patchTable->GetFVarPatchParamTextureBuffer(fvarChannel))
```

<a id="sym-1866239"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 1795 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel,GLXFBEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 1795–1833

```
1807 Если (instance)
1808   Возвращает instance->EvalPatchesFaceVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, numPatchCoords, patchCoords, patchTable, fvarChannel)
1815 Иначе
1817   Операция — (void)deviceContext
1818   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc)
1820   Если (instance)
1821     Объявляет — bool r = instance->EvalPatchesFaceVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, numPatchCoords, patchCoords, patchTable, fvarChannel);
1828     Операция — delete instance
1829     Возвращает r
1831   Возвращает false
```

<a id="sym-1866240"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 1875 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel=0) const
```

AST · строки 1875–1894

```
1885 Возвращает EvalPatches(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, duBuffer->BindVBO(), duDesc, dvBuffer->BindVBO(), dvDesc, numPatchCoords, patchCoords->BindVBO(), patchTable->GetFVarPatchArrays(fvarChannel), patchTable->GetFVarPatchIndexTextureBuffer(fvarChannel), patchTable->GetFVarPatchParamTextureBuffer(fvarChannel))
```

<a id="sym-1866241"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 1962 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel,GLXFBEvaluator const * instance,void * deviceContext=NULL)
```

AST · строки 1962–2010

```
1977 Если (instance)
1978   Возвращает instance->EvalPatchesFaceVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, numPatchCoords, patchCoords, patchTable, fvarChannel)
1988 Иначе
1990   Операция — (void)deviceContext
1991   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc, duuDesc, duvDesc, dvvDesc)
1994   Если (instance)
1995     Объявляет — bool r = instance->EvalPatchesFaceVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, numPatchCoords, patchCoords, patchTable, fvarChannel);
2005     Операция — delete instance
2006     Возвращает r
2008   Возвращает false
```

<a id="sym-1866242"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 2070 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel=0) const
```

AST · строки 2070–2095

```
2083 Возвращает EvalPatches(srcBuffer->BindVBO(), srcDesc, dstBuffer->BindVBO(), dstDesc, duBuffer->BindVBO(), duDesc, dvBuffer->BindVBO(), dvDesc, duuBuffer->BindVBO(), duuDesc, duvBuffer->BindVBO(), duvDesc, dvvBuffer->BindVBO(), dvvDesc, numPatchCoords, patchCoords->BindVBO(), patchTable->GetFVarPatchArrays(fvarChannel), patchTable->GetFVarPatchIndexTextureBuffer(fvarChannel), patchTable->GetFVarPatchParamTextureBuffer(fvarChannel))
```

<a id="sym-1866243"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::Compile

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 2105 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::Compile(BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc=BufferDescriptor (),BufferDescriptor const & dvDesc=BufferDescriptor (),BufferDescriptor const & duuDesc=BufferDescriptor (),BufferDescriptor const & duvDesc=BufferDescriptor (),BufferDescriptor const & dvvDesc=BufferDescriptor ())
```

Комментарий исходника

```
Configure GLSL kernel. A valid GL context must be made current before
calling this function. Returns false if it fails to compile the kernel.
```

<a id="sym-1866244"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::Synchronize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 2114 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::Synchronize(void * kernel)
```

Комментарий исходника

```
Wait the dispatched kernel finishes.
```

<a id="sym-1866245"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::_StencilKernel::_StencilKernel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 2122 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::_StencilKernel::_StencilKernel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866246"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::_StencilKernel::~_StencilKernel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 2123 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::_StencilKernel::~_StencilKernel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866247"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::_StencilKernel::Compile

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 2124 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::_StencilKernel::Compile(BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc,BufferDescriptor const & dvDesc,BufferDescriptor const & duuDesc,BufferDescriptor const & duvDesc,BufferDescriptor const & dvvDesc,bool interleavedDerivativeBuffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866248"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::_PatchKernel::_PatchKernel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 2150 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::_PatchKernel::_PatchKernel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866249"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::_PatchKernel::~_PatchKernel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 2151 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::_PatchKernel::~_PatchKernel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866250"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::_PatchKernel::Compile

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glXFBEvaluator.h, строка 2152 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLXFBEvaluator::_PatchKernel::Compile(BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc,BufferDescriptor const & dvDesc,BufferDescriptor const & duuDesc,BufferDescriptor const & duvDesc,BufferDescriptor const & dvvDesc,bool interleavedDerivativeBuffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866251"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLSLPatchShaderSource::GetPatchBasisShaderSource

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glslPatchShaderSource.h, строка 28 · prototype

```
std::string OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLSLPatchShaderSource::GetPatchBasisShaderSource()
```

Комментарий исходника

```
\brief Returns shader source which can be used to evaluate
position and first and second derivatives on piecewise parametric
patches resulting from subdivision refinement.
```

<a id="sym-1866252"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLSLPatchShaderSource::GetPatchDrawingShaderSource

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glslPatchShaderSource.h, строка 33 · prototype

```
std::string OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLSLPatchShaderSource::GetPatchDrawingShaderSource()
```

Комментарий исходника

```
\brief Returns shader source which can be used while drawing
piecewise parametric patches resulting from subdivision refinement,
e.g. while using GPU HW tessellation.
```

<a id="sym-1866253"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLSLPatchShaderSource::GetCommonShaderSource

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glslPatchShaderSource.h, строка 43 · prototype

```
std::string OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLSLPatchShaderSource::GetCommonShaderSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866254"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLSLPatchShaderSource::GetVertexShaderSource

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glslPatchShaderSource.h, строка 45 · prototype

```
std::string OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLSLPatchShaderSource::GetVertexShaderSource(Far::PatchDescriptor::Type type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866255"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLSLPatchShaderSource::GetTessControlShaderSource

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glslPatchShaderSource.h, строка 48 · prototype

```
std::string OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLSLPatchShaderSource::GetTessControlShaderSource(Far::PatchDescriptor::Type type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866256"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLSLPatchShaderSource::GetTessEvalShaderSource

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/glslPatchShaderSource.h, строка 51 · prototype

```
std::string OpenSubdiv::OPENSUBDIV_VERSION::Osd::GLSLPatchShaderSource::GetTessEvalShaderSource(Far::PatchDescriptor::Type type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866257"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::MeshInterface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 57 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::MeshInterface()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1866258"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::~MeshInterface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 59 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::~MeshInterface()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1866259"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::GetNumVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 61 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::GetNumVertices() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1866260"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::GetMaxValence

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 63 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::GetMaxValence() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1866261"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::UpdateVertexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 65 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::UpdateVertexBuffer(float const * vertexData,int startVertex,int numVerts)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1866262"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::UpdateVaryingBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 68 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::UpdateVaryingBuffer(float const * varyingData,int startVertex,int numVerts)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1866263"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::Refine

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 71 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::Refine()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1866264"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::Synchronize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 73 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::Synchronize()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1866265"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::GetPatchTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 75 · prototype

```
PatchTable * OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::GetPatchTable() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1866266"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::GetFarPatchTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 77 · prototype

```
Far::PatchTable const * OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::GetFarPatchTable() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1866267"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::BindVertexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 79 · prototype

```
VertexBufferBinding OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::BindVertexBuffer()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1866268"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::BindVaryingBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 81 · prototype

```
VertexBufferBinding OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::BindVaryingBuffer()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1866269"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::refineMesh

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 84 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::refineMesh(Far::TopologyRefiner & refiner,int level,bool adaptive,bool singleCreasePatch)
```

AST · строки 84–99

```
87 Если (adaptive)
88   Объявляет — Far::TopologyRefiner::AdaptiveOptions options(level);
89   Записывает в options.useSingleCreasePatch значение singleCreasePatch
90   Вызывает refiner.RefineAdaptive(options)
91 Иначе
93   Объявляет — bool fullTopologyInLastLevel = refiner.GetNumFVarChannels()>0;
95   Объявляет — Far::TopologyRefiner::UniformOptions options(level);
96   Записывает в options.fullTopologyInLastLevel значение fullTopologyInLastLevel
97   Вызывает refiner.RefineUniform(options)
```

<a id="sym-1866270"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::refineMesh

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 100 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::MeshInterface::refineMesh(Far::TopologyRefiner & refiner,int level,MeshBitset bits)
```

AST · строки 100–116

```
102 Если (bits.test(MeshAdaptive))
103   Объявляет — Far::TopologyRefiner::AdaptiveOptions options(level);
104   Записывает в options.useSingleCreasePatch значение bits.test(MeshUseSingleCreasePatch)
105   Записывает в options.useInfSharpPatch значение bits.test(MeshUseInfSharpPatch)
106   Записывает в options.considerFVarChannels значение bits.test(MeshFVarAdaptive)
107   Вызывает refiner.RefineAdaptive(options)
108 Иначе
110   Объявляет — bool fullTopologyInLastLevel = refiner.GetNumFVarChannels()>0;
112   Объявляет — Far::TopologyRefiner::UniformOptions options(level);
113   Записывает в options.fullTopologyInLastLevel значение fullTopologyInLastLevel
114   Вызывает refiner.RefineUniform(options)
```

<a id="sym-1866271"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::convertToCompatibleStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 124 · function

```
STENCIL_TABLE const * OpenSubdiv::OPENSUBDIV_VERSION::Osd::convertToCompatibleStencilTable(SRC_STENCIL_TABLE const * table,DEVICE_CONTEXT * context)
```

AST · строки 124–128

```
126 Если (! table)
126   Возвращает NULL
127 Возвращает STENCIL_TABLE::Create(table, context)
```

<a id="sym-1866272"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::convertToCompatibleStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 132 · function

```
Far::StencilTable const * OpenSubdiv::OPENSUBDIV_VERSION::Osd::convertToCompatibleStencilTable(Far::StencilTable const * table,void *)
```

AST · строки 132–138

```
136 Если (! table)
136   Возвращает NULL
137 Возвращает new Far::StencilTable(*table)
```

<a id="sym-1866273"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::convertToCompatibleStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 142 · function

```
Far::LimitStencilTable const * OpenSubdiv::OPENSUBDIV_VERSION::Osd::convertToCompatibleStencilTable(Far::LimitStencilTable const * table,void *)
```

AST · строки 142–148

```
146 Если (! table)
146   Возвращает NULL
147 Возвращает new Far::LimitStencilTable(*table)
```

<a id="sym-1866274"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::convertToCompatibleStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 152 · function

```
Far::StencilTable const * OpenSubdiv::OPENSUBDIV_VERSION::Osd::convertToCompatibleStencilTable(Far::StencilTable const * table,ID3D11DeviceContext *)
```

AST · строки 152–158

```
156 Если (! table)
156   Возвращает NULL
157 Возвращает new Far::StencilTable(*table)
```

<a id="sym-1866275"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::EvaluatorCacheT::~EvaluatorCacheT

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 171 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::EvaluatorCacheT::~EvaluatorCacheT()
```

AST · строки 171–176

```
172 Цикл — for(typename Evaluators::iterator it = _evaluators.begin(); it != _evaluators.end(); ++it)
174   Операция — delete it->evaluator
```

<a id="sym-1866276"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::EvaluatorCacheT::Entry::Entry

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 180 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::EvaluatorCacheT::Entry::Entry(BufferDescriptor const & srcDescArg,BufferDescriptor const & dstDescArg,BufferDescriptor const & duDescArg,BufferDescriptor const & dvDescArg,EVALUATOR * evalArg)
```

AST · строки 180–189

```
184 Инициализирует — : srcDesc(srcDescArg), dstDesc(dstDescArg), duDesc(duDescArg), dvDesc(dvDescArg), duuDesc(BufferDescriptor()), duvDesc(BufferDescriptor()), dvvDesc(BufferDescriptor()), evaluator(evalArg)
189 Пустое тело функции.
```

<a id="sym-1866277"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::EvaluatorCacheT::Entry::Entry

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 190 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::EvaluatorCacheT::Entry::Entry(BufferDescriptor const & srcDescArg,BufferDescriptor const & dstDescArg,BufferDescriptor const & duDescArg,BufferDescriptor const & dvDescArg,BufferDescriptor const & duuDescArg,BufferDescriptor const & duvDescArg,BufferDescriptor const & dvvDescArg,EVALUATOR * evalArg)
```

AST · строки 190–202

```
197 Инициализирует — : srcDesc(srcDescArg), dstDesc(dstDescArg), duDesc(duDescArg), dvDesc(dvDescArg), duuDesc(duuDescArg), duvDesc(duvDescArg), dvvDesc(dvvDescArg), evaluator(evalArg)
202 Пустое тело функции.
```

<a id="sym-1866278"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::EvaluatorCacheT::GetEvaluator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 211 · function

```
EVALUATOR * OpenSubdiv::OPENSUBDIV_VERSION::Osd::EvaluatorCacheT::GetEvaluator(BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,DEVICE_CONTEXT * deviceContext)
```

AST · строки 211–221

```
214 Возвращает GetEvaluator(srcDesc, dstDesc, BufferDescriptor(), BufferDescriptor(), BufferDescriptor(), BufferDescriptor(), BufferDescriptor(), deviceContext)
```

<a id="sym-1866279"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::EvaluatorCacheT::GetEvaluator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 224 · function

```
EVALUATOR * OpenSubdiv::OPENSUBDIV_VERSION::Osd::EvaluatorCacheT::GetEvaluator(BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc,BufferDescriptor const & dvDesc,DEVICE_CONTEXT * deviceContext)
```

AST · строки 224–235

```
229 Возвращает GetEvaluator(srcDesc, dstDesc, duDesc, dvDesc, BufferDescriptor(), BufferDescriptor(), BufferDescriptor(), deviceContext)
```

<a id="sym-1866280"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::EvaluatorCacheT::GetEvaluator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 238 · function

```
EVALUATOR * OpenSubdiv::OPENSUBDIV_VERSION::Osd::EvaluatorCacheT::GetEvaluator(BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc,BufferDescriptor const & dvDesc,BufferDescriptor const & duuDesc,BufferDescriptor const & duvDesc,BufferDescriptor const & dvvDesc,DEVICE_CONTEXT * deviceContext)
```

AST · строки 238–267

```
247 Цикл — for(typename Evaluators::iterator it = _evaluators.begin(); it != _evaluators.end(); ++it)
249   Если (isEqual(srcDesc, it->srcDesc) && isEqual(dstDesc, it->dstDesc) && isEqual(duDesc, it->duDesc) && isEqual(dvDesc, it->dvDesc) && isEqual(duuDesc, it->duuDesc) && isEqual(duvDesc, it->duvDesc) && isEqual(dvvDesc, it->dvvDesc))
256     Возвращает it->evaluator
259 Объявляет — EVALUATOR *e = EVALUATOR::Create(srcDesc, dstDesc, duDesc, dvDesc, duuDesc, duvDesc, dvvDesc, deviceContext);
263 Вызывает _evaluators.push_back(Entry(srcDesc, dstDesc, duDesc, dvDesc, duuDesc, duvDesc, dvvDesc, e))
266 Возвращает e
```

<a id="sym-1866281"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::EvaluatorCacheT::isEqual

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 270 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::EvaluatorCacheT::isEqual(BufferDescriptor const & a,BufferDescriptor const & b)
```

AST · строки 270–280

```
272 Объявляет — int offsetA = a.stride ? (a.offset % a.stride) : 0;
273 Объявляет — int offsetB = b.stride ? (b.offset % b.stride) : 0;
277 Возвращает (offsetA == offsetB && a.length == b.length && a.stride == b.stride)
```

<a id="sym-1866282"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::instantiatable::chk

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 293 · prototype

```
yes & OpenSubdiv::OPENSUBDIV_VERSION::Osd::instantiatable::chk(typename C::Instantiatable * t=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866283"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::instantiatable::chk

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 294 · prototype

```
no & OpenSubdiv::OPENSUBDIV_VERSION::Osd::instantiatable::chk(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866284"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GetEvaluator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 306 · function

```
EVALUATOR * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GetEvaluator(EvaluatorCacheT<EVALUATOR> * cache,BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc,BufferDescriptor const & dvDesc,BufferDescriptor const & duuDesc,BufferDescriptor const & duvDesc,BufferDescriptor const & dvvDesc,DEVICE_CONTEXT deviceContext,typename enable_if<instantiatable<EVALUATOR>::value,void>::type * t=0)
```

AST · строки 306–322

```
317 Операция — (void)t
318 Если (cache == NULL)
318   Возвращает NULL
319 Возвращает cache->GetEvaluator(srcDesc, dstDesc, duDesc, dvDesc, duuDesc, duvDesc, dvvDesc, deviceContext)
```

<a id="sym-1866285"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GetEvaluator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 325 · function

```
EVALUATOR * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GetEvaluator(EvaluatorCacheT<EVALUATOR> * cache,BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc,BufferDescriptor const & dvDesc,DEVICE_CONTEXT deviceContext,typename enable_if<instantiatable<EVALUATOR>::value,void>::type * t=0)
```

AST · строки 325–336

```
333 Операция — (void)t
334 Если (cache == NULL)
334   Возвращает NULL
335 Возвращает cache->GetEvaluator(srcDesc, dstDesc, duDesc, dvDesc, deviceContext)
```

<a id="sym-1866286"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GetEvaluator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 339 · function

```
EVALUATOR * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GetEvaluator(EvaluatorCacheT<EVALUATOR> * cache,BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,DEVICE_CONTEXT deviceContext,typename enable_if<instantiatable<EVALUATOR>::value,void>::type * t=0)
```

AST · строки 339–351

```
345 Операция — (void)t
346 Если (cache == NULL)
346   Возвращает NULL
347 Возвращает cache->GetEvaluator(srcDesc, dstDesc, BufferDescriptor(), BufferDescriptor(), deviceContext)
```

<a id="sym-1866287"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GetEvaluator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 355 · function

```
EVALUATOR * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GetEvaluator(EvaluatorCacheT<EVALUATOR> *,BufferDescriptor const &,BufferDescriptor const &,BufferDescriptor const &,BufferDescriptor const &,BufferDescriptor const &,BufferDescriptor const &,BufferDescriptor const &,DEVICE_CONTEXT,typename enable_if<!instantiatable<EVALUATOR>::value,void>::type * t=0)
```

AST · строки 355–368

```
366 Операция — (void)t
367 Возвращает NULL
```

<a id="sym-1866288"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GetEvaluator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 371 · function

```
EVALUATOR * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GetEvaluator(EvaluatorCacheT<EVALUATOR> *,BufferDescriptor const &,BufferDescriptor const &,BufferDescriptor const &,BufferDescriptor const &,DEVICE_CONTEXT,typename enable_if<!instantiatable<EVALUATOR>::value,void>::type * t=0)
```

AST · строки 371–381

```
379 Операция — (void)t
380 Возвращает NULL
```

<a id="sym-1866289"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::GetEvaluator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 384 · function

```
EVALUATOR * OpenSubdiv::OPENSUBDIV_VERSION::Osd::GetEvaluator(EvaluatorCacheT<EVALUATOR> *,BufferDescriptor const &,BufferDescriptor const &,DEVICE_CONTEXT,typename enable_if<!instantiatable<EVALUATOR>::value,void>::type * t=0)
```

AST · строки 384–392

```
390 Операция — (void)t
391 Возвращает NULL
```

<a id="sym-1866290"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::Mesh

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 411 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::Mesh(Far::TopologyRefiner * refiner,int numVertexElements,int numVaryingElements,int level,MeshBitset bits=MeshBitset (),EvaluatorCache * evaluatorCache=NULL,DeviceContext * deviceContext=NULL)
```

AST · строки 411–459

```
417 Инициализирует — : _refiner(refiner), _farPatchTable(NULL), _numVertices(0), _maxValence(0), _vertexBuffer(NULL), _varyingBuffer(NULL), _vertexStencilTable(NULL), _varyingStencilTable(NULL), _evaluatorCache(evaluatorCache), _patchTable(NULL), _deviceContext(deviceContext)
431 Вызывает assert(_refiner)
433 Вызывает MeshInterface<PATCH_TABLE>::refineMesh( *_refiner, level, bits)
436 Объявляет — int vertexBufferStride = numVertexElements + (bits.test(MeshInterleaveVarying) ? numVaryingElements : 0);
438 Объявляет — int varyingBufferStride = (bits.test(MeshInterleaveVarying) ? 0 : numVaryingElements);
441 Вызывает initializeContext(numVertexElements, numVaryingElements, level, bits)
445 Вызывает initializeVertexBuffers(_numVertices, vertexBufferStride, varyingBufferStride)
450 Записывает в _vertexDesc значение BufferDescriptor(0, numVertexElements, vertexBufferStride)
452 Если (bits.test(MeshInterleaveVarying))
453   Записывает в _varyingDesc значение BufferDescriptor( numVertexElements, numVaryingElements, vertexBufferStride)
455 Иначе
456   Записывает в _varyingDesc значение BufferDescriptor( 0, numVaryingElements, varyingBufferStride)
```

<a id="sym-1866291"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::~Mesh

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 461 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::~Mesh()
```

AST · строки 461–470

```
462 Операция — delete _refiner
463 Операция — delete _farPatchTable
464 Операция — delete _vertexBuffer
465 Операция — delete _varyingBuffer
466 Операция — delete _vertexStencilTable
467 Операция — delete _varyingStencilTable
468 Операция — delete _patchTable
```

<a id="sym-1866292"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::UpdateVertexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 472 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::UpdateVertexBuffer(float const * vertexData,int startVertex,int numVerts)
```

Передаёт управление _vertexBuffer->UpdateData с аргументами vertexData, startVertex, numVerts, _deviceContext. Сам вызов записан как отдельная инструкция.

AST · строки 472–476

```
474 Вызывает _vertexBuffer->UpdateData(vertexData, startVertex, numVerts, _deviceContext)
```

<a id="sym-1866293"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::UpdateVaryingBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 478 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::UpdateVaryingBuffer(float const * varyingData,int startVertex,int numVerts)
```

Передаёт управление _varyingBuffer->UpdateData с аргументами varyingData, startVertex, numVerts, _deviceContext. Сам вызов записан как отдельная инструкция.

AST · строки 478–482

```
480 Вызывает _varyingBuffer->UpdateData(varyingData, startVertex, numVerts, _deviceContext)
```

<a id="sym-1866294"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::Refine

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 484 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::Refine()
```

AST · строки 484–527

```
486 Объявляет — int numControlVertices = _refiner->GetLevel(0).GetNumVertices();
488 Объявляет — BufferDescriptor srcDesc = _vertexDesc;
489 Объявляет — BufferDescriptor dstDesc(srcDesc);
490 Обновляет dstDesc.offset операцией += с numControlVertices * dstDesc.stride
495 Объявляет — Evaluator const *instance = GetEvaluator<Evaluator>( _evaluatorCache, srcDesc, dstDesc, _deviceContext);
499 Вызывает Evaluator::EvalStencils(_vertexBuffer, srcDesc, _vertexBuffer, dstDesc, _vertexStencilTable, instance, _deviceContext)
504 Если (_varyingDesc.length > 0)
505   Объявляет — BufferDescriptor vSrcDesc = _varyingDesc;
506   Объявляет — BufferDescriptor vDstDesc(vSrcDesc);
507   Обновляет vDstDesc.offset операцией += с numControlVertices * vDstDesc.stride
509   Записывает в instance значение GetEvaluator<Evaluator>( _evaluatorCache, vSrcDesc, vDstDesc, _deviceContext)
513   Если (_varyingBuffer)
515     Вызывает Evaluator::EvalStencils(_varyingBuffer, vSrcDesc, _varyingBuffer, vDstDesc, _varyingStencilTable, instance, _deviceContext)
519   Иначе
521     Вызывает Evaluator::EvalStencils(_vertexBuffer, vSrcDesc, _vertexBuffer, vDstDesc, _varyingStencilTable, instance, _deviceContext)
```

<a id="sym-1866295"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::Synchronize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 529 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::Synchronize()
```

Передаёт управление Evaluator::Synchronize с аргументами _deviceContext. Сам вызов записан как отдельная инструкция.

AST · строки 529–531

```
530 Вызывает Evaluator::Synchronize(_deviceContext)
```

<a id="sym-1866296"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::GetPatchTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 533 · function

```
PatchTable * OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::GetPatchTable() const
```

AST · строки 533–535

```
534 Возвращает _patchTable
```

<a id="sym-1866297"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::GetFarPatchTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 537 · function

```
Far::PatchTable const * OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::GetFarPatchTable() const
```

AST · строки 537–539

```
538 Возвращает _farPatchTable
```

<a id="sym-1866298"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::GetNumVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 541 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::GetNumVertices() const
```

AST · строки 541–541

```
541 Возвращает _numVertices
```

<a id="sym-1866299"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::GetMaxValence

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 543 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::GetMaxValence() const
```

AST · строки 543–543

```
543 Возвращает _maxValence
```

<a id="sym-1866300"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::BindVertexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 545 · function

```
VertexBufferBinding OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::BindVertexBuffer()
```

Возвращает результат _vertexBuffer->BindVBO с аргументами _deviceContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–547

```
546 Возвращает _vertexBuffer->BindVBO(_deviceContext)
```

<a id="sym-1866301"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::BindVaryingBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 549 · function

```
VertexBufferBinding OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::BindVaryingBuffer()
```

Возвращает результат _varyingBuffer->BindVBO с аргументами _deviceContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–551

```
550 Возвращает _varyingBuffer->BindVBO(_deviceContext)
```

<a id="sym-1866302"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::GetVertexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 553 · function

```
VertexBuffer * OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::GetVertexBuffer()
```

AST · строки 553–555

```
554 Возвращает _vertexBuffer
```

<a id="sym-1866303"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::GetVaryingBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 557 · function

```
VertexBuffer * OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::GetVaryingBuffer()
```

AST · строки 557–559

```
558 Возвращает _varyingBuffer
```

<a id="sym-1866304"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::GetTopologyRefiner

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 561 · function

```
Far::TopologyRefiner const * OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::GetTopologyRefiner() const
```

AST · строки 561–563

```
562 Возвращает _refiner
```

<a id="sym-1866305"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::initializeContext

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 566 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::initializeContext(int numVertexElements,int numVaryingElements,int level,MeshBitset bits)
```

AST · строки 566–662

```
569 Вызывает assert(_refiner)
571 Объявляет — Far::StencilTableFactory::Options options;
572 Записывает в options.generateOffsets значение true
573 Записывает в options.generateIntermediateLevels значение _refiner->IsUniform() ? false : true
576 Объявляет — Far::StencilTable const * vertexStencils = NULL;
577 Объявляет — Far::StencilTable const * varyingStencils = NULL;
579 Если (numVertexElements>0)
581   Записывает в vertexStencils значение Far::StencilTableFactory::Create(*_refiner, options)
585 Если (numVaryingElements>0)
587   Записывает в options.interpolationMode значение Far::StencilTableFactory::INTERPOLATE_VARYING
590   Записывает в varyingStencils значение Far::StencilTableFactory::Create(*_refiner, options)
594 Объявляет — Far::PatchTableFactory::Options poptions(level);
595 Записывает в poptions.generateFVarTables значение bits.test(MeshFVarData)
596 Записывает в poptions.generateFVarLegacyLinearPatches значение !bits.test(MeshFVarAdaptive)
597 Записывает в poptions.generateLegacySharpCornerPatches значение !bits.test(MeshUseSmoothCornerPatch)
598 Записывает в poptions.useSingleCreasePatch значение bits.test(MeshUseSingleCreasePatch)
599 Записывает в poptions.useInfSharpPatch значение bits.test(MeshUseInfSharpPatch)
603 Если (bits.test(MeshEndCapBilinearBasis))
604   Вызывает poptions.SetEndCapType( Far::PatchTableFactory::Options::ENDCAP_BILINEAR_BASIS)
606   Записывает в poptions.shareEndCapPatchPoints значение true
607 Иначе
607   Если (bits.test(MeshEndCapBSplineBasis))
608     Вызывает poptions.SetEndCapType( Far::PatchTableFactory::Options::ENDCAP_BSPLINE_BASIS)
610   Иначе
610     Если (bits.test(MeshEndCapGregoryBasis))
611       Вызывает poptions.SetEndCapType( Far::PatchTableFactory::Options::ENDCAP_GREGORY_BASIS)
613       Записывает в poptions.shareEndCapPatchPoints значение true
614     Иначе
614       Если (bits.test(MeshEndCapLegacyGregory))
615         Вызывает poptions.SetEndCapType( Far::PatchTableFactory::Options::ENDCAP_LEGACY_GREGORY)
619 Записывает в _farPatchTable значение Far::PatchTableFactory::Create(*_refiner, poptions)
622 Если (_farPatchTable->GetLocalPointStencilTable())
624   Если (Far::StencilTable const *vertexStencilsWithLocalPoints = Far::StencilTableFactory::AppendLocalPointStencilTable( *_refiner, vertexStencils, _farPatchTable->GetLocalPointStencilTable()))
629     Операция — delete vertexStencils
630     Записывает в vertexStencils значение vertexStencilsWithLocalPoints
632   Если (varyingStencils)
633     Если (Far::StencilTable const *varyingStencilsWithLocalPoints = Far::StencilTableFactory::AppendLocalPointStencilTable( *_refiner, varyingStencils, _farPatchTable->GetLocalPointVaryingStencilTable()))
638       Операция — delete varyingStencils
639       Записывает в varyingStencils значение varyingStencilsWithLocalPoints
644 Записывает в _maxValence значение _farPatchTable->GetMaxValence()
645 Записывает в _patchTable значение PatchTable::Create(_farPatchTable, _deviceContext)
648 Записывает в _numVertices значение vertexStencils->GetNumControlVertices() + vertexStencils->GetNumStencils()
652 Записывает в _vertexStencilTable значение convertToCompatibleStencilTable<StencilTable>( vertexStencils, _deviceContext)
655 Записывает в _varyingStencilTable значение convertToCompatibleStencilTable<StencilTable>( varyingStencils, _deviceContext)
660 Операция — delete vertexStencils
661 Операция — delete varyingStencils
```

<a id="sym-1866306"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::initializeVertexBuffers

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mesh.h, строка 664 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::Mesh::initializeVertexBuffers(int numVertices,int numVertexElements,int numVaryingElements)
```

AST · строки 664–677

```
668 Если (numVertexElements)
669   Записывает в _vertexBuffer значение VertexBuffer::Create(numVertexElements, numVertices, _deviceContext)
673 Если (numVaryingElements)
674   Записывает в _varyingBuffer значение VertexBuffer::Create(numVaryingElements, numVertices, _deviceContext)
```

<a id="sym-1866307"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 37 · function

```
MTLStencilTable * OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::Create(STENCIL_TABLE * stencilTable,DEVICE_CONTEXT context)
```

AST · строки 37–41

```
40 Возвращает new MTLStencilTable(stencilTable, context)
```

<a id="sym-1866308"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::MTLStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 44 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::MTLStencilTable(Far::StencilTable const * stencilTable,MTLContext * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866309"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::MTLStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 45 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::MTLStencilTable(Far::LimitStencilTable const * stencilTable,MTLContext * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866310"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::~MTLStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 46 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::~MTLStencilTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866311"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::GetSizesBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 48 · function

```
id<MTLBuffer> OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::GetSizesBuffer() const
```

AST · строки 48–48

```
48 Возвращает _sizesBuffer
```

<a id="sym-1866312"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::GetOffsetsBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 49 · function

```
id<MTLBuffer> OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::GetOffsetsBuffer() const
```

AST · строки 49–49

```
49 Возвращает _offsetsBuffer
```

<a id="sym-1866313"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::GetIndicesBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 50 · function

```
id<MTLBuffer> OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::GetIndicesBuffer() const
```

AST · строки 50–50

```
50 Возвращает _indicesBuffer
```

<a id="sym-1866314"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::GetWeightsBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 51 · function

```
id<MTLBuffer> OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::GetWeightsBuffer() const
```

AST · строки 51–51

```
51 Возвращает _weightsBuffer
```

<a id="sym-1866315"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::GetDuWeightsBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 52 · function

```
id<MTLBuffer> OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::GetDuWeightsBuffer() const
```

AST · строки 52–52

```
52 Возвращает _duWeightsBuffer
```

<a id="sym-1866316"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::GetDvWeightsBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 53 · function

```
id<MTLBuffer> OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::GetDvWeightsBuffer() const
```

AST · строки 53–53

```
53 Возвращает _dvWeightsBuffer
```

<a id="sym-1866317"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::GetDuuWeightsBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 54 · function

```
id<MTLBuffer> OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::GetDuuWeightsBuffer() const
```

AST · строки 54–54

```
54 Возвращает _duuWeightsBuffer
```

<a id="sym-1866318"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::GetDuvWeightsBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 55 · function

```
id<MTLBuffer> OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::GetDuvWeightsBuffer() const
```

AST · строки 55–55

```
55 Возвращает _duvWeightsBuffer
```

<a id="sym-1866319"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::GetDvvWeightsBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 56 · function

```
id<MTLBuffer> OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::GetDvvWeightsBuffer() const
```

AST · строки 56–56

```
56 Возвращает _dvvWeightsBuffer
```

<a id="sym-1866320"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::GetNumStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 58 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLStencilTable::GetNumStencils() const
```

AST · строки 58–58

```
58 Возвращает _numStencils
```

<a id="sym-1866321"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 79 · prototype

```
MTLComputeEvaluator * OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::Create(BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc,BufferDescriptor const & dvDesc,MTLContext * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866322"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 85 · prototype

```
MTLComputeEvaluator * OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::Create(BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc,BufferDescriptor const & dvDesc,BufferDescriptor const & duuDesc,BufferDescriptor const & duvDesc,BufferDescriptor const & dvvDesc,MTLContext * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866323"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::MTLComputeEvaluator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 94 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::MTLComputeEvaluator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866324"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::~MTLComputeEvaluator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 95 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::~MTLComputeEvaluator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866325"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 132 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,STENCIL_TABLE const * stencilTable,MTLComputeEvaluator const * instance,MTLContext * context)
```

AST · строки 132–160

```
139 Если (instance)
140   Возвращает instance->EvalStencils(srcBuffer, srcDesc, dstBuffer, dstDesc, stencilTable, context)
144 Иначе
146   Записывает в instance значение Create(srcDesc, dstDesc, BufferDescriptor(), BufferDescriptor(), context)
150   Если (instance)
151     Объявляет — bool r = instance->EvalStencils(srcBuffer, srcDesc, dstBuffer, dstDesc, stencilTable, context);
155     Операция — delete instance
156     Возвращает r
158   Возвращает false
```

<a id="sym-1866326"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 203 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,STENCIL_TABLE const * stencilTable,MTLComputeEvaluator const * instance,MTLContext * context)
```

AST · строки 203–234

```
212 Если (instance)
213   Возвращает instance->EvalStencils(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, stencilTable, context)
219 Иначе
221   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc, context)
222   Если (instance)
223     Объявляет — bool r = instance->EvalStencils(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, stencilTable, context);
229     Операция — delete instance
230     Возвращает r
232   Возвращает false
```

<a id="sym-1866327"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 295 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,STENCIL_TABLE const * stencilTable,MTLComputeEvaluator const * instance,MTLContext * context)
```

AST · строки 295–336

```
307 Если (instance)
308   Возвращает instance->EvalStencils(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, stencilTable, context)
317 Иначе
319   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc, duuDesc, duvDesc, dvvDesc, context)
321   Если (instance)
322     Объявляет — bool r = instance->EvalStencils(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, stencilTable, context);
331     Операция — delete instance
332     Возвращает r
334   Возвращает false
```

<a id="sym-1866328"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 359 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,STENCIL_TABLE const * stencilTable,MTLContext * context) const
```

AST · строки 359–378

```
365 Возвращает EvalStencils(srcBuffer->BindMTLBuffer(context), srcDesc, dstBuffer->BindMTLBuffer(context), dstDesc, 0, BufferDescriptor(), 0, BufferDescriptor(), stencilTable->GetSizesBuffer(), stencilTable->GetOffsetsBuffer(), stencilTable->GetIndicesBuffer(), stencilTable->GetWeightsBuffer(), 0, 0, /* start = */ 0, /* end = */ stencilTable->GetNumStencils(), context)
```

<a id="sym-1866329"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 413 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,STENCIL_TABLE const * stencilTable,MTLContext * context) const
```

AST · строки 413–434

```
421 Возвращает EvalStencils(srcBuffer->BindMTLBuffer(context), srcDesc, dstBuffer->BindMTLBuffer(context), dstDesc, duBuffer->BindMTLBuffer(context), duDesc, dvBuffer->BindMTLBuffer(context), dvDesc, stencilTable->GetSizesBuffer(), stencilTable->GetOffsetsBuffer(), stencilTable->GetIndicesBuffer(), stencilTable->GetWeightsBuffer(), stencilTable->GetDuWeightsBuffer(), stencilTable->GetDvWeightsBuffer(), /* start = */ 0, /* end = */ stencilTable->GetNumStencils(), context)
```

<a id="sym-1866330"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 487 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalStencils(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,STENCIL_TABLE const * stencilTable,MTLContext * context) const
```

AST · строки 487–517

```
498 Возвращает EvalStencils(srcBuffer->BindMTLBuffer(context), srcDesc, dstBuffer->BindMTLBuffer(context), dstDesc, duBuffer->BindMTLBuffer(context), duDesc, dvBuffer->BindMTLBuffer(context), dvDesc, duuBuffer->BindMTLBuffer(context), duuDesc, duvBuffer->BindMTLBuffer(context), duvDesc, dvvBuffer->BindMTLBuffer(context), dvvDesc, stencilTable->GetSizesBuffer(), stencilTable->GetOffsetsBuffer(), stencilTable->GetIndicesBuffer(), stencilTable->GetWeightsBuffer(), stencilTable->GetDuWeightsBuffer(), stencilTable->GetDvWeightsBuffer(), stencilTable->GetDuuWeightsBuffer(), stencilTable->GetDuvWeightsBuffer(), stencilTable->GetDvvWeightsBuffer(), /* start = */ 0, /* end = */ stencilTable->GetNumStencils(), context)
```

<a id="sym-1866331"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 557 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalStencils(id<MTLBuffer> srcBuffer,BufferDescriptor const & srcDesc,id<MTLBuffer> dstBuffer,BufferDescriptor const & dstDesc,id<MTLBuffer> duBuffer,BufferDescriptor const & duDesc,id<MTLBuffer> dvBuffer,BufferDescriptor const & dvDesc,id<MTLBuffer> sizesBuffer,id<MTLBuffer> offsetsBuffer,id<MTLBuffer> indicesBuffer,id<MTLBuffer> weightsBuffer,id<MTLBuffer> duWeightsBuffer,id<MTLBuffer> dvWeightsBuffer,int start,int end,MTLContext * context) const
```

Комментарий исходника

```
\brief Dispatch the MTL compute kernel on GPU asynchronously
returns false if the kernel hasn't been compiled yet.

@param srcBuffer        MTLBuffer of input primvar source data

@param srcDesc          vertex buffer descriptor for the srcBuffer

@param dstBuffer        MTLBuffer of output primvar destination data

@param dstDesc          vertex buffer descriptor for the dstBuffer

@param duBuffer         MTLBuffer of output derivative wrt u

@param duDesc           vertex buffer descriptor for the duBuffer

@param dvBuffer         MTLBuffer of output derivative wrt v

@param dvDesc           vertex buffer descriptor for the dvBuffer

@param sizesBuffer      MTLBuffer of the sizes in the stencil table

@param offsetsBuffer    MTLBuffer of the offsets in the stencil table

@param indicesBuffer    MTLBuffer of the indices in the stencil table

@param weightsBuffer    MTLBuffer of the weights in the stencil table

@param duWeightsBuffer  MTLBuffer of the du weights in the stencil table

@param dvWeightsBuffer  MTLBuffer of the dv weights in the stencil table

@param start            start index of stencil table

@param end              end index of stencil table

@param context          used to obtain the MTLDevice object and command queue
to obtain command buffers from.
```

<a id="sym-1866332"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 627 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalStencils(id<MTLBuffer> srcBuffer,BufferDescriptor const & srcDesc,id<MTLBuffer> dstBuffer,BufferDescriptor const & dstDesc,id<MTLBuffer> duBuffer,BufferDescriptor const & duDesc,id<MTLBuffer> dvBuffer,BufferDescriptor const & dvDesc,id<MTLBuffer> duuBuffer,BufferDescriptor const & duuDesc,id<MTLBuffer> duvBuffer,BufferDescriptor const & duvDesc,id<MTLBuffer> dvvBuffer,BufferDescriptor const & dvvDesc,id<MTLBuffer> sizesBuffer,id<MTLBuffer> offsetsBuffer,id<MTLBuffer> indicesBuffer,id<MTLBuffer> weightsBuffer,id<MTLBuffer> duWeightsBuffer,id<MTLBuffer> dvWeightsBuffer,id<MTLBuffer> duuWeightsBuffer,id<MTLBuffer> duvWeightsBuffer,id<MTLBuffer> dvvWeightsBuffer,int start,int end,MTLContext * context) const
```

Комментарий исходника

```
\brief Dispatch the MTL compute kernel on GPU asynchronously
returns false if the kernel hasn't been compiled yet.

@param srcBuffer        MTLBuffer of input primvar source data

@param srcDesc          vertex buffer descriptor for the srcBuffer

@param dstBuffer        MTLBuffer of output primvar destination data

@param dstDesc          vertex buffer descriptor for the dstBuffer

@param duBuffer         MTLBuffer of output derivative wrt u

@param duDesc           vertex buffer descriptor for the duBuffer

@param dvBuffer         MTLBuffer of output derivative wrt v

@param dvDesc           vertex buffer descriptor for the dvBuffer

@param duuBuffer        MTLBuffer of output 2nd derivative wrt u

@param duuDesc          vertex buffer descriptor for the duuBuffer

@param duvBuffer        MTLBuffer of output 2nd derivative wrt u and v

@param duvDesc          vertex buffer descriptor for the duvBuffer

@param dvvBuffer        MTLBuffer of output 2nd derivative wrt v

@param dvvDesc          vertex buffer descriptor for the dvvBuffer

@param sizesBuffer      MTLBuffer of the sizes in the stencil table

@param offsetsBuffer    MTLBuffer of the offsets in the stencil table

@param indicesBuffer    MTLBuffer of the indices in the stencil table

@param weightsBuffer    MTLBuffer of the weights in the stencil table

@param duWeightsBuffer  MTLBuffer of the du weights in the stencil table

@param dvWeightsBuffer  MTLBuffer of the dv weights in the stencil table

@param duuWeightsBuffer MTLBuffer of the duu weights in the stencil table

@param duvWeightsBuffer MTLBuffer of the duv weights in the stencil table

@param dvvWeightsBuffer MTLBuffer of the dvv weights in the stencil table

@param start            start index of stencil table

@param end              end index of stencil table

@param context          used to obtain the MTLDevice object and command queue
to obtain command buffers from.
```

<a id="sym-1866333"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 688 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,MTLComputeEvaluator const * instance,MTLContext * context)
```

AST · строки 688–720

```
697 Если (instance)
698   Возвращает instance->EvalPatches(srcBuffer, srcDesc, dstBuffer, dstDesc, numPatchCoords, patchCoords, patchTable, context)
703 Иначе
705   Записывает в instance значение Create(srcDesc, dstDesc, BufferDescriptor(), BufferDescriptor(), context)
709   Если (instance)
710     Объявляет — bool r = instance->EvalPatches(srcBuffer, srcDesc, dstBuffer, dstDesc, numPatchCoords, patchCoords, patchTable, context);
715     Операция — delete instance
716     Возвращает r
718   Возвращает false
```

<a id="sym-1866334"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 769 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,MTLComputeEvaluator * instance,MTLContext * context)
```

AST · строки 769–805

```
780 Если (instance)
781   Возвращает instance->EvalPatches(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, numPatchCoords, patchCoords, patchTable, context)
788 Иначе
790   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc, context)
792   Если (instance)
793     Объявляет — bool r = instance->EvalPatches(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, numPatchCoords, patchCoords, patchTable, context);
800     Операция — delete instance
801     Возвращает r
803   Возвращает false
```

<a id="sym-1866335"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 872 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,MTLComputeEvaluator * instance,MTLContext * context)
```

AST · строки 872–918

```
886 Если (instance)
887   Возвращает instance->EvalPatches(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, numPatchCoords, patchCoords, patchTable, context)
897 Иначе
899   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc, duuDesc, duvDesc, dvvDesc, context)
902   Если (instance)
903     Объявляет — bool r = instance->EvalPatches(srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, numPatchCoords, patchCoords, patchTable, context);
913     Операция — delete instance
914     Возвращает r
916   Возвращает false
```

<a id="sym-1866336"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 949 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,MTLContext * context) const
```

AST · строки 949–967

```
957 Возвращает EvalPatches(srcBuffer->BindMTLBuffer(context), srcDesc, dstBuffer->BindMTLBuffer(context), dstDesc, 0, BufferDescriptor(), 0, BufferDescriptor(), numPatchCoords, patchCoords->BindMTLBuffer(context), patchTable->GetPatchArrays(), patchTable->GetPatchIndexBuffer(), patchTable->GetPatchParamBuffer(), context)
```

<a id="sym-1866337"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 1008 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,MTLContext * context) const
```

AST · строки 1008–1028

```
1018 Возвращает EvalPatches(srcBuffer->BindMTLBuffer(context), srcDesc, dstBuffer->BindMTLBuffer(context), dstDesc, duBuffer->BindMTLBuffer(context), duDesc, dvBuffer->BindMTLBuffer(context), dvDesc, numPatchCoords, patchCoords->BindMTLBuffer(context), patchTable->GetPatchArrays(), patchTable->GetPatchIndexBuffer(), patchTable->GetPatchParamBuffer(), context)
```

<a id="sym-1866338"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 1087 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatches(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,MTLContext * context) const
```

AST · строки 1087–1113

```
1100 Возвращает EvalPatches(srcBuffer->BindMTLBuffer(context), srcDesc, dstBuffer->BindMTLBuffer(context), dstDesc, duBuffer->BindMTLBuffer(context), duDesc, dvBuffer->BindMTLBuffer(context), dvDesc, duuBuffer->BindMTLBuffer(context), duuDesc, duvBuffer->BindMTLBuffer(context), duvDesc, dvvBuffer->BindMTLBuffer(context), dvvDesc, numPatchCoords, patchCoords->BindMTLBuffer(context), patchTable->GetPatchArrays(), patchTable->GetPatchIndexBuffer(), patchTable->GetPatchParamBuffer(), context)
```

<a id="sym-1866339"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 1115 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatches(id<MTLBuffer> srcBuffer,BufferDescriptor const & srcDesc,id<MTLBuffer> dstBuffer,BufferDescriptor const & dstDesc,id<MTLBuffer> duBuffer,BufferDescriptor const & duDesc,id<MTLBuffer> dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,id<MTLBuffer> patchCoordsBuffer,const PatchArrayVector & patchArrays,id<MTLBuffer> patchIndexBuffer,id<MTLBuffer> patchParamsBuffer,MTLContext * context) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1248](symbols-1867.md#sym-1866342) · [строка 1400](symbols-1867.md#sym-1866344) · [строка 1602](symbols-1867.md#sym-1866346) · [строка 1734](symbols-1867.md#sym-1866348)

<a id="sym-1866340"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 1126 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatches(id<MTLBuffer> srcBuffer,BufferDescriptor const & srcDesc,id<MTLBuffer> dstBuffer,BufferDescriptor const & dstDesc,id<MTLBuffer> duBuffer,BufferDescriptor const & duDesc,id<MTLBuffer> dvBuffer,BufferDescriptor const & dvDesc,id<MTLBuffer> duuBuffer,BufferDescriptor const & duuDesc,id<MTLBuffer> duvBuffer,BufferDescriptor const & duvDesc,id<MTLBuffer> dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,id<MTLBuffer> patchCoordsBuffer,const PatchArrayVector & patchArrays,id<MTLBuffer> patchIndexBuffer,id<MTLBuffer> patchParamsBuffer,MTLContext * context) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1248](symbols-1867.md#sym-1866342) · [строка 1400](symbols-1867.md#sym-1866344) · [строка 1602](symbols-1867.md#sym-1866346) · [строка 1734](symbols-1867.md#sym-1866348)

<a id="sym-1866341"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 1175 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,MTLComputeEvaluator const * instance,MTLContext * deviceContext)
```

AST · строки 1175–1209

```
1184 Если (instance)
1185   Возвращает instance->EvalPatchesVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, numPatchCoords, patchCoords, patchTable, deviceContext)
1191 Иначе
1193   Записывает в instance значение Create(srcDesc, dstDesc, BufferDescriptor(), BufferDescriptor(), deviceContext)
1197   Если (instance)
1198     Объявляет — bool r = instance->EvalPatchesVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, numPatchCoords, patchCoords, patchTable, deviceContext);
1204     Операция — delete instance
1205     Возвращает r
1207   Возвращает false
```

<a id="sym-1866342"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 1240 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,MTLContext * deviceContext) const
```

AST · строки 1240–1259

```
1248 Возвращает EvalPatches(srcBuffer->BindMTLBuffer(deviceContext), srcDesc, dstBuffer->BindMTLBuffer(deviceContext), dstDesc, 0, BufferDescriptor(), 0, BufferDescriptor(), numPatchCoords, patchCoords->BindMTLBuffer(deviceContext), patchTable->GetVaryingPatchArrays(), patchTable->GetVaryingPatchIndexBuffer(), patchTable->GetPatchParamBuffer(), deviceContext )
```

<a id="sym-1866343"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 1308 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,MTLComputeEvaluator const * instance,MTLContext * deviceContext)
```

AST · строки 1308–1347

```
1319 Если (instance)
1320   Возвращает instance->EvalPatchesVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, numPatchCoords, patchCoords, patchTable, deviceContext)
1328 Иначе
1330   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc, deviceContext)
1333   Если (instance)
1334     Объявляет — bool r = instance->EvalPatchesVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, numPatchCoords, patchCoords, patchTable, deviceContext);
1342     Операция — delete instance
1343     Возвращает r
1345   Возвращает false
```

<a id="sym-1866344"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 1390 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,MTLContext * deviceContext) const
```

AST · строки 1390–1411

```
1400 Возвращает EvalPatches(srcBuffer->BindMTLBuffer(deviceContext), srcDesc, dstBuffer->BindMTLBuffer(deviceContext), dstDesc, duBuffer->BindMTLBuffer(deviceContext), duDesc, dvBuffer->BindMTLBuffer(deviceContext), dvDesc, numPatchCoords, patchCoords->BindMTLBuffer(deviceContext), patchTable->GetVaryingPatchArrays(), patchTable->GetVaryingPatchIndexBuffer(), patchTable->GetPatchParamBuffer(), deviceContext )
```

<a id="sym-1866345"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 1479 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,MTLComputeEvaluator const * instance,MTLContext * deviceContext)
```

AST · строки 1479–1528

```
1493 Если (instance)
1494   Возвращает instance->EvalPatchesVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, numPatchCoords, patchCoords, patchTable, deviceContext)
1505 Иначе
1507   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc, duuDesc, duvDesc, dvvDesc, deviceContext)
1511   Если (instance)
1512     Объявляет — bool r = instance->EvalPatchesVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, numPatchCoords, patchCoords, patchTable, deviceContext);
1523     Операция — delete instance
1524     Возвращает r
1526   Возвращает false
```

<a id="sym-1866346"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 1589 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,MTLContext * deviceContext) const
```

AST · строки 1589–1616

```
1602 Возвращает EvalPatches(srcBuffer->BindMTLBuffer(deviceContext), srcDesc, dstBuffer->BindMTLBuffer(deviceContext), dstDesc, duBuffer->BindMTLBuffer(deviceContext), duDesc, dvBuffer->BindMTLBuffer(deviceContext), dvDesc, duuBuffer->BindMTLBuffer(deviceContext), duuDesc, duvBuffer->BindMTLBuffer(deviceContext), duvDesc, dvvBuffer->BindMTLBuffer(deviceContext), dvvDesc, numPatchCoords, patchCoords->BindMTLBuffer(deviceContext), patchTable->GetVaryingPatchArrays(), patchTable->GetVaryingPatchIndexBuffer(), patchTable->GetPatchParamBuffer(), deviceContext )
```

<a id="sym-1866347"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 1655 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel,MTLComputeEvaluator const * instance,MTLContext * deviceContext)
```

AST · строки 1655–1692

```
1665 Если (instance)
1666   Возвращает instance->EvalPatchesFaceVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, numPatchCoords, patchCoords, patchTable, fvarChannel, deviceContext)
1673 Иначе
1675   Записывает в instance значение Create(srcDesc, dstDesc, BufferDescriptor(), BufferDescriptor(), deviceContext)
1679   Если (instance)
1680     Объявляет — bool r = instance->EvalPatchesFaceVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, numPatchCoords, patchCoords, patchTable, fvarChannel, deviceContext);
1687     Операция — delete instance
1688     Возвращает r
1690   Возвращает false
```

<a id="sym-1866348"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 1725 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel,MTLContext * deviceContext) const
```

AST · строки 1725–1745

```
1734 Возвращает EvalPatches(srcBuffer->BindMTLBuffer(deviceContext), srcDesc, dstBuffer->BindMTLBuffer(deviceContext), dstDesc, 0, BufferDescriptor(), 0, BufferDescriptor(), numPatchCoords, patchCoords->BindMTLBuffer(deviceContext), patchTable->GetFVarPatchArrays(fvarChannel), patchTable->GetFVarPatchIndexBuffer(fvarChannel), patchTable->GetFVarPatchParamBuffer(fvarChannel), deviceContext )
```

<a id="sym-1866349"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 1796 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel,MTLComputeEvaluator const * instance,MTLContext * deviceContext)
```

AST · строки 1796–1838

```
1808 Если (instance)
1809   Возвращает instance->EvalPatchesFaceVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, numPatchCoords, patchCoords, patchTable, fvarChannel, deviceContext)
1818 Иначе
1820   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc, deviceContext)
1823   Если (instance)
1824     Объявляет — bool r = instance->EvalPatchesFaceVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, numPatchCoords, patchCoords, patchTable, fvarChannel, deviceContext);
1833     Операция — delete instance
1834     Возвращает r
1836   Возвращает false
```

<a id="sym-1866350"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 1883 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel,MTLContext * deviceContext) const
```

AST · строки 1883–1905

```
1894 Возвращает EvalPatches(srcBuffer->BindMTLBuffer(deviceContext), srcDesc, dstBuffer->BindMTLBuffer(deviceContext), dstDesc, duBuffer->BindMTLBuffer(deviceContext), duDesc, dvBuffer->BindMTLBuffer(deviceContext), dvDesc, numPatchCoords, patchCoords->BindMTLBuffer(deviceContext), patchTable->GetFVarPatchArrays(fvarChannel), patchTable->GetFVarPatchIndexBuffer(fvarChannel), patchTable->GetFVarPatchParamBuffer(fvarChannel), deviceContext )
```

<a id="sym-1866351"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 1974 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel,MTLComputeEvaluator const * instance,MTLContext * deviceContext)
```

AST · строки 1974–2026

```
1989 Если (instance)
1990   Возвращает instance->EvalPatchesFaceVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, numPatchCoords, patchCoords, patchTable, fvarChannel, deviceContext)
2002 Иначе
2004   Записывает в instance значение Create(srcDesc, dstDesc, duDesc, dvDesc, duuDesc, duvDesc, dvvDesc, deviceContext)
2008   Если (instance)
2009     Объявляет — bool r = instance->EvalPatchesFaceVarying( srcBuffer, srcDesc, dstBuffer, dstDesc, duBuffer, duDesc, dvBuffer, dvDesc, duuBuffer, duuDesc, duvBuffer, duvDesc, dvvBuffer, dvvDesc, numPatchCoords, patchCoords, patchTable, fvarChannel, deviceContext);
2021     Операция — delete instance
2022     Возвращает r
2024   Возвращает false
```

<a id="sym-1866352"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 2089 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::EvalPatchesFaceVarying(SRC_BUFFER * srcBuffer,BufferDescriptor const & srcDesc,DST_BUFFER * dstBuffer,BufferDescriptor const & dstDesc,DST_BUFFER * duBuffer,BufferDescriptor const & duDesc,DST_BUFFER * dvBuffer,BufferDescriptor const & dvDesc,DST_BUFFER * duuBuffer,BufferDescriptor const & duuDesc,DST_BUFFER * duvBuffer,BufferDescriptor const & duvDesc,DST_BUFFER * dvvBuffer,BufferDescriptor const & dvvDesc,int numPatchCoords,PATCHCOORD_BUFFER * patchCoords,PATCH_TABLE * patchTable,int fvarChannel,MTLContext * deviceContext) const
```

AST · строки 2089–2118

```
2103 Возвращает EvalPatches(srcBuffer->BindMTLBuffer(deviceContext), srcDesc, dstBuffer->BindMTLBuffer(deviceContext), dstDesc, duBuffer->BindMTLBuffer(deviceContext), duDesc, dvBuffer->BindMTLBuffer(deviceContext), dvDesc, duuBuffer->BindMTLBuffer(deviceContext), duuDesc, duvBuffer->BindMTLBuffer(deviceContext), duvDesc, dvvBuffer->BindMTLBuffer(deviceContext), dvvDesc, numPatchCoords, patchCoords->BindMTLBuffer(deviceContext), patchTable->GetFVarPatchArrays(fvarChannel), patchTable->GetFVarPatchIndexBuffer(fvarChannel), patchTable->GetFVarPatchParamBuffer(fvarChannel), fvarChannel, deviceContext )
```

<a id="sym-1866353"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::Compile

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 2121 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::Compile(BufferDescriptor const & srcDesc,BufferDescriptor const & dstDesc,BufferDescriptor const & duDesc,BufferDescriptor const & dvDesc,BufferDescriptor const & duuDesc,BufferDescriptor const & duvDesc,BufferDescriptor const & dvvDesc,MTLContext * context)
```

Комментарий исходника

```
Configure compute pipline state. Returns false if it fails to create the pipeline state.
```

<a id="sym-1866354"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::Synchronize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlComputeEvaluator.h, строка 2131 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLComputeEvaluator::Synchronize(MTLContext * context)
```

Комментарий исходника

```
Wait for the dispatched kernel to finish.
```

<a id="sym-1866355"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLLegacyGregoryPatchTable::~MTLLegacyGregoryPatchTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlLegacyGregoryPatchTable.h, строка 28 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLLegacyGregoryPatchTable::~MTLLegacyGregoryPatchTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866356"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLLegacyGregoryPatchTable::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlLegacyGregoryPatchTable.h, строка 31 · function

```
MTLLegacyGregoryPatchTable * OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLLegacyGregoryPatchTable::Create(Far::PatchTable const * farPatchTable,DEVICE_CONTEXT context)
```

Возвращает результат Create с аргументами farPatchTable, context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–33

```
32 Возвращает Create(farPatchTable, context)
```

<a id="sym-1866357"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLLegacyGregoryPatchTable::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlLegacyGregoryPatchTable.h, строка 35 · prototype

```
MTLLegacyGregoryPatchTable * OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLLegacyGregoryPatchTable::Create(Far::PatchTable const * farPatchTable,MTLContext * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866358"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLLegacyGregoryPatchTable::UpdateVertexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlLegacyGregoryPatchTable.h, строка 37 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLLegacyGregoryPatchTable::UpdateVertexBuffer(id<MTLBuffer> vbo,int numVertices,int numVertexElements,MTLContext * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866359"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLLegacyGregoryPatchTable::GetVertexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlLegacyGregoryPatchTable.h, строка 39 · function

```
id<MTLBuffer> OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLLegacyGregoryPatchTable::GetVertexBuffer() const
```

AST · строки 39–42

```
41 Возвращает _vertexBuffer
```

<a id="sym-1866360"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLLegacyGregoryPatchTable::GetVertexValenceBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlLegacyGregoryPatchTable.h, строка 44 · function

```
id<MTLBuffer> OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLLegacyGregoryPatchTable::GetVertexValenceBuffer() const
```

AST · строки 44–47

```
46 Возвращает _vertexValenceBuffer
```

<a id="sym-1866361"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLLegacyGregoryPatchTable::GetQuadOffsetsBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlLegacyGregoryPatchTable.h, строка 49 · function

```
id<MTLBuffer> OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLLegacyGregoryPatchTable::GetQuadOffsetsBuffer() const
```

AST · строки 49–52

```
51 Возвращает _quadOffsetsBuffer
```

<a id="sym-1866362"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLLegacyGregoryPatchTable::GetQuadOffsetsBase

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlLegacyGregoryPatchTable.h, строка 54 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLLegacyGregoryPatchTable::GetQuadOffsetsBase(Far::PatchDescriptor::Type type)
```

AST · строки 54–59

```
56 Если (type == Far::PatchDescriptor::GREGORY_BOUNDARY)
57   Возвращает _quadOffsetsBase[1]
58 Возвращает _quadOffsetsBase[0]
```

<a id="sym-1866363"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchShaderSource::GetPatchBasisShaderSource

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchShaderSource.h, строка 28 · prototype

```
std::string OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchShaderSource::GetPatchBasisShaderSource()
```

Комментарий исходника

```
\brief Returns shader source which can be used to evaluate
position and first and second derivatives on piecewise parametric
patches resulting from subdivision refinement.
```

<a id="sym-1866364"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchShaderSource::GetPatchDrawingShaderSource

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchShaderSource.h, строка 33 · prototype

```
std::string OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchShaderSource::GetPatchDrawingShaderSource()
```

Комментарий исходника

```
\brief Returns shader source which can be used while drawing
piecewise parametric patches resulting from subdivision refinement,
e.g. while using GPU HW tessellation.
```

<a id="sym-1866365"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchShaderSource::GetCommonShaderSource

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchShaderSource.h, строка 43 · prototype

```
std::string OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchShaderSource::GetCommonShaderSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866366"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchShaderSource::GetVertexShaderSource

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchShaderSource.h, строка 45 · prototype

```
std::string OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchShaderSource::GetVertexShaderSource(Far::PatchDescriptor::Type type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866367"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchShaderSource::GetHullShaderSource

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchShaderSource.h, строка 47 · prototype

```
std::string OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchShaderSource::GetHullShaderSource(Far::PatchDescriptor::Type type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866368"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchShaderSource::GetDomainShaderSource

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchShaderSource.h, строка 49 · prototype

```
std::string OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchShaderSource::GetDomainShaderSource(Far::PatchDescriptor::Type type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866369"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchShaderSource::GetVertexShaderSource

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchShaderSource.h, строка 55 · prototype

```
std::string OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchShaderSource::GetVertexShaderSource(Far::PatchDescriptor::Type type,Far::PatchDescriptor::Type fvarType)
```

Комментарий исходника

```
These methods are deprecated. Clients should determine the
patch type of a face-varying patch by inspecting the
face-varying patch array descriptors.
\brief Deprecated
```

<a id="sym-1866370"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchShaderSource::GetHullShaderSource

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchShaderSource.h, строка 58 · prototype

```
std::string OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchShaderSource::GetHullShaderSource(Far::PatchDescriptor::Type type,Far::PatchDescriptor::Type fvarType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866371"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchShaderSource::GetDomainShaderSource

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchShaderSource.h, строка 61 · prototype

```
std::string OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchShaderSource::GetDomainShaderSource(Far::PatchDescriptor::Type type,Far::PatchDescriptor::Type fvarType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866372"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::MTLPatchTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchTable.h, строка 33 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::MTLPatchTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866373"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::~MTLPatchTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchTable.h, строка 34 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::~MTLPatchTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866374"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchTable.h, строка 37 · function

```
MTLPatchTable * OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::Create(Far::PatchTable const * farPatchTable,DEVICE_CONTEXT context)
```

Возвращает результат Create с аргументами farPatchTable, context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает Create(farPatchTable, context)
```

<a id="sym-1866375"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchTable.h, строка 42 · prototype

```
MTLPatchTable * OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::Create(Far::PatchTable const * farPatchTable,MTLContext * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866376"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::GetPatchArrays

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchTable.h, строка 44 · function

```
PatchArrayVector const & OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::GetPatchArrays() const
```

Границы Ctags · строки 44–44

```
44 Возвращает _patchArrays
```

<a id="sym-1866377"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::GetPatchIndexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchTable.h, строка 45 · function

```
id<MTLBuffer> OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::GetPatchIndexBuffer() const
```

AST · строки 45–45

```
45 Возвращает _indexBuffer
```

<a id="sym-1866378"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::GetPatchParamBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchTable.h, строка 46 · function

```
id<MTLBuffer> OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::GetPatchParamBuffer() const
```

AST · строки 46–46

```
46 Возвращает _patchParamBuffer
```

<a id="sym-1866379"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::GetVaryingPatchArrays

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchTable.h, строка 48 · function

```
PatchArrayVector const & OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::GetVaryingPatchArrays() const
```

Границы Ctags · строки 48–48

```
48 Возвращает _varyingPatchArrays
```

<a id="sym-1866380"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::GetVaryingPatchIndexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchTable.h, строка 49 · function

```
id<MTLBuffer> OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::GetVaryingPatchIndexBuffer() const
```

AST · строки 49–49

```
49 Возвращает _varyingPatchIndexBuffer
```

<a id="sym-1866381"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::GetNumFVarChannels

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchTable.h, строка 51 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::GetNumFVarChannels() const
```

AST · строки 51–51

```
51 Возвращает (int)_fvarPatchArrays.size()
```

<a id="sym-1866382"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::GetFVarPatchArrays

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchTable.h, строка 52 · function

```
PatchArrayVector const & OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::GetFVarPatchArrays(int fvarChannel=0) const
```

Возвращает результат индексирования _fvarPatchArrays значением fvarChannel. Проверка допустимости индекса внутри оператора [] зависит от типа _fvarPatchArrays.

Границы Ctags · строки 52–52

```
52 Возвращает _fvarPatchArrays[fvarChannel]
```

<a id="sym-1866383"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::GetFVarPatchIndexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchTable.h, строка 53 · function

```
id<MTLBuffer> OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::GetFVarPatchIndexBuffer(int fvarChannel=0) const
```

Возвращает результат индексирования _fvarIndexBuffers значением fvarChannel. Проверка допустимости индекса внутри оператора [] зависит от типа _fvarIndexBuffers.

AST · строки 53–53

```
53 Возвращает _fvarIndexBuffers[fvarChannel]
```

<a id="sym-1866384"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::GetFVarPatchParamBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchTable.h, строка 54 · function

```
id<MTLBuffer> OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::GetFVarPatchParamBuffer(int fvarChannel=0) const
```

Возвращает результат индексирования _fvarParamBuffers значением fvarChannel. Проверка допустимости индекса внутри оператора [] зависит от типа _fvarParamBuffers.

AST · строки 54–54

```
54 Возвращает _fvarParamBuffers[fvarChannel]
```

<a id="sym-1866385"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::allocate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlPatchTable.h, строка 57 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::MTLPatchTable::allocate(Far::PatchTable const * farPatchTable,MTLContext * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866386"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CPUMTLVertexBuffer::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlVertexBuffer.h, строка 24 · prototype

```
CPUMTLVertexBuffer * OpenSubdiv::OPENSUBDIV_VERSION::Osd::CPUMTLVertexBuffer::Create(int numElements,int numVertices,MTLContext * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866387"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CPUMTLVertexBuffer::UpdateData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlVertexBuffer.h, строка 26 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Osd::CPUMTLVertexBuffer::UpdateData(const float * src,int startVertex,int numVertices,MTLContext * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866388"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CPUMTLVertexBuffer::GetNumElements

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlVertexBuffer.h, строка 28 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::CPUMTLVertexBuffer::GetNumElements() const
```

AST · строки 28–31

```
30 Возвращает _numElements
```

<a id="sym-1866389"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CPUMTLVertexBuffer::GetNumVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlVertexBuffer.h, строка 33 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::CPUMTLVertexBuffer::GetNumVertices() const
```

AST · строки 33–36

```
35 Возвращает _numVertices
```

<a id="sym-1866390"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CPUMTLVertexBuffer::BindCpuBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlVertexBuffer.h, строка 38 · prototype

```
float * OpenSubdiv::OPENSUBDIV_VERSION::Osd::CPUMTLVertexBuffer::BindCpuBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866391"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CPUMTLVertexBuffer::BindMTLBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlVertexBuffer.h, строка 39 · prototype

```
id<MTLBuffer> OpenSubdiv::OPENSUBDIV_VERSION::Osd::CPUMTLVertexBuffer::BindMTLBuffer(MTLContext * context)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 43](symbols-1867.md#sym-1866392)

<a id="sym-1866392"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CPUMTLVertexBuffer::BindVBO

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlVertexBuffer.h, строка 41 · function

```
id<MTLBuffer> OpenSubdiv::OPENSUBDIV_VERSION::Osd::CPUMTLVertexBuffer::BindVBO(MTLContext * context)
```

Возвращает результат BindMTLBuffer с аргументами context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает BindMTLBuffer(context)
```

<a id="sym-1866393"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CPUMTLVertexBuffer::CPUMTLVertexBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlVertexBuffer.h, строка 48 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::CPUMTLVertexBuffer::CPUMTLVertexBuffer(int numElements,int numVertices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866394"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::CPUMTLVertexBuffer::allocate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/mtlVertexBuffer.h, строка 50 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::CPUMTLVertexBuffer::allocate(MTLContext * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866395"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::NonCopyable::NonCopyable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/nonCopyable.h, строка 20 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::NonCopyable::NonCopyable()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1866396"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::NonCopyable::~NonCopyable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/nonCopyable.h, строка 21 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::NonCopyable::~NonCopyable()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1866397"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::NonCopyable::NonCopyable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/nonCopyable.h, строка 24 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::NonCopyable::NonCopyable(const NonCopyable &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866398"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::NonCopyable::operator =

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/nonCopyable.h, строка 25 · prototype

```
T & OpenSubdiv::OPENSUBDIV_VERSION::Osd::NonCopyable::operator =(const T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866399"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBSplineBoundaryWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 171 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBSplineBoundaryWeights(boundary,wP)
```

Вхождение вызова · строки 171–171

```
171 В теле другой функции вызывается Osd_adjustBSplineBoundaryWeights(boundary, wP). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866400"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBSplineBoundaryWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 174 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBSplineBoundaryWeights(boundary,wDs)
```

Вхождение вызова · строки 174–174

```
174 В теле другой функции вызывается Osd_adjustBSplineBoundaryWeights(boundary, wDs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866401"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBSplineBoundaryWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 175 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBSplineBoundaryWeights(boundary,wDt)
```

Вхождение вызова · строки 175–175

```
175 В теле другой функции вызывается Osd_adjustBSplineBoundaryWeights(boundary, wDt). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866402"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBSplineBoundaryWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 178 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBSplineBoundaryWeights(boundary,wDss)
```

Вхождение вызова · строки 178–178

```
178 В теле другой функции вызывается Osd_adjustBSplineBoundaryWeights(boundary, wDss). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866403"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBSplineBoundaryWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 179 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBSplineBoundaryWeights(boundary,wDst)
```

Вхождение вызова · строки 179–179

```
179 В теле другой функции вызывается Osd_adjustBSplineBoundaryWeights(boundary, wDst). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866404"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBSplineBoundaryWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 180 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBSplineBoundaryWeights(boundary,wDtt)
```

Вхождение вызова · строки 180–180

```
180 В теле другой функции вызывается Osd_adjustBSplineBoundaryWeights(boundary, wDtt). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866405"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_evalBSplineCurve

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 199 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_evalBSplineCurve(s,sWeights,OSD_OPTIONAL_INIT (wDs,dsWeights),OSD_OPTIONAL_INIT (wDss,dssWeights))
```

Вхождение вызова · строки 199–199

```
199 В теле другой функции вызывается Osd_evalBSplineCurve(s, sWeights, OSD_OPTIONAL_INIT(wDs, dsWeights), OSD_OPTIONAL_INIT(wDss, dssWeights)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866406"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_evalBSplineCurve

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 200 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_evalBSplineCurve(t,tWeights,OSD_OPTIONAL_INIT (wDt,dtWeights),OSD_OPTIONAL_INIT (wDtt,dttWeights))
```

Вхождение вызова · строки 200–200

```
200 В теле другой функции вызывается Osd_evalBSplineCurve(t, tWeights, OSD_OPTIONAL_INIT(wDt, dtWeights), OSD_OPTIONAL_INIT(wDtt, dttWeights)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866407"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_evalBezierCurve

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 284 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_evalBezierCurve(s,OSD_OPTIONAL_INIT (wP,sWeights),OSD_OPTIONAL_INIT (wDs,dsWeights),OSD_OPTIONAL_INIT (wDss,dssWeights))
```

Вхождение вызова · строки 284–284

```
284 В теле другой функции вызывается Osd_evalBezierCurve(s, OSD_OPTIONAL_INIT(wP, sWeights), OSD_OPTIONAL_INIT(wDs, dsWeights), OSD_OPTIONAL_INIT(wDss, dssWeights)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866408"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_evalBezierCurve

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 285 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_evalBezierCurve(t,OSD_OPTIONAL_INIT (wP,tWeights),OSD_OPTIONAL_INIT (wDt,dtWeights),OSD_OPTIONAL_INIT (wDtt,dttWeights))
```

Вхождение вызова · строки 285–285

```
285 В теле другой функции вызывается Osd_evalBezierCurve(t, OSD_OPTIONAL_INIT(wP, tWeights), OSD_OPTIONAL_INIT(wDt, dtWeights), OSD_OPTIONAL_INIT(wDtt, dttWeights)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866409"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_evalBezierCurve

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 344 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_evalBezierCurve(s,Bs,OSD_OPTIONAL_INIT (wDs,Bds),OSD_OPTIONAL_INIT (wDss,Bdss))
```

Вхождение вызова · строки 344–344

```
344 В теле другой функции вызывается Osd_evalBezierCurve(s, Bs, OSD_OPTIONAL_INIT(wDs, Bds), OSD_OPTIONAL_INIT(wDss, Bdss)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866410"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_evalBezierCurve

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 345 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_evalBezierCurve(t,Bt,OSD_OPTIONAL_INIT (wDt,Bdt),OSD_OPTIONAL_INIT (wDtt,Bdtt))
```

Вхождение вызова · строки 345–345

```
345 В теле другой функции вызывается Osd_evalBezierCurve(t, Bt, OSD_OPTIONAL_INIT(wDt, Bdt), OSD_OPTIONAL_INIT(wDtt, Bdtt)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866411"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBoxSplineTriBoundaryWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 857 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBoxSplineTriBoundaryWeights(boundary,wP)
```

Вхождение вызова · строки 857–857

```
857 В теле другой функции вызывается Osd_adjustBoxSplineTriBoundaryWeights(boundary, wP). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866412"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBoxSplineTriBoundaryWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 860 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBoxSplineTriBoundaryWeights(boundary,wDs)
```

Вхождение вызова · строки 860–860

```
860 В теле другой функции вызывается Osd_adjustBoxSplineTriBoundaryWeights(boundary, wDs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866413"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBoxSplineTriBoundaryWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 861 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBoxSplineTriBoundaryWeights(boundary,wDt)
```

Вхождение вызова · строки 861–861

```
861 В теле другой функции вызывается Osd_adjustBoxSplineTriBoundaryWeights(boundary, wDt). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866414"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBoxSplineTriBoundaryWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 864 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBoxSplineTriBoundaryWeights(boundary,wDss)
```

Вхождение вызова · строки 864–864

```
864 В теле другой функции вызывается Osd_adjustBoxSplineTriBoundaryWeights(boundary, wDss). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866415"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBoxSplineTriBoundaryWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 865 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBoxSplineTriBoundaryWeights(boundary,wDst)
```

Вхождение вызова · строки 865–865

```
865 В теле другой функции вызывается Osd_adjustBoxSplineTriBoundaryWeights(boundary, wDst). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866416"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBoxSplineTriBoundaryWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 866 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_adjustBoxSplineTriBoundaryWeights(boundary,wDtt)
```

Вхождение вызова · строки 866–866

```
866 В теле другой функции вызывается Osd_adjustBoxSplineTriBoundaryWeights(boundary, wDtt). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866417"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_evalBivariateMonomialsQuartic

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 884 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_evalBivariateMonomialsQuartic(s,t,stMonomials)
```

Вхождение вызова · строки 884–884

```
884 В теле другой функции вызывается Osd_evalBivariateMonomialsQuartic(s, t, stMonomials). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866418"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_convertBezierWeightsToGregory

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 1136 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_convertBezierWeightsToGregory(BP,G,wP)
```

Вхождение вызова · строки 1136–1136

```
1136 В теле другой функции вызывается Osd_convertBezierWeightsToGregory(BP, G, wP). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866419"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_convertBezierWeightsToGregory

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 1144 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_convertBezierWeightsToGregory(BDs,G,wDs)
```

Вхождение вызова · строки 1144–1144

```
1144 В теле другой функции вызывается Osd_convertBezierWeightsToGregory(BDs, G, wDs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866420"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_convertBezierWeightsToGregory

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 1145 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_convertBezierWeightsToGregory(BDt,G,wDt)
```

Вхождение вызова · строки 1145–1145

```
1145 В теле другой функции вызывается Osd_convertBezierWeightsToGregory(BDt, G, wDt). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866421"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_convertBezierWeightsToGregory

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 1152 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_convertBezierWeightsToGregory(BDss,G,wDss)
```

Вхождение вызова · строки 1152–1152

```
1152 В теле другой функции вызывается Osd_convertBezierWeightsToGregory(BDss, G, wDss). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866422"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_convertBezierWeightsToGregory

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 1153 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_convertBezierWeightsToGregory(BDst,G,wDst)
```

Вхождение вызова · строки 1153–1153

```
1153 В теле другой функции вызывается Osd_convertBezierWeightsToGregory(BDst, G, wDst). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866423"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_convertBezierWeightsToGregory

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 1154 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_convertBezierWeightsToGregory(BDtt,G,wDtt)
```

Вхождение вызова · строки 1154–1154

```
1154 В теле другой функции вызывается Osd_convertBezierWeightsToGregory(BDtt, G, wDtt). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866424"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_evalBezierCurve

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 1174 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_evalBezierCurve(t,wP,wDP,wDP2)
```

Вхождение вызова · строки 1174–1174

```
1174 В теле другой функции вызывается Osd_evalBezierCurve(t, wP, wDP, wDP2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866425"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_evalBSplineCurve

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 1187 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_evalBSplineCurve(t,wP,wDP,wDP2)
```

Вхождение вызова · строки 1187–1187

```
1187 В теле другой функции вызывается Osd_evalBSplineCurve(t, wP, wDP, wDP2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866426"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_evalBivariateMonomialsQuartic

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 1199 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_evalBivariateMonomialsQuartic(s,t,stMonomials)
```

Вхождение вызова · строки 1199–1199

```
1199 В теле другой функции вызывается Osd_evalBivariateMonomialsQuartic(s, t, stMonomials). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866427"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdAdjustBoundaryWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 1260 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdAdjustBoundaryWeights(boundary,sWeights,tWeights)
```

Вхождение вызова · строки 1260–1260

```
1260 В теле другой функции вызывается OsdAdjustBoundaryWeights(boundary, sWeights, tWeights). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866428"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdAdjustBoundaryWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 1273 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdAdjustBoundaryWeights(boundary,dsWeights,dtWeights)
```

Вхождение вызова · строки 1273–1273

```
1273 В теле другой функции вызывается OsdAdjustBoundaryWeights(boundary, dsWeights, dtWeights). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866429"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdAdjustBoundaryWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 1287 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdAdjustBoundaryWeights(boundary,dssWeights,dttWeights)
```

Вхождение вызова · строки 1287–1287

```
1287 В теле другой функции вызывается OsdAdjustBoundaryWeights(boundary, dssWeights, dttWeights). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866430"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_boundBasisBSpline

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 1345 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_boundBasisBSpline(boundary,wP,wDs,wDt,wDss,wDst,wDtt)
```

Вхождение вызова · строки 1345–1345

```
1345 В теле другой функции вызывается Osd_boundBasisBSpline(boundary, wP, wDs, wDt, wDss, wDst, wDtt). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866431"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_boundBasisBSpline

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 1447 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_boundBasisBSpline(boundaryMask,wP,wDs,wDt,wDss,wDst,wDtt)
```

Вхождение вызова · строки 1447–1448

```
1447 В теле другой функции вызывается Osd_boundBasisBSpline( boundaryMask, wP, wDs, wDt, wDss, wDst, wDtt). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866432"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_boundBasisBoxSplineTri

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 1470 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::Osd_boundBasisBoxSplineTri(boundaryMask,wP,wDs,wDt,wDss,wDst,wDtt)
```

Вхождение вызова · строки 1470–1471

```
1470 В теле другой функции вызывается Osd_boundBasisBoxSplineTri( boundaryMask, wP, wDs, wDt, wDss, wDst, wDtt). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866433"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamNormalizeTriangle

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 1557 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamNormalizeTriangle(param,uv)
```

Вхождение вызова · строки 1557–1557

```
1557 В теле другой функции вызывается OsdPatchParamNormalizeTriangle(param, uv). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866434"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamNormalize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasis.h, строка 1565 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamNormalize(param,uv)
```

Вхождение вызова · строки 1565–1565

```
1565 В теле другой функции вызывается OsdPatchParamNormalize(param, uv). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866435"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchCoordInit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasisTypes.h, строка 242 · function

```
OSD_FUNCTION_STORAGE_CLASS OsdPatchCoord OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchCoordInit(int arrayIndex,int patchIndex,int vertIndex,float s,float t)
```

AST · строки 242–252

```
245 Объявляет — OsdPatchCoord coord;
246 Записывает в coord.arrayIndex значение arrayIndex
247 Записывает в coord.patchIndex значение patchIndex
248 Записывает в coord.vertIndex значение vertIndex
249 Записывает в coord.s значение s
250 Записывает в coord.t значение t
251 Возвращает coord
```

<a id="sym-1866436"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchArrayInit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasisTypes.h, строка 266 · function

```
OSD_FUNCTION_STORAGE_CLASS OsdPatchArray OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchArrayInit(int regDesc,int desc,int numPatches,int indexBase,int stride,int primitiveIdBase)
```

AST · строки 266–278

```
270 Объявляет — OsdPatchArray array;
271 Записывает в array.regDesc значение regDesc
272 Записывает в array.desc значение desc
273 Записывает в array.numPatches значение numPatches
274 Записывает в array.indexBase значение indexBase
275 Записывает в array.stride значение stride
276 Записывает в array.primitiveIdBase значение primitiveIdBase
277 Возвращает array
```

<a id="sym-1866437"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamInit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasisTypes.h, строка 289 · function

```
OSD_FUNCTION_STORAGE_CLASS OsdPatchParam OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamInit(int field0,int field1,float sharpness)
```

AST · строки 289–296

```
291 Объявляет — OsdPatchParam param;
292 Записывает в param.field0 значение field0
293 Записывает в param.field1 значение field1
294 Записывает в param.sharpness значение sharpness
295 Возвращает param
```

<a id="sym-1866438"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamGetFaceId

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasisTypes.h, строка 300 · function

```
OSD_FUNCTION_STORAGE_CLASS int OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamGetFaceId(OsdPatchParam param)
```

AST · строки 300–303

```
302 Возвращает (param.field0 & 0xfffffff)
```

<a id="sym-1866439"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamGetU

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasisTypes.h, строка 307 · function

```
OSD_FUNCTION_STORAGE_CLASS int OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamGetU(OsdPatchParam param)
```

AST · строки 307–310

```
309 Возвращает ((param.field1 >> 22) & 0x3ff)
```

<a id="sym-1866440"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamGetV

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasisTypes.h, строка 314 · function

```
OSD_FUNCTION_STORAGE_CLASS int OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamGetV(OsdPatchParam param)
```

AST · строки 314–317

```
316 Возвращает ((param.field1 >> 12) & 0x3ff)
```

<a id="sym-1866441"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamGetTransition

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasisTypes.h, строка 321 · function

```
OSD_FUNCTION_STORAGE_CLASS int OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamGetTransition(OsdPatchParam param)
```

AST · строки 321–324

```
323 Возвращает ((param.field0 >> 28) & 0xf)
```

<a id="sym-1866442"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamGetBoundary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasisTypes.h, строка 328 · function

```
OSD_FUNCTION_STORAGE_CLASS int OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamGetBoundary(OsdPatchParam param)
```

AST · строки 328–331

```
330 Возвращает ((param.field1 >> 7) & 0x1f)
```

<a id="sym-1866443"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamGetNonQuadRoot

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasisTypes.h, строка 335 · function

```
OSD_FUNCTION_STORAGE_CLASS int OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamGetNonQuadRoot(OsdPatchParam param)
```

AST · строки 335–338

```
337 Возвращает ((param.field1 >> 4) & 0x1)
```

<a id="sym-1866444"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamGetDepth

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasisTypes.h, строка 342 · function

```
OSD_FUNCTION_STORAGE_CLASS int OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamGetDepth(OsdPatchParam param)
```

AST · строки 342–345

```
344 Возвращает (param.field1 & 0xf)
```

<a id="sym-1866445"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamGetParamFraction

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasisTypes.h, строка 349 · function

```
OSD_FUNCTION_STORAGE_CLASS OSD_REAL OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamGetParamFraction(OsdPatchParam param)
```

AST · строки 349–353

```
351 Возвращает 1.0f / OSD_REAL_CAST(1 << (OsdPatchParamGetDepth(param) - OsdPatchParamGetNonQuadRoot(param)))
```

<a id="sym-1866446"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamIsRegular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasisTypes.h, строка 357 · function

```
OSD_FUNCTION_STORAGE_CLASS bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamIsRegular(OsdPatchParam param)
```

AST · строки 357–360

```
359 Возвращает (((param.field1 >> 5) & 0x1) != 0)
```

<a id="sym-1866447"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamIsTriangleRotated

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasisTypes.h, строка 364 · function

```
OSD_FUNCTION_STORAGE_CLASS bool OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamIsTriangleRotated(OsdPatchParam param)
```

AST · строки 364–368

```
366 Возвращает ((OsdPatchParamGetU(param) + OsdPatchParamGetV(param)) >= (1 << OsdPatchParamGetDepth(param)))
```

<a id="sym-1866448"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamNormalize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasisTypes.h, строка 407 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamNormalize(param,uv)
```

Вхождение вызова · строки 407–407

```
407 В теле другой функции вызывается OsdPatchParamNormalize(param, uv). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866449"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamUnnormalize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/patchBasisTypes.h, строка 424 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::OsdPatchParamUnnormalize(param,uv)
```

Вхождение вызова · строки 424–424

```
424 В теле другой функции вызывается OsdPatchParamUnnormalize(param, uv). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1866450"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchCoord::PatchCoord

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/types.h, строка 36 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchCoord::PatchCoord(Far::PatchTable::PatchHandle handleArg,float sArg,float tArg)
```

AST · строки 36–37

```
36 Инициализирует — : handle(handleArg), s(sArg), t(tArg)
37 Пустое тело функции.
```

<a id="sym-1866451"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchCoord::PatchCoord

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/types.h, строка 39 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchCoord::PatchCoord()
```

AST · строки 39–43

```
39 Инициализирует — : s(0), t(0)
40 Записывает в handle.arrayIndex значение 0
41 Записывает в handle.patchIndex значение 0
42 Записывает в handle.vertIndex значение 0
```

<a id="sym-1866452"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::PatchArray

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/types.h, строка 51 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::PatchArray(Far::PatchDescriptor desc_in,int numPatches_in,int indexBase_in,int primitiveIdBase_in)
```

AST · строки 51–56

```
52 Инициализирует — : regDesc(desc_in), desc(desc_in), numPatches(numPatches_in), indexBase(indexBase_in), stride(desc_in.GetNumControlVertices()), primitiveIdBase(primitiveIdBase_in)
56 Пустое тело функции.
```

<a id="sym-1866453"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::PatchArray

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/types.h, строка 58 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::PatchArray(Far::PatchDescriptor regDesc_in,Far::PatchDescriptor irregDesc_in,int numPatches_in,int indexBase_in,int primitiveIdBase_in)
```

AST · строки 58–64

```
59 Инициализирует — : regDesc(regDesc_in), desc(irregDesc_in), numPatches(numPatches_in), indexBase(indexBase_in), stride(std::max(regDesc_in.GetNumControlVertices(), irregDesc_in.GetNumControlVertices())), primitiveIdBase(primitiveIdBase_in)
64 Пустое тело функции.
```

<a id="sym-1866454"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::GetDescriptor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/types.h, строка 66 · function

```
Far::PatchDescriptor const & OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::GetDescriptor() const
```

Границы Ctags · строки 66–68

```
67 Возвращает desc
```

<a id="sym-1866455"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::GetDescriptorRegular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/types.h, строка 69 · function

```
Far::PatchDescriptor const & OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::GetDescriptorRegular() const
```

Границы Ctags · строки 69–71

```
70 Возвращает regDesc
```

<a id="sym-1866456"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::GetDescriptorIrregular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/types.h, строка 72 · function

```
Far::PatchDescriptor const & OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::GetDescriptorIrregular() const
```

Границы Ctags · строки 72–74

```
73 Возвращает desc
```

<a id="sym-1866457"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::GetPatchType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/types.h, строка 76 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::GetPatchType() const
```

Возвращает результат desc.GetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–78

```
77 Возвращает desc.GetType()
```

<a id="sym-1866458"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::GetPatchTypeRegular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/types.h, строка 79 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::GetPatchTypeRegular() const
```

Возвращает результат regDesc.GetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–81

```
80 Возвращает regDesc.GetType()
```

<a id="sym-1866459"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::GetPatchTypeIrregular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/types.h, строка 82 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::GetPatchTypeIrregular() const
```

Возвращает результат desc.GetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–84

```
83 Возвращает desc.GetType()
```

<a id="sym-1866460"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::GetNumPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/types.h, строка 86 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::GetNumPatches() const
```

AST · строки 86–88

```
87 Возвращает numPatches
```

<a id="sym-1866461"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::GetIndexBase

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/types.h, строка 89 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::GetIndexBase() const
```

AST · строки 89–91

```
90 Возвращает indexBase
```

<a id="sym-1866462"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::GetStride

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/types.h, строка 92 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::GetStride() const
```

AST · строки 92–94

```
93 Возвращает stride
```

<a id="sym-1866463"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::GetPrimitiveIdBase

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/osd/types.h, строка 95 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Osd::PatchArray::GetPrimitiveIdBase() const
```

AST · строки 95–97

```
96 Возвращает primitiveIdBase
```

<a id="sym-1866464"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetTopologicalSplitType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/bilinearScheme.h, строка 27 · function

```
Split OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetTopologicalSplitType()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_BILINEAR_SCHEME_H
```

AST · строки 27–27

```
27 Возвращает SPLIT_TO_QUADS
```

<a id="sym-1866465"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetRegularFaceSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/bilinearScheme.h, строка 30 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetRegularFaceSize()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_BILINEAR_SCHEME_H
```

AST · строки 30–30

```
30 Возвращает 4
```

<a id="sym-1866466"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetRegularVertexValence

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/bilinearScheme.h, строка 33 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetRegularVertexValence()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_BILINEAR_SCHEME_H
```

AST · строки 33–33

```
33 Возвращает 4
```

<a id="sym-1866467"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetLocalNeighborhoodSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/bilinearScheme.h, строка 36 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetLocalNeighborhoodSize()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_BILINEAR_SCHEME_H
```

AST · строки 36–36

```
36 Возвращает 0
```

<a id="sym-1866468"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeEdgeVertexMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/bilinearScheme.h, строка 45 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeEdgeVertexMask(EDGE const & edge,MASK & mask,Crease::Rule,Crease::Rule) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_BILINEAR_SCHEME_H
```

Передаёт управление assignCreaseMaskForEdge с аргументами edge, mask. Сам вызов записан как отдельная инструкция.

AST · строки 45–49

```
48 Вызывает assignCreaseMaskForEdge(edge, mask)
```

<a id="sym-1866469"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeVertexVertexMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/bilinearScheme.h, строка 54 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeVertexVertexMask(VERTEX const & vertex,MASK & mask,Crease::Rule,Crease::Rule) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_BILINEAR_SCHEME_H
```

Передаёт управление assignCornerMaskForVertex с аргументами vertex, mask. Сам вызов записан как отдельная инструкция.

AST · строки 54–58

```
57 Вызывает assignCornerMaskForVertex(vertex, mask)
```

<a id="sym-1866470"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerLimitMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/bilinearScheme.h, строка 67 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerLimitMask(VERTEX const &,MASK & posMask) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_BILINEAR_SCHEME_H
```

AST · строки 67–75

```
69 Вызывает posMask.SetNumVertexWeights(1)
70 Вызывает posMask.SetNumEdgeWeights(0)
71 Вызывает posMask.SetNumFaceWeights(0)
72 Вызывает posMask.SetFaceWeightsForFaceCenters(false)
74 Записывает в posMask.VertexWeight(0) значение 1.0f
```

<a id="sym-1866471"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseLimitMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/bilinearScheme.h, строка 80 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseLimitMask(VERTEX const & vertex,MASK & posMask,int const[2]) const
```

Передаёт управление assignCornerLimitMask с аргументами vertex, posMask. Сам вызов записан как отдельная инструкция.

AST · строки 80–84

```
83 Вызывает assignCornerLimitMask(vertex, posMask)
```

<a id="sym-1866472"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothLimitMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/bilinearScheme.h, строка 89 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothLimitMask(VERTEX const & vertex,MASK & posMask) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_BILINEAR_SCHEME_H
```

Передаёт управление assignCornerLimitMask с аргументами vertex, posMask. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает assignCornerLimitMask(vertex, posMask)
```

<a id="sym-1866473"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerLimitTangentMasks

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/bilinearScheme.h, строка 101 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerLimitTangentMasks(VERTEX const &,MASK & tan1Mask,MASK & tan2Mask) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_BILINEAR_SCHEME_H
```

AST · строки 101–121

```
104 Вызывает tan1Mask.SetNumVertexWeights(1)
105 Вызывает tan1Mask.SetNumEdgeWeights(2)
106 Вызывает tan1Mask.SetNumFaceWeights(0)
107 Вызывает tan1Mask.SetFaceWeightsForFaceCenters(false)
109 Вызывает tan2Mask.SetNumVertexWeights(1)
110 Вызывает tan2Mask.SetNumEdgeWeights(2)
111 Вызывает tan2Mask.SetNumFaceWeights(0)
112 Вызывает tan2Mask.SetFaceWeightsForFaceCenters(false)
114 Записывает в tan1Mask.VertexWeight(0) значение -1.0f
115 Записывает в tan1Mask.EdgeWeight(0) значение 1.0f
116 Записывает в tan1Mask.EdgeWeight(1) значение 0.0f
118 Записывает в tan2Mask.VertexWeight(0) значение -1.0f
119 Записывает в tan2Mask.EdgeWeight(0) значение 0.0f
120 Записывает в tan2Mask.EdgeWeight(1) значение 1.0f
```

<a id="sym-1866474"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseLimitTangentMasks

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/bilinearScheme.h, строка 126 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseLimitTangentMasks(VERTEX const & vertex,MASK & tan1Mask,MASK & tan2Mask,int const[2]) const
```

Передаёт управление assignCornerLimitTangentMasks с аргументами vertex, tan1Mask, tan2Mask. Сам вызов записан как отдельная инструкция.

AST · строки 126–130

```
129 Вызывает assignCornerLimitTangentMasks(vertex, tan1Mask, tan2Mask)
```

<a id="sym-1866475"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothLimitTangentMasks

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/bilinearScheme.h, строка 135 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothLimitTangentMasks(VERTEX const & vertex,MASK & tan1Mask,MASK & tan2Mask) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_BILINEAR_SCHEME_H
```

Передаёт управление assignCornerLimitTangentMasks с аргументами vertex, tan1Mask, tan2Mask. Сам вызов записан как отдельная инструкция.

AST · строки 135–139

```
138 Вызывает assignCornerLimitTangentMasks(vertex, tan1Mask, tan2Mask)
```

<a id="sym-1866476"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetTopologicalSplitType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/catmarkScheme.h, строка 30 · function

```
Split OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetTopologicalSplitType()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_CATMARK_SCHEME_H
```

AST · строки 30–30

```
30 Возвращает SPLIT_TO_QUADS
```

<a id="sym-1866477"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetRegularFaceSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/catmarkScheme.h, строка 33 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetRegularFaceSize()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_CATMARK_SCHEME_H
```

AST · строки 33–33

```
33 Возвращает 4
```

<a id="sym-1866478"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetRegularVertexValence

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/catmarkScheme.h, строка 36 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetRegularVertexValence()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_CATMARK_SCHEME_H
```

AST · строки 36–36

```
36 Возвращает 4
```

<a id="sym-1866479"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetLocalNeighborhoodSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/catmarkScheme.h, строка 39 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetLocalNeighborhoodSize()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_CATMARK_SCHEME_H
```

AST · строки 39–39

```
39 Возвращает 1
```

<a id="sym-1866480"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothMaskForEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/catmarkScheme.h, строка 54 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothMaskForEdge(EDGE const & edge,MASK & mask) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_CATMARK_SCHEME_H
```

AST · строки 54–121

```
56 Операция — typedef typename MASK::Weight Weight;
58 Объявляет — int faceCount = edge.GetNumFaces();
60 Вызывает mask.SetNumVertexWeights(2)
61 Вызывает mask.SetNumEdgeWeights(0)
62 Вызывает mask.SetNumFaceWeights(faceCount)
63 Вызывает mask.SetFaceWeightsForFaceCenters(true)
69 Объявляет — bool face0IsTri = false;
70 Объявляет — bool face1IsTri = false;
71 Объявляет — bool useTriangleOption = (_options.GetTriangleSubdivision() == Options::TRI_SUB_SMOOTH);
72 Если (useTriangleOption)
73   Если (faceCount == 2)
79     Объявляет — int vertsPerFace[2];
80     Вызывает edge.GetNumVerticesPerFace(vertsPerFace)
82     Записывает в face0IsTri значение (vertsPerFace[0] == 3)
83     Записывает в face1IsTri значение (vertsPerFace[1] == 3)
84     Записывает в useTriangleOption значение face0IsTri || face1IsTri
85   Иначе
86     Записывает в useTriangleOption значение false
90 Если (! useTriangleOption)
91   Записывает в mask.VertexWeight(0) значение 0.25f
92   Записывает в mask.VertexWeight(1) значение 0.25f
94   Если (faceCount == 2)
95     Записывает в mask.FaceWeight(0) значение 0.25f
96     Записывает в mask.FaceWeight(1) значение 0.25f
97   Иначе
98     Объявляет — Weight fWeight = 0.5f / (Weight)faceCount;
99     Цикл — for (int i = 0; i < faceCount; ++i)
100       Записывает в mask.FaceWeight(i) значение fWeight
103 Иначе
107   Объявляет — const Weight CATMARK_SMOOTH_TRI_EDGE_WEIGHT = (Weight) 0.470;
109   Объявляет — Weight f0Weight = face0IsTri ? CATMARK_SMOOTH_TRI_EDGE_WEIGHT : 0.25f;
110   Объявляет — Weight f1Weight = face1IsTri ? CATMARK_SMOOTH_TRI_EDGE_WEIGHT : 0.25f;
112   Объявляет — Weight fWeight = 0.5f * (f0Weight + f1Weight);
113   Объявляет — Weight vWeight = 0.5f * (1.0f - 2.0f * fWeight);
115   Записывает в mask.VertexWeight(0) значение vWeight
116   Записывает в mask.VertexWeight(1) значение vWeight
118   Записывает в mask.FaceWeight(0) значение fWeight
119   Записывает в mask.FaceWeight(1) значение fWeight
```

<a id="sym-1866481"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseMaskForVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/catmarkScheme.h, строка 131 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseMaskForVertex(VERTEX const & vertex,MASK & mask,int const creaseEnds[2]) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_CATMARK_SCHEME_H
```

AST · строки 131–151

```
133 Операция — typedef typename MASK::Weight Weight;
135 Объявляет — int valence = vertex.GetNumEdges();
137 Вызывает mask.SetNumVertexWeights(1)
138 Вызывает mask.SetNumEdgeWeights(valence)
139 Вызывает mask.SetNumFaceWeights(0)
140 Вызывает mask.SetFaceWeightsForFaceCenters(false)
142 Объявляет — Weight vWeight = 0.75f;
143 Объявляет — Weight eWeight = 0.125f;
145 Записывает в mask.VertexWeight(0) значение vWeight
146 Цикл — for (int i = 0; i < valence; ++i)
147   Записывает в mask.EdgeWeight(i) значение 0.0f
149 Записывает в mask.EdgeWeight(creaseEnds[0]) значение eWeight
150 Записывает в mask.EdgeWeight(creaseEnds[1]) значение eWeight
```

<a id="sym-1866482"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothMaskForVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/catmarkScheme.h, строка 156 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothMaskForVertex(VERTEX const & vertex,MASK & mask) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_CATMARK_SCHEME_H
```

AST · строки 156–183

```
158 Операция — typedef typename MASK::Weight Weight;
165 Вызывает assert(vertex.GetNumFaces() == vertex.GetNumEdges())
167 Объявляет — int valence = vertex.GetNumFaces();
169 Вызывает mask.SetNumVertexWeights(1)
170 Вызывает mask.SetNumEdgeWeights(valence)
171 Вызывает mask.SetNumFaceWeights(valence)
172 Вызывает mask.SetFaceWeightsForFaceCenters(true)
174 Объявляет — Weight vWeight = (Weight)(valence - 2) / (Weight)valence;
175 Объявляет — Weight fWeight = 1.0f / (Weight)(valence * valence);
176 Объявляет — Weight eWeight = fWeight;
178 Записывает в mask.VertexWeight(0) значение vWeight
179 Цикл — for (int i = 0; i < valence; ++i)
180   Записывает в mask.EdgeWeight(i) значение eWeight
181   Записывает в mask.FaceWeight(i) значение fWeight
```

<a id="sym-1866483"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerLimitMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/catmarkScheme.h, строка 191 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerLimitMask(VERTEX const &,MASK & posMask) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_CATMARK_SCHEME_H
```

AST · строки 191–199

```
193 Вызывает posMask.SetNumVertexWeights(1)
194 Вызывает posMask.SetNumEdgeWeights(0)
195 Вызывает posMask.SetNumFaceWeights(0)
196 Вызывает posMask.SetFaceWeightsForFaceCenters(false)
198 Записывает в posMask.VertexWeight(0) значение 1.0f
```

<a id="sym-1866484"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseLimitMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/catmarkScheme.h, строка 204 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseLimitMask(VERTEX const & vertex,MASK & posMask,int const creaseEnds[2]) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_CATMARK_SCHEME_H
```

AST · строки 204–225

```
207 Операция — typedef typename MASK::Weight Weight;
209 Объявляет — int valence = vertex.GetNumEdges();
211 Вызывает posMask.SetNumVertexWeights(1)
212 Вызывает posMask.SetNumEdgeWeights(valence)
213 Вызывает posMask.SetNumFaceWeights(0)
214 Вызывает posMask.SetFaceWeightsForFaceCenters(false)
216 Объявляет — Weight vWeight = (Weight)(2.0 / 3.0);
217 Объявляет — Weight eWeight = (Weight)(1.0 / 6.0);
219 Записывает в posMask.VertexWeight(0) значение vWeight
220 Цикл — for (int i = 0; i < valence; ++i)
221   Записывает в posMask.EdgeWeight(i) значение 0.0f
223 Записывает в posMask.EdgeWeight(creaseEnds[0]) значение eWeight
224 Записывает в posMask.EdgeWeight(creaseEnds[1]) значение eWeight
```

<a id="sym-1866485"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothLimitMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/catmarkScheme.h, строка 230 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothLimitMask(VERTEX const & vertex,MASK & posMask) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_CATMARK_SCHEME_H
```

AST · строки 230–275

```
232 Операция — typedef typename MASK::Weight Weight;
234 Объявляет — int valence = vertex.GetNumFaces();
235 Если (valence == 2)
236   Вызывает assignCornerLimitMask(vertex, posMask)
237   Завершает вызов без значения
240 Вызывает posMask.SetNumVertexWeights(1)
241 Вызывает posMask.SetNumEdgeWeights(valence)
242 Вызывает posMask.SetNumFaceWeights(valence)
243 Вызывает posMask.SetFaceWeightsForFaceCenters(false)
246 Если (valence == 4)
247   Объявляет — Weight fWeight = (Weight)(1.0 / 36.0);
248   Объявляет — Weight eWeight = (Weight)(1.0 / 9.0);
249   Объявляет — Weight vWeight = (Weight)(4.0 / 9.0);
251   Записывает в posMask.VertexWeight(0) значение vWeight
253   Записывает в posMask.EdgeWeight(0) значение eWeight
254   Записывает в posMask.EdgeWeight(1) значение eWeight
255   Записывает в posMask.EdgeWeight(2) значение eWeight
256   Записывает в posMask.EdgeWeight(3) значение eWeight
258   Записывает в posMask.FaceWeight(0) значение fWeight
259   Записывает в posMask.FaceWeight(1) значение fWeight
260   Записывает в posMask.FaceWeight(2) значение fWeight
261   Записывает в posMask.FaceWeight(3) значение fWeight
262 Иначе
263   Объявляет — Weight Valence = (Weight) valence;
265   Объявляет — Weight fWeight = 1.0f / (Valence * (Valence + 5.0f));
266   Объявляет — Weight eWeight = 4.0f * fWeight;
267   Объявляет — Weight vWeight = 1.0f - Valence * (eWeight + fWeight);
269   Записывает в posMask.VertexWeight(0) значение vWeight
270   Цикл — for (int i = 0; i < valence; ++i)
271     Записывает в posMask.EdgeWeight(i) значение eWeight
272     Записывает в posMask.FaceWeight(i) значение fWeight
```

<a id="sym-1866486"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerLimitTangentMasks

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/catmarkScheme.h, строка 284 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerLimitTangentMasks(VERTEX const & vertex,MASK & tan1Mask,MASK & tan2Mask) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_CATMARK_SCHEME_H
```

AST · строки 284–312

```
287 Объявляет — int valence = vertex.GetNumEdges();
289 Вызывает tan1Mask.SetNumVertexWeights(1)
290 Вызывает tan1Mask.SetNumEdgeWeights(valence)
291 Вызывает tan1Mask.SetNumFaceWeights(0)
292 Вызывает tan1Mask.SetFaceWeightsForFaceCenters(false)
294 Вызывает tan2Mask.SetNumVertexWeights(1)
295 Вызывает tan2Mask.SetNumEdgeWeights(valence)
296 Вызывает tan2Mask.SetNumFaceWeights(0)
297 Вызывает tan2Mask.SetFaceWeightsForFaceCenters(false)
300 Записывает в tan1Mask.VertexWeight(0) значение -1.0f
301 Записывает в tan1Mask.EdgeWeight(0) значение 1.0f
302 Записывает в tan1Mask.EdgeWeight(1) значение 0.0f
304 Записывает в tan2Mask.VertexWeight(0) значение -1.0f
305 Записывает в tan2Mask.EdgeWeight(0) значение 0.0f
306 Записывает в tan2Mask.EdgeWeight(1) значение 1.0f
308 Цикл — for (int i = 2; i < valence; ++i)
309   Записывает в tan1Mask.EdgeWeight(i) значение 0.0f
310   Записывает в tan2Mask.EdgeWeight(i) значение 0.0f
```

<a id="sym-1866487"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseLimitTangentMasks

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/catmarkScheme.h, строка 317 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseLimitTangentMasks(VERTEX const & vertex,MASK & tan1Mask,MASK & tan2Mask,int const creaseEnds[2]) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_CATMARK_SCHEME_H
```

AST · строки 317–431

```
320 Операция — typedef typename MASK::Weight Weight;
329 Объявляет — int numEdges = vertex.GetNumEdges();
330 Объявляет — int numFaces = vertex.GetNumFaces();
332 Вызывает tan1Mask.SetNumVertexWeights(1)
333 Вызывает tan1Mask.SetNumEdgeWeights(numEdges)
334 Вызывает tan1Mask.SetNumFaceWeights(numFaces)
335 Вызывает tan1Mask.SetFaceWeightsForFaceCenters(false)
337 Записывает в tan1Mask.VertexWeight(0) значение 0.0f
338 Цикл — for (int i = 0; i < numEdges; ++i)
339   Записывает в tan1Mask.EdgeWeight(i) значение 0.0f
341 Цикл — for (int i = 0; i < numFaces; ++i)
342   Записывает в tan1Mask.FaceWeight(i) значение 0.0f
345 Записывает в tan1Mask.EdgeWeight(creaseEnds[0]) значение 0.5f
346 Записывает в tan1Mask.EdgeWeight(creaseEnds[1]) значение -0.5f
357 Вызывает tan2Mask.SetNumVertexWeights(1)
358 Вызывает tan2Mask.SetNumEdgeWeights(numEdges)
359 Вызывает tan2Mask.SetNumFaceWeights(numFaces)
360 Вызывает tan2Mask.SetFaceWeightsForFaceCenters(false)
363 Цикл — for (int i = 0; i < creaseEnds[0]; ++i)
364   Записывает в tan2Mask.EdgeWeight(i) значение 0.0f
365   Записывает в tan2Mask.FaceWeight(i) значение 0.0f
369 Объявляет — int interiorEdgeCount = creaseEnds[1] - creaseEnds[0] - 1;
370 Если (interiorEdgeCount == 1)
373   Записывает в tan2Mask.VertexWeight(0) значение (Weight)(-4.0 / 6.0)
375   Записывает в tan2Mask.EdgeWeight(creaseEnds[0]) значение (Weight)(-1.0 / 6.0)
376   Записывает в tan2Mask.EdgeWeight(creaseEnds[0] + 1) значение (Weight)( 4.0 / 6.0)
377   Записывает в tan2Mask.EdgeWeight(creaseEnds[1]) значение (Weight)(-1.0 / 6.0)
379   Записывает в tan2Mask.FaceWeight(creaseEnds[0]) значение (Weight)(1.0 / 6.0)
380   Записывает в tan2Mask.FaceWeight(creaseEnds[0] + 1) значение (Weight)(1.0 / 6.0)
381 Иначе
381   Если (interiorEdgeCount > 1)
384     Объявляет — double k = (double) (interiorEdgeCount + 1);
385     Объявляет — double theta = M_PI / k;
387     Объявляет — double cosTheta = std::cos(theta);
388     Объявляет — double sinTheta = std::sin(theta);
391     Объявляет — double commonDenom = 1.0f / (k * (3.0f + cosTheta));
392     Объявляет — double R = (cosTheta + 1.0f) / sinTheta;
394     Объявляет — double vertexWeight = 4.0f * R * (cosTheta - 1.0f);
395     Объявляет — double creaseWeight = -R * (1.0f + 2.0f * cosTheta);
397     Записывает в tan2Mask.VertexWeight(0) значение (Weight) (vertexWeight * commonDenom)
399     Записывает в tan2Mask.EdgeWeight(creaseEnds[0]) значение (Weight) (creaseWeight * commonDenom)
400     Записывает в tan2Mask.EdgeWeight(creaseEnds[1]) значение (Weight) (creaseWeight * commonDenom)
402     Записывает в tan2Mask.FaceWeight(creaseEnds[0]) значение (Weight) (sinTheta * commonDenom)
404     Объявляет — double sinThetaI = 0.0f;
405     Объявляет — double sinThetaIplus1 = sinTheta;
406     Цикл — for (int i = 1; i < k; ++i)
407       Записывает в sinThetaI значение sinThetaIplus1
408       Записывает в sinThetaIplus1 значение std::sin((i+1)*theta)
410       Записывает в tan2Mask.EdgeWeight(creaseEnds[0] + i) значение (Weight) ((4.0f * sinThetaI) * commonDenom)
411       Записывает в tan2Mask.FaceWeight(creaseEnds[0] + i) значение (Weight) ((sinThetaI + sinThetaIplus1) * commonDenom)
413   Иначе
416     Записывает в tan2Mask.VertexWeight(0) значение -6.0f
418     Записывает в tan2Mask.EdgeWeight(creaseEnds[0]) значение 3.0f
419     Записывает в tan2Mask.EdgeWeight(creaseEnds[1]) значение 3.0f
421     Записывает в tan2Mask.FaceWeight(creaseEnds[0]) значение 0.0f
425 Цикл — for (int i = creaseEnds[1]; i < numFaces; ++i)
426   Записывает в tan2Mask.FaceWeight(i) значение 0.0f
428 Цикл — for (int i = creaseEnds[1] + 1; i < numEdges; ++i)
429   Записывает в tan2Mask.EdgeWeight(i) значение 0.0f
```

<a id="sym-1866488"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothLimitTangentMasks

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/catmarkScheme.h, строка 436 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothLimitTangentMasks(VERTEX const & vertex,MASK & tan1Mask,MASK & tan2Mask) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_CATMARK_SCHEME_H
```

AST · строки 436–511

```
439 Операция — typedef typename MASK::Weight Weight;
441 Объявляет — int valence = vertex.GetNumFaces();
442 Если (valence == 2)
443   Вызывает assignCornerLimitTangentMasks(vertex, tan1Mask, tan2Mask)
444   Завершает вызов без значения
448 Вызывает tan1Mask.SetNumVertexWeights(1)
449 Вызывает tan1Mask.SetNumEdgeWeights(valence)
450 Вызывает tan1Mask.SetNumFaceWeights(valence)
451 Вызывает tan1Mask.SetFaceWeightsForFaceCenters(false)
453 Записывает в tan1Mask.VertexWeight(0) значение 0.0f
455 Если (valence == 4)
456   Записывает в tan1Mask.EdgeWeight(0) значение 4.0f
457   Записывает в tan1Mask.EdgeWeight(1) значение 0.0f
458   Записывает в tan1Mask.EdgeWeight(2) значение -4.0f
459   Записывает в tan1Mask.EdgeWeight(3) значение 0.0f
461   Записывает в tan1Mask.FaceWeight(0) значение 1.0f
462   Записывает в tan1Mask.FaceWeight(1) значение -1.0f
463   Записывает в tan1Mask.FaceWeight(2) значение -1.0f
464   Записывает в tan1Mask.FaceWeight(3) значение 1.0f
465 Иначе
466   Объявляет — double theta = 2.0f * M_PI / (double)valence;
468   Объявляет — double cosTheta = std::cos(theta);
469   Объявляет — double cosHalfTheta = std::cos(theta * 0.5f);
471   Объявляет — double lambda = (5.0 / 16.0) + (1.0 / 16.0) * (cosTheta + cosHalfTheta * std::sqrt(2.0f * (9.0f + cosTheta)));
474   Объявляет — double edgeWeightScale = 4.0f;
475   Объявляет — double faceWeightScale = 1.0f / (4.0f * lambda - 1.0f);
477   Цикл — for (int i = 0; i < valence; ++i)
478     Объявляет — double cosThetaI = std::cos( i * theta);
479     Объявляет — double cosThetaIplus1 = std::cos((i+1)* theta);
481     Записывает в tan1Mask.EdgeWeight(i) значение (Weight) (edgeWeightScale * cosThetaI)
482     Записывает в tan1Mask.FaceWeight(i) значение (Weight) (faceWeightScale * (cosThetaI + cosThetaIplus1))
487 Вызывает tan2Mask.SetNumVertexWeights(1)
488 Вызывает tan2Mask.SetNumEdgeWeights(valence)
489 Вызывает tan2Mask.SetNumFaceWeights(valence)
490 Вызывает tan2Mask.SetFaceWeightsForFaceCenters(false)
492 Записывает в tan2Mask.VertexWeight(0) значение 0.0f
493 Если (valence == 4)
494   Записывает в tan2Mask.EdgeWeight(0) значение 0.0f
495   Записывает в tan2Mask.EdgeWeight(1) значение 4.0f
496   Записывает в tan2Mask.EdgeWeight(2) значение 0.0f
497   Записывает в tan2Mask.EdgeWeight(3) значение -4.0f
499   Записывает в tan2Mask.FaceWeight(0) значение 1.0f
500   Записывает в tan2Mask.FaceWeight(1) значение 1.0f
501   Записывает в tan2Mask.FaceWeight(2) значение -1.0f
502   Записывает в tan2Mask.FaceWeight(3) значение -1.0f
503 Иначе
504   Записывает в tan2Mask.EdgeWeight(0) значение tan1Mask.EdgeWeight(valence-1)
505   Записывает в tan2Mask.FaceWeight(0) значение tan1Mask.FaceWeight(valence-1)
506   Цикл — for (int i = 1; i < valence; ++i)
507     Записывает в tan2Mask.EdgeWeight(i) значение tan1Mask.EdgeWeight(i-1)
508     Записывает в tan2Mask.FaceWeight(i) значение tan1Mask.FaceWeight(i-1)
```

<a id="sym-1866489"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::IsSmooth

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 53 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::IsSmooth(float sharpness)
```

Результат определяет оператор <= для левого операнда sharpness и правого операнда SHARPNESS_SMOOTH.

AST · строки 53–53

```
53 Возвращает sharpness <= SHARPNESS_SMOOTH
```

<a id="sym-1866490"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::IsSharp

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 54 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::IsSharp(float sharpness)
```

Результат определяет оператор > для левого операнда sharpness и правого операнда SHARPNESS_SMOOTH.

AST · строки 54–54

```
54 Возвращает sharpness > SHARPNESS_SMOOTH
```

<a id="sym-1866491"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::IsInfinite

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 55 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::IsInfinite(float sharpness)
```

Результат определяет оператор >= для левого операнда sharpness и правого операнда SHARPNESS_INFINITE.

AST · строки 55–55

```
55 Возвращает sharpness >= SHARPNESS_INFINITE
```

<a id="sym-1866492"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::IsSemiSharp

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 56 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::IsSemiSharp(float sharpness)
```

AST · строки 56–56

```
56 Возвращает (SHARPNESS_SMOOTH < sharpness) && (sharpness < SHARPNESS_INFINITE)
```

<a id="sym-1866493"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::Crease

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 74 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::Crease()
```

AST · строки 74–74

```
74 Инициализирует — : _options()
74 Пустое тело функции.
```

<a id="sym-1866494"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::Crease

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 75 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::Crease(Options const & options)
```

AST · строки 75–75

```
75 Инициализирует — : _options(options)
75 Пустое тело функции.
```

<a id="sym-1866495"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::~Crease

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 76 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::~Crease()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1866496"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::IsUniform

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 78 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::IsUniform() const
```

AST · строки 78–78

```
78 Возвращает _options.GetCreasingMethod() == Options::CREASE_UNIFORM
```

<a id="sym-1866497"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::SharpenBoundaryEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 87 · prototype

```
float OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::SharpenBoundaryEdge(float edgeSharpness) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866508)

Комментарий исходника

```
@{
Optional sharp features:
Since options treat certain topological features as infinitely sharp -- boundaries
or (in future) non-manifold features -- sharpness values should be adjusted before use.
The following methods will adjust (by return) specific values according to the options
applied.
```

<a id="sym-1866498"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::SharpenBoundaryVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 88 · prototype

```
float OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::SharpenBoundaryVertex(float edgeSharpness) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866509)

<a id="sym-1866499"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::SubdivideUniformSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 107 · prototype

```
float OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::SubdivideUniformSharpness(float vertexOrEdgeSharpness) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866511)

Комментарий исходника

```
@{
Sharpness subdivision:
The computation of a Uniform subdivided sharpness value is as follows:
- Smooth edges or verts stay Smooth
- Sharp edges or verts stay Sharp
- semi-sharp edges or verts are decremented by 1.0
but for Chaikin (and potentially future non-uniform schemes that improve upon it) the
computation is more involved.  In the case of edges in particular, the sharpness of a
child edge is determined by the sharpness in the neighborhood of the end vertex
corresponding to the child.  For this reason, an alternative to subdividing sharpness
that computes all child edges around a vertex is given.
```

<a id="sym-1866500"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::SubdivideVertexSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 109 · prototype

```
float OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::SubdivideVertexSharpness(float vertexSharpness) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866512)

<a id="sym-1866501"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::SubdivideEdgeSharpnessAtVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 111 · prototype

```
float OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::SubdivideEdgeSharpnessAtVertex(float edgeSharpness,int incidentEdgeCountAtEndVertex,float const * edgeSharpnessAroundEndVertex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866502"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::SubdivideEdgeSharpnessesAroundVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 115 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::SubdivideEdgeSharpnessesAroundVertex(int incidentEdgeCountAtVertex,float const * incidentEdgeSharpnessAroundVertex,float * childEdgesSharpnessAroundVertex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866503"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::DetermineVertexVertexRule

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 127 · prototype

```
Rule OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::DetermineVertexVertexRule(float vertexSharpness,int incidentEdgeCount,float const * incidentEdgeSharpness) const
```

Комментарий исходника

```
@{
Rule determination:
Mask queries do not require the Rule to be known, it can be determined from
the information provided, but it is generally more efficient when the Rule is known
and provided.  In particular, the Smooth case dominates and is known to be applicable
based on the origin of the vertex without inspection of sharpness.
```

<a id="sym-1866504"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::DetermineVertexVertexRule

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 130 · prototype

```
Rule OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::DetermineVertexVertexRule(float vertexSharpness,int sharpEdgeCount) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866505"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::ComputeFractionalWeightAtVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 145 · prototype

```
float OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::ComputeFractionalWeightAtVertex(float vertexSharpness,float childVertexSharpness,int incidentEdgeCount,float const * incidentEdgeSharpness,float const * childEdgesSharpness) const
```

Комментарий исходника

```
\brief Transitional weighting:
When the rules applicable to a parent vertex and its child differ, one or more
sharpness values has "decayed" to zero.  Both rules are then applicable and blended
by a weight between 0 and 1 that reflects the transition.  Most often this will be
a single sharpness value that decays from within the interval [0,1] to zero -- and
the weight to apply is exactly that sharpness value -- but more than one may decay,
and values > 1 may also decay to 0 in a single step while others within [0,1] may
remain > 0.
So to properly determine a transitional weight, sharpness values for both the
parent and child must be inspected, combined and clamped accordingly.
```

<a id="sym-1866506"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::GetSharpEdgePairOfCrease

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 151 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::GetSharpEdgePairOfCrease(float const * incidentEdgeSharpness,int incidentEdgeCount,int sharpEdgePair[2]) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866513)

<a id="sym-1866507"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::decrementSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 161 · prototype

```
float OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::decrementSharpness(float sharpness) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866510)

<a id="sym-1866508"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::SharpenBoundaryEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 172 · function

```
float OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::SharpenBoundaryEdge(float) const
```

AST · строки 172–180

```
179 Возвращает SHARPNESS_INFINITE
```

<a id="sym-1866509"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::SharpenBoundaryVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 183 · function

```
float OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::SharpenBoundaryVertex(float vertexSharpness) const
```

AST · строки 183–187

```
185 Возвращает (_options.GetVtxBoundaryInterpolation() == Options::VTX_BOUNDARY_EDGE_AND_CORNER) ? SHARPNESS_INFINITE : vertexSharpness
```

<a id="sym-1866510"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::decrementSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 190 · function

```
float OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::decrementSharpness(float sharpness) const
```

AST · строки 190–196

```
192 Если (IsSmooth(sharpness))
192   Возвращает Crease::SHARPNESS_SMOOTH
193 Если (IsInfinite(sharpness))
193   Возвращает Crease::SHARPNESS_INFINITE
194 Если (sharpness > 1.0f)
194   Возвращает (sharpness - 1.0f)
195 Возвращает Crease::SHARPNESS_SMOOTH
```

<a id="sym-1866511"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::SubdivideUniformSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 199 · function

```
float OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::SubdivideUniformSharpness(float vertexOrEdgeSharpness) const
```

Возвращает результат decrementSharpness с аргументами vertexOrEdgeSharpness. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает decrementSharpness(vertexOrEdgeSharpness)
```

<a id="sym-1866512"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::SubdivideVertexSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 205 · function

```
float OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::SubdivideVertexSharpness(float vertexSharpness) const
```

Возвращает результат decrementSharpness с аргументами vertexSharpness. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает decrementSharpness(vertexSharpness)
```

<a id="sym-1866513"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::GetSharpEdgePairOfCrease

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/crease.h, строка 211 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Crease::GetSharpEdgePairOfCrease(float const * incidentEdgeSharpness,int incidentEdgeCount,int sharpEdgePair[2]) const
```

AST · строки 211–222

```
217 Записывает в sharpEdgePair[0] значение 0
218 Цикл с условием — while (IsSmooth(incidentEdgeSharpness[sharpEdgePair[0]]))
218   Операция — ++ sharpEdgePair[0]
220 Записывает в sharpEdgePair[1] значение incidentEdgeCount - 1
221 Цикл с условием — while (IsSmooth(incidentEdgeSharpness[sharpEdgePair[1]]))
221   Операция — -- sharpEdgePair[1]
```

<a id="sym-1866514"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetTopologicalSplitType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/loopScheme.h, строка 31 · function

```
Split OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetTopologicalSplitType()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_LOOP_SCHEME_H
```

AST · строки 31–31

```
31 Возвращает SPLIT_TO_TRIS
```

<a id="sym-1866515"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetRegularFaceSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/loopScheme.h, строка 34 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetRegularFaceSize()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_LOOP_SCHEME_H
```

AST · строки 34–34

```
34 Возвращает 3
```

<a id="sym-1866516"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetRegularVertexValence

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/loopScheme.h, строка 37 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetRegularVertexValence()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_LOOP_SCHEME_H
```

AST · строки 37–37

```
37 Возвращает 6
```

<a id="sym-1866517"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetLocalNeighborhoodSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/loopScheme.h, строка 40 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetLocalNeighborhoodSize()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_LOOP_SCHEME_H
```

AST · строки 40–40

```
40 Возвращает 1
```

<a id="sym-1866518"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseMaskForEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/loopScheme.h, строка 53 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseMaskForEdge(EDGE const &,MASK & mask) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_LOOP_SCHEME_H
```

AST · строки 53–62

```
55 Вызывает mask.SetNumVertexWeights(2)
56 Вызывает mask.SetNumEdgeWeights(0)
57 Вызывает mask.SetNumFaceWeights(0)
58 Вызывает mask.SetFaceWeightsForFaceCenters(false)
60 Записывает в mask.VertexWeight(0) значение 0.5f
61 Записывает в mask.VertexWeight(1) значение 0.5f
```

<a id="sym-1866519"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothMaskForEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/loopScheme.h, строка 67 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothMaskForEdge(EDGE const & edge,MASK & mask) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_LOOP_SCHEME_H
```

AST · строки 67–112

```
69 Объявляет — int faceCount = edge.GetNumFaces();
71 Вызывает mask.SetNumVertexWeights(2)
72 Вызывает mask.SetNumEdgeWeights(0)
73 Вызывает mask.SetNumFaceWeights(faceCount)
74 Вызывает mask.SetFaceWeightsForFaceCenters(false)
93 Операция — typedef typename MASK::Weight Weight;
95 Объявляет — Weight vWeight = mask.AreFaceWeightsForFaceCenters() ? 0.125f : 0.375f;
96 Объявляет — Weight fWeight = mask.AreFaceWeightsForFaceCenters() ? 0.375f : 0.125f;
98 Записывает в mask.VertexWeight(0) значение vWeight
99 Записывает в mask.VertexWeight(1) значение vWeight
101 Если (faceCount == 2)
102   Записывает в mask.FaceWeight(0) значение fWeight
103   Записывает в mask.FaceWeight(1) значение fWeight
104 Иначе
107   Обновляет fWeight операцией *= с 2.0f / (Weight) faceCount
108   Цикл — for (int i = 0; i < faceCount; ++i)
109     Записывает в mask.FaceWeight(i) значение fWeight
```

<a id="sym-1866520"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerMaskForVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/loopScheme.h, строка 125 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerMaskForVertex(VERTEX const &,MASK & mask) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_LOOP_SCHEME_H
```

AST · строки 125–133

```
127 Вызывает mask.SetNumVertexWeights(1)
128 Вызывает mask.SetNumEdgeWeights(0)
129 Вызывает mask.SetNumFaceWeights(0)
130 Вызывает mask.SetFaceWeightsForFaceCenters(false)
132 Записывает в mask.VertexWeight(0) значение 1.0f
```

<a id="sym-1866521"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseMaskForVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/loopScheme.h, строка 138 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseMaskForVertex(VERTEX const & vertex,MASK & mask,int const creaseEnds[2]) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_LOOP_SCHEME_H
```

AST · строки 138–158

```
140 Операция — typedef typename MASK::Weight Weight;
142 Объявляет — int valence = vertex.GetNumEdges();
144 Вызывает mask.SetNumVertexWeights(1)
145 Вызывает mask.SetNumEdgeWeights(valence)
146 Вызывает mask.SetNumFaceWeights(0)
147 Вызывает mask.SetFaceWeightsForFaceCenters(false)
149 Объявляет — Weight vWeight = 0.75f;
150 Объявляет — Weight eWeight = 0.125f;
152 Записывает в mask.VertexWeight(0) значение vWeight
153 Цикл — for (int i = 0; i < valence; ++i)
154   Записывает в mask.EdgeWeight(i) значение 0.0f
156 Записывает в mask.EdgeWeight(creaseEnds[0]) значение eWeight
157 Записывает в mask.EdgeWeight(creaseEnds[1]) значение eWeight
```

<a id="sym-1866522"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothMaskForVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/loopScheme.h, строка 163 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothMaskForVertex(VERTEX const & vertex,MASK & mask) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_LOOP_SCHEME_H
```

AST · строки 163–197

```
165 Операция — typedef typename MASK::Weight Weight;
167 Объявляет — int valence = vertex.GetNumFaces();
169 Вызывает mask.SetNumVertexWeights(1)
170 Вызывает mask.SetNumEdgeWeights(valence)
171 Вызывает mask.SetNumFaceWeights(0)
172 Вызывает mask.SetFaceWeightsForFaceCenters(false)
175 Объявляет — Weight eWeight = (Weight) 0.0625f;
176 Объявляет — Weight vWeight = (Weight) 0.625f;
178 Если (valence != 6)
183   Объявляет — double dValence = (double) valence;
184   Объявляет — double invValence = 1.0f / dValence;
185   Объявляет — double cosTheta = std::cos(M_PI * 2.0f * invValence);
187   Объявляет — double beta = 0.25f * cosTheta + 0.375f;
189   Записывает в eWeight значение (Weight) ((0.625f - (beta * beta)) * invValence)
190   Записывает в vWeight значение (Weight) (1.0f - (eWeight * dValence))
193 Записывает в mask.VertexWeight(0) значение vWeight
194 Цикл — for (int i = 0; i < valence; ++i)
195   Записывает в mask.EdgeWeight(i) значение eWeight
```

<a id="sym-1866523"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerLimitMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/loopScheme.h, строка 206 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerLimitMask(VERTEX const &,MASK & posMask) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_LOOP_SCHEME_H
```

AST · строки 206–214

```
208 Вызывает posMask.SetNumVertexWeights(1)
209 Вызывает posMask.SetNumEdgeWeights(0)
210 Вызывает posMask.SetNumFaceWeights(0)
211 Вызывает posMask.SetFaceWeightsForFaceCenters(false)
213 Записывает в posMask.VertexWeight(0) значение 1.0f
```

<a id="sym-1866524"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseLimitMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/loopScheme.h, строка 219 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseLimitMask(VERTEX const & vertex,MASK & posMask,int const creaseEnds[2]) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_LOOP_SCHEME_H
```

AST · строки 219–251

```
222 Операция — typedef typename MASK::Weight Weight;
224 Объявляет — int valence = vertex.GetNumEdges();
226 Вызывает posMask.SetNumVertexWeights(1)
227 Вызывает posMask.SetNumEdgeWeights(valence)
228 Вызывает posMask.SetNumFaceWeights(0)
229 Вызывает posMask.SetFaceWeightsForFaceCenters(false)
242 Объявляет — Weight vWeight = (Weight) (4.0 / 6.0);
243 Объявляет — Weight eWeight = (Weight) (1.0 / 6.0);
245 Записывает в posMask.VertexWeight(0) значение vWeight
246 Цикл — for (int i = 0; i < valence; ++i)
247   Записывает в posMask.EdgeWeight(i) значение 0.0f
249 Записывает в posMask.EdgeWeight(creaseEnds[0]) значение eWeight
250 Записывает в posMask.EdgeWeight(creaseEnds[1]) значение eWeight
```

<a id="sym-1866525"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothLimitMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/loopScheme.h, строка 256 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothLimitMask(VERTEX const & vertex,MASK & posMask) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_LOOP_SCHEME_H
```

AST · строки 256–297

```
258 Операция — typedef typename MASK::Weight Weight;
260 Объявляет — int valence = vertex.GetNumFaces();
262 Вызывает posMask.SetNumVertexWeights(1)
263 Вызывает posMask.SetNumEdgeWeights(valence)
264 Вызывает posMask.SetNumFaceWeights(0)
265 Вызывает posMask.SetFaceWeightsForFaceCenters(false)
268 Если (valence == 6)
269   Объявляет — Weight eWeight = (Weight) (1.0 / 12.0);
270   Объявляет — Weight vWeight = 0.5f;
272   Записывает в posMask.VertexWeight(0) значение vWeight
274   Записывает в posMask.EdgeWeight(0) значение eWeight
275   Записывает в posMask.EdgeWeight(1) значение eWeight
276   Записывает в posMask.EdgeWeight(2) значение eWeight
277   Записывает в posMask.EdgeWeight(3) значение eWeight
278   Записывает в posMask.EdgeWeight(4) значение eWeight
279   Записывает в posMask.EdgeWeight(5) значение eWeight
281 Иначе
282   Объявляет — double dValence = (double) valence;
283   Объявляет — double invValence = 1.0f / dValence;
284   Объявляет — double cosTheta = std::cos(M_PI * 2.0f * invValence);
286   Объявляет — double beta = 0.25f * cosTheta + 0.375f;
287   Объявляет — double gamma = (0.625f - (beta * beta)) * invValence;
289   Объявляет — Weight eWeight = (Weight) (1.0f / (dValence + 3.0f / (8.0f * gamma)));
290   Объявляет — Weight vWeight = (Weight) (1.0f - (eWeight * dValence));
292   Записывает в posMask.VertexWeight(0) значение vWeight
293   Цикл — for (int i = 0; i < valence; ++i)
294     Записывает в posMask.EdgeWeight(i) значение eWeight
```

<a id="sym-1866526"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerLimitTangentMasks

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/loopScheme.h, строка 369 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerLimitTangentMasks(VERTEX const & vertex,MASK & tan1Mask,MASK & tan2Mask) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_LOOP_SCHEME_H
```

AST · строки 369–398

```
372 Объявляет — int valence = vertex.GetNumEdges();
374 Вызывает tan1Mask.SetNumVertexWeights(1)
375 Вызывает tan1Mask.SetNumEdgeWeights(valence)
376 Вызывает tan1Mask.SetNumFaceWeights(0)
377 Вызывает tan1Mask.SetFaceWeightsForFaceCenters(false)
379 Вызывает tan2Mask.SetNumVertexWeights(1)
380 Вызывает tan2Mask.SetNumEdgeWeights(valence)
381 Вызывает tan2Mask.SetNumFaceWeights(0)
382 Вызывает tan2Mask.SetFaceWeightsForFaceCenters(false)
385 Записывает в tan1Mask.VertexWeight(0) значение -3.0f
386 Записывает в tan1Mask.EdgeWeight(0) значение 3.0f
387 Записывает в tan1Mask.EdgeWeight(1) значение 0.0f
389 Записывает в tan2Mask.VertexWeight(0) значение -3.0f
390 Записывает в tan2Mask.EdgeWeight(0) значение 0.0f
391 Записывает в tan2Mask.EdgeWeight(1) значение 3.0f
394 Цикл — for (int i = 2; i < valence; ++i)
395   Записывает в tan1Mask.EdgeWeight(i) значение 0.0f
396   Записывает в tan2Mask.EdgeWeight(i) значение 0.0f
```

<a id="sym-1866527"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseLimitTangentMasks

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/loopScheme.h, строка 403 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseLimitTangentMasks(VERTEX const & vertex,MASK & tan1Mask,MASK & tan2Mask,int const creaseEnds[2]) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_LOOP_SCHEME_H
```

AST · строки 403–510

```
406 Операция — typedef typename MASK::Weight Weight;
415 Объявляет — int valence = vertex.GetNumEdges();
417 Вызывает tan1Mask.SetNumVertexWeights(1)
418 Вызывает tan1Mask.SetNumEdgeWeights(valence)
419 Вызывает tan1Mask.SetNumFaceWeights(0)
420 Вызывает tan1Mask.SetFaceWeightsForFaceCenters(false)
422 Записывает в tan1Mask.VertexWeight(0) значение 0.0f
423 Цикл — for (int i = 0; i < valence; ++i)
424   Записывает в tan1Mask.EdgeWeight(i) значение 0.0f
428 Записывает в tan1Mask.EdgeWeight(creaseEnds[0]) значение 1.5f
429 Записывает в tan1Mask.EdgeWeight(creaseEnds[1]) значение -1.5f
451 Вызывает tan2Mask.SetNumVertexWeights(1)
452 Вызывает tan2Mask.SetNumEdgeWeights(valence)
453 Вызывает tan2Mask.SetNumFaceWeights(0)
454 Вызывает tan2Mask.SetFaceWeightsForFaceCenters(false)
456 Цикл — for (int i = 0; i < creaseEnds[0]; ++i)
457   Записывает в tan2Mask.EdgeWeight(i) значение 0.0f
459 Объявляет — int interiorEdgeCount = creaseEnds[1] - creaseEnds[0] - 1;
460 Если (interiorEdgeCount == 2)
463   Объявляет — static Weight const Root3 = (Weight) 1.73205080756887729352;
464   Объявляет — static Weight const Root3by2 = (Weight) (Root3 * 0.5);
466   Записывает в tan2Mask.VertexWeight(0) значение -Root3
468   Записывает в tan2Mask.EdgeWeight(creaseEnds[0]) значение -Root3by2
469   Записывает в tan2Mask.EdgeWeight(creaseEnds[1]) значение -Root3by2
471   Записывает в tan2Mask.EdgeWeight(creaseEnds[0] + 1) значение Root3
472   Записывает в tan2Mask.EdgeWeight(creaseEnds[0] + 2) значение Root3
473 Иначе
473   Если (interiorEdgeCount > 2)
478     Объявляет — double theta = M_PI / (interiorEdgeCount + 1);
480     Записывает в tan2Mask.VertexWeight(0) значение 0.0f
482     Объявляет — Weight cWeight = (Weight) (-3.0f * std::sin(theta));
483     Записывает в tan2Mask.EdgeWeight(creaseEnds[0]) значение cWeight
484     Записывает в tan2Mask.EdgeWeight(creaseEnds[1]) значение cWeight
486     Объявляет — double eCoeff = -3.0f * 2.0f * (std::cos(theta) - 1.0f);
487     Цикл — for (int i = 1; i <= interiorEdgeCount; ++i)
488       Записывает в tan2Mask.EdgeWeight(creaseEnds[0] + i) значение (Weight) (eCoeff * std::sin(i * theta))
490   Иначе
490     Если (interiorEdgeCount == 1)
493       Записывает в tan2Mask.VertexWeight(0) значение -3.0f
495       Записывает в tan2Mask.EdgeWeight(creaseEnds[0]) значение 0.0f
496       Записывает в tan2Mask.EdgeWeight(creaseEnds[1]) значение 0.0f
498       Записывает в tan2Mask.EdgeWeight(creaseEnds[0] + 1) значение 3.0f
499     Иначе
502       Записывает в tan2Mask.VertexWeight(0) значение -6.0f
504       Записывает в tan2Mask.EdgeWeight(creaseEnds[0]) значение 3.0f
505       Записывает в tan2Mask.EdgeWeight(creaseEnds[1]) значение 3.0f
507 Цикл — for (int i = creaseEnds[1] + 1; i < valence; ++i)
508   Записывает в tan2Mask.EdgeWeight(i) значение 0.0f
```

<a id="sym-1866528"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothLimitTangentMasks

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/loopScheme.h, строка 515 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothLimitTangentMasks(VERTEX const & vertex,MASK & tan1Mask,MASK & tan2Mask) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_LOOP_SCHEME_H
```

AST · строки 515–559

```
518 Операция — typedef typename MASK::Weight Weight;
520 Объявляет — int valence = vertex.GetNumFaces();
522 Вызывает tan1Mask.SetNumVertexWeights(1)
523 Вызывает tan1Mask.SetNumEdgeWeights(valence)
524 Вызывает tan1Mask.SetNumFaceWeights(0)
525 Вызывает tan1Mask.SetFaceWeightsForFaceCenters(false)
527 Вызывает tan2Mask.SetNumVertexWeights(1)
528 Вызывает tan2Mask.SetNumEdgeWeights(valence)
529 Вызывает tan2Mask.SetNumFaceWeights(0)
530 Вызывает tan2Mask.SetFaceWeightsForFaceCenters(false)
532 Записывает в tan1Mask.VertexWeight(0) значение 0.0f
533 Записывает в tan2Mask.VertexWeight(0) значение 0.0f
535 Если (valence == 6)
536   Объявляет — static Weight const Root3by2 = (Weight)(0.5 * 1.73205080756887729352);
538   Записывает в tan1Mask.EdgeWeight(0) значение 1.0f
539   Записывает в tan1Mask.EdgeWeight(1) значение 0.5f
540   Записывает в tan1Mask.EdgeWeight(2) значение -0.5f
541   Записывает в tan1Mask.EdgeWeight(3) значение -1.0f
542   Записывает в tan1Mask.EdgeWeight(4) значение -0.5f
543   Записывает в tan1Mask.EdgeWeight(5) значение 0.5f
545   Записывает в tan2Mask.EdgeWeight(0) значение 0.0f
546   Записывает в tan2Mask.EdgeWeight(1) значение Root3by2
547   Записывает в tan2Mask.EdgeWeight(2) значение Root3by2
548   Записывает в tan2Mask.EdgeWeight(3) значение 0.0f
549   Записывает в tan2Mask.EdgeWeight(4) значение -Root3by2
550   Записывает в tan2Mask.EdgeWeight(5) значение -Root3by2
551 Иначе
552   Объявляет — double alpha = 2.0f * M_PI / valence;
553   Цикл — for (int i = 0; i < valence; ++i)
554     Объявляет — double alphaI = alpha * i;
555     Записывает в tan1Mask.EdgeWeight(i) значение (Weight) std::cos(alphaI)
556     Записывает в tan2Mask.EdgeWeight(i) значение (Weight) std::sin(alphaI)
```

<a id="sym-1866529"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Options::Options

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/options.h, строка 62 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Options::Options()
```

AST · строки 62–65

```
62 Инициализирует — : _vtxBoundInterp(VTX_BOUNDARY_NONE), _fvarLinInterp(FVAR_LINEAR_ALL), _creasingMethod(CREASE_UNIFORM), _triangleSub(TRI_SUB_CATMARK)
65 Пустое тело функции.
```

<a id="sym-1866530"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Options::GetVtxBoundaryInterpolation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/options.h, строка 72 · function

```
VtxBoundaryInterpolation OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Options::GetVtxBoundaryInterpolation() const
```

AST · строки 72–72

```
72 Возвращает (VtxBoundaryInterpolation) _vtxBoundInterp
```

<a id="sym-1866531"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Options::SetVtxBoundaryInterpolation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/options.h, строка 75 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Options::SetVtxBoundaryInterpolation(VtxBoundaryInterpolation b)
```

AST · строки 75–75

```
75 Записывает в _vtxBoundInterp значение (EnumIntType) b
```

<a id="sym-1866532"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Options::GetFVarLinearInterpolation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/options.h, строка 78 · function

```
FVarLinearInterpolation OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Options::GetFVarLinearInterpolation() const
```

AST · строки 78–78

```
78 Возвращает (FVarLinearInterpolation) _fvarLinInterp
```

<a id="sym-1866533"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Options::SetFVarLinearInterpolation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/options.h, строка 81 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Options::SetFVarLinearInterpolation(FVarLinearInterpolation b)
```

AST · строки 81–81

```
81 Записывает в _fvarLinInterp значение (EnumIntType) b
```

<a id="sym-1866534"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Options::GetCreasingMethod

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/options.h, строка 84 · function

```
CreasingMethod OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Options::GetCreasingMethod() const
```

AST · строки 84–84

```
84 Возвращает (CreasingMethod) _creasingMethod
```

<a id="sym-1866535"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Options::SetCreasingMethod

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/options.h, строка 87 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Options::SetCreasingMethod(CreasingMethod c)
```

AST · строки 87–87

```
87 Записывает в _creasingMethod значение (EnumIntType) c
```

<a id="sym-1866536"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Options::GetTriangleSubdivision

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/options.h, строка 90 · function

```
TriangleSubdivision OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Options::GetTriangleSubdivision() const
```

AST · строки 90–90

```
90 Возвращает (TriangleSubdivision) _triangleSub
```

<a id="sym-1866537"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Options::SetTriangleSubdivision

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/options.h, строка 93 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Options::SetTriangleSubdivision(TriangleSubdivision t)
```

AST · строки 93–93

```
93 Записывает в _triangleSub значение (EnumIntType) t
```

<a id="sym-1866538"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::Scheme

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 53 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::Scheme()
```

AST · строки 53–53

```
53 Инициализирует — : _options()
53 Пустое тело функции.
```

<a id="sym-1866539"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::Scheme

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 55 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::Scheme(Options const & options)
```

AST · строки 55–55

```
55 Инициализирует — : _options(options)
55 Пустое тело функции.
```

<a id="sym-1866540"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetOptions

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 57 · function

```
Options OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetOptions() const
```

AST · строки 57–57

```
57 Возвращает _options
```

<a id="sym-1866541"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::SetOptions

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 58 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::SetOptions(const Options & newOptions)
```

Выполняет присваивание _options из newOptions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–58

```
58 Записывает в _options значение newOptions
```

<a id="sym-1866542"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeFaceVertexMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 64 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeFaceVertexMask(FACE const & faceNeighborhood,MASK & faceVertexMask) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866581)

Комментарий исходника

```

\brief Face-vertex masks - trivial for all current schemes
```

<a id="sym-1866543"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeEdgeVertexMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 82 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeEdgeVertexMask(EDGE const & edgeNeighborhood,MASK & edgeVertexMask,Crease::Rule parentRule=Crease::RULE_UNKNOWN,Crease::Rule childRule=Crease::RULE_UNKNOWN) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1867.md#sym-1866468) · [вариант 2](symbols-1867.md#sym-1866582)

Комментарий исходника

```

\brief Edge-vertex masks
If known, the Rule for the edge and/or the derived vertex can be specified to
accelerate the computation (though the Rule for the parent is trivially determined).
In particular, knowing the child rule can avoid the need to subdivide the sharpness
of the edge to see if it is a transitional crease that warrants fractional blending.

Whether to use the "Rules" in this interface is really debatable -- the parent Rule
is really based on the edge and its sharpness, while the child Rule is technically
based on the neighborhood of the child vertex, but it can be deduced from the two
child edges' sharpness.  So the Crease methods used to compute these rules differ
from those for the vertex-vertex mask.  Perhaps a simple pair of new methods for
Crease should be added specific to the edge-vertex case, i.e. one that takes a
single sharpness (for the parent rule) and one that takes a pair (for the child).
```

<a id="sym-1866544"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeVertexVertexMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 96 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeVertexVertexMask(VERTEX const & vertexNeighborhood,MASK & vertexVertexMask,Crease::Rule parentRule=Crease::RULE_UNKNOWN,Crease::Rule childRule=Crease::RULE_UNKNOWN) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1867.md#sym-1866469) · [вариант 2](symbols-1867.md#sym-1866583)

Комментарий исходника

```

\brief Vertex-vertex masks
If known, a single Rule or pair of Rules can be specified (indicating a crease
transition) to accelerate the computation.  Either no Rules, the first, or both should
be specified.  Specification of only the first Rule implies it to be true for both
(wish the compiler would allow such default value specification), i.e. no transition.
The case of knowing the parent Rule but deferring determination of the child Rule to
this method is not supported.
```

<a id="sym-1866545"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeVertexLimitMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 125 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeVertexLimitMask(VERTEX const & vertexNeighborhood,MASK & positionMask,Crease::Rule vertexRule) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866584)

Комментарий исходника

```

\brief Limit masks for vertices -- position and tangents
These presume that a vertex is suitably isolated for its limit to be well-defined
and, unlike the refinement masks, the subdivision Rule for the vertex (presumably at
its last level of refinement) is required rather than being optional.  In the
presence of semi-sharp creasing that has not decayed to zero, the limit is neither
sharp nor smooth -- in such cases the Rule specified by the caller determines the
result.

For tangent masks, the direction of the first tangent (T1) is oriented towards the
leading edge of the vertex, i.e. the first incident edge of the vertex (beginning
the set of incident edges in counter-clockwise order).  The second tangent (T2) lies
within the tangent plane such that its normal can be computed as T1 x T2.  So for a
boundary vertex, T1 will point along the boundary in the direction of the leading
edge while T2 points inward across the limit surface.

As for magnitude, no assumptions should be made of the magnitudes of the resulting
tangent vectors.  Common formulae often factor out scale factors that contribute to
magnitude.  While some attempt has been made to make magnitudes more consistent
between regular corners, boundaries and the interior, the same has not been done at
irregular vertices -- at least not yet.  This may be addressed in future, as having
consistent magnitudes returned here can aid in the construction of patches from
limit positions and tangents.
```

<a id="sym-1866546"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeVertexLimitMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 129 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeVertexLimitMask(VERTEX const & vertexNeighborhood,MASK & positionMask,MASK & tangent1Mask,MASK & tangent2Mask,Crease::Rule vertexRule) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866585)

<a id="sym-1866547"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetTopologicalSplitType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 136 · prototype

```
Split OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetTopologicalSplitType()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1867.md#sym-1866464) · [вариант 2](symbols-1867.md#sym-1866476) · [вариант 3](symbols-1867.md#sym-1866514)

Комментарий исходника

```

Static methods defining traits/properties of the scheme:
```

<a id="sym-1866548"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetRegularFaceSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 137 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetRegularFaceSize()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1867.md#sym-1866465) · [вариант 2](symbols-1867.md#sym-1866477) · [вариант 3](symbols-1867.md#sym-1866515)

<a id="sym-1866549"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetRegularVertexValence

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 138 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetRegularVertexValence()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1867.md#sym-1866466) · [вариант 2](symbols-1867.md#sym-1866478) · [вариант 3](symbols-1867.md#sym-1866516)

<a id="sym-1866550"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetLocalNeighborhoodSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 139 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::GetLocalNeighborhoodSize()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1867.md#sym-1866467) · [вариант 2](symbols-1867.md#sym-1866479) · [вариант 3](symbols-1867.md#sym-1866517)

<a id="sym-1866551"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseMaskForEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 150 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseMaskForEdge(EDGE const & edge,MASK & mask) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1867.md#sym-1866518) · [вариант 2](symbols-1867.md#sym-1866579)

Комментарий исходника

```
Subdivision/refinement masks -- two for edge-vertices and three for vertex-vertices:
```

<a id="sym-1866552"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothMaskForEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 152 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothMaskForEdge(EDGE const & edge,MASK & mask) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1867.md#sym-1866480) · [вариант 2](symbols-1867.md#sym-1866519)

Употребления имени в той же области · [строка 387](symbols-1867.md#sym-1866582)

<a id="sym-1866553"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerMaskForVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 155 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerMaskForVertex(VERTEX const & edge,MASK & mask) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1867.md#sym-1866520) · [вариант 2](symbols-1867.md#sym-1866580)

Употребления имени в той же области · [строка 57](symbols-1867.md#sym-1866469) · [строка 539](symbols-1867.md#sym-1866583)

<a id="sym-1866554"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseMaskForVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 157 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseMaskForVertex(VERTEX const & edge,MASK & mask,int const creaseEnds[2]) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1867.md#sym-1866481) · [вариант 2](symbols-1867.md#sym-1866521)

Употребления имени в той же области · [строка 537](symbols-1867.md#sym-1866583)

<a id="sym-1866555"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothMaskForVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 159 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothMaskForVertex(VERTEX const & edge,MASK & mask) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1867.md#sym-1866482) · [вариант 2](symbols-1867.md#sym-1866522)

Употребления имени в той же области · [строка 502](symbols-1867.md#sym-1866583)

<a id="sym-1866556"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerLimitMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 165 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerLimitMask(VERTEX const & vertex,MASK & pos) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1867.md#sym-1866470) · [вариант 2](symbols-1867.md#sym-1866483) · [вариант 3](symbols-1867.md#sym-1866523)

Комментарий исходника

```

Limit masks for position and tangents at vertices -- three cases for each:
```

<a id="sym-1866557"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseLimitMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 167 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseLimitMask(VERTEX const & vertex,MASK & pos,int const creaseEnds[2]) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1867.md#sym-1866484) · [вариант 2](symbols-1867.md#sym-1866524)

Употребления имени в той же области · [строка 603](symbols-1867.md#sym-1866584) · [строка 628](symbols-1867.md#sym-1866585)

<a id="sym-1866558"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothLimitMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 169 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothLimitMask(VERTEX const & vertex,MASK & pos) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1867.md#sym-1866472) · [вариант 2](symbols-1867.md#sym-1866485) · [вариант 3](symbols-1867.md#sym-1866525)

Употребления имени в той же области · [строка 595](symbols-1867.md#sym-1866584) · [строка 619](symbols-1867.md#sym-1866585)

<a id="sym-1866559"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerLimitTangentMasks

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 172 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerLimitTangentMasks(VERTEX const & vertex,MASK & tan1,MASK & tan2) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1867.md#sym-1866473) · [вариант 2](symbols-1867.md#sym-1866486) · [вариант 3](symbols-1867.md#sym-1866526)

Употребления имени в той же области · [строка 129](symbols-1867.md#sym-1866474) · [строка 138](symbols-1867.md#sym-1866475) · [строка 443](symbols-1867.md#sym-1866488) · [строка 632](symbols-1867.md#sym-1866585)

<a id="sym-1866560"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseLimitTangentMasks

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 174 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseLimitTangentMasks(VERTEX const & vertex,MASK & tan1,MASK & tan2,int const creaseEnds[2]) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1867.md#sym-1866487) · [вариант 2](symbols-1867.md#sym-1866527)

Употребления имени в той же области · [строка 629](symbols-1867.md#sym-1866585)

<a id="sym-1866561"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothLimitTangentMasks

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 176 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignSmoothLimitTangentMasks(VERTEX const & vertex,MASK & tan1,MASK & tan2) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1867.md#sym-1866475) · [вариант 2](symbols-1867.md#sym-1866488) · [вариант 3](symbols-1867.md#sym-1866528)

Употребления имени в той же области · [строка 620](symbols-1867.md#sym-1866585)

<a id="sym-1866562"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::LocalMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 198 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::LocalMask(Weight * v,Weight * e,Weight * f)
```

AST · строки 198–198

```
198 Инициализирует — : _vWeights(v), _eWeights(e), _fWeights(f)
198 Пустое тело функции.
```

<a id="sym-1866563"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::~LocalMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 199 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::~LocalMask()
```

AST · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-1866564"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::GetNumVertexWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 206 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::GetNumVertexWeights() const
```

AST · строки 206–206

```
206 Возвращает _vCount
```

<a id="sym-1866565"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::GetNumEdgeWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 207 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::GetNumEdgeWeights() const
```

AST · строки 207–207

```
207 Возвращает _eCount
```

<a id="sym-1866566"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::GetNumFaceWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 208 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::GetNumFaceWeights() const
```

AST · строки 208–208

```
208 Возвращает _fCount
```

<a id="sym-1866567"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::SetNumVertexWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 210 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::SetNumVertexWeights(int count)
```

Выполняет присваивание _vCount из count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 210–210

```
210 Записывает в _vCount значение count
```

<a id="sym-1866568"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::SetNumEdgeWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 211 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::SetNumEdgeWeights(int count)
```

Выполняет присваивание _eCount из count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 211–211

```
211 Записывает в _eCount значение count
```

<a id="sym-1866569"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::SetNumFaceWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 212 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::SetNumFaceWeights(int count)
```

Выполняет присваивание _fCount из count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 212–212

```
212 Записывает в _fCount значение count
```

<a id="sym-1866570"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::VertexWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 214 · function

```
Weight const & OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::VertexWeight(int index) const
```

Возвращает результат индексирования _vWeights значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _vWeights.

Границы Ctags · строки 214–214

```
214 Возвращает _vWeights[index]
```

<a id="sym-1866571"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::EdgeWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 215 · function

```
Weight const & OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::EdgeWeight(int index) const
```

Возвращает результат индексирования _eWeights значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _eWeights.

Границы Ctags · строки 215–215

```
215 Возвращает _eWeights[index]
```

<a id="sym-1866572"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::FaceWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 216 · function

```
Weight const & OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::FaceWeight(int index) const
```

Возвращает результат индексирования _fWeights значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _fWeights.

Границы Ctags · строки 216–216

```
216 Возвращает _fWeights[index]
```

<a id="sym-1866573"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::VertexWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 218 · function

```
Weight & OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::VertexWeight(int index)
```

Возвращает результат индексирования _vWeights значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _vWeights.

Границы Ctags · строки 218–218

```
218 Возвращает _vWeights[index]
```

<a id="sym-1866574"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::EdgeWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 219 · function

```
Weight & OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::EdgeWeight(int index)
```

Возвращает результат индексирования _eWeights значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _eWeights.

Границы Ctags · строки 219–219

```
219 Возвращает _eWeights[index]
```

<a id="sym-1866575"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::FaceWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 220 · function

```
Weight & OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::FaceWeight(int index)
```

Возвращает результат индексирования _fWeights значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _fWeights.

Границы Ctags · строки 220–220

```
220 Возвращает _fWeights[index]
```

<a id="sym-1866576"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::AreFaceWeightsForFaceCenters

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 222 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::AreFaceWeightsForFaceCenters() const
```

AST · строки 222–222

```
222 Возвращает _fWeightsForCenters
```

<a id="sym-1866577"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::SetFaceWeightsForFaceCenters

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 223 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::SetFaceWeightsForFaceCenters(bool on)
```

Выполняет присваивание _fWeightsForCenters из on. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 223–223

```
223 Записывает в _fWeightsForCenters значение on
```

<a id="sym-1866578"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::CombineVertexVertexMasks

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 232 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::LocalMask::CombineVertexVertexMasks(Weight thisCoeff,Weight dstCoeff,USER_MASK & dst) const
```

AST · строки 232–279

```
242 Записывает в dst.VertexWeight(0) значение dstCoeff * dst.VertexWeight(0) + thisCoeff * this->VertexWeight(0)
244 Объявляет — int edgeWeightCount = this->GetNumEdgeWeights();
245 Если (edgeWeightCount)
246   Если (dst.GetNumEdgeWeights() == 0)
247     Вызывает dst.SetNumEdgeWeights(edgeWeightCount)
248     Цикл — for (int i = 0; i < edgeWeightCount; ++i)
249       Записывает в dst.EdgeWeight(i) значение thisCoeff * this->EdgeWeight(i)
251   Иначе
252     Цикл — for (int i = 0; i < edgeWeightCount; ++i)
253       Записывает в dst.EdgeWeight(i) значение dstCoeff * dst.EdgeWeight(i) + thisCoeff * this->EdgeWeight(i)
258 Объявляет — int faceWeightCount = this->GetNumFaceWeights();
259 Если (faceWeightCount)
264   Если (dst.GetNumFaceWeights() == 0)
265     Вызывает dst.SetNumFaceWeights(faceWeightCount)
266     Вызывает dst.SetFaceWeightsForFaceCenters(this->AreFaceWeightsForFaceCenters())
268     Цикл — for (int i = 0; i < faceWeightCount; ++i)
269       Записывает в dst.FaceWeight(i) значение thisCoeff * this->FaceWeight(i)
271   Иначе
272     Вызывает assert(this->AreFaceWeightsForFaceCenters() == dst.AreFaceWeightsForFaceCenters())
274     Цикл — for (int i = 0; i < faceWeightCount; ++i)
275       Записывает в dst.FaceWeight(i) значение dstCoeff * dst.FaceWeight(i) + thisCoeff * this->FaceWeight(i)
```

<a id="sym-1866579"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseMaskForEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 300 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCreaseMaskForEdge(EDGE const &,MASK & mask) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_SCHEME_H
```

AST · строки 300–309

```
302 Вызывает mask.SetNumVertexWeights(2)
303 Вызывает mask.SetNumEdgeWeights(0)
304 Вызывает mask.SetNumFaceWeights(0)
305 Вызывает mask.SetFaceWeightsForFaceCenters(false)
307 Записывает в mask.VertexWeight(0) значение 0.5f
308 Записывает в mask.VertexWeight(1) значение 0.5f
```

<a id="sym-1866580"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerMaskForVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 314 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::assignCornerMaskForVertex(VERTEX const &,MASK & mask) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_SCHEME_H
```

AST · строки 314–322

```
316 Вызывает mask.SetNumVertexWeights(1)
317 Вызывает mask.SetNumEdgeWeights(0)
318 Вызывает mask.SetNumFaceWeights(0)
319 Вызывает mask.SetFaceWeightsForFaceCenters(false)
321 Записывает в mask.VertexWeight(0) значение 1.0f
```

<a id="sym-1866581"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeFaceVertexMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 331 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeFaceVertexMask(FACE const & face,MASK & mask) const
```

AST · строки 331–344

```
333 Объявляет — int vertCount = face.GetNumVertices();
335 Вызывает mask.SetNumVertexWeights(vertCount)
336 Вызывает mask.SetNumEdgeWeights(0)
337 Вызывает mask.SetNumFaceWeights(0)
338 Вызывает mask.SetFaceWeightsForFaceCenters(false)
340 Объявляет — typename MASK::Weight vWeight = 1.0f / (typename MASK::Weight) vertCount;
341 Цикл — for (int i = 0; i < vertCount; ++i)
342   Записывает в mask.VertexWeight(i) значение vWeight
```

<a id="sym-1866582"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeEdgeVertexMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 375 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeEdgeVertexMask(EDGE const & edge,MASK & mask,Crease::Rule parentRule,Crease::Rule childRule) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_SCHEME_H
```

AST · строки 375–454

```
385 Если ((parentRule == Crease::RULE_SMOOTH) || ((parentRule == Crease::RULE_UNKNOWN) && (edge.GetSharpness() <= 0.0f)))
387   Вызывает assignSmoothMaskForEdge(edge, mask)
388   Завершает вызов без значения
390 Если (childRule == Crease::RULE_CREASE)
391   Вызывает assignCreaseMaskForEdge(edge, mask)
392   Завершает вызов без значения
406 Если (childRule == Crease::RULE_UNKNOWN)
407   Объявляет — Crease crease(_options);
409   Объявляет — bool childIsCrease = false;
410   Если (parentRule == Crease::RULE_CREASE)
412     Записывает в childIsCrease значение true
413   Иначе
413     Если (edge.GetSharpness() >= 1.0f)
415       Записывает в childIsCrease значение true
416     Иначе
416       Если (crease.IsUniform())
418         Записывает в childIsCrease значение false
419       Иначе
421         Объявляет — float cEdgeSharpness[2];
422         Вызывает edge.GetChildSharpnesses(crease, cEdgeSharpness)
423         Записывает в childIsCrease значение (cEdgeSharpness[0] > 0.0f) && (cEdgeSharpness[1] > 0.0f)
425   Если (childIsCrease)
426     Вызывает assignCreaseMaskForEdge(edge, mask)
427     Завершает вызов без значения
440 Вызывает assignSmoothMaskForEdge(edge, mask)
442 Операция — typedef typename MASK::Weight Weight;
444 Объявляет — Weight pWeight = edge.GetSharpness();
445 Объявляет — Weight cWeight = 1.0f - pWeight;
447 Записывает в mask.VertexWeight(0) значение pWeight * 0.5f + cWeight * mask.VertexWeight(0)
448 Записывает в mask.VertexWeight(1) значение pWeight * 0.5f + cWeight * mask.VertexWeight(1)
450 Объявляет — int faceCount = mask.GetNumFaceWeights();
451 Цикл — for (int i = 0; i < faceCount; ++i)
452   Обновляет mask.FaceWeight(i) операцией *= с cWeight
```

<a id="sym-1866583"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeVertexVertexMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 495 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeVertexVertexMask(VERTEX const & vertex,MASK & mask,Crease::Rule pRule,Crease::Rule cRule) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_SDC_SCHEME_H
```

AST · строки 495–582

```
501 Если ((pRule == Crease::RULE_SMOOTH) || (pRule == Crease::RULE_DART))
502   Вызывает assignSmoothMaskForVertex(vertex, mask)
503   Завершает вызов без значения
506 Если ((cRule == Crease::RULE_UNKNOWN) && (pRule != Crease::RULE_UNKNOWN))
507   Записывает в cRule значение pRule
509 Объявляет — int valence = vertex.GetNumEdges();
515 Объявляет — float * pEdgeSharpnessBuffer = (float *)alloca(valence*sizeof(float)), * pEdgeSharpness = 0, pVertexSharpness = 0.0f;
519 Объявляет — bool requireParentSharpness = (pRule == Crease::RULE_UNKNOWN) || (pRule == Crease::RULE_CREASE) || (pRule != cRule);
522 Если (requireParentSharpness)
523   Записывает в pVertexSharpness значение vertex.GetSharpness()
524   Записывает в pEdgeSharpness значение vertex.GetSharpnessPerEdge(pEdgeSharpnessBuffer)
526   Если (pRule == Crease::RULE_UNKNOWN)
527     Записывает в pRule значение Crease(_options).DetermineVertexVertexRule(pVertexSharpness, valence, pEdgeSharpness)
530 Если ((pRule == Crease::RULE_SMOOTH) || (pRule == Crease::RULE_DART))
531   Вызывает assignSmoothMaskForVertex(vertex, mask)
532   Завершает вызов без значения
533 Иначе
533   Если (pRule == Crease::RULE_CREASE)
534     Объявляет — int creaseEnds[2];
535     Вызывает Crease(_options).GetSharpEdgePairOfCrease(pEdgeSharpness, valence, creaseEnds)
537     Вызывает assignCreaseMaskForVertex(vertex, mask, creaseEnds)
538   Иначе
539     Вызывает assignCornerMaskForVertex(vertex, mask)
541 Если (cRule == pRule)
541   Завершает вызов без значения
546 Объявляет — Crease crease(_options);
548 Объявляет — float * cEdgeSharpnessBuffer = (float *)alloca(valence*sizeof(float)), * cEdgeSharpness = vertex.GetChildSharpnessPerEdge(crease, cEdgeSharpnessBuffer), cVertexSharpness = vertex.GetChildSharpness(crease);
552 Если (cRule == Crease::RULE_UNKNOWN)
553   Записывает в cRule значение crease.DetermineVertexVertexRule(cVertexSharpness, valence, cEdgeSharpness)
554   Если (cRule == pRule)
554     Завершает вызов без значения
561 Операция — typedef typename MASK::Weight Weight;
563 Объявляет — Weight * cMaskWeights = (Weight *)alloca((1 + 2 * valence)*sizeof(Weight));
564 Объявляет — LocalMask<Weight> cMask(cMaskWeights, cMaskWeights + 1, cMaskWeights + 1 + valence);
566 Если ((cRule == Crease::RULE_SMOOTH) || (cRule == Crease::RULE_DART))
567   Вызывает assignSmoothMaskForVertex(vertex, cMask)
568 Иначе
568   Если (cRule == Crease::RULE_CREASE)
569     Объявляет — int creaseEnds[2];
570     Вызывает Crease(_options).GetSharpEdgePairOfCrease(cEdgeSharpness, valence, creaseEnds)
572     Вызывает assignCreaseMaskForVertex(vertex, cMask, creaseEnds)
573   Иначе
574     Вызывает assignCornerMaskForVertex(vertex, cMask)
577 Объявляет — Weight pWeight = crease.ComputeFractionalWeightAtVertex(pVertexSharpness, cVertexSharpness, valence, pEdgeSharpness, cEdgeSharpness);
579 Объявляет — Weight cWeight = 1.0f - pWeight;
581 Вызывает cMask.CombineVertexVertexMasks(cWeight, pWeight, mask)
```

<a id="sym-1866584"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeVertexLimitMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 590 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeVertexLimitMask(VERTEX const & vertex,MASK & mask,Crease::Rule rule) const
```

AST · строки 590–607

```
594 Если ((rule == Crease::RULE_SMOOTH) || (rule == Crease::RULE_DART))
595   Вызывает assignSmoothLimitMask(vertex, mask)
596 Иначе
596   Если (rule == Crease::RULE_CREASE)
597     Объявляет — float * edgeSharpness = (float *)alloca(vertex.GetNumEdges() * sizeof(float));
598     Вызывает vertex.GetSharpnessPerEdge(edgeSharpness)
600     Объявляет — int creaseEnds[2];
601     Вызывает Crease(_options).GetSharpEdgePairOfCrease(edgeSharpness, vertex.GetNumEdges(), creaseEnds)
603     Вызывает assignCreaseLimitMask(vertex, mask, creaseEnds)
604   Иначе
605     Вызывает assignCornerLimitMask(vertex, mask)
```

<a id="sym-1866585"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeVertexLimitMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/scheme.h, строка 612 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Sdc::Scheme::ComputeVertexLimitMask(VERTEX const & vertex,MASK & posMask,MASK & tan1Mask,MASK & tan2Mask,Crease::Rule rule) const
```

AST · строки 612–634

```
618 Если ((rule == Crease::RULE_SMOOTH) || (rule == Crease::RULE_DART))
619   Вызывает assignSmoothLimitMask(vertex, posMask)
620   Вызывает assignSmoothLimitTangentMasks(vertex, tan1Mask, tan2Mask)
621 Иначе
621   Если (rule == Crease::RULE_CREASE)
622     Объявляет — float * edgeSharpness = (float *)alloca(vertex.GetNumEdges() * sizeof(float));
623     Вызывает vertex.GetSharpnessPerEdge(edgeSharpness)
625     Объявляет — int creaseEnds[2];
626     Вызывает Crease(_options).GetSharpEdgePairOfCrease(edgeSharpness, vertex.GetNumEdges(), creaseEnds)
628     Вызывает assignCreaseLimitMask(vertex, posMask, creaseEnds)
629     Вызывает assignCreaseLimitTangentMasks(vertex, tan1Mask, tan2Mask, creaseEnds)
630   Иначе
631     Вызывает assignCornerLimitMask(vertex, posMask)
632     Вызывает assignCornerLimitTangentMasks(vertex, tan1Mask, tan2Mask)
```

<a id="sym-1866586"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::SchemeTypeTraits::GetType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/types.h, строка 42 · function

```
SchemeType OpenSubdiv::OPENSUBDIV_VERSION::Sdc::SchemeTypeTraits::GetType(SchemeType schemeType)
```

AST · строки 42–42

```
42 Возвращает schemeType
```

<a id="sym-1866587"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::SchemeTypeTraits::GetTopologicalSplitType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/types.h, строка 44 · prototype

```
Split OpenSubdiv::OPENSUBDIV_VERSION::Sdc::SchemeTypeTraits::GetTopologicalSplitType(SchemeType schemeType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866588"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::SchemeTypeTraits::GetRegularFaceSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/types.h, строка 45 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Sdc::SchemeTypeTraits::GetRegularFaceSize(SchemeType schemeType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866589"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::SchemeTypeTraits::GetRegularVertexValence

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/types.h, строка 46 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Sdc::SchemeTypeTraits::GetRegularVertexValence(SchemeType schemeType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866590"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::SchemeTypeTraits::GetLocalNeighborhoodSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/types.h, строка 47 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Sdc::SchemeTypeTraits::GetLocalNeighborhoodSize(SchemeType schemeType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866591"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Sdc::SchemeTypeTraits::GetName

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/sdc/types.h, строка 49 · prototype

```
char const * OpenSubdiv::OPENSUBDIV_VERSION::Sdc::SchemeTypeTraits::GetName(SchemeType schemeType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866592"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::ConstArray::ConstArray

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/array.h, строка 50 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::ConstArray::ConstArray()
```

AST · строки 50–50

```
50 Инициализирует — : _begin(0), _size(0)
50 Пустое тело функции.
```

<a id="sym-1866593"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::ConstArray::ConstArray

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/array.h, строка 52 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::ConstArray::ConstArray(value_type const * ptr,size_type sizeArg)
```

AST · строки 52–53

```
52 Инициализирует — : _begin(ptr), _size(sizeArg)
53 Пустое тело функции.
```

<a id="sym-1866594"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::ConstArray::size

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/array.h, строка 55 · function

```
size_type OpenSubdiv::OPENSUBDIV_VERSION::Vtr::ConstArray::size() const
```

AST · строки 55–55

```
55 Возвращает _size
```

<a id="sym-1866595"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::ConstArray::empty

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/array.h, строка 57 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::ConstArray::empty() const
```

Результат определяет оператор == для левого операнда _size и правого операнда 0.

AST · строки 57–57

```
57 Возвращает _size==0
```

<a id="sym-1866596"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::ConstArray::operator []

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/array.h, строка 59 · function

```
const_reference OpenSubdiv::OPENSUBDIV_VERSION::Vtr::ConstArray::operator [](int index) const
```

Возвращает результат индексирования _begin значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _begin.

AST · строки 59–59

```
59 Возвращает _begin[index]
```

<a id="sym-1866597"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::ConstArray::begin

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/array.h, строка 60 · function

```
const_iterator OpenSubdiv::OPENSUBDIV_VERSION::Vtr::ConstArray::begin() const
```

AST · строки 60–60

```
60 Возвращает _begin
```

<a id="sym-1866598"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::ConstArray::end

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/array.h, строка 61 · function

```
const_iterator OpenSubdiv::OPENSUBDIV_VERSION::Vtr::ConstArray::end() const
```

AST · строки 61–61

```
61 Возвращает _begin + _size
```

<a id="sym-1866599"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::ConstArray::FindIndexIn4Tuple

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/array.h, строка 63 · function

```
size_type OpenSubdiv::OPENSUBDIV_VERSION::Vtr::ConstArray::FindIndexIn4Tuple(value_type value) const
```

AST · строки 63–71

```
64 Вызывает assert(_size>=4)
65 Если (value == _begin[0])
65   Возвращает 0
66 Если (value == _begin[1])
66   Возвращает 1
67 Если (value == _begin[2])
67   Возвращает 2
68 Если (value == _begin[3])
68   Возвращает 3
69 Вызывает assert("FindIndexIn4Tuple() did not find expected value!" == 0)
70 Возвращает -1
```

<a id="sym-1866600"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::ConstArray::FindIndex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/array.h, строка 73 · function

```
size_type OpenSubdiv::OPENSUBDIV_VERSION::Vtr::ConstArray::FindIndex(value_type value) const
```

AST · строки 73–80

```
74 Цикл — for (size_type i=0; i<size(); ++i)
75   Если (value==_begin[i])
76     Возвращает i
79 Возвращает -1
```

<a id="sym-1866601"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::Array::Array

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/array.h, строка 101 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::Array::Array()
```

AST · строки 101–101

```
101 Инициализирует — : ConstArray<TYPE>()
101 Пустое тело функции.
```

<a id="sym-1866602"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::Array::Array

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/array.h, строка 103 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::Array::Array(value_type * ptr,size_type sizeArg)
```

AST · строки 103–103

```
103 Инициализирует — : ConstArray<TYPE>(ptr, sizeArg)
103 Пустое тело функции.
```

<a id="sym-1866603"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::Array::operator []

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/array.h, строка 107 · function

```
const_reference OpenSubdiv::OPENSUBDIV_VERSION::Vtr::Array::operator [](int index) const
```

AST · строки 107–109

```
108 Возвращает ConstArray<TYPE>::_begin[index]
```

<a id="sym-1866604"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::Array::operator []

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/array.h, строка 111 · function

```
reference OpenSubdiv::OPENSUBDIV_VERSION::Vtr::Array::operator [](int index)
```

AST · строки 111–113

```
112 Возвращает const_cast<reference>(ConstArray<TYPE>::_begin[index])
```

<a id="sym-1866605"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::Array::begin

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/array.h, строка 115 · function

```
iterator OpenSubdiv::OPENSUBDIV_VERSION::Vtr::Array::begin()
```

AST · строки 115–117

```
116 Возвращает const_cast<iterator>(ConstArray<TYPE>::_begin)
```

<a id="sym-1866606"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::Array::end

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/array.h, строка 119 · function

```
iterator OpenSubdiv::OPENSUBDIV_VERSION::Vtr::Array::end()
```

AST · строки 119–122

```
120 Возвращает const_cast<iterator>(ConstArray<TYPE>::_begin + ConstArray<TYPE>::_size)
```

<a id="sym-1866607"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FaceInterface::FaceInterface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 41 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FaceInterface::FaceInterface()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1866608"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FaceInterface::FaceInterface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 42 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FaceInterface::FaceInterface(int vertCount)
```

AST · строки 42–42

```
42 Инициализирует — : _vertCount(vertCount)
42 Пустое тело функции.
```

<a id="sym-1866609"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FaceInterface::~FaceInterface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 43 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FaceInterface::~FaceInterface()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1866610"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FaceInterface::GetNumVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 46 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FaceInterface::GetNumVertices() const
```

AST · строки 46–46

```
46 Возвращает _vertCount
```

<a id="sym-1866611"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::EdgeInterface::EdgeInterface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 58 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::EdgeInterface::EdgeInterface()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1866612"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::EdgeInterface::EdgeInterface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 59 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::EdgeInterface::EdgeInterface(Level const & level)
```

AST · строки 59–59

```
59 Инициализирует — : _level(&level)
59 Пустое тело функции.
```

<a id="sym-1866613"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::EdgeInterface::~EdgeInterface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 60 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::EdgeInterface::~EdgeInterface()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1866614"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::EdgeInterface::SetIndex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 62 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::EdgeInterface::SetIndex(int edgeIndex)
```

Выполняет присваивание _eIndex из edgeIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–62

```
62 Записывает в _eIndex значение edgeIndex
```

<a id="sym-1866615"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::EdgeInterface::GetNumFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 65 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::EdgeInterface::GetNumFaces() const
```

AST · строки 65–65

```
65 Возвращает _level->getEdgeFaces(_eIndex).size()
```

<a id="sym-1866616"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::EdgeInterface::GetSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 66 · function

```
float OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::EdgeInterface::GetSharpness() const
```

Возвращает результат _level->getEdgeSharpness с аргументами _eIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает _level->getEdgeSharpness(_eIndex)
```

<a id="sym-1866617"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::EdgeInterface::GetChildSharpnesses

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 68 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::EdgeInterface::GetChildSharpnesses(Sdc::Crease const &,float s[2]) const
```

AST · строки 68–71

```
70 Записывает в s[0] значение s[1] = GetSharpness() - 1.0f
```

<a id="sym-1866618"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::EdgeInterface::GetNumVerticesPerFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 73 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::EdgeInterface::GetNumVerticesPerFace(int vertsPerFace[]) const
```

AST · строки 73–78

```
74 Объявляет — ConstIndexArray eFaces = _level->getEdgeFaces(_eIndex);
75 Цикл — for (int i = 0; i < eFaces.size(); ++i)
76   Записывает в vertsPerFace[i] значение _level->getFaceVertices(eFaces[i]).size()
```

<a id="sym-1866619"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::VertexInterface::VertexInterface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 92 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::VertexInterface::VertexInterface()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1866620"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::VertexInterface::VertexInterface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 93 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::VertexInterface::VertexInterface(Level const & parent,Level const & child)
```

AST · строки 93–93

```
93 Инициализирует — : _parent(&parent), _child(&child)
93 Пустое тело функции.
```

<a id="sym-1866621"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::VertexInterface::~VertexInterface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 94 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::VertexInterface::~VertexInterface()
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1866622"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::VertexInterface::SetIndex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 96 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::VertexInterface::SetIndex(int parentIndex,int childIndex)
```

AST · строки 96–101

```
97 Записывает в _pIndex значение parentIndex
98 Записывает в _cIndex значение childIndex
99 Записывает в _eCount значение _parent->getVertexEdges(_pIndex).size()
100 Записывает в _fCount значение _parent->getVertexFaces(_pIndex).size()
```

<a id="sym-1866623"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::VertexInterface::GetNumEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 104 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::VertexInterface::GetNumEdges() const
```

AST · строки 104–104

```
104 Возвращает _eCount
```

<a id="sym-1866624"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::VertexInterface::GetNumFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 105 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::VertexInterface::GetNumFaces() const
```

AST · строки 105–105

```
105 Возвращает _fCount
```

<a id="sym-1866625"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::VertexInterface::GetSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 107 · function

```
float OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::VertexInterface::GetSharpness() const
```

Возвращает результат _parent->getVertexSharpness с аргументами _pIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает _parent->getVertexSharpness(_pIndex)
```

<a id="sym-1866626"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::VertexInterface::GetSharpnessPerEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 108 · function

```
float * OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::VertexInterface::GetSharpnessPerEdge(float pSharpness[]) const
```

AST · строки 108–114

```
109 Объявляет — ConstIndexArray pEdges = _parent->getVertexEdges(_pIndex);
110 Цикл — for (int i = 0; i < _eCount; ++i)
111   Записывает в pSharpness[i] значение _parent->getEdgeSharpness(pEdges[i])
113 Возвращает pSharpness
```

<a id="sym-1866627"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::VertexInterface::GetChildSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 116 · function

```
float OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::VertexInterface::GetChildSharpness(Sdc::Crease const &) const
```

Возвращает результат _child->getVertexSharpness с аргументами _cIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает _child->getVertexSharpness(_cIndex)
```

<a id="sym-1866628"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::VertexInterface::GetChildSharpnessPerEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/componentInterfaces.h, строка 117 · function

```
float * OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::VertexInterface::GetChildSharpnessPerEdge(Sdc::Crease const & crease,float cSharpness[]) const
```

AST · строки 117–122

```
118 Объявляет — internal::StackBuffer<float,16> pSharpness(_eCount);
119 Вызывает GetSharpnessPerEdge(pSharpness)
120 Вызывает crease.SubdivideEdgeSharpnessesAroundVertex(_eCount, pSharpness, cSharpness)
121 Возвращает cSharpness
```

<a id="sym-1866629"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ETag::ETag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 71 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ETag::ETag()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1866630"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ETag::clear

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 73 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ETag::clear()
```

AST · строки 73–73

```
73 Вызывает std::memset(this, 0, sizeof(ETag))
```

<a id="sym-1866631"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ETag::combineWithLevelETag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 82 · prototype

```
Level::ETag OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ETag::combineWithLevelETag(Level::ETag) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866702)

<a id="sym-1866632"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::ValueTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 92 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::ValueTag()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1866633"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::clear

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 94 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::clear()
```

AST · строки 94–94

```
94 Вызывает std::memset(this, 0, sizeof(ValueTag))
```

<a id="sym-1866634"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::isMismatch

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 96 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::isMismatch() const
```

AST · строки 96–96

```
96 Возвращает _mismatch
```

<a id="sym-1866635"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::isCrease

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 97 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::isCrease() const
```

AST · строки 97–97

```
97 Возвращает _crease
```

<a id="sym-1866636"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::isCorner

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 98 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::isCorner() const
```

Возвращает результат применения оператора ! к _crease.

AST · строки 98–98

```
98 Возвращает !_crease
```

<a id="sym-1866637"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::isSemiSharp

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 99 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::isSemiSharp() const
```

AST · строки 99–99

```
99 Возвращает _semiSharp
```

<a id="sym-1866638"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::isInfSharp

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 100 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::isInfSharp() const
```

AST · строки 100–100

```
100 Возвращает !_semiSharp && !_crease
```

<a id="sym-1866639"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::isDepSharp

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 101 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::isDepSharp() const
```

AST · строки 101–101

```
101 Возвращает _depSharp
```

<a id="sym-1866640"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::hasCreaseEnds

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 102 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::hasCreaseEnds() const
```

AST · строки 102–102

```
102 Возвращает _crease || _semiSharp
```

<a id="sym-1866641"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::hasInfSharpEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 104 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::hasInfSharpEdges() const
```

AST · строки 104–104

```
104 Возвращает _infSharpEdges
```

<a id="sym-1866642"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::hasInfIrregularity

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 105 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::hasInfIrregularity() const
```

AST · строки 105–105

```
105 Возвращает _infIrregular
```

<a id="sym-1866643"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::combineWithLevelVTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 120 · prototype

```
Level::VTag OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::combineWithLevelVTag(Level::VTag) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866703)

<a id="sym-1866644"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::ValueTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 123 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::ValueTag(ValueTagSize bits)
```

AST · строки 123–125

```
124 Вызывает std::memcpy(this, &bits, sizeof(bits))
```

<a id="sym-1866645"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::getBits

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 126 · function

```
ValueTagSize OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::getBits() const
```

AST · строки 126–130

```
127 Объявляет — ValueTagSize bits;
128 Вызывает std::memcpy(&bits, this, sizeof(bits))
129 Возвращает bits
```

<a id="sym-1866646"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::FVarLevel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 155 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::FVarLevel(Level const & level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866647"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::~FVarLevel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 156 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::~FVarLevel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866648"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getLevel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 159 · function

```
Level const & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getLevel() const
```

Границы Ctags · строки 159–159

```
159 Возвращает _level
```

<a id="sym-1866649"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getNumValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 161 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getNumValues() const
```

AST · строки 161–161

```
161 Возвращает _valueCount
```

<a id="sym-1866650"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getNumFaceValuesTotal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 162 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getNumFaceValuesTotal() const
```

AST · строки 162–162

```
162 Возвращает (int) _faceVertValues.size()
```

<a id="sym-1866651"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::isLinear

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 164 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::isLinear() const
```

AST · строки 164–164

```
164 Возвращает _isLinear
```

<a id="sym-1866652"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::hasLinearBoundaries

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 165 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::hasLinearBoundaries() const
```

AST · строки 165–165

```
165 Возвращает _hasLinearBoundaries
```

<a id="sym-1866653"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::hasSmoothBoundaries

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 166 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::hasSmoothBoundaries() const
```

Возвращает результат применения оператора ! к _hasLinearBoundaries.

AST · строки 166–166

```
166 Возвращает ! _hasLinearBoundaries
```

<a id="sym-1866654"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::hasCreaseEnds

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 167 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::hasCreaseEnds() const
```

Возвращает результат hasSmoothBoundaries без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает hasSmoothBoundaries()
```

<a id="sym-1866655"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getOptions

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 169 · function

```
Sdc::Options OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getOptions() const
```

AST · строки 169–169

```
169 Возвращает _options
```

<a id="sym-1866656"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getFaceValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 172 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getFaceValues(Index fIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866691)

Комментарий исходника

```
Queries per face:
```

<a id="sym-1866657"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getFaceValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 173 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getFaceValues(Index fIndex)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866692)

<a id="sym-1866658"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getEdgeTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 176 · function

```
ETag OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getEdgeTag(Index eIndex) const
```

Возвращает результат индексирования _edgeTags значением eIndex. Проверка допустимости индекса внутри оператора [] зависит от типа _edgeTags.

AST · строки 176–176

```
176 Возвращает _edgeTags[eIndex]
```

<a id="sym-1866659"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::edgeTopologyMatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 177 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::edgeTopologyMatches(Index eIndex) const
```

AST · строки 177–177

```
177 Возвращает !getEdgeTag(eIndex)._mismatch
```

<a id="sym-1866660"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getNumVertexValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 180 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getNumVertexValues(Index v) const
```

Возвращает результат индексирования _vertSiblingCounts значением v. Проверка допустимости индекса внутри оператора [] зависит от типа _vertSiblingCounts.

AST · строки 180–180

```
180 Возвращает _vertSiblingCounts[v]
```

<a id="sym-1866661"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValueOffset

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 181 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValueOffset(Index v,Sibling i=0) const
```

AST · строки 181–181

```
181 Возвращает _vertSiblingOffsets[v] + i
```

<a id="sym-1866662"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValue

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 183 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValue(Index v,Sibling i=0) const
```

AST · строки 183–183

```
183 Возвращает _vertValueIndices[getVertexValueOffset(v,i)]
```

<a id="sym-1866663"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::findVertexValueIndex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 185 · prototype

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::findVertexValueIndex(Index vertexIndex,Index valueIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866701)

<a id="sym-1866664"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 188 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValues(Index vIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866695)

Комментарий исходника

```
Methods to access/modify array properties per vertex:
```

<a id="sym-1866665"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 189 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValues(Index vIndex)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866696)

<a id="sym-1866666"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValueTags

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 191 · prototype

```
ConstValueTagArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValueTags(Index vIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866697)

<a id="sym-1866667"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValueTags

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 192 · prototype

```
ValueTagArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValueTags(Index vIndex)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866698)

<a id="sym-1866668"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValueCreaseEnds

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 194 · prototype

```
ConstCreaseEndPairArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValueCreaseEnds(Index vIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866699)

<a id="sym-1866669"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValueCreaseEnds

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 195 · prototype

```
CreaseEndPairArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValueCreaseEnds(Index vIndex)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866700)

<a id="sym-1866670"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexFaceSiblings

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 197 · prototype

```
ConstSiblingArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexFaceSiblings(Index vIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866693)

<a id="sym-1866671"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexFaceSiblings

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 198 · prototype

```
SiblingArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexFaceSiblings(Index vIndex)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866694)

<a id="sym-1866672"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getValueTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 201 · function

```
ValueTag OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getValueTag(Index valueIndex) const
```

Возвращает результат индексирования _vertValueTags значением valueIndex. Проверка допустимости индекса внутри оператора [] зависит от типа _vertValueTags.

AST · строки 201–201

```
201 Возвращает _vertValueTags[valueIndex]
```

<a id="sym-1866673"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::valueTopologyMatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 202 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::valueTopologyMatches(Index valueIndex) const
```

AST · строки 202–202

```
202 Возвращает !getValueTag(valueIndex)._mismatch
```

<a id="sym-1866674"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getValueCreaseEndPair

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 204 · function

```
CreaseEndPair OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getValueCreaseEndPair(Index valueIndex) const
```

Возвращает результат индексирования _vertValueCreaseEnds значением valueIndex. Проверка допустимости индекса внутри оператора [] зависит от типа _vertValueCreaseEnds.

AST · строки 204–204

```
204 Возвращает _vertValueCreaseEnds[valueIndex]
```

<a id="sym-1866675"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getFaceValueTags

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 207 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getFaceValueTags(Index faceIndex,ValueTag valueTags[]) const
```

Комментарий исходника

```
Tag queries related to faces (use Level methods for those returning Level::VTag/ETag)
```

<a id="sym-1866676"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getFaceCompositeValueTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 209 · prototype

```
ValueTag OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getFaceCompositeValueTag(Index faceIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866677"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getEdgeFaceValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 212 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getEdgeFaceValues(Index eIndex,int fIncToEdge,Index valuesPerVert[2]) const
```

Комментарий исходника

```
Higher-level topological queries, i.e. values in a neighborhood:
```

<a id="sym-1866678"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexEdgeValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 213 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexEdgeValues(Index vIndex,Index valuesPerEdge[]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866679"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexCreaseEndValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 214 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexCreaseEndValues(Index vIndex,Sibling sibling,Index endValues[2]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866680"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::setOptions

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 217 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::setOptions(Sdc::Options const & options)
```

Комментарий исходника

```
Initialization and allocation helpers:
```

<a id="sym-1866681"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::resizeVertexValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 218 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::resizeVertexValues(int numVertexValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866682"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::resizeValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 219 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::resizeValues(int numValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866683"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::resizeComponents

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 220 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::resizeComponents()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866684"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::completeTopologyFromFaceValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 223 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::completeTopologyFromFaceValues(int regBoundaryValence)
```

Комментарий исходника

```
Topological analysis methods -- tagging and face-value population:
```

<a id="sym-1866685"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::initializeFaceValuesFromFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 224 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::initializeFaceValuesFromFaceVertices()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866686"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::initializeFaceValuesFromVertexFaceSiblings

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 225 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::initializeFaceValuesFromVertexFaceSiblings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866687"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::gatherValueSpans

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 228 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::gatherValueSpans(Index vIndex,ValueSpan * vValueSpans) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866688"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::validate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 231 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::validate() const
```

Комментарий исходника

```
Debugging methods:
```

<a id="sym-1866689"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::print

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 232 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::print() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866690"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::buildFaceVertexSiblingsFromVertexFaceSiblings

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 233 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::buildFaceVertexSiblingsFromVertexFaceSiblings(std::vector<Sibling> & fvSiblings) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866691"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getFaceValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 281 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getFaceValues(Index fIndex) const
```

AST · строки 281–286

```
283 Объявляет — int vCount = _level.getNumFaceVertices(fIndex);
284 Объявляет — int vOffset = _level.getOffsetOfFaceVertices(fIndex);
285 Возвращает ConstIndexArray(&_faceVertValues[vOffset], vCount)
```

<a id="sym-1866692"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getFaceValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 288 · function

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getFaceValues(Index fIndex)
```

AST · строки 288–293

```
290 Объявляет — int vCount = _level.getNumFaceVertices(fIndex);
291 Объявляет — int vOffset = _level.getOffsetOfFaceVertices(fIndex);
292 Возвращает IndexArray(&_faceVertValues[vOffset], vCount)
```

<a id="sym-1866693"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexFaceSiblings

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 296 · function

```
FVarLevel::ConstSiblingArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexFaceSiblings(Index vIndex) const
```

AST · строки 296–301

```
298 Объявляет — int vCount = _level.getNumVertexFaces(vIndex);
299 Объявляет — int vOffset = _level.getOffsetOfVertexFaces(vIndex);
300 Возвращает ConstSiblingArray(&_vertFaceSiblings[vOffset], vCount)
```

<a id="sym-1866694"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexFaceSiblings

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 303 · function

```
FVarLevel::SiblingArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexFaceSiblings(Index vIndex)
```

AST · строки 303–308

```
305 Объявляет — int vCount = _level.getNumVertexFaces(vIndex);
306 Объявляет — int vOffset = _level.getOffsetOfVertexFaces(vIndex);
307 Возвращает SiblingArray(&_vertFaceSiblings[vOffset], vCount)
```

<a id="sym-1866695"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 311 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValues(Index vIndex) const
```

AST · строки 311–316

```
313 Объявляет — int vCount = getNumVertexValues(vIndex);
314 Объявляет — int vOffset = getVertexValueOffset(vIndex);
315 Возвращает ConstIndexArray(&_vertValueIndices[vOffset], vCount)
```

<a id="sym-1866696"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 318 · function

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValues(Index vIndex)
```

AST · строки 318–323

```
320 Объявляет — int vCount = getNumVertexValues(vIndex);
321 Объявляет — int vOffset = getVertexValueOffset(vIndex);
322 Возвращает IndexArray(&_vertValueIndices[vOffset], vCount)
```

<a id="sym-1866697"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValueTags

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 326 · function

```
FVarLevel::ConstValueTagArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValueTags(Index vIndex) const
```

AST · строки 326–331

```
328 Объявляет — int vCount = getNumVertexValues(vIndex);
329 Объявляет — int vOffset = getVertexValueOffset(vIndex);
330 Возвращает ConstValueTagArray(&_vertValueTags[vOffset], vCount)
```

<a id="sym-1866698"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValueTags

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 333 · function

```
FVarLevel::ValueTagArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValueTags(Index vIndex)
```

AST · строки 333–338

```
335 Объявляет — int vCount = getNumVertexValues(vIndex);
336 Объявляет — int vOffset = getVertexValueOffset(vIndex);
337 Возвращает ValueTagArray(&_vertValueTags[vOffset], vCount)
```

<a id="sym-1866699"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValueCreaseEnds

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 341 · function

```
FVarLevel::ConstCreaseEndPairArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValueCreaseEnds(Index vIndex) const
```

AST · строки 341–346

```
343 Объявляет — int vCount = getNumVertexValues(vIndex);
344 Объявляет — int vOffset = getVertexValueOffset(vIndex);
345 Возвращает ConstCreaseEndPairArray(&_vertValueCreaseEnds[vOffset], vCount)
```

<a id="sym-1866700"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValueCreaseEnds

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 348 · function

```
FVarLevel::CreaseEndPairArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::getVertexValueCreaseEnds(Index vIndex)
```

AST · строки 348–353

```
350 Объявляет — int vCount = getNumVertexValues(vIndex);
351 Объявляет — int vOffset = getVertexValueOffset(vIndex);
352 Возвращает CreaseEndPairArray(&_vertValueCreaseEnds[vOffset], vCount)
```

<a id="sym-1866701"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::findVertexValueIndex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 356 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::findVertexValueIndex(Index vertexIndex,Index valueIndex) const
```

AST · строки 356–365

```
358 Если (_level.getDepth() > 0)
358   Возвращает valueIndex
360 Объявляет — Index vvIndex = getVertexValueOffset(vertexIndex);
361 Цикл с условием — while (_vertValueIndices[vvIndex] != valueIndex)
362   Операция — ++ vvIndex
364 Возвращает vvIndex
```

<a id="sym-1866702"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ETag::combineWithLevelETag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 371 · function

```
Level::ETag OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ETag::combineWithLevelETag(Level::ETag levelTag) const
```

Границы Ctags · строки 371–378

```
373 Если (this->_mismatch)
374   Записывает в levelTag._boundary значение true
375   Записывает в levelTag._infSharp значение true
377 Возвращает levelTag
```

<a id="sym-1866703"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::combineWithLevelVTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarLevel.h, строка 380 · function

```
Level::VTag OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarLevel::ValueTag::combineWithLevelVTag(Level::VTag levelTag) const
```

Границы Ctags · строки 380–413

```
382 Если (this->_mismatch)
390   Если (this->isCorner())
391     Записывает в levelTag._rule значение (Level::VTag::VTagSize) Sdc::Crease::RULE_CORNER
392   Иначе
393     Записывает в levelTag._rule значение (Level::VTag::VTagSize) Sdc::Crease::RULE_CREASE
395   Если (this->isCrease() || this->isSemiSharp())
396     Записывает в levelTag._infSharp значение false
397     Записывает в levelTag._infSharpCrease значение true
398     Записывает в levelTag._corner значение false
399   Иначе
400     Записывает в levelTag._infSharp значение true
401     Записывает в levelTag._infSharpCrease значение false
402     Записывает в levelTag._corner значение !this->_infIrregular && !this->_infSharpEdges
404   Записывает в levelTag._infSharpEdges значение true
405   Записывает в levelTag._infIrregular значение this->_infIrregular
407   Записывает в levelTag._boundary значение true
408   Записывает в levelTag._xordinary значение this->_xordinary
410   Обновляет levelTag._nonManifold операцией |= с this->_nonManifold
412 Возвращает levelTag
```

<a id="sym-1866704"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::FVarRefinement

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarRefinement.h, строка 44 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::FVarRefinement(Refinement const & refinement,FVarLevel & parent,FVarLevel & child)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866705"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::~FVarRefinement

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarRefinement.h, строка 45 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::~FVarRefinement()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866706"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::getChildValueParentSource

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarRefinement.h, строка 47 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::getChildValueParentSource(Index vIndex,int sibling) const
```

AST · строки 47–49

```
48 Возвращает _childValueParentSource[_childFVar.getVertexValueOffset(vIndex, (LocalIndex)sibling)]
```

<a id="sym-1866707"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::getFractionalWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarRefinement.h, строка 51 · prototype

```
float OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::getFractionalWeight(Index pVert,LocalIndex pSibling,Index cVert,LocalIndex cSibling) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866708"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::applyRefinement

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarRefinement.h, строка 56 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::applyRefinement()
```

Комментарий исходника

```
Modifiers supporting application of the refinement:
```

<a id="sym-1866709"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::estimateAndAllocateChildValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarRefinement.h, строка 58 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::estimateAndAllocateChildValues()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866710"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::populateChildValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarRefinement.h, строка 59 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::populateChildValues()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866711"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::populateChildValuesFromFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarRefinement.h, строка 60 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::populateChildValuesFromFaceVertices()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866712"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::populateChildValuesFromEdgeVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarRefinement.h, строка 61 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::populateChildValuesFromEdgeVertices()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866713"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::populateChildValuesForEdgeVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarRefinement.h, строка 62 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::populateChildValuesForEdgeVertex(Index cVert,Index pEdge)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866714"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::populateChildValuesFromVertexVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarRefinement.h, строка 63 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::populateChildValuesFromVertexVertices()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866715"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::populateChildValuesForVertexVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarRefinement.h, строка 64 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::populateChildValuesForVertexVertex(Index cVert,Index pVert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866716"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::trimAndFinalizeChildValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarRefinement.h, строка 65 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::trimAndFinalizeChildValues()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866717"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::propagateEdgeTags

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarRefinement.h, строка 67 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::propagateEdgeTags()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866718"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::propagateValueTags

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarRefinement.h, строка 68 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::propagateValueTags()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866719"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::propagateValueCreases

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarRefinement.h, строка 69 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::propagateValueCreases()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866720"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::reclassifySemisharpValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/fvarRefinement.h, строка 70 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::FVarRefinement::reclassifySemisharpValues()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866721"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::VTag::VTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 81 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::VTag::VTag()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1866722"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::VTag::clear

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 86 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::VTag::clear()
```

AST · строки 86–86

```
86 Вызывает std::memset((void*) this, 0, sizeof(VTag))
```

<a id="sym-1866723"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::VTag::VTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 112 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::VTag::VTag(VTagSize bits)
```

AST · строки 112–114

```
113 Вызывает std::memcpy(this, &bits, sizeof(bits))
```

<a id="sym-1866724"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::VTag::getBits

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 115 · function

```
VTagSize OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::VTag::getBits() const
```

AST · строки 115–119

```
116 Объявляет — VTagSize bits;
117 Вызывает std::memcpy(&bits, this, sizeof(bits))
118 Возвращает bits
```

<a id="sym-1866725"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::VTag::BitwiseOr

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 121 · prototype

```
VTag OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::VTag::BitwiseOr(VTag const vTags[],int size=4)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866726"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::ETag::ETag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 124 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::ETag::ETag()
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-1866727"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::ETag::clear

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 127 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::ETag::clear()
```

AST · строки 127–127

```
127 Вызывает std::memset((void*) this, 0, sizeof(ETag))
```

<a id="sym-1866728"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::ETag::ETag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 137 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::ETag::ETag(ETagSize bits)
```

AST · строки 137–139

```
138 Вызывает std::memcpy(this, &bits, sizeof(bits))
```

<a id="sym-1866729"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::ETag::getBits

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 140 · function

```
ETagSize OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::ETag::getBits() const
```

AST · строки 140–144

```
141 Объявляет — ETagSize bits;
142 Вызывает std::memcpy(&bits, this, sizeof(bits))
143 Возвращает bits
```

<a id="sym-1866730"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::ETag::BitwiseOr

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 146 · prototype

```
ETag OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::ETag::BitwiseOr(ETag const eTags[],int size=4)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866731"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::FTag::FTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 149 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::FTag::FTag()
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-1866732"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::FTag::clear

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 151 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::FTag::clear()
```

AST · строки 151–151

```
151 Вызывает std::memset((void*) this, 0, sizeof(FTag))
```

<a id="sym-1866733"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::VSpan::VSpan

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 177 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::VSpan::VSpan()
```

AST · строки 177–177

```
177 Вызывает std::memset((void*) this, 0, sizeof(VSpan))
```

<a id="sym-1866734"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::VSpan::clear

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 179 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::VSpan::clear()
```

AST · строки 179–179

```
179 Вызывает std::memset((void*) this, 0, sizeof(VSpan))
```

<a id="sym-1866735"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::VSpan::isAssigned

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 180 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::VSpan::isAssigned() const
```

Результат определяет оператор > для левого операнда _numFaces и правого операнда 0.

AST · строки 180–180

```
180 Возвращает _numFaces > 0
```

<a id="sym-1866736"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::Level

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 191 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::Level()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866737"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::~Level

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 192 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::~Level()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866738"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getDepth

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 195 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getDepth() const
```

AST · строки 195–195

```
195 Возвращает _depth
```

<a id="sym-1866739"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 197 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumVertices() const
```

AST · строки 197–197

```
197 Возвращает _vertCount
```

<a id="sym-1866740"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 198 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumFaces() const
```

AST · строки 198–198

```
198 Возвращает _faceCount
```

<a id="sym-1866741"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 199 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumEdges() const
```

AST · строки 199–199

```
199 Возвращает _edgeCount
```

<a id="sym-1866742"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumFaceVerticesTotal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 202 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumFaceVerticesTotal() const
```

AST · строки 202–202

```
202 Возвращает (int) _faceVertIndices.size()
```

<a id="sym-1866743"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumFaceEdgesTotal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 203 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumFaceEdgesTotal() const
```

AST · строки 203–203

```
203 Возвращает (int) _faceEdgeIndices.size()
```

<a id="sym-1866744"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumEdgeVerticesTotal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 204 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumEdgeVerticesTotal() const
```

AST · строки 204–204

```
204 Возвращает (int) _edgeVertIndices.size()
```

<a id="sym-1866745"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumEdgeFacesTotal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 205 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumEdgeFacesTotal() const
```

AST · строки 205–205

```
205 Возвращает (int) _edgeFaceIndices.size()
```

<a id="sym-1866746"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumVertexFacesTotal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 206 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumVertexFacesTotal() const
```

AST · строки 206–206

```
206 Возвращает (int) _vertFaceIndices.size()
```

<a id="sym-1866747"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumVertexEdgesTotal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 207 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumVertexEdgesTotal() const
```

AST · строки 207–207

```
207 Возвращает (int) _vertEdgeIndices.size()
```

<a id="sym-1866748"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getMaxValence

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 209 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getMaxValence() const
```

AST · строки 209–209

```
209 Возвращает _maxValence
```

<a id="sym-1866749"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getMaxEdgeFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 210 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getMaxEdgeFaces() const
```

AST · строки 210–210

```
210 Возвращает _maxEdgeFaces
```

<a id="sym-1866750"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 223 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceVertices(Index faceIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866857)

Комментарий исходника

```
Methods to access the relation tables/indices -- note that for some relations
(i.e. those where a component is "contained by" a neighbor, or more generally
when the neighbor is a simplex of higher dimension) we store an additional
"local index", e.g. for the case of vert-faces if one of the faces F[i] is
incident a vertex V, then L[i] is the "local index" in F[i] of vertex V.
Once have only quads (or tris), this local index need only occupy two bits
and could conceivably be packed into the same integer as the face index, but
for now, given the need to support faces of potentially high valence we'll
use an 8- or 16-bit integer.

Methods to access the six topological relations:
```

<a id="sym-1866751"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 224 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceEdges(Index faceIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866861)

<a id="sym-1866752"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 225 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeVertices(Index edgeIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866876)

<a id="sym-1866753"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 226 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeFaces(Index edgeIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866878)

<a id="sym-1866754"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 227 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexFaces(Index vertIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866863)

<a id="sym-1866755"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 228 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexEdges(Index vertIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866869)

<a id="sym-1866756"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeFaceLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 230 · prototype

```
ConstLocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeFaceLocalIndices(Index edgeIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866880)

<a id="sym-1866757"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexFaceLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 231 · prototype

```
ConstLocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexFaceLocalIndices(Index vertIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866865)

<a id="sym-1866758"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexEdgeLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 232 · prototype

```
ConstLocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexEdgeLocalIndices(Index vertIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866871)

<a id="sym-1866759"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 235 · prototype

```
float OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeSharpness(Index edgeIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866884)

Комментарий исходника

```
Replace these with access to sharpness buffers/arrays rather than elements:
```

<a id="sym-1866760"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 236 · prototype

```
float OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexSharpness(Index vertIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866886)

<a id="sym-1866761"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexRule

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 237 · prototype

```
Sdc::Crease::Rule OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexRule(Index vertIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866888)

<a id="sym-1866762"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::findEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 239 · prototype

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::findEdge(Index v0Index,Index v1Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866763"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::setFaceHole

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 242 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::setFaceHole(Index faceIndex,bool b)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866889)

Комментарий исходника

```
Holes
```

<a id="sym-1866764"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::isFaceHole

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 243 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::isFaceHole(Index faceIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866890)

<a id="sym-1866765"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFVarOptions

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 246 · prototype

```
Sdc::Options OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFVarOptions(int channel) const
```

Комментарий исходника

```
Face-varying
```

<a id="sym-1866766"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumFVarChannels

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 247 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumFVarChannels() const
```

AST · строки 247–247

```
247 Возвращает (int) _fvarChannels.size()
```

<a id="sym-1866767"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumFVarValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 248 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumFVarValues(int channel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866768"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceFVarValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 249 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceFVarValues(Index faceIndex,int channel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866769"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFVarLevel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 251 · function

```
FVarLevel & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFVarLevel(int channel)
```

Границы Ctags · строки 251–251

```
251 Возвращает *_fvarChannels[channel]
```

<a id="sym-1866770"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFVarLevel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 252 · function

```
FVarLevel const & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFVarLevel(int channel) const
```

Границы Ctags · строки 252–252

```
252 Возвращает *_fvarChannels[channel]
```

<a id="sym-1866771"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::setEdgeNonManifold

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 255 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::setEdgeNonManifold(Index edgeIndex,bool b)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866891)

Комментарий исходника

```
Manifold/non-manifold tags:
```

<a id="sym-1866772"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::isEdgeNonManifold

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 256 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::isEdgeNonManifold(Index edgeIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866892)

<a id="sym-1866773"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::setVertexNonManifold

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 258 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::setVertexNonManifold(Index vertIndex,bool b)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866893)

<a id="sym-1866774"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::isVertexNonManifold

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 259 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::isVertexNonManifold(Index vertIndex) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866894)

<a id="sym-1866775"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 262 · function

```
VTag const & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexTag(Index vertIndex) const
```

Возвращает результат индексирования _vertTags значением vertIndex. Проверка допустимости индекса внутри оператора [] зависит от типа _vertTags.

Границы Ctags · строки 262–262

```
262 Возвращает _vertTags[vertIndex]
```

<a id="sym-1866776"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 263 · function

```
ETag const & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeTag(Index edgeIndex) const
```

Возвращает результат индексирования _edgeTags значением edgeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа _edgeTags.

Границы Ctags · строки 263–263

```
263 Возвращает _edgeTags[edgeIndex]
```

<a id="sym-1866777"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 264 · function

```
FTag const & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceTag(Index faceIndex) const
```

Возвращает результат индексирования _faceTags значением faceIndex. Проверка допустимости индекса внутри оператора [] зависит от типа _faceTags.

Границы Ctags · строки 264–264

```
264 Возвращает _faceTags[faceIndex]
```

<a id="sym-1866778"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 266 · function

```
VTag & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexTag(Index vertIndex)
```

Возвращает результат индексирования _vertTags значением vertIndex. Проверка допустимости индекса внутри оператора [] зависит от типа _vertTags.

Границы Ctags · строки 266–266

```
266 Возвращает _vertTags[vertIndex]
```

<a id="sym-1866779"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 267 · function

```
ETag & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeTag(Index edgeIndex)
```

Возвращает результат индексирования _edgeTags значением edgeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа _edgeTags.

Границы Ctags · строки 267–267

```
267 Возвращает _edgeTags[edgeIndex]
```

<a id="sym-1866780"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 268 · function

```
FTag & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceTag(Index faceIndex)
```

Возвращает результат индексирования _faceTags значением faceIndex. Проверка допустимости индекса внутри оператора [] зависит от типа _faceTags.

Границы Ctags · строки 268–268

```
268 Возвращает _faceTags[faceIndex]
```

<a id="sym-1866781"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getTopologyErrorString

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 296 · prototype

```
char const * OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getTopologyErrorString(TopologyError errCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866782"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::validateTopology

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 300 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::validateTopology(ValidationCallback callback=0,void const * clientData=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866783"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::print

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 302 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::print(const Refinement * parentRefinement=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866784"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::isSingleCreasePatch

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 307 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::isSingleCreasePatch(Index face,float * sharpnessOut=NULL,int * rotationOut=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866785"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::doesVertexFVarTopologyMatch

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 320 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::doesVertexFVarTopologyMatch(Index vIndex,int fvarChannel) const
```

Комментарий исходника

```

When inspecting topology, the component tags -- particularly VTag and ETag -- are most
often inspected in groups for the face to which they belong.  They are designed to be
bitwise OR'd (the result then referred to as a "composite" tag) to make quick decisions
about the face as a whole to avoid tedious topological inspection.

The same logic can be applied to topology in a FVar channel when tags specific to that
channel are used.  Note that the VTags apply to the FVar values assigned to the corners
of the face and not the vertex as a whole.  The "composite" face-varying VTag for a
vertex is the union of VTags of all distinct FVar values for that vertex.
```

<a id="sym-1866786"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::doesFaceFVarTopologyMatch

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 321 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::doesFaceFVarTopologyMatch(Index fIndex,int fvarChannel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866787"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::doesEdgeFVarTopologyMatch

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 322 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::doesEdgeFVarTopologyMatch(Index eIndex,int fvarChannel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866788"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceVTags

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 324 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceVTags(Index fIndex,VTag vTags[],int fvarChannel=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866789"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceETags

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 325 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceETags(Index fIndex,ETag eTags[],int fvarChannel=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866790"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceCompositeVTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 327 · prototype

```
VTag OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceCompositeVTag(Index fIndex,int fvarChannel=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866791"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceCompositeVTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 328 · prototype

```
VTag OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceCompositeVTag(ConstIndexArray & fVerts) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866792"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexCompositeFVarVTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 330 · prototype

```
VTag OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexCompositeFVarVTag(Index vIndex,int fvarChannel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866793"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherQuadLinearPatchPoints

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 338 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherQuadLinearPatchPoints(Index fIndex,Index patchPoints[],int rotation=0,int fvarChannel=-1) const
```

Комментарий исходника

```

When gathering "patch points" we may want the indices of the vertices or the corresponding
FVar values for a particular channel.  Both are represented and equally accessible within
the faces, so we allow all to be returned through these methods.  Setting the optional FVar
channel to -1 will retrieve indices of vertices instead of FVar values:
```

<a id="sym-1866794"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherQuadRegularInteriorPatchPoints

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 341 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherQuadRegularInteriorPatchPoints(Index fIndex,Index patchPoints[],int rotation=0,int fvarChannel=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866795"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherQuadRegularBoundaryPatchPoints

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 343 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherQuadRegularBoundaryPatchPoints(Index fIndex,Index patchPoints[],int boundaryEdgeInFace,int fvarChannel=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866796"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherQuadRegularCornerPatchPoints

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 345 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherQuadRegularCornerPatchPoints(Index fIndex,Index patchPoints[],int cornerVertInFace,int fvarChannel=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866797"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherQuadRegularRingAroundVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 348 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherQuadRegularRingAroundVertex(Index vIndex,Index ringPoints[],int fvarChannel=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866798"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherQuadRegularPartialRingAroundVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 350 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherQuadRegularPartialRingAroundVertex(Index vIndex,VSpan const & span,Index ringPoints[],int fvarChannel=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866799"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherTriRegularInteriorPatchPoints

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 354 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherTriRegularInteriorPatchPoints(Index fIndex,Index patchVerts[],int rotation=0) const
```

Комментарий исходника

```
WIP -- for future use, need to extend for face-varying...
```

<a id="sym-1866800"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherTriRegularBoundaryVertexPatchPoints

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 355 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherTriRegularBoundaryVertexPatchPoints(Index fIndex,Index patchVerts[],int boundaryVertInFace) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866801"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherTriRegularBoundaryEdgePatchPoints

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 356 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherTriRegularBoundaryEdgePatchPoints(Index fIndex,Index patchVerts[],int boundaryEdgeInFace) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866802"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherTriRegularCornerVertexPatchPoints

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 357 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherTriRegularCornerVertexPatchPoints(Index fIndex,Index patchVerts[],int cornerVertInFace) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866803"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherTriRegularCornerEdgePatchPoints

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 358 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::gatherTriRegularCornerEdgePatchPoints(Index fIndex,Index patchVerts[],int cornerEdgeInFace) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866804"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 362 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeFaces(int numFaces)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866895)

Комментарий исходника

```
Sizing methods used to construct a level to populate:
```

<a id="sym-1866805"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 363 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeFaceVertices(int numFaceVertsTotal)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866896)

<a id="sym-1866806"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeFaceEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 364 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeFaceEdges(int numFaceEdgesTotal)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866897)

<a id="sym-1866807"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 366 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeEdges(int numEdges)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866898)

<a id="sym-1866808"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeEdgeVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 367 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeEdgeVertices()
```

[Разбор связанной реализации](symbols-1867.md#sym-1866899)

<a id="sym-1866809"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeEdgeFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 368 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeEdgeFaces(int numEdgeFacesTotal)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866900)

<a id="sym-1866810"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 370 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeVertices(int numVertices)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866901)

<a id="sym-1866811"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeVertexFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 371 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeVertexFaces(int numVertexFacesTotal)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866902)

<a id="sym-1866812"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeVertexEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 372 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeVertexEdges(int numVertexEdgesTotal)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866903)

<a id="sym-1866813"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::setMaxValence

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 374 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::setMaxValence(int maxValence)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866875)

<a id="sym-1866814"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 377 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceVertices(Index faceIndex)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866858)

Комментарий исходника

```
Modifiers to populate the relations for each component:
```

<a id="sym-1866815"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 378 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceEdges(Index faceIndex)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866862)

<a id="sym-1866816"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 379 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeVertices(Index edgeIndex)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866877)

<a id="sym-1866817"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 380 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeFaces(Index edgeIndex)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866879)

<a id="sym-1866818"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 381 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexFaces(Index vertIndex)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866864)

<a id="sym-1866819"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 382 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexEdges(Index vertIndex)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866870)

<a id="sym-1866820"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeFaceLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 384 · prototype

```
LocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeFaceLocalIndices(Index edgeIndex)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866881)

<a id="sym-1866821"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexFaceLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 385 · prototype

```
LocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexFaceLocalIndices(Index vertIndex)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866866)

<a id="sym-1866822"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexEdgeLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 386 · prototype

```
LocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexEdgeLocalIndices(Index vertIndex)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866872)

<a id="sym-1866823"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 389 · prototype

```
float & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeSharpness(Index edgeIndex)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866885)

Комментарий исходника

```
Replace these with access to sharpness buffers/arrays rather than elements:
```

<a id="sym-1866824"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 390 · prototype

```
float & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexSharpness(Index vertIndex)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866887)

<a id="sym-1866825"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::createFVarChannel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 393 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::createFVarChannel(int fvarValueCount,Sdc::Options const & options)
```

Комментарий исходника

```
Create, destroy and populate face-varying channels:
```

<a id="sym-1866826"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::destroyFVarChannel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 394 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::destroyFVarChannel(int channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866827"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceFVarValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 396 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceFVarValues(Index faceIndex,int channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866828"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::completeFVarChannelTopology

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 398 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::completeFVarChannelTopology(int channel,int regBoundaryValence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866829"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 402 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumFaceVertices(Index faceIndex) const
```

AST · строки 402–402

```
402 Возвращает _faceVertCountsAndOffsets[2*faceIndex]
```

<a id="sym-1866830"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getOffsetOfFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 403 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getOffsetOfFaceVertices(Index faceIndex) const
```

AST · строки 403–403

```
403 Возвращает _faceVertCountsAndOffsets[2*faceIndex + 1]
```

<a id="sym-1866831"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumFaceEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 405 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumFaceEdges(Index faceIndex) const
```

Возвращает результат getNumFaceVertices с аргументами faceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–405

```
405 Возвращает getNumFaceVertices(faceIndex)
```

<a id="sym-1866832"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getOffsetOfFaceEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 406 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getOffsetOfFaceEdges(Index faceIndex) const
```

Возвращает результат getOffsetOfFaceVertices с аргументами faceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–406

```
406 Возвращает getOffsetOfFaceVertices(faceIndex)
```

<a id="sym-1866833"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumEdgeVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 408 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumEdgeVertices(Index) const
```

AST · строки 408–408

```
408 Возвращает 2
```

<a id="sym-1866834"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getOffsetOfEdgeVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 409 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getOffsetOfEdgeVertices(Index edgeIndex) const
```

AST · строки 409–409

```
409 Возвращает 2 * edgeIndex
```

<a id="sym-1866835"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumEdgeFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 411 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumEdgeFaces(Index edgeIndex) const
```

AST · строки 411–411

```
411 Возвращает _edgeFaceCountsAndOffsets[2*edgeIndex]
```

<a id="sym-1866836"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getOffsetOfEdgeFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 412 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getOffsetOfEdgeFaces(Index edgeIndex) const
```

AST · строки 412–412

```
412 Возвращает _edgeFaceCountsAndOffsets[2*edgeIndex + 1]
```

<a id="sym-1866837"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumVertexFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 414 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumVertexFaces(Index vertIndex) const
```

AST · строки 414–414

```
414 Возвращает _vertFaceCountsAndOffsets[2*vertIndex]
```

<a id="sym-1866838"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getOffsetOfVertexFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 415 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getOffsetOfVertexFaces(Index vertIndex) const
```

AST · строки 415–415

```
415 Возвращает _vertFaceCountsAndOffsets[2*vertIndex + 1]
```

<a id="sym-1866839"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumVertexEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 417 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getNumVertexEdges(Index vertIndex) const
```

AST · строки 417–417

```
417 Возвращает _vertEdgeCountsAndOffsets[2*vertIndex]
```

<a id="sym-1866840"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getOffsetOfVertexEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 418 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getOffsetOfVertexEdges(Index vertIndex) const
```

AST · строки 418–418

```
418 Возвращает _vertEdgeCountsAndOffsets[2*vertIndex + 1]
```

<a id="sym-1866841"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 420 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceVertices() const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866860)

<a id="sym-1866842"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 431 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeFaceVertices(Index FaceIndex,int count)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866859)

Комментарий исходника

```

Note that for some relations, the size of the relations for a child component
can vary radically from its parent due to the sparsity of the refinement.  So
in these cases a few additional utilities are provided to help define the set
of incident components.  Assuming adequate memory has been allocated, the
"resize" methods here initialize the set of incident components by setting
both the size and the appropriate offset, while "trim" is use to quickly lower
the size from an upper bound and nothing else.
```

<a id="sym-1866843"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeEdgeFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 433 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeEdgeFaces(Index edgeIndex,int count)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866882)

<a id="sym-1866844"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::trimEdgeFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 434 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::trimEdgeFaces(Index edgeIndex,int count)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866883)

<a id="sym-1866845"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeVertexFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 436 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeVertexFaces(Index vertIndex,int count)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866867)

<a id="sym-1866846"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::trimVertexFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 437 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::trimVertexFaces(Index vertIndex,int count)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866868)

<a id="sym-1866847"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeVertexEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 439 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeVertexEdges(Index vertIndex,int count)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866873)

<a id="sym-1866848"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::trimVertexEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 440 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::trimVertexEdges(Index vertIndex,int count)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866874)

<a id="sym-1866849"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::completeTopologyFromFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 451 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::completeTopologyFromFaceVertices()
```

Комментарий исходника

```

Initial plans were to have a few specific classes properly construct the
topology from scratch, e.g. the Refinement class and a Factory class for
the base level, by populating all topological relations.  The need to have
a class construct full topology given only a simple face-vertex list, made
it necessary to write code to define and orient all relations -- and most
of that seemed best placed here.
```

<a id="sym-1866850"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::findEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 452 · prototype

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::findEdge(Index v0,Index v1,ConstIndexArray v0Edges) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866851"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::orientIncidentComponents

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 455 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::orientIncidentComponents()
```

Комментарий исходника

```
Methods supporting the above:
```

<a id="sym-1866852"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::orderVertexFacesAndEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 456 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::orderVertexFacesAndEdges(Index vIndex,Index * vFaces,Index * vEdges) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866853"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::orderVertexFacesAndEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 457 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::orderVertexFacesAndEdges(Index vIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866854"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::testVertexNonManifoldCrease

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 458 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::testVertexNonManifoldCrease(Index vIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866855"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::populateLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 459 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::populateLocalIndices()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866856"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::shareFaceVertCountsAndOffsets

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 461 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::shareFaceVertCountsAndOffsets() const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866904)

<a id="sym-1866857"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 544 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceVertices(Index faceIndex) const
```

Возвращает результат ConstIndexArray с аргументами &_faceVertIndices[_faceVertCountsAndOffsets[faceIndex*2+1]], _faceVertCountsAndOffsets[faceIndex*2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–547

```
545 Возвращает ConstIndexArray(&_faceVertIndices[_faceVertCountsAndOffsets[faceIndex*2+1]], _faceVertCountsAndOffsets[faceIndex*2])
```

<a id="sym-1866858"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 549 · function

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceVertices(Index faceIndex)
```

Возвращает результат IndexArray с аргументами &_faceVertIndices[_faceVertCountsAndOffsets[faceIndex*2+1]], _faceVertCountsAndOffsets[faceIndex*2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–552

```
550 Возвращает IndexArray(&_faceVertIndices[_faceVertCountsAndOffsets[faceIndex*2+1]], _faceVertCountsAndOffsets[faceIndex*2])
```

<a id="sym-1866859"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 555 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeFaceVertices(Index faceIndex,int count)
```

AST · строки 555–563

```
557 Объявляет — int* countOffsetPair = &_faceVertCountsAndOffsets[faceIndex*2];
559 Записывает в countOffsetPair[0] значение count
560 Записывает в countOffsetPair[1] значение (faceIndex == 0) ? 0 : (countOffsetPair[-2] + countOffsetPair[-1])
562 Записывает в _maxValence значение std::max(_maxValence, count)
```

<a id="sym-1866860"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 566 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceVertices() const
```

AST · строки 566–568

```
567 Возвращает ConstIndexArray(&_faceVertIndices[0], (int)_faceVertIndices.size())
```

<a id="sym-1866861"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 574 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceEdges(Index faceIndex) const
```

Возвращает результат ConstIndexArray с аргументами &_faceEdgeIndices[_faceVertCountsAndOffsets[faceIndex*2+1]], _faceVertCountsAndOffsets[faceIndex*2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 574–577

```
575 Возвращает ConstIndexArray(&_faceEdgeIndices[_faceVertCountsAndOffsets[faceIndex*2+1]], _faceVertCountsAndOffsets[faceIndex*2])
```

<a id="sym-1866862"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 579 · function

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getFaceEdges(Index faceIndex)
```

Возвращает результат IndexArray с аргументами &_faceEdgeIndices[_faceVertCountsAndOffsets[faceIndex*2+1]], _faceVertCountsAndOffsets[faceIndex*2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–582

```
580 Возвращает IndexArray(&_faceEdgeIndices[_faceVertCountsAndOffsets[faceIndex*2+1]], _faceVertCountsAndOffsets[faceIndex*2])
```

<a id="sym-1866863"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 588 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexFaces(Index vertIndex) const
```

AST · строки 588–591

```
589 Возвращает ConstIndexArray( (&_vertFaceIndices[0]) + _vertFaceCountsAndOffsets[vertIndex*2+1], _vertFaceCountsAndOffsets[vertIndex*2])
```

<a id="sym-1866864"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 593 · function

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexFaces(Index vertIndex)
```

AST · строки 593–596

```
594 Возвращает IndexArray( (&_vertFaceIndices[0]) + _vertFaceCountsAndOffsets[vertIndex*2+1], _vertFaceCountsAndOffsets[vertIndex*2])
```

<a id="sym-1866865"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexFaceLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 599 · function

```
ConstLocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexFaceLocalIndices(Index vertIndex) const
```

AST · строки 599–602

```
600 Возвращает ConstLocalIndexArray( (&_vertFaceLocalIndices[0]) + _vertFaceCountsAndOffsets[vertIndex*2+1], _vertFaceCountsAndOffsets[vertIndex*2])
```

<a id="sym-1866866"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexFaceLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 604 · function

```
LocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexFaceLocalIndices(Index vertIndex)
```

AST · строки 604–607

```
605 Возвращает LocalIndexArray( (&_vertFaceLocalIndices[0]) + _vertFaceCountsAndOffsets[vertIndex*2+1], _vertFaceCountsAndOffsets[vertIndex*2])
```

<a id="sym-1866867"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeVertexFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 610 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeVertexFaces(Index vertIndex,int count)
```

AST · строки 610–615

```
611 Объявляет — int* countOffsetPair = &_vertFaceCountsAndOffsets[vertIndex*2];
613 Записывает в countOffsetPair[0] значение count
614 Записывает в countOffsetPair[1] значение (vertIndex == 0) ? 0 : (countOffsetPair[-2] + countOffsetPair[-1])
```

<a id="sym-1866868"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::trimVertexFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 617 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::trimVertexFaces(Index vertIndex,int count)
```

AST · строки 617–619

```
618 Записывает в _vertFaceCountsAndOffsets[vertIndex*2] значение count
```

<a id="sym-1866869"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 625 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexEdges(Index vertIndex) const
```

AST · строки 625–628

```
626 Возвращает ConstIndexArray( (&_vertEdgeIndices[0]) +_vertEdgeCountsAndOffsets[vertIndex*2+1], _vertEdgeCountsAndOffsets[vertIndex*2])
```

<a id="sym-1866870"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 630 · function

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexEdges(Index vertIndex)
```

AST · строки 630–633

```
631 Возвращает IndexArray( (&_vertEdgeIndices[0]) +_vertEdgeCountsAndOffsets[vertIndex*2+1], _vertEdgeCountsAndOffsets[vertIndex*2])
```

<a id="sym-1866871"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexEdgeLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 636 · function

```
ConstLocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexEdgeLocalIndices(Index vertIndex) const
```

AST · строки 636–639

```
637 Возвращает ConstLocalIndexArray( (&_vertEdgeLocalIndices[0]) + _vertEdgeCountsAndOffsets[vertIndex*2+1], _vertEdgeCountsAndOffsets[vertIndex*2])
```

<a id="sym-1866872"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexEdgeLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 641 · function

```
LocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexEdgeLocalIndices(Index vertIndex)
```

AST · строки 641–644

```
642 Возвращает LocalIndexArray( (&_vertEdgeLocalIndices[0]) + _vertEdgeCountsAndOffsets[vertIndex*2+1], _vertEdgeCountsAndOffsets[vertIndex*2])
```

<a id="sym-1866873"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeVertexEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 647 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeVertexEdges(Index vertIndex,int count)
```

AST · строки 647–654

```
648 Объявляет — int* countOffsetPair = &_vertEdgeCountsAndOffsets[vertIndex*2];
650 Записывает в countOffsetPair[0] значение count
651 Записывает в countOffsetPair[1] значение (vertIndex == 0) ? 0 : (countOffsetPair[-2] + countOffsetPair[-1])
653 Записывает в _maxValence значение std::max(_maxValence, count)
```

<a id="sym-1866874"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::trimVertexEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 656 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::trimVertexEdges(Index vertIndex,int count)
```

AST · строки 656–658

```
657 Записывает в _vertEdgeCountsAndOffsets[vertIndex*2] значение count
```

<a id="sym-1866875"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::setMaxValence

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 661 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::setMaxValence(int valence)
```

Выполняет присваивание _maxValence из valence. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 661–663

```
662 Записывает в _maxValence значение valence
```

<a id="sym-1866876"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 669 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeVertices(Index edgeIndex) const
```

Возвращает результат ConstIndexArray с аргументами &_edgeVertIndices[edgeIndex*2], 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 669–671

```
670 Возвращает ConstIndexArray(&_edgeVertIndices[edgeIndex*2], 2)
```

<a id="sym-1866877"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 673 · function

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeVertices(Index edgeIndex)
```

Возвращает результат IndexArray с аргументами &_edgeVertIndices[edgeIndex*2], 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 673–675

```
674 Возвращает IndexArray(&_edgeVertIndices[edgeIndex*2], 2)
```

<a id="sym-1866878"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 681 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeFaces(Index edgeIndex) const
```

Возвращает результат ConstIndexArray с аргументами &_edgeFaceIndices[0] + _edgeFaceCountsAndOffsets[edgeIndex*2+1], _edgeFaceCountsAndOffsets[edgeIndex*2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 681–685

```
682 Возвращает ConstIndexArray(&_edgeFaceIndices[0] + _edgeFaceCountsAndOffsets[edgeIndex*2+1], _edgeFaceCountsAndOffsets[edgeIndex*2])
```

<a id="sym-1866879"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 687 · function

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeFaces(Index edgeIndex)
```

Возвращает результат IndexArray с аргументами &_edgeFaceIndices[0] + _edgeFaceCountsAndOffsets[edgeIndex*2+1], _edgeFaceCountsAndOffsets[edgeIndex*2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 687–691

```
688 Возвращает IndexArray(&_edgeFaceIndices[0] + _edgeFaceCountsAndOffsets[edgeIndex*2+1], _edgeFaceCountsAndOffsets[edgeIndex*2])
```

<a id="sym-1866880"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeFaceLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 694 · function

```
ConstLocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeFaceLocalIndices(Index edgeIndex) const
```

Возвращает результат ConstLocalIndexArray с аргументами &_edgeFaceLocalIndices[0] + _edgeFaceCountsAndOffsets[edgeIndex*2+1], _edgeFaceCountsAndOffsets[edgeIndex*2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–698

```
695 Возвращает ConstLocalIndexArray(&_edgeFaceLocalIndices[0] + _edgeFaceCountsAndOffsets[edgeIndex*2+1], _edgeFaceCountsAndOffsets[edgeIndex*2])
```

<a id="sym-1866881"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeFaceLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 700 · function

```
LocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeFaceLocalIndices(Index edgeIndex)
```

Возвращает результат LocalIndexArray с аргументами &_edgeFaceLocalIndices[0] + _edgeFaceCountsAndOffsets[edgeIndex*2+1], _edgeFaceCountsAndOffsets[edgeIndex*2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 700–704

```
701 Возвращает LocalIndexArray(&_edgeFaceLocalIndices[0] + _edgeFaceCountsAndOffsets[edgeIndex*2+1], _edgeFaceCountsAndOffsets[edgeIndex*2])
```

<a id="sym-1866882"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeEdgeFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 707 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeEdgeFaces(Index edgeIndex,int count)
```

AST · строки 707–714

```
708 Объявляет — int* countOffsetPair = &_edgeFaceCountsAndOffsets[edgeIndex*2];
710 Записывает в countOffsetPair[0] значение count
711 Записывает в countOffsetPair[1] значение (edgeIndex == 0) ? 0 : (countOffsetPair[-2] + countOffsetPair[-1])
713 Записывает в _maxEdgeFaces значение std::max(_maxEdgeFaces, count)
```

<a id="sym-1866883"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::trimEdgeFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 716 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::trimEdgeFaces(Index edgeIndex,int count)
```

AST · строки 716–718

```
717 Записывает в _edgeFaceCountsAndOffsets[edgeIndex*2] значение count
```

<a id="sym-1866884"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 724 · function

```
float OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeSharpness(Index edgeIndex) const
```

Возвращает результат индексирования _edgeSharpness значением edgeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа _edgeSharpness.

AST · строки 724–726

```
725 Возвращает _edgeSharpness[edgeIndex]
```

<a id="sym-1866885"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 728 · function

```
float & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getEdgeSharpness(Index edgeIndex)
```

Возвращает результат индексирования _edgeSharpness значением edgeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа _edgeSharpness.

AST · строки 728–730

```
729 Возвращает _edgeSharpness[edgeIndex]
```

<a id="sym-1866886"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 733 · function

```
float OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexSharpness(Index vertIndex) const
```

Возвращает результат индексирования _vertSharpness значением vertIndex. Проверка допустимости индекса внутри оператора [] зависит от типа _vertSharpness.

AST · строки 733–735

```
734 Возвращает _vertSharpness[vertIndex]
```

<a id="sym-1866887"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 737 · function

```
float & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexSharpness(Index vertIndex)
```

Возвращает результат индексирования _vertSharpness значением vertIndex. Проверка допустимости индекса внутри оператора [] зависит от типа _vertSharpness.

AST · строки 737–739

```
738 Возвращает _vertSharpness[vertIndex]
```

<a id="sym-1866888"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexRule

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 742 · function

```
Sdc::Crease::Rule OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::getVertexRule(Index vertIndex) const
```

AST · строки 742–744

```
743 Возвращает (Sdc::Crease::Rule) _vertTags[vertIndex]._rule
```

<a id="sym-1866889"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::setFaceHole

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 750 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::setFaceHole(Index faceIndex,bool b)
```

AST · строки 750–752

```
751 Записывает в _faceTags[faceIndex]._hole значение b
```

<a id="sym-1866890"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::isFaceHole

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 754 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::isFaceHole(Index faceIndex) const
```

AST · строки 754–756

```
755 Возвращает _faceTags[faceIndex]._hole
```

<a id="sym-1866891"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::setEdgeNonManifold

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 762 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::setEdgeNonManifold(Index edgeIndex,bool b)
```

AST · строки 762–764

```
763 Записывает в _edgeTags[edgeIndex]._nonManifold значение b
```

<a id="sym-1866892"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::isEdgeNonManifold

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 766 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::isEdgeNonManifold(Index edgeIndex) const
```

AST · строки 766–768

```
767 Возвращает _edgeTags[edgeIndex]._nonManifold
```

<a id="sym-1866893"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::setVertexNonManifold

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 771 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::setVertexNonManifold(Index vertIndex,bool b)
```

AST · строки 771–773

```
772 Записывает в _vertTags[vertIndex]._nonManifold значение b
```

<a id="sym-1866894"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::isVertexNonManifold

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 775 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::isVertexNonManifold(Index vertIndex) const
```

AST · строки 775–777

```
776 Возвращает _vertTags[vertIndex]._nonManifold
```

<a id="sym-1866895"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 783 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeFaces(int faceCount)
```

AST · строки 783–789

```
784 Записывает в _faceCount значение faceCount
785 Вызывает _faceVertCountsAndOffsets.resize(2 * faceCount)
787 Вызывает _faceTags.resize(faceCount)
788 Вызывает std::memset((void*) &_faceTags[0], 0, _faceCount * sizeof(FTag))
```

<a id="sym-1866896"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 791 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeFaceVertices(int totalFaceVertCount)
```

Передаёт управление _faceVertIndices.resize с аргументами totalFaceVertCount. Сам вызов записан как отдельная инструкция.

AST · строки 791–793

```
792 Вызывает _faceVertIndices.resize(totalFaceVertCount)
```

<a id="sym-1866897"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeFaceEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 795 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeFaceEdges(int totalFaceEdgeCount)
```

Передаёт управление _faceEdgeIndices.resize с аргументами totalFaceEdgeCount. Сам вызов записан как отдельная инструкция.

AST · строки 795–797

```
796 Вызывает _faceEdgeIndices.resize(totalFaceEdgeCount)
```

<a id="sym-1866898"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 800 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeEdges(int edgeCount)
```

AST · строки 800–811

```
802 Записывает в _edgeCount значение edgeCount
803 Вызывает _edgeFaceCountsAndOffsets.resize(2 * edgeCount)
805 Вызывает _edgeSharpness.resize(edgeCount)
806 Вызывает _edgeTags.resize(edgeCount)
808 Если (edgeCount>0)
809   Вызывает std::memset((void*) &_edgeTags[0], 0, _edgeCount * sizeof(ETag))
```

<a id="sym-1866899"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeEdgeVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 813 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeEdgeVertices()
```

Передаёт управление _edgeVertIndices.resize с аргументами 2 * _edgeCount. Сам вызов записан как отдельная инструкция.

AST · строки 813–816

```
815 Вызывает _edgeVertIndices.resize(2 * _edgeCount)
```

<a id="sym-1866900"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeEdgeFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 818 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeEdgeFaces(int totalEdgeFaceCount)
```

AST · строки 818–822

```
820 Вызывает _edgeFaceIndices.resize(totalEdgeFaceCount)
821 Вызывает _edgeFaceLocalIndices.resize(totalEdgeFaceCount)
```

<a id="sym-1866901"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 825 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeVertices(int vertCount)
```

AST · строки 825–834

```
827 Записывает в _vertCount значение vertCount
828 Вызывает _vertFaceCountsAndOffsets.resize(2 * vertCount)
829 Вызывает _vertEdgeCountsAndOffsets.resize(2 * vertCount)
831 Вызывает _vertSharpness.resize(vertCount)
832 Вызывает _vertTags.resize(vertCount)
833 Вызывает std::memset((void*) &_vertTags[0], 0, _vertCount * sizeof(VTag))
```

<a id="sym-1866902"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeVertexFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 836 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeVertexFaces(int totalVertFaceCount)
```

AST · строки 836–840

```
838 Вызывает _vertFaceIndices.resize(totalVertFaceCount)
839 Вызывает _vertFaceLocalIndices.resize(totalVertFaceCount)
```

<a id="sym-1866903"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeVertexEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 842 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::resizeVertexEdges(int totalVertEdgeCount)
```

AST · строки 842–846

```
844 Вызывает _vertEdgeIndices.resize(totalVertEdgeCount)
845 Вызывает _vertEdgeLocalIndices.resize(totalVertEdgeCount)
```

<a id="sym-1866904"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::shareFaceVertCountsAndOffsets

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/level.h, строка 849 · function

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Level::shareFaceVertCountsAndOffsets() const
```

AST · строки 849–854

```
852 Возвращает IndexArray(const_cast<Index *>(&_faceVertCountsAndOffsets[0]), (int)_faceVertCountsAndOffsets.size())
```

<a id="sym-1866905"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::Refinement

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 55 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::Refinement(Level const & parent,Level & child,Sdc::Options const & schemeOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866906"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::~Refinement

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 56 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::~Refinement()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866907"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::parent

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 58 · function

```
Level const & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::parent() const
```

Границы Ctags · строки 58–58

```
58 Возвращает *_parent
```

<a id="sym-1866908"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::child

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 59 · function

```
Level const & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::child() const
```

Границы Ctags · строки 59–59

```
59 Возвращает *_child
```

<a id="sym-1866909"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::child

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 60 · function

```
Level & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::child()
```

Границы Ctags · строки 60–60

```
60 Возвращает *_child
```

<a id="sym-1866910"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getSplitType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 62 · function

```
Sdc::Split OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getSplitType() const
```

AST · строки 62–62

```
62 Возвращает _splitType
```

<a id="sym-1866911"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getRegularFaceSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 63 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getRegularFaceSize() const
```

AST · строки 63–63

```
63 Возвращает _regFaceSize
```

<a id="sym-1866912"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getOptions

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 64 · function

```
Sdc::Options OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getOptions() const
```

AST · строки 64–64

```
64 Возвращает _options
```

<a id="sym-1866913"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getNumFVarChannels

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 67 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getNumFVarChannels() const
```

AST · строки 67–67

```
67 Возвращает (int) _fvarChannels.size()
```

<a id="sym-1866914"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFVarRefinement

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 69 · function

```
FVarRefinement const & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFVarRefinement(int c) const
```

Границы Ctags · строки 69–69

```
69 Возвращает *_fvarChannels[c]
```

<a id="sym-1866915"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::Options::Options

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 91 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::Options::Options()
```

AST · строки 91–94

```
91 Инициализирует — : _sparse(false), _faceVertsFirst(false), _minimalTopology(false)
94 Пустое тело функции.
```

<a id="sym-1866916"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::refine

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 104 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::refine(Options options=Options ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1866917"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::hasFaceVerticesFirst

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 106 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::hasFaceVerticesFirst() const
```

AST · строки 106–106

```
106 Возвращает _faceVertsFirst
```

<a id="sym-1866918"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getNumChildFacesFromFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 113 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getNumChildFacesFromFaces() const
```

AST · строки 113–113

```
113 Возвращает _childFaceFromFaceCount
```

<a id="sym-1866919"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getNumChildEdgesFromFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 114 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getNumChildEdgesFromFaces() const
```

AST · строки 114–114

```
114 Возвращает _childEdgeFromFaceCount
```

<a id="sym-1866920"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getNumChildEdgesFromEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 115 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getNumChildEdgesFromEdges() const
```

AST · строки 115–115

```
115 Возвращает _childEdgeFromEdgeCount
```

<a id="sym-1866921"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getNumChildVerticesFromFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 116 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getNumChildVerticesFromFaces() const
```

AST · строки 116–116

```
116 Возвращает _childVertFromFaceCount
```

<a id="sym-1866922"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getNumChildVerticesFromEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 117 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getNumChildVerticesFromEdges() const
```

AST · строки 117–117

```
117 Возвращает _childVertFromEdgeCount
```

<a id="sym-1866923"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getNumChildVerticesFromVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 118 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getNumChildVerticesFromVertices() const
```

AST · строки 118–118

```
118 Возвращает _childVertFromVertCount
```

<a id="sym-1866924"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFirstChildFaceFromFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 120 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFirstChildFaceFromFaces() const
```

AST · строки 120–120

```
120 Возвращает _firstChildFaceFromFace
```

<a id="sym-1866925"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFirstChildEdgeFromFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 121 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFirstChildEdgeFromFaces() const
```

AST · строки 121–121

```
121 Возвращает _firstChildEdgeFromFace
```

<a id="sym-1866926"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFirstChildEdgeFromEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 122 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFirstChildEdgeFromEdges() const
```

AST · строки 122–122

```
122 Возвращает _firstChildEdgeFromEdge
```

<a id="sym-1866927"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFirstChildVertexFromFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 123 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFirstChildVertexFromFaces() const
```

AST · строки 123–123

```
123 Возвращает _firstChildVertFromFace
```

<a id="sym-1866928"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFirstChildVertexFromEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 124 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFirstChildVertexFromEdges() const
```

AST · строки 124–124

```
124 Возвращает _firstChildVertFromEdge
```

<a id="sym-1866929"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFirstChildVertexFromVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 125 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFirstChildVertexFromVertices() const
```

AST · строки 125–125

```
125 Возвращает _firstChildVertFromVert
```

<a id="sym-1866930"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFaceChildVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 127 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFaceChildVertex(Index f) const
```

Возвращает результат индексирования _faceChildVertIndex значением f. Проверка допустимости индекса внутри оператора [] зависит от типа _faceChildVertIndex.

AST · строки 127–127

```
127 Возвращает _faceChildVertIndex[f]
```

<a id="sym-1866931"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getEdgeChildVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 128 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getEdgeChildVertex(Index e) const
```

Возвращает результат индексирования _edgeChildVertIndex значением e. Проверка допустимости индекса внутри оператора [] зависит от типа _edgeChildVertIndex.

AST · строки 128–128

```
128 Возвращает _edgeChildVertIndex[e]
```

<a id="sym-1866932"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getVertexChildVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 129 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getVertexChildVertex(Index v) const
```

Возвращает результат индексирования _vertChildVertIndex значением v. Проверка допустимости индекса внутри оператора [] зависит от типа _vertChildVertIndex.

AST · строки 129–129

```
129 Возвращает _vertChildVertIndex[v]
```

<a id="sym-1866933"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFaceChildFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 131 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFaceChildFaces(Index parentFace) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867001)

<a id="sym-1866934"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFaceChildEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 132 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFaceChildEdges(Index parentFace) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867003)

<a id="sym-1866935"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getEdgeChildEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 133 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getEdgeChildEdges(Index parentEdge) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867005)

<a id="sym-1866936"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::isChildVertexComplete

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 136 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::isChildVertexComplete(Index v) const
```

AST · строки 136–136

```
136 Возвращает ! _childVertexTag[v]._incomplete
```

<a id="sym-1866937"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getChildFaceParentFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 138 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getChildFaceParentFace(Index f) const
```

Возвращает результат индексирования _childFaceParentIndex значением f. Проверка допустимости индекса внутри оператора [] зависит от типа _childFaceParentIndex.

AST · строки 138–138

```
138 Возвращает _childFaceParentIndex[f]
```

<a id="sym-1866938"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getChildFaceInParentFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 139 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getChildFaceInParentFace(Index f) const
```

AST · строки 139–139

```
139 Возвращает _childFaceTag[f]._indexInParent
```

<a id="sym-1866939"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getChildEdgeParentIndex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 141 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getChildEdgeParentIndex(Index e) const
```

Возвращает результат индексирования _childEdgeParentIndex значением e. Проверка допустимости индекса внутри оператора [] зависит от типа _childEdgeParentIndex.

AST · строки 141–141

```
141 Возвращает _childEdgeParentIndex[e]
```

<a id="sym-1866940"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getChildVertexParentIndex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 143 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getChildVertexParentIndex(Index v) const
```

Возвращает результат индексирования _childVertexParentIndex значением v. Проверка допустимости индекса внутри оператора [] зависит от типа _childVertexParentIndex.

AST · строки 143–143

```
143 Возвращает _childVertexParentIndex[v]
```

<a id="sym-1866941"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFaceChildFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 150 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFaceChildFaces(Index parentFace)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867002)

<a id="sym-1866942"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFaceChildEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 151 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFaceChildEdges(Index parentFace)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867004)

<a id="sym-1866943"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getEdgeChildEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 152 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getEdgeChildEdges(Index parentEdge)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867006)

<a id="sym-1866944"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::SparseTag::SparseTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 173 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::SparseTag::SparseTag()
```

AST · строки 173–173

```
173 Инициализирует — : _selected(0), _transitional(0)
173 Пустое тело функции.
```

<a id="sym-1866945"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::ChildTag::ChildTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 180 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::ChildTag::ChildTag()
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-1866946"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getParentFaceSparseTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 188 · function

```
SparseTag const & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getParentFaceSparseTag(Index f) const
```

Возвращает результат индексирования _parentFaceTag значением f. Проверка допустимости индекса внутри оператора [] зависит от типа _parentFaceTag.

Границы Ctags · строки 188–188

```
188 Возвращает _parentFaceTag[f]
```

<a id="sym-1866947"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getParentEdgeSparseTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 189 · function

```
SparseTag const & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getParentEdgeSparseTag(Index e) const
```

Возвращает результат индексирования _parentEdgeTag значением e. Проверка допустимости индекса внутри оператора [] зависит от типа _parentEdgeTag.

Границы Ctags · строки 189–189

```
189 Возвращает _parentEdgeTag[e]
```

<a id="sym-1866948"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getParentVertexSparseTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 190 · function

```
SparseTag const & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getParentVertexSparseTag(Index v) const
```

Возвращает результат индексирования _parentVertexTag значением v. Проверка допустимости индекса внутри оператора [] зависит от типа _parentVertexTag.

Границы Ctags · строки 190–190

```
190 Возвращает _parentVertexTag[v]
```

<a id="sym-1866949"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getParentFaceSparseTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 192 · function

```
SparseTag & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getParentFaceSparseTag(Index f)
```

Возвращает результат индексирования _parentFaceTag значением f. Проверка допустимости индекса внутри оператора [] зависит от типа _parentFaceTag.

Границы Ctags · строки 192–192

```
192 Возвращает _parentFaceTag[f]
```

<a id="sym-1866950"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getParentEdgeSparseTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 193 · function

```
SparseTag & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getParentEdgeSparseTag(Index e)
```

Возвращает результат индексирования _parentEdgeTag значением e. Проверка допустимости индекса внутри оператора [] зависит от типа _parentEdgeTag.

Границы Ctags · строки 193–193

```
193 Возвращает _parentEdgeTag[e]
```

<a id="sym-1866951"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getParentVertexSparseTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 194 · function

```
SparseTag & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getParentVertexSparseTag(Index v)
```

Возвращает результат индексирования _parentVertexTag значением v. Проверка допустимости индекса внутри оператора [] зависит от типа _parentVertexTag.

Границы Ctags · строки 194–194

```
194 Возвращает _parentVertexTag[v]
```

<a id="sym-1866952"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getChildFaceTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 196 · function

```
ChildTag const & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getChildFaceTag(Index f) const
```

Возвращает результат индексирования _childFaceTag значением f. Проверка допустимости индекса внутри оператора [] зависит от типа _childFaceTag.

Границы Ctags · строки 196–196

```
196 Возвращает _childFaceTag[f]
```

<a id="sym-1866953"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getChildEdgeTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 197 · function

```
ChildTag const & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getChildEdgeTag(Index e) const
```

Возвращает результат индексирования _childEdgeTag значением e. Проверка допустимости индекса внутри оператора [] зависит от типа _childEdgeTag.

Границы Ctags · строки 197–197

```
197 Возвращает _childEdgeTag[e]
```

<a id="sym-1866954"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getChildVertexTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 198 · function

```
ChildTag const & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getChildVertexTag(Index v) const
```

Возвращает результат индексирования _childVertexTag значением v. Проверка допустимости индекса внутри оператора [] зависит от типа _childVertexTag.

Границы Ctags · строки 198–198

```
198 Возвращает _childVertexTag[v]
```

<a id="sym-1866955"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getChildFaceTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 200 · function

```
ChildTag & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getChildFaceTag(Index f)
```

Возвращает результат индексирования _childFaceTag значением f. Проверка допустимости индекса внутри оператора [] зависит от типа _childFaceTag.

Границы Ctags · строки 200–200

```
200 Возвращает _childFaceTag[f]
```

<a id="sym-1866956"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getChildEdgeTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 201 · function

```
ChildTag & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getChildEdgeTag(Index e)
```

Возвращает результат индексирования _childEdgeTag значением e. Проверка допустимости индекса внутри оператора [] зависит от типа _childEdgeTag.

Границы Ctags · строки 201–201

```
201 Возвращает _childEdgeTag[e]
```

<a id="sym-1866957"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getChildVertexTag

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 202 · function

```
ChildTag & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getChildVertexTag(Index v)
```

Возвращает результат индексирования _childVertexTag значением v. Проверка допустимости индекса внутри оператора [] зависит от типа _childVertexTag.

Границы Ctags · строки 202–202

```
202 Возвращает _childVertexTag[v]
```

<a id="sym-1866958"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateParentToChildMapping

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 210 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateParentToChildMapping()
```

Комментарий исходника

```

Methods involved in constructing the parent-to-child mapping -- when the
refinement is sparse, additional methods are needed to identify the selection:
```

<a id="sym-1866959"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateParentChildIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 211 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateParentChildIndices()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866960"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::printParentToChildMapping

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 212 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::printParentToChildMapping() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1866961"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::allocateParentChildIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 214 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::allocateParentChildIndices()
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1866962"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::initializeSparseSelectionTags

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 217 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::initializeSparseSelectionTags()
```

Комментарий исходника

```
Supporting method for sparse refinement:
```

<a id="sym-1866963"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::markSparseChildComponentIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 218 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::markSparseChildComponentIndices()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866964"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::markSparseVertexChildren

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 219 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::markSparseVertexChildren()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866965"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::markSparseEdgeChildren

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 220 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::markSparseEdgeChildren()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866966"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::markSparseFaceChildren

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 222 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::markSparseFaceChildren()
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1866967"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::initializeChildComponentCounts

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 224 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::initializeChildComponentCounts()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866968"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateChildToParentMapping

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 229 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateChildToParentMapping()
```

Комментарий исходника

```

Methods involved in constructing the child-to-parent mapping:
```

<a id="sym-1866969"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateFaceParentVectors

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 231 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateFaceParentVectors(ChildTag const initialChildTags[2][4])
```

Реализация для этой записи пока не установлена.

<a id="sym-1866970"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateFaceParentFromParentFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 232 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateFaceParentFromParentFaces(ChildTag const initialChildTags[2][4])
```

Реализация для этой записи пока не установлена.

<a id="sym-1866971"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateEdgeParentVectors

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 234 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateEdgeParentVectors(ChildTag const initialChildTags[2][4])
```

Реализация для этой записи пока не установлена.

<a id="sym-1866972"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateEdgeParentFromParentFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 235 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateEdgeParentFromParentFaces(ChildTag const initialChildTags[2][4])
```

Реализация для этой записи пока не установлена.

<a id="sym-1866973"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateEdgeParentFromParentEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 236 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateEdgeParentFromParentEdges(ChildTag const initialChildTags[2][4])
```

Реализация для этой записи пока не установлена.

<a id="sym-1866974"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateVertexParentVectors

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 238 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateVertexParentVectors(ChildTag const initialChildTags[2][4])
```

Реализация для этой записи пока не установлена.

<a id="sym-1866975"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateVertexParentFromParentFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 239 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateVertexParentFromParentFaces(ChildTag const initialChildTags[2][4])
```

Реализация для этой записи пока не установлена.

<a id="sym-1866976"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateVertexParentFromParentEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 240 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateVertexParentFromParentEdges(ChildTag const initialChildTags[2][4])
```

Реализация для этой записи пока не установлена.

<a id="sym-1866977"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateVertexParentFromParentVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 241 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateVertexParentFromParentVertices(ChildTag const initialChildTags[2][4])
```

Реализация для этой записи пока не установлена.

<a id="sym-1866978"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::propagateComponentTags

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 246 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::propagateComponentTags()
```

Комментарий исходника

```

Methods involved in propagating component tags from parent to child:
```

<a id="sym-1866979"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateFaceTagVectors

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 248 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateFaceTagVectors()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866980"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateFaceTagsFromParentFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 249 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateFaceTagsFromParentFaces()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866981"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateEdgeTagVectors

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 251 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateEdgeTagVectors()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866982"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateEdgeTagsFromParentFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 252 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateEdgeTagsFromParentFaces()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866983"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateEdgeTagsFromParentEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 253 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateEdgeTagsFromParentEdges()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866984"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateVertexTagVectors

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 255 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateVertexTagVectors()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866985"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateVertexTagsFromParentFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 256 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateVertexTagsFromParentFaces()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866986"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateVertexTagsFromParentEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 257 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateVertexTagsFromParentEdges()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866987"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateVertexTagsFromParentVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 258 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateVertexTagsFromParentVertices()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866988"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::Relations::setAll

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 272 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::Relations::setAll(bool enable)
```

AST · строки 272–279

```
273 Записывает в _faceVertices значение enable
274 Записывает в _faceEdges значение enable
275 Записывает в _edgeVertices значение enable
276 Записывает в _edgeFaces значение enable
277 Записывает в _vertexFaces значение enable
278 Записывает в _vertexEdges значение enable
```

<a id="sym-1866989"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::subdivideTopology

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 282 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::subdivideTopology(Relations const & relationsToSubdivide)
```

Реализация для этой записи пока не установлена.

<a id="sym-1866990"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateFaceVertexRelation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 284 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateFaceVertexRelation()
```

Явное объявление · строки 284–284

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1866991"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateFaceEdgeRelation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 285 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateFaceEdgeRelation()
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1866992"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateEdgeVertexRelation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 286 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateEdgeVertexRelation()
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1866993"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateEdgeFaceRelation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 287 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateEdgeFaceRelation()
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1866994"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateVertexFaceRelation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 288 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateVertexFaceRelation()
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1866995"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateVertexEdgeRelation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 289 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::populateVertexEdgeRelation()
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1866996"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::subdivideSharpnessValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 294 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::subdivideSharpnessValues()
```

Комментарий исходника

```

Methods involved in subdividing and inspecting sharpness values:
```

<a id="sym-1866997"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::subdivideVertexSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 296 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::subdivideVertexSharpness()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866998"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::subdivideEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 297 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::subdivideEdgeSharpness()
```

Реализация для этой записи пока не установлена.

<a id="sym-1866999"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::reclassifySemisharpVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 298 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::reclassifySemisharpVertices()
```

Реализация для этой записи пока не установлена.

<a id="sym-1867000"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::subdivideFVarChannels

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 303 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::subdivideFVarChannels()
```

Комментарий исходника

```

Methods involved in subdividing face-varying topology:
```

