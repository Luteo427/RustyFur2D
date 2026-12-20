# Записи 1465001–1466000

[По модулям](README.md) · [Предыдущий том](symbols-1465.md) · [Следующий том](symbols-1467.md)

<a id="sym-1465001"></a>

## FMeshDescription::Polygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 147 · function

```
const FPolygonArray & FMeshDescription::Polygons() const
```

Границы Ctags · строки 147–147

```
147 Возвращает static_cast<const TMeshElementContainer<FPolygonID>&>(PolygonElements->Get())
```

<a id="sym-1465002"></a>

## FMeshDescription::PolygonGroups

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 149 · function

```
FPolygonGroupArray & FMeshDescription::PolygonGroups()
```

Границы Ctags · строки 149–149

```
149 Возвращает static_cast<TMeshElementContainer<FPolygonGroupID>&>(PolygonGroupElements->Get())
```

<a id="sym-1465003"></a>

## FMeshDescription::PolygonGroups

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 150 · function

```
const FPolygonGroupArray & FMeshDescription::PolygonGroups() const
```

Границы Ctags · строки 150–150

```
150 Возвращает static_cast<const TMeshElementContainer<FPolygonGroupID>&>(PolygonGroupElements->Get())
```

<a id="sym-1465004"></a>

## FMeshDescription::VertexAttributes

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 152 · function

```
TAttributesSet<FVertexID> & FMeshDescription::VertexAttributes()
```

Границы Ctags · строки 152–152

```
152 Возвращает Vertices().GetAttributes()
```

<a id="sym-1465005"></a>

## FMeshDescription::VertexAttributes

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 153 · function

```
const TAttributesSet<FVertexID> & FMeshDescription::VertexAttributes() const
```

Границы Ctags · строки 153–153

```
153 Возвращает Vertices().GetAttributes()
```

<a id="sym-1465006"></a>

## FMeshDescription::VertexInstanceAttributes

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 155 · function

```
TAttributesSet<FVertexInstanceID> & FMeshDescription::VertexInstanceAttributes()
```

Границы Ctags · строки 155–155

```
155 Возвращает VertexInstances().GetAttributes()
```

<a id="sym-1465007"></a>

## FMeshDescription::VertexInstanceAttributes

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 156 · function

```
const TAttributesSet<FVertexInstanceID> & FMeshDescription::VertexInstanceAttributes() const
```

Границы Ctags · строки 156–156

```
156 Возвращает VertexInstances().GetAttributes()
```

<a id="sym-1465008"></a>

## FMeshDescription::EdgeAttributes

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 158 · function

```
TAttributesSet<FEdgeID> & FMeshDescription::EdgeAttributes()
```

Границы Ctags · строки 158–158

```
158 Возвращает Edges().GetAttributes()
```

<a id="sym-1465009"></a>

## FMeshDescription::EdgeAttributes

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 159 · function

```
const TAttributesSet<FEdgeID> & FMeshDescription::EdgeAttributes() const
```

Границы Ctags · строки 159–159

```
159 Возвращает Edges().GetAttributes()
```

<a id="sym-1465010"></a>

## FMeshDescription::UVAttributes

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 161 · function

```
TAttributesSet<FUVID> & FMeshDescription::UVAttributes(int32 Index)
```

Границы Ctags · строки 161–161

```
161 Возвращает UVs(Index).GetAttributes()
```

<a id="sym-1465011"></a>

## FMeshDescription::UVAttributes

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 162 · function

```
const TAttributesSet<FUVID> & FMeshDescription::UVAttributes(int32 Index) const
```

Границы Ctags · строки 162–162

```
162 Возвращает UVs(Index).GetAttributes()
```

<a id="sym-1465012"></a>

## FMeshDescription::TriangleAttributes

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 164 · function

```
TAttributesSet<FTriangleID> & FMeshDescription::TriangleAttributes()
```

Границы Ctags · строки 164–164

```
164 Возвращает Triangles().GetAttributes()
```

<a id="sym-1465013"></a>

## FMeshDescription::TriangleAttributes

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 165 · function

```
const TAttributesSet<FTriangleID> & FMeshDescription::TriangleAttributes() const
```

Границы Ctags · строки 165–165

```
165 Возвращает Triangles().GetAttributes()
```

<a id="sym-1465014"></a>

## FMeshDescription::PolygonAttributes

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 167 · function

```
TAttributesSet<FPolygonID> & FMeshDescription::PolygonAttributes()
```

Границы Ctags · строки 167–167

```
167 Возвращает Polygons().GetAttributes()
```

<a id="sym-1465015"></a>

## FMeshDescription::PolygonAttributes

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 168 · function

```
const TAttributesSet<FPolygonID> & FMeshDescription::PolygonAttributes() const
```

Границы Ctags · строки 168–168

```
168 Возвращает Polygons().GetAttributes()
```

<a id="sym-1465016"></a>

## FMeshDescription::PolygonGroupAttributes

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 170 · function

```
TAttributesSet<FPolygonGroupID> & FMeshDescription::PolygonGroupAttributes()
```

Границы Ctags · строки 170–170

```
170 Возвращает PolygonGroups().GetAttributes()
```

<a id="sym-1465017"></a>

## FMeshDescription::PolygonGroupAttributes

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 171 · function

```
const TAttributesSet<FPolygonGroupID> & FMeshDescription::PolygonGroupAttributes() const
```

Границы Ctags · строки 171–171

```
171 Возвращает PolygonGroups().GetAttributes()
```

<a id="sym-1465018"></a>

## FMeshDescription::GetElements

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 173 · function

```
TMap<FName,FMeshElementTypeWrapper> & FMeshDescription::GetElements()
```

Границы Ctags · строки 173–173

```
173 Возвращает Elements
```

<a id="sym-1465019"></a>

## FMeshDescription::GetElements

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 174 · function

```
const TMap<FName,FMeshElementTypeWrapper> & FMeshDescription::GetElements() const
```

Границы Ctags · строки 174–174

```
174 Возвращает Elements
```

<a id="sym-1465020"></a>

## FMeshDescription::SuspendVertexIndexing

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 176 · function

```
void FMeshDescription::SuspendVertexIndexing()
```

AST · строки 176–176

```
176 Вызывает VertexToVertexInstances.Suspend()
176 Вызывает VertexToEdges.Suspend()
```

<a id="sym-1465021"></a>

## FMeshDescription::SuspendVertexInstanceIndexing

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 177 · function

```
void FMeshDescription::SuspendVertexInstanceIndexing()
```

Передаёт управление VertexInstanceToTriangles.Suspend без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 177–177

```
177 Вызывает VertexInstanceToTriangles.Suspend()
```

<a id="sym-1465022"></a>

## FMeshDescription::SuspendEdgeIndexing

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 178 · function

```
void FMeshDescription::SuspendEdgeIndexing()
```

Передаёт управление EdgeToTriangles.Suspend без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 178–178

```
178 Вызывает EdgeToTriangles.Suspend()
```

<a id="sym-1465023"></a>

## FMeshDescription::SuspendPolygonIndexing

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 179 · function

```
void FMeshDescription::SuspendPolygonIndexing()
```

Передаёт управление PolygonToTriangles.Suspend без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 179–179

```
179 Вызывает PolygonToTriangles.Suspend()
```

<a id="sym-1465024"></a>

## FMeshDescription::SuspendPolygonGroupIndexing

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 180 · function

```
void FMeshDescription::SuspendPolygonGroupIndexing()
```

AST · строки 180–180

```
180 Вызывает PolygonGroupToPolygons.Suspend()
180 Вызывает PolygonGroupToTriangles.Suspend()
```

<a id="sym-1465025"></a>

## FMeshDescription::SuspendUVIndexing

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 181 · function

```
void FMeshDescription::SuspendUVIndexing()
```

Передаёт управление UVToTriangles.Suspend без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 181–181

```
181 Вызывает UVToTriangles.Suspend()
```

<a id="sym-1465026"></a>

## FMeshDescription::ResumeVertexIndexing

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 183 · function

```
void FMeshDescription::ResumeVertexIndexing()
```

AST · строки 183–183

```
183 Вызывает VertexToVertexInstances.Resume()
183 Вызывает VertexToEdges.Resume()
```

<a id="sym-1465027"></a>

## FMeshDescription::ResumeVertexInstanceIndexing

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 184 · function

```
void FMeshDescription::ResumeVertexInstanceIndexing()
```

Передаёт управление VertexInstanceToTriangles.Resume без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 184–184

```
184 Вызывает VertexInstanceToTriangles.Resume()
```

<a id="sym-1465028"></a>

## FMeshDescription::ResumeEdgeIndexing

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 185 · function

```
void FMeshDescription::ResumeEdgeIndexing()
```

Передаёт управление EdgeToTriangles.Resume без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 185–185

```
185 Вызывает EdgeToTriangles.Resume()
```

<a id="sym-1465029"></a>

## FMeshDescription::ResumePolygonIndexing

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 186 · function

```
void FMeshDescription::ResumePolygonIndexing()
```

Передаёт управление PolygonToTriangles.Resume без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 186–186

```
186 Вызывает PolygonToTriangles.Resume()
```

<a id="sym-1465030"></a>

## FMeshDescription::ResumePolygonGroupIndexing

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 187 · function

```
void FMeshDescription::ResumePolygonGroupIndexing()
```

AST · строки 187–187

```
187 Вызывает PolygonGroupToPolygons.Resume()
187 Вызывает PolygonGroupToTriangles.Resume()
```

<a id="sym-1465031"></a>

## FMeshDescription::ResumeUVIndexing

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 188 · function

```
void FMeshDescription::ResumeUVIndexing()
```

Передаёт управление UVToTriangles.Resume без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 188–188

```
188 Вызывает UVToTriangles.Resume()
```

<a id="sym-1465032"></a>

## FMeshDescription::BuildVertexIndexers

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 190 · function

```
void FMeshDescription::BuildVertexIndexers()
```

AST · строки 190–190

```
190 Вызывает VertexToVertexInstances.Build()
190 Вызывает VertexToEdges.Build()
```

<a id="sym-1465033"></a>

## FMeshDescription::BuildVertexInstanceIndexers

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 191 · function

```
void FMeshDescription::BuildVertexInstanceIndexers()
```

Передаёт управление VertexInstanceToTriangles.Build без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 191–191

```
191 Вызывает VertexInstanceToTriangles.Build()
```

<a id="sym-1465034"></a>

## FMeshDescription::BuildEdgeIndexers

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 192 · function

```
void FMeshDescription::BuildEdgeIndexers()
```

Передаёт управление EdgeToTriangles.Build без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–192

```
192 Вызывает EdgeToTriangles.Build()
```

<a id="sym-1465035"></a>

## FMeshDescription::BuildPolygonIndexers

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 193 · function

```
void FMeshDescription::BuildPolygonIndexers()
```

Передаёт управление PolygonToTriangles.Build без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 193–193

```
193 Вызывает PolygonToTriangles.Build()
```

<a id="sym-1465036"></a>

## FMeshDescription::BuildPolygonGroupIndexers

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 194 · function

```
void FMeshDescription::BuildPolygonGroupIndexers()
```

AST · строки 194–194

```
194 Операция — PolygonGroupToPolygons.Build(), PolygonGroupToTriangles.Build()
```

<a id="sym-1465037"></a>

## FMeshDescription::ReserveNewVertices

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 200 · function

```
void FMeshDescription::ReserveNewVertices(const int32 NumVertices)
```

AST · строки 200–203

```
202 Вызывает VertexElements->Get().Reserve(VertexElements->Get().Num() + NumVertices)
```

<a id="sym-1465038"></a>

## FMeshDescription::CreateVertex

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 206 · function

```
FVertexID FMeshDescription::CreateVertex()
```

AST · строки 206–210

```
208 Объявляет — const FVertexID VertexID = VertexElements->Get().Add();
209 Возвращает VertexID
```

<a id="sym-1465039"></a>

## FMeshDescription::CreateVertexWithID

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 213 · function

```
void FMeshDescription::CreateVertexWithID(const FVertexID VertexID)
```

AST · строки 213–216

```
215 Вызывает VertexElements->Get().Insert(VertexID)
```

<a id="sym-1465040"></a>

## FMeshDescription::DeleteVertex

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 219 · function

```
void FMeshDescription::DeleteVertex(const FVertexID VertexID)
```

AST · строки 219–226

```
221 Вызывает check(VertexToVertexInstances.Find(VertexID).Num() == 0)
222 Вызывает check(VertexToEdges.Find(VertexID).Num() == 0)
223 Вызывает VertexElements->Get().Remove(VertexID)
224 Вызывает VertexToVertexInstances.RemoveKey(VertexID)
225 Вызывает VertexToEdges.RemoveKey(VertexID)
```

<a id="sym-1465041"></a>

## FMeshDescription::IsVertexValid

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 229 · function

```
bool FMeshDescription::IsVertexValid(const FVertexID VertexID) const
```

AST · строки 229–232

```
231 Возвращает VertexElements->Get().IsValid(VertexID)
```

<a id="sym-1465042"></a>

## FMeshDescription::ReserveNewVertexInstances

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 235 · function

```
void FMeshDescription::ReserveNewVertexInstances(const int32 NumVertexInstances)
```

AST · строки 235–238

```
237 Вызывает VertexInstanceElements->Get().Reserve(VertexInstanceElements->Get().Num() + NumVertexInstances)
```

<a id="sym-1465043"></a>

## FMeshDescription::CreateVertexInstance

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 241 · function

```
FVertexInstanceID FMeshDescription::CreateVertexInstance(const FVertexID VertexID)
```

AST · строки 241–246

```
243 Объявляет — const FVertexInstanceID VertexInstanceID = VertexInstanceElements->Get().Add();
244 Вызывает CreateVertexInstance_Internal(VertexInstanceID, VertexID)
245 Возвращает VertexInstanceID
```

<a id="sym-1465044"></a>

## FMeshDescription::CreateVertexInstanceWithID

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 249 · function

```
void FMeshDescription::CreateVertexInstanceWithID(const FVertexInstanceID VertexInstanceID,const FVertexID VertexID)
```

AST · строки 249–253

```
251 Вызывает VertexInstanceElements->Get().Insert(VertexInstanceID)
252 Вызывает CreateVertexInstance_Internal(VertexInstanceID, VertexID)
```

<a id="sym-1465045"></a>

## FMeshDescription::DeleteVertexInstance

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 256 · prototype

```
void FMeshDescription::DeleteVertexInstance(const FVertexInstanceID VertexInstanceID,TArray<FVertexID> * InOutOrphanedVerticesPtr=nullptr)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464433)

Комментарий исходника

```
Deletes a vertex instance from a mesh
```

<a id="sym-1465046"></a>

## FMeshDescription::IsVertexInstanceValid

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 259 · function

```
bool FMeshDescription::IsVertexInstanceValid(const FVertexInstanceID VertexInstanceID) const
```

AST · строки 259–262

```
261 Возвращает VertexInstanceElements->Get().IsValid(VertexInstanceID)
```

<a id="sym-1465047"></a>

## FMeshDescription::ReserveNewUVs

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 265 · function

```
void FMeshDescription::ReserveNewUVs(const int32 NumUVs,const int32 UVChannel=0)
```

AST · строки 265–268

```
267 Вызывает UVElements->Get(UVChannel).Reserve(UVElements->Get(UVChannel).Num() + NumUVs)
```

<a id="sym-1465048"></a>

## FMeshDescription::CreateUV

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 271 · function

```
FUVID FMeshDescription::CreateUV(const int32 UVChannel=0)
```

AST · строки 271–275

```
273 Объявляет — const FUVID UVID = UVElements->Get(UVChannel).Add();
274 Возвращает UVID
```

<a id="sym-1465049"></a>

## FMeshDescription::CreateUVWithID

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 278 · function

```
void FMeshDescription::CreateUVWithID(const FUVID UVID,const int32 UVChannel=0)
```

AST · строки 278–281

```
280 Вызывает UVElements->Get(UVChannel).Insert(UVID)
```

<a id="sym-1465050"></a>

## FMeshDescription::DeleteUV

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 284 · function

```
void FMeshDescription::DeleteUV(const FUVID UVID,const int32 UVChannel=0)
```

AST · строки 284–289

```
286 Вызывает check(UVToTriangles.Find(UVID).Num() == 0)
287 Вызывает UVElements->Get(UVChannel).Remove(UVID)
288 Вызывает UVToTriangles.RemoveKey(UVID)
```

<a id="sym-1465051"></a>

## FMeshDescription::IsUVValid

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 292 · function

```
bool FMeshDescription::IsUVValid(const FUVID UVID,const int32 UVChannel=0) const
```

AST · строки 292–295

```
294 Возвращает UVElements->Get(UVChannel).IsValid(UVID)
```

<a id="sym-1465052"></a>

## FMeshDescription::ReserveNewEdges

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 298 · function

```
void FMeshDescription::ReserveNewEdges(const int32 NumEdges)
```

AST · строки 298–301

```
300 Вызывает EdgeElements->Get().Reserve(EdgeElements->Get().Num() + NumEdges)
```

<a id="sym-1465053"></a>

## FMeshDescription::CreateEdge

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 304 · function

```
FEdgeID FMeshDescription::CreateEdge(const FVertexID VertexID0,const FVertexID VertexID1)
```

AST · строки 304–309

```
306 Объявляет — const FEdgeID EdgeID = EdgeElements->Get().Add();
307 Вызывает CreateEdge_Internal(EdgeID, VertexID0, VertexID1)
308 Возвращает EdgeID
```

<a id="sym-1465054"></a>

## FMeshDescription::CreateEdgeWithID

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 312 · function

```
void FMeshDescription::CreateEdgeWithID(const FEdgeID EdgeID,const FVertexID VertexID0,const FVertexID VertexID1)
```

AST · строки 312–316

```
314 Вызывает EdgeElements->Get().Insert(EdgeID)
315 Вызывает CreateEdge_Internal(EdgeID, VertexID0, VertexID1)
```

<a id="sym-1465055"></a>

## FMeshDescription::DeleteEdge

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 319 · prototype

```
void FMeshDescription::DeleteEdge(const FEdgeID EdgeID,TArray<FVertexID> * InOutOrphanedVerticesPtr=nullptr)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464436)

Комментарий исходника

```
Deletes an edge from the mesh
```

<a id="sym-1465056"></a>

## FMeshDescription::IsEdgeValid

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 322 · function

```
bool FMeshDescription::IsEdgeValid(const FEdgeID EdgeID) const
```

AST · строки 322–325

```
324 Возвращает EdgeElements->Get().IsValid(EdgeID)
```

<a id="sym-1465057"></a>

## FMeshDescription::ReserveNewTriangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 328 · function

```
void FMeshDescription::ReserveNewTriangles(const int32 NumTriangles)
```

AST · строки 328–331

```
330 Вызывает TriangleElements->Get().Reserve(TriangleElements->Get().Num() + NumTriangles)
```

<a id="sym-1465058"></a>

## FMeshDescription::CreateTriangle

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 334 · function

```
FTriangleID FMeshDescription::CreateTriangle(const FPolygonGroupID PolygonGroupID,TArrayView<const FVertexInstanceID> VertexInstanceIDs,TArray<FEdgeID> * OutEdgeIDs=nullptr)
```

AST · строки 334–339

```
336 Объявляет — const FTriangleID TriangleID = TriangleElements->Get().Add();
337 Вызывает CreateTriangle_Internal(TriangleID, PolygonGroupID, VertexInstanceIDs, OutEdgeIDs)
338 Возвращает TriangleID
```

<a id="sym-1465059"></a>

## FMeshDescription::CreateTriangleWithID

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 342 · function

```
void FMeshDescription::CreateTriangleWithID(const FTriangleID TriangleID,const FPolygonGroupID PolygonGroupID,TArrayView<const FVertexInstanceID> VertexInstanceIDs,TArray<FEdgeID> * OutEdgeIDs=nullptr)
```

AST · строки 342–346

```
344 Вызывает TriangleElements->Get().Insert(TriangleID)
345 Вызывает CreateTriangle_Internal(TriangleID, PolygonGroupID, VertexInstanceIDs, OutEdgeIDs)
```

<a id="sym-1465060"></a>

## FMeshDescription::DeleteTriangle

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 349 · prototype

```
void FMeshDescription::DeleteTriangle(const FTriangleID TriangleID,TArray<FEdgeID> * InOutOrphanedEdgesPtr=nullptr,TArray<FVertexInstanceID> * InOutOrphanedVertexInstancesPtr=nullptr,TArray<FPolygonGroupID> * InOutOrphanedPolygonGroupsPtr=nullptr)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464440)

Комментарий исходника

```
Deletes a triangle from the mesh
```

<a id="sym-1465061"></a>

## FMeshDescription::DeleteTriangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 354 · prototype

```
void FMeshDescription::DeleteTriangles(const TArray<FTriangleID> & Triangles)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464441)

Комментарий исходника

```
Deletes triangles from the mesh and remove all orphaned polygon groups, vertex instances, edges and vertices.
Will not compact the internal arrays, you must call Compact() manually.
```

<a id="sym-1465062"></a>

## FMeshDescription::IsTriangleValid

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 357 · function

```
bool FMeshDescription::IsTriangleValid(const FTriangleID TriangleID) const
```

AST · строки 357–360

```
359 Возвращает TriangleElements->Get().IsValid(TriangleID)
```

<a id="sym-1465063"></a>

## FMeshDescription::ReserveNewPolygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 363 · function

```
void FMeshDescription::ReserveNewPolygons(const int32 NumPolygons)
```

AST · строки 363–366

```
365 Вызывает PolygonElements->Get().Reserve(PolygonElements->Get().Num() + NumPolygons)
```

<a id="sym-1465064"></a>

## FMeshDescription::CreatePolygon

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 369 · function

```
FPolygonID FMeshDescription::CreatePolygon(const FPolygonGroupID PolygonGroupID,TArrayView<const FVertexInstanceID> VertexInstanceIDs,TArray<FEdgeID> * OutEdgeIDs=nullptr)
```

AST · строки 369–374

```
371 Объявляет — const FPolygonID PolygonID = PolygonElements->Get().Add();
372 Вызывает CreatePolygon_Internal(PolygonID, PolygonGroupID, VertexInstanceIDs, OutEdgeIDs)
373 Возвращает PolygonID
```

<a id="sym-1465065"></a>

## FMeshDescription::CreatePolygonWithID

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 377 · function

```
void FMeshDescription::CreatePolygonWithID(const FPolygonID PolygonID,const FPolygonGroupID PolygonGroupID,TArrayView<const FVertexInstanceID> VertexInstanceIDs,TArray<FEdgeID> * OutEdgeIDs=nullptr)
```

AST · строки 377–381

```
379 Вызывает PolygonElements->Get().Insert(PolygonID)
380 Вызывает CreatePolygon_Internal(PolygonID, PolygonGroupID, VertexInstanceIDs, OutEdgeIDs)
```

<a id="sym-1465066"></a>

## FMeshDescription::DeletePolygon

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 384 · prototype

```
void FMeshDescription::DeletePolygon(const FPolygonID PolygonID,TArray<FEdgeID> * InOutOrphanedEdgesPtr=nullptr,TArray<FVertexInstanceID> * InOutOrphanedVertexInstancesPtr=nullptr,TArray<FPolygonGroupID> * InOutOrphanedPolygonGroupsPtr=nullptr)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464444)

Комментарий исходника

```
Deletes a polygon from the mesh
```

<a id="sym-1465067"></a>

## FMeshDescription::DeletePolygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 389 · prototype

```
void FMeshDescription::DeletePolygons(const TArray<FPolygonID> & Polygons)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464445)

Комментарий исходника

```
Deletes polygons from the mesh and remove all orphaned polygon groups, vertex instances, edges and vertices.
Will not compact the internal arrays, you must call Compact() manually.
```

<a id="sym-1465068"></a>

## FMeshDescription::IsPolygonValid

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 392 · function

```
bool FMeshDescription::IsPolygonValid(const FPolygonID PolygonID) const
```

AST · строки 392–395

```
394 Возвращает PolygonElements->Get().IsValid(PolygonID)
```

<a id="sym-1465069"></a>

## FMeshDescription::ReserveNewPolygonGroups

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 398 · function

```
void FMeshDescription::ReserveNewPolygonGroups(const int32 NumPolygonGroups)
```

AST · строки 398–401

```
400 Вызывает PolygonGroupElements->Get().Reserve(PolygonGroupElements->Get().Num() + NumPolygonGroups)
```

<a id="sym-1465070"></a>

## FMeshDescription::CreatePolygonGroup

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 404 · function

```
FPolygonGroupID FMeshDescription::CreatePolygonGroup()
```

AST · строки 404–408

```
406 Объявляет — const FPolygonGroupID PolygonGroupID = PolygonGroupElements->Get().Add();
407 Возвращает PolygonGroupID
```

<a id="sym-1465071"></a>

## FMeshDescription::CreatePolygonGroupWithID

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 411 · function

```
void FMeshDescription::CreatePolygonGroupWithID(const FPolygonGroupID PolygonGroupID)
```

AST · строки 411–414

```
413 Вызывает PolygonGroupElements->Get().Insert(PolygonGroupID)
```

<a id="sym-1465072"></a>

## FMeshDescription::DeletePolygonGroup

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 417 · function

```
void FMeshDescription::DeletePolygonGroup(const FPolygonGroupID PolygonGroupID)
```

AST · строки 417–423

```
419 Вызывает check(PolygonGroupToPolygons.Find(PolygonGroupID).Num() == 0)
420 Вызывает PolygonGroupElements->Get().Remove(PolygonGroupID)
421 Вызывает PolygonGroupToPolygons.RemoveKey(PolygonGroupID)
422 Вызывает PolygonGroupToTriangles.RemoveKey(PolygonGroupID)
```

<a id="sym-1465073"></a>

## FMeshDescription::IsPolygonGroupValid

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 426 · function

```
bool FMeshDescription::IsPolygonGroupValid(const FPolygonGroupID PolygonGroupID) const
```

AST · строки 426–429

```
428 Возвращает PolygonGroupElements->Get().IsValid(PolygonGroupID)
```

<a id="sym-1465074"></a>

## FMeshDescription::IsVertexOrphaned

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 441 · prototype

```
bool FMeshDescription::IsVertexOrphaned(const FVertexID VertexID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464446)

Комментарий исходника

```
Returns whether a given vertex is orphaned, i.e. it doesn't form part of any polygon
```

<a id="sym-1465075"></a>

## FMeshDescription::GetVertexPairEdge

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 444 · prototype

```
FEdgeID FMeshDescription::GetVertexPairEdge(const FVertexID VertexID0,const FVertexID VertexID1) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464447)

Комментарий исходника

```
Returns the edge ID defined by the two given vertex IDs, if there is one; otherwise INDEX_NONE
```

<a id="sym-1465076"></a>

## FMeshDescription::GetVertexConnectedEdgeIDs

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 447 · function

```
TArrayView<const FEdgeID> FMeshDescription::GetVertexConnectedEdgeIDs(const FVertexID VertexID) const
```

AST · строки 447–450

```
449 Возвращает VertexToEdges.Find<FEdgeID>(VertexID)
```

<a id="sym-1465077"></a>

## FMeshDescription::GetVertexConnectedEdges

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 453 · function

```
TArray<FEdgeID> FMeshDescription::GetVertexConnectedEdges(const FVertexID VertexID) const
```

AST · строки 453–456

```
455 Возвращает TArray<FEdgeID>(GetVertexConnectedEdgeIDs(VertexID))
```

<a id="sym-1465078"></a>

## FMeshDescription::GetNumVertexConnectedEdges

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 459 · function

```
int32 FMeshDescription::GetNumVertexConnectedEdges(const FVertexID VertexID) const
```

AST · строки 459–462

```
461 Возвращает VertexToEdges.Find(VertexID).Num()
```

<a id="sym-1465079"></a>

## FMeshDescription::GetVertexVertexInstanceIDs

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 465 · function

```
TArrayView<const FVertexInstanceID> FMeshDescription::GetVertexVertexInstanceIDs(const FVertexID VertexID) const
```

AST · строки 465–468

```
467 Возвращает VertexToVertexInstances.Find<FVertexInstanceID>(VertexID)
```

<a id="sym-1465080"></a>

## FMeshDescription::GetVertexVertexInstances

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 471 · function

```
TArray<FVertexInstanceID> FMeshDescription::GetVertexVertexInstances(const FVertexID VertexID) const
```

AST · строки 471–474

```
473 Возвращает TArray<FVertexInstanceID>(GetVertexVertexInstanceIDs(VertexID))
```

<a id="sym-1465081"></a>

## FMeshDescription::GetNumVertexVertexInstances

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 477 · function

```
int32 FMeshDescription::GetNumVertexVertexInstances(const FVertexID VertexID) const
```

AST · строки 477–480

```
479 Возвращает VertexToVertexInstances.Find(VertexID).Num()
```

<a id="sym-1465082"></a>

## FMeshDescription::GetVertexConnectedTriangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 484 · function

```
void FMeshDescription::GetVertexConnectedTriangles(const FVertexID VertexID,TArray<FTriangleID,Alloc> & OutConnectedTriangleIDs) const
```

AST · строки 484–492

```
486 Вызывает OutConnectedTriangleIDs.Reset(GetNumVertexConnectedTriangles(VertexID))
487 Перебор — for (const FVertexInstanceID& VertexInstanceID : VertexToVertexInstances.Find<FVertexInstanceID>(VertexID))
489   Объявляет — TArrayView<const FTriangleID> ConnectedTris = VertexInstanceToTriangles.Find<FTriangleID>(VertexInstanceID);
490   Вызывает OutConnectedTriangleIDs.Append(ConnectedTris.GetData(), ConnectedTris.Num())
```

<a id="sym-1465083"></a>

## FMeshDescription::GetVertexConnectedTriangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 496 · function

```
TArray<FTriangleID,Alloc> FMeshDescription::GetVertexConnectedTriangles(const FVertexID VertexID) const
```

AST · строки 496–501

```
498 Объявляет — TArray<FTriangleID, Alloc> Result;
499 Вызывает this->GetVertexConnectedTriangles(VertexID, Result)
500 Возвращает Result
```

<a id="sym-1465084"></a>

## FMeshDescription::GetVertexConnectedTriangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 504 · function

```
TArray<FTriangleID> FMeshDescription::GetVertexConnectedTriangles(const FVertexID VertexID) const
```

AST · строки 504–509

```
506 Объявляет — TArray<FTriangleID> Result;
507 Вызывает this->GetVertexConnectedTriangles(VertexID, Result)
508 Возвращает Result
```

<a id="sym-1465085"></a>

## FMeshDescription::GetNumVertexConnectedTriangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 512 · function

```
int32 FMeshDescription::GetNumVertexConnectedTriangles(const FVertexID VertexID) const
```

AST · строки 512–518

```
514 Объявляет — TArrayView<const FVertexInstanceID> VertexInstances = VertexToVertexInstances.Find<FVertexInstanceID>(VertexID);
515 Возвращает Algo::TransformAccumulate(VertexInstances, [this](const FVertexInstanceID ID) { return VertexInstanceToTriangles.Find(ID).Num(); }, 0)
```

<a id="sym-1465086"></a>

## FMeshDescription::GetNumVertexConnectedTriangles::__anon2a2a2d2d0202

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 516 · function

```
FMeshDescription::GetNumVertexConnectedTriangles::__anon2a2a2d2d0202(const FVertexInstanceID ID)
```

Лямбда AST · строки 516–516

```
516 Захват лямбды — [this]
516 Возвращает VertexInstanceToTriangles.Find(ID).Num()
```

<a id="sym-1465087"></a>

## FMeshDescription::GetVertexConnectedPolygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 522 · function

```
void FMeshDescription::GetVertexConnectedPolygons(const FVertexID VertexID,TArray<FPolygonID,Alloc> & OutConnectedPolygonIDs) const
```

AST · строки 522–532

```
524 Вызывает OutConnectedPolygonIDs.Reset()
525 Перебор — for (const FVertexInstanceID& VertexInstanceID : VertexToVertexInstances.Find<FVertexInstanceID>(VertexID))
527   Перебор — for (const FTriangleID& TriangleID : VertexInstanceToTriangles.Find<FTriangleID>(VertexInstanceID))
529     Вызывает OutConnectedPolygonIDs.AddUnique(TrianglePolygons[TriangleID])
```

<a id="sym-1465088"></a>

## FMeshDescription::GetVertexConnectedPolygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 536 · function

```
TArray<FPolygonID,Alloc> FMeshDescription::GetVertexConnectedPolygons(const FVertexID VertexID) const
```

AST · строки 536–541

```
538 Объявляет — TArray<FPolygonID, Alloc> Result;
539 Вызывает this->GetVertexConnectedPolygons(VertexID, Result)
540 Возвращает Result
```

<a id="sym-1465089"></a>

## FMeshDescription::GetVertexConnectedPolygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 544 · function

```
TArray<FPolygonID> FMeshDescription::GetVertexConnectedPolygons(const FVertexID VertexID) const
```

AST · строки 544–549

```
546 Объявляет — TArray<FPolygonID> Result;
547 Вызывает this->GetVertexConnectedPolygons(VertexID, Result)
548 Возвращает Result
```

<a id="sym-1465090"></a>

## FMeshDescription::GetNumVertexConnectedPolygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 552 · function

```
int32 FMeshDescription::GetNumVertexConnectedPolygons(const FVertexID VertexID) const
```

AST · строки 552–555

```
554 Возвращает GetVertexConnectedPolygons<TInlineAllocator<8>>(VertexID).Num()
```

<a id="sym-1465091"></a>

## FMeshDescription::GetVertexAdjacentVertices

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 559 · function

```
void FMeshDescription::GetVertexAdjacentVertices(const FVertexID VertexID,TArray<FVertexID,Alloc> & OutAdjacentVertexIDs) const
```

AST · строки 559–571

```
561 Объявляет — TArrayView<const FEdgeID> ConnectedEdgeIDs = VertexToEdges.Find<FEdgeID>(VertexID);
562 Вызывает OutAdjacentVertexIDs.SetNumUninitialized(ConnectedEdgeIDs.Num())
564 Объявляет — int32 Index = 0;
565 Перебор — for (const FEdgeID& EdgeID : ConnectedEdgeIDs)
567   Объявляет — TArrayView<const FVertexID> EdgeVertexIDs = EdgeVertices[EdgeID];
568   Записывает в OutAdjacentVertexIDs[Index] значение (EdgeVertexIDs[0] == VertexID) ? EdgeVertexIDs[1] : EdgeVertexIDs[0]
569   Операция — Index++
```

<a id="sym-1465092"></a>

## FMeshDescription::GetVertexAdjacentVertices

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 575 · function

```
TArray<FVertexID,Alloc> FMeshDescription::GetVertexAdjacentVertices(const FVertexID VertexID) const
```

AST · строки 575–580

```
577 Объявляет — TArray<FVertexID, Alloc> Result;
578 Вызывает this->GetVertexAdjacentVertices(VertexID, Result)
579 Возвращает Result
```

<a id="sym-1465093"></a>

## FMeshDescription::GetVertexAdjacentVertices

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 583 · function

```
TArray<FVertexID> FMeshDescription::GetVertexAdjacentVertices(const FVertexID VertexID) const
```

AST · строки 583–588

```
585 Объявляет — TArray<FVertexID> Result;
586 Вызывает this->GetVertexAdjacentVertices(VertexID, Result)
587 Возвращает Result
```

<a id="sym-1465094"></a>

## FMeshDescription::GetVertexPosition

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 591 · function

```
FVector3f FMeshDescription::GetVertexPosition(const FVertexID VertexID) const
```

Возвращает результат индексирования VertexPositions значением VertexID. Проверка допустимости индекса внутри оператора [] зависит от типа VertexPositions.

AST · строки 591–594

```
593 Возвращает VertexPositions[VertexID]
```

<a id="sym-1465095"></a>

## FMeshDescription::GetVertexPositions

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 596 · function

```
TVertexAttributesRef<FVector3f> FMeshDescription::GetVertexPositions()
```

AST · строки 596–599

```
598 Возвращает VertexPositions
```

<a id="sym-1465096"></a>

## FMeshDescription::GetVertexPositions

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 601 · function

```
TVertexAttributesRef<const FVector3f> FMeshDescription::GetVertexPositions() const
```

AST · строки 601–604

```
603 Возвращает VertexPositions
```

<a id="sym-1465097"></a>

## FMeshDescription::GetVertexInstanceVertex

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 610 · function

```
FVertexID FMeshDescription::GetVertexInstanceVertex(const FVertexInstanceID VertexInstanceID) const
```

Возвращает результат индексирования VertexInstanceVertices значением VertexInstanceID. Проверка допустимости индекса внутри оператора [] зависит от типа VertexInstanceVertices.

AST · строки 610–613

```
612 Возвращает VertexInstanceVertices[VertexInstanceID]
```

<a id="sym-1465098"></a>

## FMeshDescription::GetVertexInstancePairEdge

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 616 · prototype

```
FEdgeID FMeshDescription::GetVertexInstancePairEdge(const FVertexInstanceID VertexInstanceID0,const FVertexInstanceID VertexInstanceID1) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464448)

Комментарий исходника

```
Returns the edge ID defined by the two given vertex instance IDs, if there is one; otherwise INDEX_NONE
```

<a id="sym-1465099"></a>

## FMeshDescription::GetVertexInstanceConnectedTriangleIDs

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 619 · function

```
TArrayView<const FTriangleID> FMeshDescription::GetVertexInstanceConnectedTriangleIDs(const FVertexInstanceID VertexInstanceID) const
```

AST · строки 619–622

```
621 Возвращает VertexInstanceToTriangles.Find<FTriangleID>(VertexInstanceID)
```

<a id="sym-1465100"></a>

## FMeshDescription::GetVertexInstanceConnectedTriangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 625 · function

```
TArray<FTriangleID> FMeshDescription::GetVertexInstanceConnectedTriangles(const FVertexInstanceID VertexInstanceID) const
```

AST · строки 625–628

```
627 Возвращает TArray<FTriangleID>(GetVertexInstanceConnectedTriangleIDs(VertexInstanceID))
```

<a id="sym-1465101"></a>

## FMeshDescription::GetNumVertexInstanceConnectedTriangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 631 · function

```
int32 FMeshDescription::GetNumVertexInstanceConnectedTriangles(const FVertexInstanceID VertexInstanceID) const
```

AST · строки 631–634

```
633 Возвращает VertexInstanceToTriangles.Find(VertexInstanceID).Num()
```

<a id="sym-1465102"></a>

## FMeshDescription::GetVertexInstanceConnectedPolygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 638 · function

```
void FMeshDescription::GetVertexInstanceConnectedPolygons(const FVertexInstanceID VertexInstanceID,TArray<FPolygonID,Alloc> & OutPolygonIDs) const
```

AST · строки 638–645

```
640 Вызывает OutPolygonIDs.Reset(VertexInstanceToTriangles.Find(VertexInstanceID).Num())
641 Перебор — for (const FTriangleID& TriangleID : VertexInstanceToTriangles.Find<FTriangleID>(VertexInstanceID))
643   Вызывает OutPolygonIDs.AddUnique(TrianglePolygons[TriangleID])
```

<a id="sym-1465103"></a>

## FMeshDescription::GetVertexInstanceConnectedPolygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 649 · function

```
TArray<FPolygonID,Alloc> FMeshDescription::GetVertexInstanceConnectedPolygons(const FVertexInstanceID VertexInstanceID) const
```

AST · строки 649–654

```
651 Объявляет — TArray<FPolygonID, Alloc> Result;
652 Вызывает this->GetVertexInstanceConnectedPolygons(VertexInstanceID, Result)
653 Возвращает Result
```

<a id="sym-1465104"></a>

## FMeshDescription::GetVertexInstanceConnectedPolygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 657 · function

```
TArray<FPolygonID> FMeshDescription::GetVertexInstanceConnectedPolygons(const FVertexInstanceID VertexInstanceID) const
```

AST · строки 657–662

```
659 Объявляет — TArray<FPolygonID> Result;
660 Вызывает this->GetVertexInstanceConnectedPolygons(VertexInstanceID, Result)
661 Возвращает Result
```

<a id="sym-1465105"></a>

## FMeshDescription::GetNumVertexInstanceConnectedPolygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 665 · function

```
int32 FMeshDescription::GetNumVertexInstanceConnectedPolygons(const FVertexInstanceID VertexInstanceID) const
```

AST · строки 665–668

```
667 Возвращает GetVertexInstanceConnectedPolygons<TInlineAllocator<8>>(VertexInstanceID).Num()
```

<a id="sym-1465106"></a>

## FMeshDescription::IsEdgeInternal

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 675 · function

```
bool FMeshDescription::IsEdgeInternal(const FEdgeID EdgeID) const
```

AST · строки 675–680

```
677 Объявляет — TArrayView<const FTriangleID> ConnectedTriangles = EdgeToTriangles.Find<FTriangleID>(EdgeID);
678 Возвращает ConnectedTriangles.Num() == 2 && TrianglePolygons[ConnectedTriangles[0]] == TrianglePolygons[ConnectedTriangles[1]]
```

<a id="sym-1465107"></a>

## FMeshDescription::IsEdgeInternalToPolygon

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 683 · function

```
bool FMeshDescription::IsEdgeInternalToPolygon(const FEdgeID EdgeID,const FPolygonID PolygonID) const
```

AST · строки 683–689

```
685 Объявляет — TArrayView<const FTriangleID> ConnectedTriangles = EdgeToTriangles.Find<FTriangleID>(EdgeID);
686 Возвращает ConnectedTriangles.Num() == 2 && TrianglePolygons[ConnectedTriangles[0]] == PolygonID && TrianglePolygons[ConnectedTriangles[1]] == PolygonID
```

<a id="sym-1465108"></a>

## FMeshDescription::GetEdgeConnectedTriangleIDs

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 692 · function

```
TArrayView<const FTriangleID> FMeshDescription::GetEdgeConnectedTriangleIDs(const FEdgeID EdgeID) const
```

AST · строки 692–695

```
694 Возвращает EdgeToTriangles.Find<FTriangleID>(EdgeID)
```

<a id="sym-1465109"></a>

## FMeshDescription::GetEdgeConnectedTriangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 698 · function

```
TArray<FTriangleID> FMeshDescription::GetEdgeConnectedTriangles(const FEdgeID EdgeID) const
```

AST · строки 698–701

```
700 Возвращает TArray<FTriangleID>(GetEdgeConnectedTriangleIDs(EdgeID))
```

<a id="sym-1465110"></a>

## FMeshDescription::GetNumEdgeConnectedTriangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 703 · function

```
int32 FMeshDescription::GetNumEdgeConnectedTriangles(const FEdgeID EdgeID) const
```

AST · строки 703–706

```
705 Возвращает EdgeToTriangles.Find(EdgeID).Num()
```

<a id="sym-1465111"></a>

## FMeshDescription::GetEdgeConnectedPolygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 710 · function

```
void FMeshDescription::GetEdgeConnectedPolygons(const FEdgeID EdgeID,TArray<FPolygonID,Alloc> & OutPolygonIDs) const
```

AST · строки 710–717

```
712 Вызывает OutPolygonIDs.Reset(EdgeToTriangles.Find(EdgeID).Num())
713 Перебор — for (const FTriangleID& TriangleID : EdgeToTriangles.Find<FTriangleID>(EdgeID))
715   Вызывает OutPolygonIDs.AddUnique(TrianglePolygons[TriangleID])
```

<a id="sym-1465112"></a>

## FMeshDescription::GetEdgeConnectedPolygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 721 · function

```
TArray<FPolygonID,Alloc> FMeshDescription::GetEdgeConnectedPolygons(const FEdgeID EdgeID) const
```

AST · строки 721–726

```
723 Объявляет — TArray<FPolygonID, Alloc> Result;
724 Вызывает this->GetEdgeConnectedPolygons(EdgeID, Result)
725 Возвращает Result
```

<a id="sym-1465113"></a>

## FMeshDescription::GetEdgeConnectedPolygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 729 · function

```
TArray<FPolygonID> FMeshDescription::GetEdgeConnectedPolygons(const FEdgeID EdgeID) const
```

AST · строки 729–734

```
731 Объявляет — TArray<FPolygonID> Result;
732 Вызывает this->GetEdgeConnectedPolygons(EdgeID, Result)
733 Возвращает Result
```

<a id="sym-1465114"></a>

## FMeshDescription::GetNumEdgeConnectedPolygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 737 · function

```
int32 FMeshDescription::GetNumEdgeConnectedPolygons(const FEdgeID EdgeID) const
```

AST · строки 737–740

```
739 Возвращает GetEdgeConnectedPolygons<TInlineAllocator<8>>(EdgeID).Num()
```

<a id="sym-1465115"></a>

## FMeshDescription::GetEdgeVertex

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 743 · function

```
FVertexID FMeshDescription::GetEdgeVertex(const FEdgeID EdgeID,int32 VertexNumber) const
```

AST · строки 743–748

```
745 Вызывает check(VertexNumber == 0 || VertexNumber == 1)
746 Объявляет — TArrayView<const FVertexID> EdgeVertexIDs = EdgeVertices[EdgeID];
747 Возвращает EdgeVertexIDs[VertexNumber]
```

<a id="sym-1465116"></a>

## FMeshDescription::GetEdgeVertices

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 751 · function

```
TArrayView<const FVertexID> FMeshDescription::GetEdgeVertices(const FEdgeID EdgeID) const
```

Возвращает результат индексирования EdgeVertices значением EdgeID. Проверка допустимости индекса внутри оператора [] зависит от типа EdgeVertices.

AST · строки 751–754

```
753 Возвращает EdgeVertices[EdgeID]
```

<a id="sym-1465117"></a>

## FMeshDescription::GetTrianglePolygon

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 761 · function

```
FPolygonID FMeshDescription::GetTrianglePolygon(const FTriangleID TriangleID) const
```

Возвращает результат индексирования TrianglePolygons значением TriangleID. Проверка допустимости индекса внутри оператора [] зависит от типа TrianglePolygons.

AST · строки 761–764

```
763 Возвращает TrianglePolygons[TriangleID]
```

<a id="sym-1465118"></a>

## FMeshDescription::GetTrianglePolygonGroup

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 767 · function

```
FPolygonGroupID FMeshDescription::GetTrianglePolygonGroup(const FTriangleID TriangleID) const
```

Возвращает результат индексирования TrianglePolygonGroups значением TriangleID. Проверка допустимости индекса внутри оператора [] зависит от типа TrianglePolygonGroups.

AST · строки 767–770

```
769 Возвращает TrianglePolygonGroups[TriangleID]
```

<a id="sym-1465119"></a>

## FMeshDescription::IsTrianglePartOfNgon

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 773 · function

```
bool FMeshDescription::IsTrianglePartOfNgon(const FTriangleID TriangleID) const
```

AST · строки 773–776

```
775 Возвращает PolygonToTriangles.Find(TrianglePolygons[TriangleID]).Num() > 1
```

<a id="sym-1465120"></a>

## FMeshDescription::GetTriangleVertexInstances

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 779 · function

```
TArrayView<const FVertexInstanceID> FMeshDescription::GetTriangleVertexInstances(const FTriangleID TriangleID) const
```

Возвращает результат индексирования TriangleVertexInstances значением TriangleID. Проверка допустимости индекса внутри оператора [] зависит от типа TriangleVertexInstances.

AST · строки 779–782

```
781 Возвращает TriangleVertexInstances[TriangleID]
```

<a id="sym-1465121"></a>

## FMeshDescription::GetTriangleVertexInstance

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 785 · function

```
FVertexInstanceID FMeshDescription::GetTriangleVertexInstance(const FTriangleID TriangleID,const int32 Index) const
```

AST · строки 785–790

```
787 Вызывает check(Index >= 0 && Index < 3)
788 Объявляет — TArrayView<const FVertexInstanceID> TriVertexInstanceIDs = TriangleVertexInstances[TriangleID];
789 Возвращает TriVertexInstanceIDs[Index]
```

<a id="sym-1465122"></a>

## FMeshDescription::GetTriangleVertices

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 794 · function

```
void FMeshDescription::GetTriangleVertices(const FTriangleID TriangleID,TArrayView<FVertexID> OutVertexIDs) const
```

AST · строки 794–802

```
796 Вызывает check(OutVertexIDs.Num() >= 3)
797 Объявляет — TArrayView<const FVertexID> TriVerts = TriangleVertices[TriangleID];
798 Цикл — for (int32 Index = 0; Index < 3; ++Index)
800   Записывает в OutVertexIDs[Index] значение TriVerts[Index]
```

<a id="sym-1465123"></a>

## FMeshDescription::GetTriangleVertices

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 805 · function

```
TArrayView<const FVertexID> FMeshDescription::GetTriangleVertices(const FTriangleID TriangleID) const
```

Возвращает результат индексирования TriangleVertices значением TriangleID. Проверка допустимости индекса внутри оператора [] зависит от типа TriangleVertices.

AST · строки 805–808

```
807 Возвращает TriangleVertices[TriangleID]
```

<a id="sym-1465124"></a>

## FMeshDescription::GetTriangleEdges

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 812 · function

```
void FMeshDescription::GetTriangleEdges(const FTriangleID TriangleID,TArrayView<FEdgeID> OutEdgeIDs) const
```

AST · строки 812–820

```
814 Вызывает check(OutEdgeIDs.Num() >= 3)
815 Объявляет — TArrayView<const FEdgeID> TriEdges = TriangleEdges[TriangleID];
816 Цикл — for (int32 Index = 0; Index < 3; ++Index)
818   Записывает в OutEdgeIDs[Index] значение TriEdges[Index]
```

<a id="sym-1465125"></a>

## FMeshDescription::GetTriangleEdges

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 823 · function

```
TArrayView<FEdgeID> FMeshDescription::GetTriangleEdges(const FTriangleID TriangleID) const
```

Возвращает результат индексирования TriangleEdges значением TriangleID. Проверка допустимости индекса внутри оператора [] зависит от типа TriangleEdges.

AST · строки 823–826

```
825 Возвращает TriangleEdges[TriangleID]
```

<a id="sym-1465126"></a>

## FMeshDescription::GetTriangleAdjacentTriangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 830 · function

```
void FMeshDescription::GetTriangleAdjacentTriangles(const FTriangleID TriangleID,TArray<FTriangleID,Alloc> & OutTriangleIDs) const
```

AST · строки 830–844

```
832 Вызывает OutTriangleIDs.Reset()
833 Перебор — for (const FEdgeID& EdgeID : GetTriangleEdges(TriangleID))
835   Перебор — for (const int32& TriangleIndex : EdgeToTriangles.Find(EdgeID))
837     Объявляет — FTriangleID OtherTriangleID(TriangleIndex);
838     Если (OtherTriangleID != TriangleID)
840       Вызывает OutTriangleIDs.Add(OtherTriangleID)
```

<a id="sym-1465127"></a>

## FMeshDescription::GetTriangleAdjacentTriangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 848 · function

```
TArray<FTriangleID,Alloc> FMeshDescription::GetTriangleAdjacentTriangles(const FTriangleID TriangleID) const
```

AST · строки 848–853

```
850 Объявляет — TArray<FTriangleID, Alloc> Result;
851 Вызывает this->GetTriangleAdjacentTriangles(TriangleID, Result)
852 Возвращает Result
```

<a id="sym-1465128"></a>

## FMeshDescription::GetTriangleAdjacentTriangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 856 · function

```
TArray<FTriangleID> FMeshDescription::GetTriangleAdjacentTriangles(const FTriangleID TriangleID) const
```

AST · строки 856–861

```
858 Объявляет — TArray<FTriangleID> Result;
859 Вызывает this->GetTriangleAdjacentTriangles(TriangleID, Result)
860 Возвращает Result
```

<a id="sym-1465129"></a>

## FMeshDescription::GetTriangleUVIndices

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 864 · function

```
TArrayView<FUVID> FMeshDescription::GetTriangleUVIndices(const FTriangleID TriangleID,int32 UVChannel=0) const
```

Возвращает результат TriangleUVs.Get с аргументами TriangleID, UVChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 864–867

```
866 Возвращает TriangleUVs.Get(TriangleID, UVChannel)
```

<a id="sym-1465130"></a>

## FMeshDescription::GetVertexInstanceForTriangleVertex

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 870 · function

```
FVertexInstanceID FMeshDescription::GetVertexInstanceForTriangleVertex(const FTriangleID TriangleID,const FVertexID VertexID) const
```

AST · строки 870–877

```
872 Объявляет — const FVertexInstanceID* VertexInstanceIDPtr = Algo::FindByPredicate( GetTriangleVertexInstances(TriangleID), [this, VertexID](const FVertexInstanceID VertexInstanceID) { return (GetVertexInstanceVertex(VertexInstanceID) == VertexID); });
876 Возвращает VertexInstanceIDPtr ? *VertexInstanceIDPtr : FVertexInstanceID(INDEX_NONE)
```

<a id="sym-1465131"></a>

## FMeshDescription::GetVertexInstanceForTriangleVertex::__anon2a2a2d2d0302

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 874 · function

```
FMeshDescription::GetVertexInstanceForTriangleVertex::__anon2a2a2d2d0302(const FVertexInstanceID VertexInstanceID)
```

Лямбда AST · строки 874–874

```
874 Захват лямбды — [this, VertexID]
874 Возвращает (GetVertexInstanceVertex(VertexInstanceID) == VertexID)
```

<a id="sym-1465132"></a>

## FMeshDescription::ReverseTriangleFacing

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 880 · prototype

```
void FMeshDescription::ReverseTriangleFacing(const FTriangleID TriangleID)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464469)

Комментарий исходника

```
Reverse the winding order of the vertices of this triangle
```

<a id="sym-1465133"></a>

## FMeshDescription::SetTriangleUVIndices

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 883 · prototype

```
void FMeshDescription::SetTriangleUVIndices(const FTriangleID TriangleID,TArrayView<const FUVID> UVIDs,int32 UVChannel=0)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464438)

Комментарий исходника

```
Set the UV indices for this triangle
```

<a id="sym-1465134"></a>

## FMeshDescription::GetPolygonTriangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 889 · function

```
TArrayView<const FTriangleID> FMeshDescription::GetPolygonTriangles(const FPolygonID PolygonID) const
```

AST · строки 889–892

```
891 Возвращает PolygonToTriangles.Find<FTriangleID>(PolygonID)
```

<a id="sym-1465135"></a>

## FMeshDescription::GetPolygonTriangleIDs

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 895 · function

```
TArray<FTriangleID> FMeshDescription::GetPolygonTriangleIDs(const FPolygonID PolygonID) const
```

AST · строки 895–898

```
897 Возвращает TArray<FTriangleID>(GetPolygonTriangles(PolygonID))
```

<a id="sym-1465136"></a>

## FMeshDescription::GetNumPolygonTriangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 901 · function

```
int32 FMeshDescription::GetNumPolygonTriangles(const FPolygonID PolygonID) const
```

AST · строки 901–904

```
903 Возвращает PolygonToTriangles.Find(PolygonID).Num()
```

<a id="sym-1465137"></a>

## FMeshDescription::GetPolygonVertexInstances

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 908 · function

```
void FMeshDescription::GetPolygonVertexInstances(const FPolygonID PolygonID,TArray<FVertexInstanceID,Alloc> & OutVertexInstanceIDs) const
```

AST · строки 908–928

```
910 Вызывает OutVertexInstanceIDs.SetNumUninitialized(GetNumPolygonVertices(PolygonID))
911 Объявляет — TArrayView<const FTriangleID> Tris = PolygonToTriangles.Find<FTriangleID>(PolygonID);
912 Если (Tris.Num() == 1)
914   Записывает в OutVertexInstanceIDs значение TriangleVertexInstances[Tris[0]]
916 Иначе
918   Объявляет — TArray<TTuple<int32, int32>, TInlineAllocator<8>> Result;
919   Вызывает Result.SetNumUninitialized(Tris.Num() + 2)
920   Вызывает FindPolygonPerimeter(Tris, Result)
921   Цикл — for (int32 Index = 0; Index < Result.Num(); Index++)
923     Объявляет — FTriangleID TriangleID = Tris[Result[Index].Get<0>()];
924     Объявляет — int32 VertexInstanceNumber = Result[Index].Get<1>();
925     Записывает в OutVertexInstanceIDs[Index] значение TriangleVertexInstances[TriangleID][VertexInstanceNumber]
```

<a id="sym-1465138"></a>

## FMeshDescription::GetPolygonVertexInstances

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 931 · function

```
TArray<FVertexInstanceID,Alloc> FMeshDescription::GetPolygonVertexInstances(const FPolygonID PolygonID) const
```

AST · строки 931–936

```
933 Объявляет — TArray<FVertexInstanceID, Alloc> Result;
934 Вызывает this->GetPolygonVertexInstances(PolygonID, Result)
935 Возвращает Result
```

<a id="sym-1465139"></a>

## FMeshDescription::GetPolygonVertexInstances

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 938 · function

```
TArray<FVertexInstanceID> FMeshDescription::GetPolygonVertexInstances(const FPolygonID PolygonID) const
```

AST · строки 938–943

```
940 Объявляет — TArray<FVertexInstanceID> Result;
941 Вызывает this->GetPolygonVertexInstances(PolygonID, Result)
942 Возвращает Result
```

<a id="sym-1465140"></a>

## FMeshDescription::GetNumPolygonVertices

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 946 · function

```
int32 FMeshDescription::GetNumPolygonVertices(const FPolygonID PolygonID) const
```

AST · строки 946–950

```
948 Объявляет — TArrayView<const FTriangleID> Tris = PolygonToTriangles.Find<FTriangleID>(PolygonID);
949 Возвращает Tris.Num() + 2
```

<a id="sym-1465141"></a>

## FMeshDescription::GetPolygonVertices

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 954 · function

```
void FMeshDescription::GetPolygonVertices(const FPolygonID PolygonID,TArray<FVertexID,Alloc> & OutVertexIDs) const
```

AST · строки 954–974

```
956 Вызывает OutVertexIDs.SetNumUninitialized(GetNumPolygonVertices(PolygonID))
957 Объявляет — TArrayView<const FTriangleID> Tris = PolygonToTriangles.Find<FTriangleID>(PolygonID);
958 Если (Tris.Num() == 1)
960   Записывает в OutVertexIDs значение TriangleVertices[Tris[0]]
962 Иначе
964   Объявляет — TArray<TTuple<int32, int32>, TInlineAllocator<8>> Result;
965   Вызывает Result.SetNumUninitialized(Tris.Num() + 2)
966   Вызывает FindPolygonPerimeter(Tris, Result)
967   Цикл — for (int32 Index = 0; Index < Result.Num(); Index++)
969     Объявляет — FTriangleID TriangleID = Tris[Result[Index].Get<0>()];
970     Объявляет — int32 VertexNumber = Result[Index].Get<1>();
971     Записывает в OutVertexIDs[Index] значение TriangleVertices[TriangleID][VertexNumber]
```

<a id="sym-1465142"></a>

## FMeshDescription::GetPolygonVertices

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 978 · function

```
TArray<FVertexID,Alloc> FMeshDescription::GetPolygonVertices(const FPolygonID PolygonID) const
```

AST · строки 978–983

```
980 Объявляет — TArray<FVertexID, Alloc> Result;
981 Вызывает this->GetPolygonVertices(PolygonID, Result)
982 Возвращает Result
```

<a id="sym-1465143"></a>

## FMeshDescription::GetPolygonVertices

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 986 · function

```
TArray<FVertexID> FMeshDescription::GetPolygonVertices(const FPolygonID PolygonID) const
```

AST · строки 986–991

```
988 Объявляет — TArray<FVertexID> Result;
989 Вызывает this->GetPolygonVertices(PolygonID, Result)
990 Возвращает Result
```

<a id="sym-1465144"></a>

## FMeshDescription::GetPolygonPerimeterEdges

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 995 · function

```
void FMeshDescription::GetPolygonPerimeterEdges(const FPolygonID PolygonID,TArray<FEdgeID,Alloc> & OutEdgeIDs) const
```

AST · строки 995–1015

```
997 Вызывает OutEdgeIDs.SetNumUninitialized(GetNumPolygonVertices(PolygonID))
998 Объявляет — TArrayView<const FTriangleID> Tris = PolygonToTriangles.Find<FTriangleID>(PolygonID);
999 Если (Tris.Num() == 1)
1001   Записывает в OutEdgeIDs значение TriangleEdges[Tris[0]]
1003 Иначе
1005   Объявляет — TArray<TTuple<int32, int32>, TInlineAllocator<8>> Result;
1006   Вызывает Result.SetNumUninitialized(Tris.Num() + 2)
1007   Вызывает FindPolygonPerimeter(Tris, Result)
1008   Цикл — for (int32 Index = 0; Index < Result.Num(); Index++)
1010     Объявляет — FTriangleID TriangleID = Tris[Result[Index].Get<0>()];
1011     Объявляет — int32 EdgeNumber = Result[Index].Get<1>();
1012     Записывает в OutEdgeIDs[Index] значение TriangleEdges[TriangleID][EdgeNumber]
```

<a id="sym-1465145"></a>

## FMeshDescription::GetPolygonPerimeterEdges

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1019 · function

```
TArray<FEdgeID,Alloc> FMeshDescription::GetPolygonPerimeterEdges(const FPolygonID PolygonID) const
```

AST · строки 1019–1024

```
1021 Объявляет — TArray<FEdgeID, Alloc> Result;
1022 Вызывает this->GetPolygonPerimeterEdges(PolygonID, Result)
1023 Возвращает Result
```

<a id="sym-1465146"></a>

## FMeshDescription::GetPolygonPerimeterEdges

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1027 · function

```
TArray<FEdgeID> FMeshDescription::GetPolygonPerimeterEdges(const FPolygonID PolygonID) const
```

AST · строки 1027–1032

```
1029 Объявляет — TArray<FEdgeID> Result;
1030 Вызывает this->GetPolygonPerimeterEdges(PolygonID, Result)
1031 Возвращает Result
```

<a id="sym-1465147"></a>

## FMeshDescription::GetPolygonInternalEdges

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1037 · function

```
void FMeshDescription::GetPolygonInternalEdges(const FPolygonID PolygonID,TArray<FEdgeID,Alloc> & OutEdgeIDs) const
```

AST · строки 1037–1054

```
1039 Вызывает OutEdgeIDs.Reset(GetNumPolygonVertices(PolygonID) - 3)
1040 Если (GetNumPolygonVertices(PolygonID) > 3)
1042   Объявляет — TArray<FVertexInstanceID> VertexInstanceIDs = GetPolygonVertexInstances(PolygonID);
1043   Перебор — for (const FVertexInstanceID& VertexInstanceID : VertexInstanceIDs)
1045     Перебор — for (const FEdgeID& EdgeID : GetVertexConnectedEdgeIDs(GetVertexInstanceVertex(VertexInstanceID)))
1047       Если (!OutEdgeIDs.Contains(EdgeID) && IsEdgeInternalToPolygon(EdgeID, PolygonID))
1049         Вызывает OutEdgeIDs.Add(EdgeID)
```

<a id="sym-1465148"></a>

## FMeshDescription::GetPolygonInternalEdges

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1058 · function

```
TArray<FEdgeID,Alloc> FMeshDescription::GetPolygonInternalEdges(const FPolygonID PolygonID) const
```

AST · строки 1058–1063

```
1060 Объявляет — TArray<FEdgeID, Alloc> Result;
1061 Вызывает this->GetPolygonInternalEdges(PolygonID, Result)
1062 Возвращает Result
```

<a id="sym-1465149"></a>

## FMeshDescription::GetPolygonInternalEdges

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1066 · function

```
TArray<FEdgeID> FMeshDescription::GetPolygonInternalEdges(const FPolygonID PolygonID) const
```

AST · строки 1066–1071

```
1068 Объявляет — TArray<FEdgeID> Result;
1069 Вызывает this->GetPolygonInternalEdges(PolygonID, Result)
1070 Возвращает Result
```

<a id="sym-1465150"></a>

## FMeshDescription::GetNumPolygonInternalEdges

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1074 · function

```
int32 FMeshDescription::GetNumPolygonInternalEdges(const FPolygonID PolygonID) const
```

AST · строки 1074–1077

```
1076 Возвращает PolygonToTriangles.Find(PolygonID).Num() - 1
```

<a id="sym-1465151"></a>

## FMeshDescription::GetPolygonAdjacentPolygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1081 · function

```
void FMeshDescription::GetPolygonAdjacentPolygons(const FPolygonID PolygonID,TArray<FPolygonID,Alloc> & OutPolygonIDs) const
```

AST · строки 1081–1094

```
1083 Вызывает OutPolygonIDs.Reset()
1084 Перебор — for (const FEdgeID& EdgeID : GetPolygonPerimeterEdges<TInlineAllocator<16>>(PolygonID))
1086   Перебор — for (const FPolygonID& OtherPolygonID : GetEdgeConnectedPolygons<TInlineAllocator<8>>(EdgeID))
1088     Если (OtherPolygonID != PolygonID)
1090       Вызывает OutPolygonIDs.Add(OtherPolygonID)
```

<a id="sym-1465152"></a>

## FMeshDescription::GetPolygonAdjacentPolygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1098 · function

```
TArray<FPolygonID,Alloc> FMeshDescription::GetPolygonAdjacentPolygons(const FPolygonID PolygonID) const
```

AST · строки 1098–1103

```
1100 Объявляет — TArray<FPolygonID, Alloc> Result;
1101 Вызывает this->GetPolygonAdjacentPolygons(PolygonID, Result)
1102 Возвращает Result
```

<a id="sym-1465153"></a>

## FMeshDescription::GetPolygonAdjacentPolygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1106 · function

```
TArray<FPolygonID> FMeshDescription::GetPolygonAdjacentPolygons(const FPolygonID PolygonID) const
```

AST · строки 1106–1111

```
1108 Объявляет — TArray<FPolygonID> Result;
1109 Вызывает this->GetPolygonAdjacentPolygons(PolygonID, Result)
1110 Возвращает Result
```

<a id="sym-1465154"></a>

## FMeshDescription::GetPolygonPolygonGroup

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1114 · function

```
FPolygonGroupID FMeshDescription::GetPolygonPolygonGroup(const FPolygonID PolygonID) const
```

Возвращает результат индексирования PolygonPolygonGroups значением PolygonID. Проверка допустимости индекса внутри оператора [] зависит от типа PolygonPolygonGroups.

AST · строки 1114–1117

```
1116 Возвращает PolygonPolygonGroups[PolygonID]
```

<a id="sym-1465155"></a>

## FMeshDescription::GetVertexInstanceForPolygonVertex

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1120 · function

```
FVertexInstanceID FMeshDescription::GetVertexInstanceForPolygonVertex(const FPolygonID PolygonID,const FVertexID VertexID) const
```

AST · строки 1120–1127

```
1122 Объявляет — TArray<FVertexInstanceID> VertexInstanceIDs = GetPolygonVertexInstances(PolygonID);
1123 Объявляет — const FVertexInstanceID* VertexInstanceIDPtr = VertexInstanceIDs.FindByPredicate( [this, VertexID](const FVertexInstanceID VertexInstanceID) { return (GetVertexInstanceVertex(VertexInstanceID) == VertexID); });
1126 Возвращает VertexInstanceIDPtr ? *VertexInstanceIDPtr : FVertexInstanceID(INDEX_NONE)
```

<a id="sym-1465156"></a>

## FMeshDescription::GetVertexInstanceForPolygonVertex::__anon2a2a2d2d0402

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1124 · function

```
FMeshDescription::GetVertexInstanceForPolygonVertex::__anon2a2a2d2d0402(const FVertexInstanceID VertexInstanceID)
```

Лямбда AST · строки 1124–1124

```
1124 Захват лямбды — [this, VertexID]
1124 Возвращает (GetVertexInstanceVertex(VertexInstanceID) == VertexID)
```

<a id="sym-1465157"></a>

## FMeshDescription::SetPolygonVertexInstance

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1130 · prototype

```
void FMeshDescription::SetPolygonVertexInstance(const FPolygonID PolygonID,const int32 PerimeterIndex,const FVertexInstanceID VertexInstanceID)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464449)

Комментарий исходника

```
Set the vertex instance at the given index around the polygon to the new value
```

<a id="sym-1465158"></a>

## FMeshDescription::SetPolygonVertexInstances

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1131 · prototype

```
void FMeshDescription::SetPolygonVertexInstances(const FPolygonID PolygonID,TArrayView<const FVertexInstanceID> VertexInstanceIDs)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464450)

<a id="sym-1465159"></a>

## FMeshDescription::SetPolygonPolygonGroup

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1134 · function

```
void FMeshDescription::SetPolygonPolygonGroup(const FPolygonID PolygonID,const FPolygonGroupID PolygonGroupID)
```

AST · строки 1134–1151

```
1136 Объявляет — FPolygonGroupID OldPolygonGroupID = PolygonPolygonGroups[PolygonID];
1137 Вызывает PolygonGroupToPolygons.RemoveReferenceFromKey(OldPolygonGroupID, PolygonID)
1139 Записывает в PolygonPolygonGroups[PolygonID] значение PolygonGroupID
1140 Вызывает PolygonGroupToPolygons.AddReferenceToKey(PolygonGroupID, PolygonID)
1142 Перебор — for (const int32& TriangleIndex: PolygonToTriangles.Find(PolygonID))
1144   Объявляет — const FTriangleID TriangleID(TriangleIndex);
1145   Вызывает check(TrianglePolygonGroups[TriangleID] == OldPolygonGroupID)
1146   Вызывает PolygonGroupToTriangles.RemoveReferenceFromKey(OldPolygonGroupID, TriangleID)
1148   Записывает в TrianglePolygonGroups[TriangleID] значение PolygonGroupID
1149   Вызывает PolygonGroupToTriangles.AddReferenceToKey(PolygonGroupID, TriangleID)
```

<a id="sym-1465160"></a>

## FMeshDescription::ReversePolygonFacing

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1154 · prototype

```
void FMeshDescription::ReversePolygonFacing(const FPolygonID PolygonID)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464470)

Комментарий исходника

```
Reverse the winding order of the vertices of this polygon
```

<a id="sym-1465161"></a>

## FMeshDescription::FindPolygonPerimeter

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1157 · prototype

```
void FMeshDescription::FindPolygonPerimeter(TArrayView<const FTriangleID> Triangles,TArrayView<TTuple<int32,int32>> Result) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464457)

Комментарий исходника

```
Determines the vertex instances which form the perimeter of a polygon
```

<a id="sym-1465162"></a>

## FMeshDescription::FindPolygonPerimeter

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1158 · prototype

```
void FMeshDescription::FindPolygonPerimeter(const FPolygonID PolygonID,TArrayView<FEdgeID> Edges) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464456)

<a id="sym-1465163"></a>

## FMeshDescription::ComputePolygonTriangulation

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1161 · prototype

```
void FMeshDescription::ComputePolygonTriangulation(const FPolygonID PolygonID)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464458)

Комментарий исходника

```
Generates triangles and internal edges for the given polygon
```

<a id="sym-1465164"></a>

## FMeshDescription::SplitPolygon

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1163 · prototype

```
void FMeshDescription::SplitPolygon(FPolygonID PolygonID)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464460)

<a id="sym-1465165"></a>

## FMeshDescription::GetPolygonGroupPolygonIDs

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1170 · function

```
TArrayView<const FPolygonID> FMeshDescription::GetPolygonGroupPolygonIDs(const FPolygonGroupID PolygonGroupID) const
```

AST · строки 1170–1173

```
1172 Возвращает PolygonGroupToPolygons.Find<FPolygonID>(PolygonGroupID)
```

<a id="sym-1465166"></a>

## FMeshDescription::GetPolygonGroupPolygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1176 · function

```
TArray<FPolygonID> FMeshDescription::GetPolygonGroupPolygons(const FPolygonGroupID PolygonGroupID) const
```

AST · строки 1176–1179

```
1178 Возвращает TArray<FPolygonID>(GetPolygonGroupPolygonIDs(PolygonGroupID))
```

<a id="sym-1465167"></a>

## FMeshDescription::GetPolygonGroupTriangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1182 · function

```
TArrayView<const FTriangleID> FMeshDescription::GetPolygonGroupTriangles(const FPolygonGroupID PolygonGroupID) const
```

AST · строки 1182–1185

```
1184 Возвращает PolygonGroupToTriangles.Find<FTriangleID>(PolygonGroupID)
```

<a id="sym-1465168"></a>

## FMeshDescription::GetNumPolygonGroupPolygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1188 · function

```
int32 FMeshDescription::GetNumPolygonGroupPolygons(const FPolygonGroupID PolygonGroupID) const
```

AST · строки 1188–1191

```
1190 Возвращает PolygonGroupToPolygons.Find(PolygonGroupID).Num()
```

<a id="sym-1465169"></a>

## FMeshDescription::GetNumPolygonGroupTriangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1194 · function

```
int32 FMeshDescription::GetNumPolygonGroupTriangles(const FPolygonGroupID PolygonGroupID) const
```

AST · строки 1194–1197

```
1196 Возвращает PolygonGroupToTriangles.Find(PolygonGroupID).Num()
```

<a id="sym-1465170"></a>

## FMeshDescription::RemapPolygonGroups

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1200 · prototype

```
void FMeshDescription::RemapPolygonGroups(const TMap<FPolygonGroupID,FPolygonGroupID> & Remap)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464472)

Комментарий исходника

```
Remaps polygon groups according to the supplied map
```

<a id="sym-1465171"></a>

## FMeshDescription::TransferPolygonGroup

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1203 · prototype

```
void FMeshDescription::TransferPolygonGroup(FPolygonGroupID SourceID,FPolygonGroupID DestinationID)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464473)

Комментарий исходника

```
Transfer the source polygon group data to the destination polygon group. The source data is append to the destination
```

<a id="sym-1465172"></a>

## FMeshDescription::NeedsCompact

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1209 · prototype

```
bool FMeshDescription::NeedsCompact() const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464427)

Комментарий исходника

```
Determines if calling Compact() would perform actual compaction or not.
```

<a id="sym-1465173"></a>

## FMeshDescription::Compact

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1212 · prototype

```
void FMeshDescription::Compact(FElementIDRemappings & OutRemappings)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464428)

Комментарий исходника

```
Compacts the data held in the mesh description, and returns an object describing how the IDs have been remapped.
```

<a id="sym-1465174"></a>

## FMeshDescription::Remap

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1215 · prototype

```
void FMeshDescription::Remap(const FElementIDRemappings & Remappings)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464429)

Комментарий исходника

```
Remaps the element IDs in the mesh description according to the passed in object
```

<a id="sym-1465175"></a>

## FMeshDescription::GetNumUVElementChannels

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1218 · function

```
int32 FMeshDescription::GetNumUVElementChannels() const
```

Возвращает результат UVElements->GetNumChannels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1218–1218

```
1218 Возвращает UVElements->GetNumChannels()
```

<a id="sym-1465176"></a>

## FMeshDescription::SetNumUVChannels

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1221 · prototype

```
void FMeshDescription::SetNumUVChannels(const int32 NumUVChannels)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464464)

Комментарий исходника

```
Sets the specified number of UV channels
```

<a id="sym-1465177"></a>

## FMeshDescription::GetBounds

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1224 · prototype

```
FBoxSphereBounds FMeshDescription::GetBounds() const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464462)

Комментарий исходника

```
Returns bounds of vertices
```

<a id="sym-1465178"></a>

## FMeshDescription::TriangulateMesh

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1227 · prototype

```
void FMeshDescription::TriangulateMesh()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464463)

Комментарий исходника

```
Retriangulates the entire mesh
```

<a id="sym-1465179"></a>

## FMeshDescription::ReverseAllPolygonFacing

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1230 · prototype

```
void FMeshDescription::ReverseAllPolygonFacing()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464471)

Комментарий исходника

```
Reverses the winding order of all polygons in the mesh
```

<a id="sym-1465180"></a>

## FMeshDescription::GetTriangleCornerAngleForVertex

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1232 · prototype

```
float FMeshDescription::GetTriangleCornerAngleForVertex(const FTriangleID TriangleID,const FVertexID VertexID) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1465181"></a>

## FMeshDescription::GetPolygonCornerAngleForVertex

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1233 · prototype

```
float FMeshDescription::GetPolygonCornerAngleForVertex(const FPolygonID PolygonID,const FVertexID VertexID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464465)

<a id="sym-1465182"></a>

## FMeshDescription::ComputeBoundingBox

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1235 · prototype

```
FBox FMeshDescription::ComputeBoundingBox() const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464468)

<a id="sym-1465183"></a>

## FMeshDescription::ComputePolygonPlane

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1239 · prototype

```
FPlane FMeshDescription::ComputePolygonPlane(TArrayView<const FVertexInstanceID> PerimeterVertexInstanceIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464451)

<a id="sym-1465184"></a>

## FMeshDescription::ComputePolygonNormal

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1240 · prototype

```
FVector FMeshDescription::ComputePolygonNormal(TArrayView<const FVertexInstanceID> PerimeterVertexInstanceIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464452)

<a id="sym-1465185"></a>

## FMeshDescription::Initialize

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1244 · prototype

```
void FMeshDescription::Initialize()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464404)

<a id="sym-1465186"></a>

## FMeshDescription::InitializeIndexers

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1245 · prototype

```
void FMeshDescription::InitializeIndexers()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464405)

<a id="sym-1465187"></a>

## FMeshDescription::Cache

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1246 · prototype

```
void FMeshDescription::Cache()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464406)

<a id="sym-1465188"></a>

## FMeshDescription::CreateVertexInstance_Internal

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1248 · prototype

```
void FMeshDescription::CreateVertexInstance_Internal(const FVertexInstanceID VertexInstanceID,const FVertexID VertexID)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464431)

<a id="sym-1465189"></a>

## FMeshDescription::CreateEdge_Internal

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1249 · prototype

```
void FMeshDescription::CreateEdge_Internal(const FEdgeID EdgeID,const FVertexID VertexID0,const FVertexID VertexID1)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464434)

<a id="sym-1465190"></a>

## FMeshDescription::CreateTriangle_Internal

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1250 · prototype

```
void FMeshDescription::CreateTriangle_Internal(const FTriangleID TriangleID,const FPolygonGroupID PolygonGroupID,TArrayView<const FVertexInstanceID> VertexInstanceIDs,TArray<FEdgeID> * OutEdgeIDs)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464437)

<a id="sym-1465191"></a>

## FMeshDescription::CreatePolygon_Internal

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1251 · prototype

```
void FMeshDescription::CreatePolygon_Internal(const FPolygonID PolygonID,const FPolygonGroupID PolygonGroupID,TArrayView<const FVertexInstanceID> VertexInstanceIDs,TArray<FEdgeID> * OutEdgeIDs)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464442)

<a id="sym-1465192"></a>

## FMeshDescription::CreatePolygonTriangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1252 · prototype

```
void FMeshDescription::CreatePolygonTriangles(const FPolygonID PolygonID,TArrayView<const FVertexInstanceID> VertexInstanceIDs)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464461)

<a id="sym-1465193"></a>

## FMeshDescription::RemovePolygonTriangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1253 · prototype

```
void FMeshDescription::RemovePolygonTriangles(const FPolygonID PolygonID)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464459)

<a id="sym-1465194"></a>

## FMeshDescription::DeleteVertexInstance_Internal

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1256 · prototype

```
void FMeshDescription::DeleteVertexInstance_Internal(const FVertexInstanceID VertexInstanceID,TContainer<FVertexID> * InOutOrphanedVerticesPtr=nullptr)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464432)

<a id="sym-1465195"></a>

## FMeshDescription::DeleteEdge_Internal

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1258 · prototype

```
void FMeshDescription::DeleteEdge_Internal(const FEdgeID EdgeID,TContainer<FVertexID> * InOutOrphanedVerticesPtr=nullptr)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464435)

<a id="sym-1465196"></a>

## FMeshDescription::DeleteTriangle_Internal

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1260 · prototype

```
void FMeshDescription::DeleteTriangle_Internal(const FTriangleID TriangleID,TContainer<FEdgeID> * InOutOrphanedEdgesPtr=nullptr,TContainer<FVertexInstanceID> * InOutOrphanedVertexInstancesPtr=nullptr,TContainer<FPolygonGroupID> * InOutOrphanedPolygonGroupsPtr=nullptr)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464439)

<a id="sym-1465197"></a>

## FMeshDescription::DeletePolygon_Internal

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1262 · prototype

```
void FMeshDescription::DeletePolygon_Internal(const FPolygonID PolygonID,TContainer<FEdgeID> * InOutOrphanedEdgesPtr=nullptr,TContainer<FVertexInstanceID> * InOutOrphanedVertexInstancesPtr=nullptr,TContainer<FPolygonGroupID> * InOutOrphanedPolygonGroupsPtr=nullptr)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464443)

<a id="sym-1465198"></a>

## FMeshDescription::FixUpElementIDs

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1265 · prototype

```
void FMeshDescription::FixUpElementIDs(const FElementIDRemappings & Remappings)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464430)

Комментарий исходника

```
Given a set of index remappings, fixes up references to element IDs
```

<a id="sym-1465199"></a>

## FMeshDescription::AddUnique

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1268 · function

```
void FMeshDescription::AddUnique(TArray<T> & Container,const T & Item)
```

Передаёт управление Container.AddUnique с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 1268–1271

```
1270 Вызывает Container.AddUnique(Item)
```

<a id="sym-1465200"></a>

## FMeshDescription::AddUnique

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1274 · function

```
void FMeshDescription::AddUnique(TSet<T> & Container,const T & Item)
```

Передаёт управление Container.Add с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 1274–1277

```
1276 Вызывает Container.Add(Item)
```

<a id="sym-1465201"></a>

## FMeshDescriptionBulkData::FMeshDescriptionBulkData

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1331 · prototype

```
FMeshDescriptionBulkData::FMeshDescriptionBulkData()
```

Явное объявление · строки 1331–1331

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1465202"></a>

## FMeshDescriptionBulkData::Serialize

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1334 · prototype

```
void FMeshDescriptionBulkData::Serialize(FArchive & Ar,UObject * Owner)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464476)

Комментарий исходника

```
Serialization
```

<a id="sym-1465203"></a>

## FMeshDescriptionBulkData::SaveMeshDescription

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1337 · prototype

```
void FMeshDescriptionBulkData::SaveMeshDescription(FMeshDescription & MeshDescription)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464477)

Комментарий исходника

```
Store a new mesh description in the bulk data
```

<a id="sym-1465204"></a>

## FMeshDescriptionBulkData::LoadMeshDescription

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1340 · prototype

```
void FMeshDescriptionBulkData::LoadMeshDescription(FMeshDescription & MeshDescription)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464478)

Комментарий исходника

```
Load the mesh description from the bulk data
```

<a id="sym-1465205"></a>

## FMeshDescriptionBulkData::Empty

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1343 · prototype

```
void FMeshDescriptionBulkData::Empty()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464480)

Комментарий исходника

```
Empties the bulk data
```

<a id="sym-1465206"></a>

## FMeshDescriptionBulkData::IsEmpty

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1346 · function

```
bool FMeshDescriptionBulkData::IsEmpty() const
```

AST · строки 1346–1346

```
1346 Возвращает !BulkData.HasPayloadData()
```

<a id="sym-1465207"></a>

## FMeshDescriptionBulkData::GetUnversionedIdString

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1353 · function

```
FString FMeshDescriptionBulkData::GetUnversionedIdString() const
```

AST · строки 1353–1356

```
1355 Возвращает GetIdStringFromVersionList(GetFrozenVersions())
```

<a id="sym-1465208"></a>

## FMeshDescriptionBulkData::GetVersionedIdString

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1363 · function

```
FString FMeshDescriptionBulkData::GetVersionedIdString() const
```

AST · строки 1363–1366

```
1365 Возвращает GetIdStringFromVersionList(FMeshDescription::GetSerializationFormatVersions())
```

<a id="sym-1465209"></a>

## FMeshDescriptionBulkData::GetIdString

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1369 · function

```
FString FMeshDescriptionBulkData::GetIdString() const
```

Возвращает результат GetUnversionedIdString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1369–1372

```
1371 Возвращает GetUnversionedIdString()
```

<a id="sym-1465210"></a>

## FMeshDescriptionBulkData::GetSerializationVersionIdString

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1378 · prototype

```
FString FMeshDescriptionBulkData::GetSerializationVersionIdString()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464483)

Комментарий исходника

```
Return an ID string that represents the serialization version for FMeshDescription based on the
 live custom versions. This differs from GetVersionedIdString() in that it does not include
 the content hash.
```

<a id="sym-1465211"></a>

## FMeshDescriptionBulkData::UseHashAsGuid

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1381 · prototype

```
void FMeshDescriptionBulkData::UseHashAsGuid()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464485)

Комментарий исходника

```
Uses a hash as the GUID, useful to prevent recomputing content already in cache.
```

<a id="sym-1465212"></a>

## FMeshDescriptionBulkData::GetBulkDataSize

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1384 · function

```
int64 FMeshDescriptionBulkData::GetBulkDataSize()
```

Возвращает результат BulkData.GetPayloadSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1384–1384

```
1384 Возвращает BulkData.GetPayloadSize()
```

<a id="sym-1465213"></a>

## FMeshDescriptionBulkData::GetMeshDescriptionCustomVersions

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1387 · prototype

```
TConstArrayView<FGuid> FMeshDescriptionBulkData::GetMeshDescriptionCustomVersions()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464474)

Комментарий исходника

```
Returns the CustomVersions GUIDs that are used when serializing an FMeshDescription.
```

<a id="sym-1465214"></a>

## FMeshDescriptionBulkData::UpdateMeshDescriptionFormat

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1390 · prototype

```
void FMeshDescriptionBulkData::UpdateMeshDescriptionFormat()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464479)

<a id="sym-1465215"></a>

## FMeshDescriptionBulkData::GetIdStringFromVersionList

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1392 · prototype

```
FString FMeshDescriptionBulkData::GetIdStringFromVersionList(TConstArrayView<TPair<FGuid,int32>> InVersionList) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464481)

<a id="sym-1465216"></a>

## FMeshDescriptionBulkData::GetFrozenVersions

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1394 · prototype

```
TConstArrayView<TPair<FGuid,int32>> FMeshDescriptionBulkData::GetFrozenVersions()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464484)

<a id="sym-1465217"></a>

## FMeshDescriptionBulkData::GetHash

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 1407 · prototype

```
FGuid FMeshDescriptionBulkData::GetHash() const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464482)

Комментарий исходника

```
Gets this bulk data hash
```

<a id="sym-1465218"></a>

## UMeshDescriptionBase::Serialize

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 31 · prototype

```
void UMeshDescriptionBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464486)

Комментарий исходника

```
UObject interface
```

<a id="sym-1465219"></a>

## UMeshDescriptionBase::GetMeshDescription

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 35 · function

```
FMeshDescription & UMeshDescriptionBase::GetMeshDescription()
```

Границы Ctags · строки 35–38

```
37 Возвращает OwnedMeshDescription
```

<a id="sym-1465220"></a>

## UMeshDescriptionBase::GetMeshDescription

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 40 · function

```
const FMeshDescription & UMeshDescriptionBase::GetMeshDescription() const
```

Границы Ctags · строки 40–43

```
42 Возвращает OwnedMeshDescription
```

<a id="sym-1465221"></a>

## UMeshDescriptionBase::SetMeshDescription

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 46 · function

```
void UMeshDescriptionBase::SetMeshDescription(FMeshDescription InMeshDescription)
```

AST · строки 46–49

```
48 Записывает в OwnedMeshDescription значение MoveTemp(InMeshDescription)
```

<a id="sym-1465222"></a>

## UMeshDescriptionBase::RegisterAttributes

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 52 · prototype

```
void UMeshDescriptionBase::RegisterAttributes()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464487)

Комментарий исходника

```
UMeshDescriptionBase interface
```

<a id="sym-1465223"></a>

## UMeshDescriptionBase::GetRequiredAttributes

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 53 · function

```
FMeshAttributes & UMeshDescriptionBase::GetRequiredAttributes()
```

Границы Ctags · строки 53–53

```
53 Возвращает *RequiredAttributes
```

<a id="sym-1465224"></a>

## UMeshDescriptionBase::GetRequiredAttributes

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 54 · function

```
const FMeshAttributes & UMeshDescriptionBase::GetRequiredAttributes() const
```

Границы Ctags · строки 54–54

```
54 Возвращает *RequiredAttributes
```

<a id="sym-1465225"></a>

## UMeshDescriptionBase::Reset

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 58 · prototype

```
void UMeshDescriptionBase::Reset()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464488)

Комментарий исходника

```
Reset the contained mesh description
```

<a id="sym-1465226"></a>

## UMeshDescriptionBase::Vertices

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 61 · function

```
FVertexArray & UMeshDescriptionBase::Vertices()
```

Границы Ctags · строки 61–61

```
61 Возвращает GetMeshDescription().Vertices()
```

<a id="sym-1465227"></a>

## UMeshDescriptionBase::Vertices

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 62 · function

```
const FVertexArray & UMeshDescriptionBase::Vertices() const
```

Границы Ctags · строки 62–62

```
62 Возвращает GetMeshDescription().Vertices()
```

<a id="sym-1465228"></a>

## UMeshDescriptionBase::VertexInstances

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 64 · function

```
FVertexInstanceArray & UMeshDescriptionBase::VertexInstances()
```

Границы Ctags · строки 64–64

```
64 Возвращает GetMeshDescription().VertexInstances()
```

<a id="sym-1465229"></a>

## UMeshDescriptionBase::VertexInstances

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 65 · function

```
const FVertexInstanceArray & UMeshDescriptionBase::VertexInstances() const
```

Границы Ctags · строки 65–65

```
65 Возвращает GetMeshDescription().VertexInstances()
```

<a id="sym-1465230"></a>

## UMeshDescriptionBase::Edges

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 67 · function

```
FEdgeArray & UMeshDescriptionBase::Edges()
```

Границы Ctags · строки 67–67

```
67 Возвращает GetMeshDescription().Edges()
```

<a id="sym-1465231"></a>

## UMeshDescriptionBase::Edges

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 68 · function

```
const FEdgeArray & UMeshDescriptionBase::Edges() const
```

Границы Ctags · строки 68–68

```
68 Возвращает GetMeshDescription().Edges()
```

<a id="sym-1465232"></a>

## UMeshDescriptionBase::Triangles

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 70 · function

```
FTriangleArray & UMeshDescriptionBase::Triangles()
```

Границы Ctags · строки 70–70

```
70 Возвращает GetMeshDescription().Triangles()
```

<a id="sym-1465233"></a>

## UMeshDescriptionBase::Triangles

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 71 · function

```
const FTriangleArray & UMeshDescriptionBase::Triangles() const
```

Границы Ctags · строки 71–71

```
71 Возвращает GetMeshDescription().Triangles()
```

<a id="sym-1465234"></a>

## UMeshDescriptionBase::Polygons

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 73 · function

```
FPolygonArray & UMeshDescriptionBase::Polygons()
```

Границы Ctags · строки 73–73

```
73 Возвращает GetMeshDescription().Polygons()
```

<a id="sym-1465235"></a>

## UMeshDescriptionBase::Polygons

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 74 · function

```
const FPolygonArray & UMeshDescriptionBase::Polygons() const
```

Границы Ctags · строки 74–74

```
74 Возвращает GetMeshDescription().Polygons()
```

<a id="sym-1465236"></a>

## UMeshDescriptionBase::PolygonGroups

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 76 · function

```
FPolygonGroupArray & UMeshDescriptionBase::PolygonGroups()
```

Границы Ctags · строки 76–76

```
76 Возвращает GetMeshDescription().PolygonGroups()
```

<a id="sym-1465237"></a>

## UMeshDescriptionBase::PolygonGroups

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 77 · function

```
const FPolygonGroupArray & UMeshDescriptionBase::PolygonGroups() const
```

Границы Ctags · строки 77–77

```
77 Возвращает GetMeshDescription().PolygonGroups()
```

<a id="sym-1465238"></a>

## UMeshDescriptionBase::VertexAttributes

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 80 · function

```
TAttributesSet<FVertexID> & UMeshDescriptionBase::VertexAttributes()
```

Границы Ctags · строки 80–80

```
80 Возвращает GetMeshDescription().VertexAttributes()
```

<a id="sym-1465239"></a>

## UMeshDescriptionBase::VertexAttributes

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 81 · function

```
const TAttributesSet<FVertexID> & UMeshDescriptionBase::VertexAttributes() const
```

Границы Ctags · строки 81–81

```
81 Возвращает GetMeshDescription().VertexAttributes()
```

<a id="sym-1465240"></a>

## UMeshDescriptionBase::VertexInstanceAttributes

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 83 · function

```
TAttributesSet<FVertexInstanceID> & UMeshDescriptionBase::VertexInstanceAttributes()
```

Границы Ctags · строки 83–83

```
83 Возвращает GetMeshDescription().VertexInstanceAttributes()
```

<a id="sym-1465241"></a>

## UMeshDescriptionBase::VertexInstanceAttributes

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 84 · function

```
const TAttributesSet<FVertexInstanceID> & UMeshDescriptionBase::VertexInstanceAttributes() const
```

Границы Ctags · строки 84–84

```
84 Возвращает GetMeshDescription().VertexInstanceAttributes()
```

<a id="sym-1465242"></a>

## UMeshDescriptionBase::EdgeAttributes

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 86 · function

```
TAttributesSet<FEdgeID> & UMeshDescriptionBase::EdgeAttributes()
```

Границы Ctags · строки 86–86

```
86 Возвращает GetMeshDescription().EdgeAttributes()
```

<a id="sym-1465243"></a>

## UMeshDescriptionBase::EdgeAttributes

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 87 · function

```
const TAttributesSet<FEdgeID> & UMeshDescriptionBase::EdgeAttributes() const
```

Границы Ctags · строки 87–87

```
87 Возвращает GetMeshDescription().EdgeAttributes()
```

<a id="sym-1465244"></a>

## UMeshDescriptionBase::TriangleAttributes

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 89 · function

```
TAttributesSet<FTriangleID> & UMeshDescriptionBase::TriangleAttributes()
```

Границы Ctags · строки 89–89

```
89 Возвращает GetMeshDescription().TriangleAttributes()
```

<a id="sym-1465245"></a>

## UMeshDescriptionBase::TriangleAttributes

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 90 · function

```
const TAttributesSet<FTriangleID> & UMeshDescriptionBase::TriangleAttributes() const
```

Границы Ctags · строки 90–90

```
90 Возвращает GetMeshDescription().TriangleAttributes()
```

<a id="sym-1465246"></a>

## UMeshDescriptionBase::PolygonAttributes

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 92 · function

```
TAttributesSet<FPolygonID> & UMeshDescriptionBase::PolygonAttributes()
```

Границы Ctags · строки 92–92

```
92 Возвращает GetMeshDescription().PolygonAttributes()
```

<a id="sym-1465247"></a>

## UMeshDescriptionBase::PolygonAttributes

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 93 · function

```
const TAttributesSet<FPolygonID> & UMeshDescriptionBase::PolygonAttributes() const
```

Границы Ctags · строки 93–93

```
93 Возвращает GetMeshDescription().PolygonAttributes()
```

<a id="sym-1465248"></a>

## UMeshDescriptionBase::PolygonGroupAttributes

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 95 · function

```
TAttributesSet<FPolygonGroupID> & UMeshDescriptionBase::PolygonGroupAttributes()
```

Границы Ctags · строки 95–95

```
95 Возвращает GetMeshDescription().PolygonGroupAttributes()
```

<a id="sym-1465249"></a>

## UMeshDescriptionBase::PolygonGroupAttributes

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 96 · function

```
const TAttributesSet<FPolygonGroupID> & UMeshDescriptionBase::PolygonGroupAttributes() const
```

Границы Ctags · строки 96–96

```
96 Возвращает GetMeshDescription().PolygonGroupAttributes()
```

<a id="sym-1465250"></a>

## UMeshDescriptionBase::GetVertexPositions

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 99 · function

```
TVertexAttributesRef<FVector3f> UMeshDescriptionBase::GetVertexPositions()
```

AST · строки 99–99

```
99 Возвращает GetRequiredAttributes().GetVertexPositions()
```

<a id="sym-1465251"></a>

## UMeshDescriptionBase::GetVertexPositions

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 100 · function

```
TVertexAttributesConstRef<FVector3f> UMeshDescriptionBase::GetVertexPositions() const
```

AST · строки 100–100

```
100 Возвращает GetRequiredAttributes().GetVertexPositions()
```

<a id="sym-1465252"></a>

## UMeshDescriptionBase::Empty

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 106 · prototype

```
void UMeshDescriptionBase::Empty()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464489)

Комментарий исходника

```
Empty the mesh description
```

<a id="sym-1465253"></a>

## UMeshDescriptionBase::IsEmpty

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 110 · prototype

```
bool UMeshDescriptionBase::IsEmpty() const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464490)

Комментарий исходника

```
Return whether the mesh description is empty
```

<a id="sym-1465254"></a>

## UMeshDescriptionBase::ReserveNewVertices

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 118 · prototype

```
void UMeshDescriptionBase::ReserveNewVertices(int32 NumberOfNewVertices)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464491)

Комментарий исходника

```
Reserves space for this number of new vertices
```

<a id="sym-1465255"></a>

## UMeshDescriptionBase::CreateVertex

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 122 · prototype

```
FVertexID UMeshDescriptionBase::CreateVertex()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464492)

Комментарий исходника

```
Adds a new vertex to the mesh and returns its ID
```

<a id="sym-1465256"></a>

## UMeshDescriptionBase::CreateVertexWithID

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 126 · prototype

```
void UMeshDescriptionBase::CreateVertexWithID(FVertexID VertexID)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464493)

Комментарий исходника

```
Adds a new vertex to the mesh with the given ID
```

<a id="sym-1465257"></a>

## UMeshDescriptionBase::DeleteVertex

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 130 · prototype

```
void UMeshDescriptionBase::DeleteVertex(FVertexID VertexID)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464494)

Комментарий исходника

```
Deletes a vertex from the mesh
```

<a id="sym-1465258"></a>

## UMeshDescriptionBase::IsVertexValid

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 134 · prototype

```
bool UMeshDescriptionBase::IsVertexValid(FVertexID VertexID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464495)

Комментарий исходника

```
Returns whether the passed vertex ID is valid
```

<a id="sym-1465259"></a>

## UMeshDescriptionBase::GetVertexCount

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 138 · function

```
int32 UMeshDescriptionBase::GetVertexCount() const
```

AST · строки 138–138

```
138 Возвращает Vertices().Num()
```

<a id="sym-1465260"></a>

## UMeshDescriptionBase::ReserveNewVertexInstances

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 142 · prototype

```
void UMeshDescriptionBase::ReserveNewVertexInstances(int32 NumberOfNewVertexInstances)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464496)

Комментарий исходника

```
Reserves space for this number of new vertex instances
```

<a id="sym-1465261"></a>

## UMeshDescriptionBase::CreateVertexInstance

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 146 · prototype

```
FVertexInstanceID UMeshDescriptionBase::CreateVertexInstance(FVertexID VertexID)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464497)

Комментарий исходника

```
Adds a new vertex instance to the mesh and returns its ID
```

<a id="sym-1465262"></a>

## UMeshDescriptionBase::CreateVertexInstanceWithID

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 150 · prototype

```
void UMeshDescriptionBase::CreateVertexInstanceWithID(FVertexInstanceID VertexInstanceID,FVertexID VertexID)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464498)

Комментарий исходника

```
Adds a new vertex instance to the mesh with the given ID
```

<a id="sym-1465263"></a>

## UMeshDescriptionBase::DeleteVertexInstance

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 154 · prototype

```
void UMeshDescriptionBase::DeleteVertexInstance(FVertexInstanceID VertexInstanceID,TArray<FVertexID> & OrphanedVertices)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464499)

Комментарий исходника

```
Deletes a vertex instance from a mesh
```

<a id="sym-1465264"></a>

## UMeshDescriptionBase::IsVertexInstanceValid

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 158 · prototype

```
bool UMeshDescriptionBase::IsVertexInstanceValid(FVertexInstanceID VertexInstanceID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464500)

Комментарий исходника

```
Returns whether the passed vertex instance ID is valid
```

<a id="sym-1465265"></a>

## UMeshDescriptionBase::GetVertexInstanceCount

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 162 · function

```
int32 UMeshDescriptionBase::GetVertexInstanceCount() const
```

AST · строки 162–162

```
162 Возвращает VertexInstances().Num()
```

<a id="sym-1465266"></a>

## UMeshDescriptionBase::ReserveNewEdges

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 166 · prototype

```
void UMeshDescriptionBase::ReserveNewEdges(int32 NumberOfNewEdges)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464501)

Комментарий исходника

```
Reserves space for this number of new edges
```

<a id="sym-1465267"></a>

## UMeshDescriptionBase::CreateEdge

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 170 · prototype

```
FEdgeID UMeshDescriptionBase::CreateEdge(FVertexID VertexID0,FVertexID VertexID1)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464502)

Комментарий исходника

```
Adds a new edge to the mesh and returns its ID
```

<a id="sym-1465268"></a>

## UMeshDescriptionBase::CreateEdgeWithID

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 174 · prototype

```
void UMeshDescriptionBase::CreateEdgeWithID(FEdgeID EdgeID,FVertexID VertexID0,FVertexID VertexID1)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464503)

Комментарий исходника

```
Adds a new edge to the mesh with the given ID
```

<a id="sym-1465269"></a>

## UMeshDescriptionBase::DeleteEdge

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 178 · prototype

```
void UMeshDescriptionBase::DeleteEdge(FEdgeID EdgeID,TArray<FVertexID> & OrphanedVertices)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464504)

Комментарий исходника

```
Deletes an edge from a mesh
```

<a id="sym-1465270"></a>

## UMeshDescriptionBase::IsEdgeValid

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 182 · prototype

```
bool UMeshDescriptionBase::IsEdgeValid(FEdgeID EdgeID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464505)

Комментарий исходника

```
Returns whether the passed edge ID is valid
```

<a id="sym-1465271"></a>

## UMeshDescriptionBase::GetEdgeCount

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 186 · function

```
int32 UMeshDescriptionBase::GetEdgeCount() const
```

AST · строки 186–186

```
186 Возвращает Edges().Num()
```

<a id="sym-1465272"></a>

## UMeshDescriptionBase::ReserveNewTriangles

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 190 · prototype

```
void UMeshDescriptionBase::ReserveNewTriangles(int32 NumberOfNewTriangles)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464506)

Комментарий исходника

```
Reserves space for this number of new triangles
```

<a id="sym-1465273"></a>

## UMeshDescriptionBase::CreateTriangle

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 194 · prototype

```
FTriangleID UMeshDescriptionBase::CreateTriangle(FPolygonGroupID PolygonGroupID,const TArray<FVertexInstanceID> & VertexInstanceIDs,TArray<FEdgeID> & NewEdgeIDs)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464507)

Комментарий исходника

```
Adds a new triangle to the mesh and returns its ID. This will also make an encapsulating polygon, and any missing edges.
```

<a id="sym-1465274"></a>

## UMeshDescriptionBase::CreateTriangleWithID

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 198 · prototype

```
void UMeshDescriptionBase::CreateTriangleWithID(FTriangleID TriangleID,FPolygonGroupID PolygonGroupID,const TArray<FVertexInstanceID> & VertexInstanceIDs,TArray<FEdgeID> & NewEdgeIDs)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464508)

Комментарий исходника

```
Adds a new triangle to the mesh with the given ID. This will also make an encapsulating polygon, and any missing edges.
```

<a id="sym-1465275"></a>

## UMeshDescriptionBase::DeleteTriangle

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 202 · prototype

```
void UMeshDescriptionBase::DeleteTriangle(FTriangleID TriangleID,TArray<FEdgeID> & OrphanedEdges,TArray<FVertexInstanceID> & OrphanedVertexInstances,TArray<FPolygonGroupID> & OrphanedPolygonGroupsPtr)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464509)

Комментарий исходника

```
Deletes a triangle from the mesh
```

<a id="sym-1465276"></a>

## UMeshDescriptionBase::IsTriangleValid

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 206 · prototype

```
bool UMeshDescriptionBase::IsTriangleValid(const FTriangleID TriangleID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464510)

Комментарий исходника

```
Returns whether the passed triangle ID is valid
```

<a id="sym-1465277"></a>

## UMeshDescriptionBase::GetTriangleCount

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 210 · function

```
int32 UMeshDescriptionBase::GetTriangleCount() const
```

AST · строки 210–210

```
210 Возвращает Triangles().Num()
```

<a id="sym-1465278"></a>

## UMeshDescriptionBase::ReserveNewPolygons

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 214 · prototype

```
void UMeshDescriptionBase::ReserveNewPolygons(const int32 NumberOfNewPolygons)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464511)

Комментарий исходника

```
Reserves space for this number of new polygons
```

<a id="sym-1465279"></a>

## UMeshDescriptionBase::CreatePolygon

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 218 · prototype

```
FPolygonID UMeshDescriptionBase::CreatePolygon(FPolygonGroupID PolygonGroupID,TArray<FVertexInstanceID> & VertexInstanceIDs,TArray<FEdgeID> & NewEdgeIDs)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464512)

Комментарий исходника

```
Adds a new polygon to the mesh and returns its ID. This will also make any missing edges, and all constituent triangles.
```

<a id="sym-1465280"></a>

## UMeshDescriptionBase::CreatePolygonWithID

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 222 · prototype

```
void UMeshDescriptionBase::CreatePolygonWithID(FPolygonID PolygonID,FPolygonGroupID PolygonGroupID,TArray<FVertexInstanceID> & VertexInstanceIDs,TArray<FEdgeID> & NewEdgeIDs)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464513)

Комментарий исходника

```
Adds a new polygon to the mesh with the given ID. This will also make any missing edges, and all constituent triangles.
```

<a id="sym-1465281"></a>

## UMeshDescriptionBase::DeletePolygon

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 226 · prototype

```
void UMeshDescriptionBase::DeletePolygon(FPolygonID PolygonID,TArray<FEdgeID> & OrphanedEdges,TArray<FVertexInstanceID> & OrphanedVertexInstances,TArray<FPolygonGroupID> & OrphanedPolygonGroups)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464514)

Комментарий исходника

```
Deletes a polygon from the mesh
```

<a id="sym-1465282"></a>

## UMeshDescriptionBase::IsPolygonValid

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 230 · prototype

```
bool UMeshDescriptionBase::IsPolygonValid(FPolygonID PolygonID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464515)

Комментарий исходника

```
Returns whether the passed polygon ID is valid
```

<a id="sym-1465283"></a>

## UMeshDescriptionBase::GetPolygonCount

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 234 · function

```
int32 UMeshDescriptionBase::GetPolygonCount() const
```

AST · строки 234–234

```
234 Возвращает Polygons().Num()
```

<a id="sym-1465284"></a>

## UMeshDescriptionBase::ReserveNewPolygonGroups

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 238 · prototype

```
void UMeshDescriptionBase::ReserveNewPolygonGroups(int32 NumberOfNewPolygonGroups)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464516)

Комментарий исходника

```
Reserves space for this number of new polygon groups
```

<a id="sym-1465285"></a>

## UMeshDescriptionBase::CreatePolygonGroup

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 242 · prototype

```
FPolygonGroupID UMeshDescriptionBase::CreatePolygonGroup()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464517)

Комментарий исходника

```
Adds a new polygon group to the mesh and returns its ID
```

<a id="sym-1465286"></a>

## UMeshDescriptionBase::CreatePolygonGroupWithID

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 246 · prototype

```
void UMeshDescriptionBase::CreatePolygonGroupWithID(FPolygonGroupID PolygonGroupID)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464518)

Комментарий исходника

```
Adds a new polygon group to the mesh with the given ID
```

<a id="sym-1465287"></a>

## UMeshDescriptionBase::DeletePolygonGroup

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 250 · prototype

```
void UMeshDescriptionBase::DeletePolygonGroup(FPolygonGroupID PolygonGroupID)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464519)

Комментарий исходника

```
Deletes a polygon group from the mesh
```

<a id="sym-1465288"></a>

## UMeshDescriptionBase::IsPolygonGroupValid

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 254 · prototype

```
bool UMeshDescriptionBase::IsPolygonGroupValid(FPolygonGroupID PolygonGroupID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464520)

Комментарий исходника

```
Returns whether the passed polygon group ID is valid
```

<a id="sym-1465289"></a>

## UMeshDescriptionBase::GetPolygonGroupCount

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 258 · function

```
int32 UMeshDescriptionBase::GetPolygonGroupCount() const
```

AST · строки 258–258

```
258 Возвращает PolygonGroups().Num()
```

<a id="sym-1465290"></a>

## UMeshDescriptionBase::IsVertexOrphaned

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 266 · prototype

```
bool UMeshDescriptionBase::IsVertexOrphaned(FVertexID VertexID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464521)

Комментарий исходника

```
Returns whether a given vertex is orphaned, i.e. it doesn't form part of any polygon
```

<a id="sym-1465291"></a>

## UMeshDescriptionBase::GetVertexPairEdge

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 270 · prototype

```
FEdgeID UMeshDescriptionBase::GetVertexPairEdge(FVertexID VertexID0,FVertexID VertexID1) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464522)

Комментарий исходника

```
Returns the edge ID defined by the two given vertex IDs, if there is one; otherwise INDEX_NONE
```

<a id="sym-1465292"></a>

## UMeshDescriptionBase::GetVertexConnectedEdges

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 274 · prototype

```
void UMeshDescriptionBase::GetVertexConnectedEdges(FVertexID VertexID,TArray<FEdgeID> & OutEdgeIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464523)

Комментарий исходника

```
Returns reference to an array of Edge IDs connected to this vertex
```

<a id="sym-1465293"></a>

## UMeshDescriptionBase::GetNumVertexConnectedEdges

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 278 · prototype

```
int32 UMeshDescriptionBase::GetNumVertexConnectedEdges(FVertexID VertexID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464524)

Комментарий исходника

```
Returns number of edges connected to this vertex
```

<a id="sym-1465294"></a>

## UMeshDescriptionBase::GetVertexVertexInstances

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 282 · prototype

```
void UMeshDescriptionBase::GetVertexVertexInstances(FVertexID VertexID,TArray<FVertexInstanceID> & OutVertexInstanceIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464525)

Комментарий исходника

```
Returns reference to an array of VertexInstance IDs instanced from this vertex
```

<a id="sym-1465295"></a>

## UMeshDescriptionBase::GetNumVertexVertexInstances

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 286 · prototype

```
int32 UMeshDescriptionBase::GetNumVertexVertexInstances(FVertexID VertexID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464526)

Комментарий исходника

```
Returns number of vertex instances created from this vertex
```

<a id="sym-1465296"></a>

## UMeshDescriptionBase::GetVertexConnectedTriangles

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 290 · prototype

```
void UMeshDescriptionBase::GetVertexConnectedTriangles(FVertexID VertexID,TArray<FTriangleID> & OutConnectedTriangleIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464527)

Комментарий исходника

```
Returns the triangles connected to this vertex
```

<a id="sym-1465297"></a>

## UMeshDescriptionBase::GetNumVertexConnectedTriangles

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 294 · prototype

```
int32 UMeshDescriptionBase::GetNumVertexConnectedTriangles(FVertexID VertexID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464528)

Комментарий исходника

```
Returns number of triangles connected to this vertex
```

<a id="sym-1465298"></a>

## UMeshDescriptionBase::GetVertexConnectedPolygons

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 298 · prototype

```
void UMeshDescriptionBase::GetVertexConnectedPolygons(FVertexID VertexID,TArray<FPolygonID> & OutConnectedPolygonIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464529)

Комментарий исходника

```
Returns the polygons connected to this vertex
```

<a id="sym-1465299"></a>

## UMeshDescriptionBase::GetNumVertexConnectedPolygons

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 302 · prototype

```
int32 UMeshDescriptionBase::GetNumVertexConnectedPolygons(FVertexID VertexID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464530)

Комментарий исходника

```
Returns the number of polygons connected to this vertex
```

<a id="sym-1465300"></a>

## UMeshDescriptionBase::GetVertexAdjacentVertices

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 306 · prototype

```
void UMeshDescriptionBase::GetVertexAdjacentVertices(FVertexID VertexID,TArray<FVertexID> & OutAdjacentVertexIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464531)

Комментарий исходника

```
Returns the vertices adjacent to this vertex
```

<a id="sym-1465301"></a>

## UMeshDescriptionBase::GetVertexPosition

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 310 · prototype

```
FVector UMeshDescriptionBase::GetVertexPosition(FVertexID VertexID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464532)

Комментарий исходника

```
Gets a vertex position
```

<a id="sym-1465302"></a>

## UMeshDescriptionBase::SetVertexPosition

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 314 · prototype

```
void UMeshDescriptionBase::SetVertexPosition(FVertexID VertexID,const FVector & Position)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464533)

Комментарий исходника

```
Sets a vertex position
```

<a id="sym-1465303"></a>

## UMeshDescriptionBase::GetVertexInstanceVertex

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 322 · prototype

```
FVertexID UMeshDescriptionBase::GetVertexInstanceVertex(FVertexInstanceID VertexInstanceID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464534)

Комментарий исходника

```
Returns the vertex ID associated with the given vertex instance
```

<a id="sym-1465304"></a>

## UMeshDescriptionBase::GetVertexInstancePairEdge

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 326 · prototype

```
FEdgeID UMeshDescriptionBase::GetVertexInstancePairEdge(FVertexInstanceID VertexInstanceID0,FVertexInstanceID VertexInstanceID1) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464535)

Комментарий исходника

```
Returns the edge ID defined by the two given vertex instance IDs, if there is one; otherwise INDEX_NONE
```

<a id="sym-1465305"></a>

## UMeshDescriptionBase::GetVertexInstanceConnectedTriangles

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 330 · prototype

```
void UMeshDescriptionBase::GetVertexInstanceConnectedTriangles(FVertexInstanceID VertexInstanceID,TArray<FTriangleID> & OutConnectedTriangleIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464536)

Комментарий исходника

```
Returns reference to an array of Triangle IDs connected to this vertex instance
```

<a id="sym-1465306"></a>

## UMeshDescriptionBase::GetNumVertexInstanceConnectedTriangles

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 334 · prototype

```
int32 UMeshDescriptionBase::GetNumVertexInstanceConnectedTriangles(FVertexInstanceID VertexInstanceID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464537)

Комментарий исходника

```
Returns the number of triangles connected to this vertex instance
```

<a id="sym-1465307"></a>

## UMeshDescriptionBase::GetVertexInstanceConnectedPolygons

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 338 · prototype

```
void UMeshDescriptionBase::GetVertexInstanceConnectedPolygons(FVertexInstanceID VertexInstanceID,TArray<FPolygonID> & OutConnectedPolygonIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464538)

Комментарий исходника

```
Returns the polygons connected to this vertex instance
```

<a id="sym-1465308"></a>

## UMeshDescriptionBase::GetNumVertexInstanceConnectedPolygons

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 342 · prototype

```
int32 UMeshDescriptionBase::GetNumVertexInstanceConnectedPolygons(FVertexInstanceID VertexInstanceID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464539)

Комментарий исходника

```
Returns the number of polygons connected to this vertex instance.
```

<a id="sym-1465309"></a>

## UMeshDescriptionBase::IsEdgeInternal

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 350 · prototype

```
bool UMeshDescriptionBase::IsEdgeInternal(FEdgeID EdgeID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464540)

Комментарий исходника

```
Determine whether a given edge is an internal edge between triangles of a polygon
```

<a id="sym-1465310"></a>

## UMeshDescriptionBase::IsEdgeInternalToPolygon

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 354 · prototype

```
bool UMeshDescriptionBase::IsEdgeInternalToPolygon(FEdgeID EdgeID,FPolygonID PolygonID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464541)

Комментарий исходника

```
Determine whether a given edge is an internal edge between triangles of a specific polygon
```

<a id="sym-1465311"></a>

## UMeshDescriptionBase::GetEdgeConnectedTriangles

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 358 · prototype

```
void UMeshDescriptionBase::GetEdgeConnectedTriangles(FEdgeID EdgeID,TArray<FTriangleID> & OutConnectedTriangleIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464542)

Комментарий исходника

```
Returns reference to an array of triangle IDs connected to this edge
```

<a id="sym-1465312"></a>

## UMeshDescriptionBase::GetNumEdgeConnectedTriangles

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 362 · prototype

```
int32 UMeshDescriptionBase::GetNumEdgeConnectedTriangles(FEdgeID EdgeID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464543)

Комментарий исходника

```
Returns the number of triangles connected to this edge
```

<a id="sym-1465313"></a>

## UMeshDescriptionBase::GetEdgeConnectedPolygons

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 366 · prototype

```
void UMeshDescriptionBase::GetEdgeConnectedPolygons(FEdgeID EdgeID,TArray<FPolygonID> & OutConnectedPolygonIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464544)

Комментарий исходника

```
Returns the polygons connected to this edge
```

<a id="sym-1465314"></a>

## UMeshDescriptionBase::GetNumEdgeConnectedPolygons

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 370 · prototype

```
int32 UMeshDescriptionBase::GetNumEdgeConnectedPolygons(FEdgeID EdgeID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464545)

Комментарий исходника

```
Returns the number of polygons connected to this edge
```

<a id="sym-1465315"></a>

## UMeshDescriptionBase::GetEdgeVertex

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 374 · prototype

```
FVertexID UMeshDescriptionBase::GetEdgeVertex(FEdgeID EdgeID,int32 VertexNumber) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464546)

Комментарий исходника

```
Returns the vertex ID corresponding to one of the edge endpoints
```

<a id="sym-1465316"></a>

## UMeshDescriptionBase::GetEdgeVertices

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 378 · prototype

```
void UMeshDescriptionBase::GetEdgeVertices(const FEdgeID EdgeID,TArray<FVertexID> & OutVertexIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464547)

Комментарий исходника

```
Returns a pair of vertex IDs defining the edge
```

<a id="sym-1465317"></a>

## UMeshDescriptionBase::GetTrianglePolygon

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 386 · prototype

```
FPolygonID UMeshDescriptionBase::GetTrianglePolygon(FTriangleID TriangleID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464548)

Комментарий исходника

```
Get the polygon which contains this triangle
```

<a id="sym-1465318"></a>

## UMeshDescriptionBase::GetTrianglePolygonGroup

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 390 · prototype

```
FPolygonGroupID UMeshDescriptionBase::GetTrianglePolygonGroup(FTriangleID TriangleID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464549)

Комментарий исходника

```
Get the polygon group which contains this triangle
```

<a id="sym-1465319"></a>

## UMeshDescriptionBase::IsTrianglePartOfNgon

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 394 · prototype

```
bool UMeshDescriptionBase::IsTrianglePartOfNgon(FTriangleID TriangleID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464550)

Комментарий исходника

```
Determines if this triangle is part of an n-gon
```

<a id="sym-1465320"></a>

## UMeshDescriptionBase::GetTriangleVertexInstances

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 398 · prototype

```
void UMeshDescriptionBase::GetTriangleVertexInstances(FTriangleID TriangleID,TArray<FVertexInstanceID> & OutVertexInstanceIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464551)

Комментарий исходника

```
Get the vertex instances which define this triangle
```

<a id="sym-1465321"></a>

## UMeshDescriptionBase::GetTriangleVertexInstance

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 402 · prototype

```
FVertexInstanceID UMeshDescriptionBase::GetTriangleVertexInstance(FTriangleID TriangleID,int32 Index) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464552)

Комментарий исходника

```
Get the specified vertex instance by index
```

<a id="sym-1465322"></a>

## UMeshDescriptionBase::GetTriangleVertices

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 406 · prototype

```
void UMeshDescriptionBase::GetTriangleVertices(FTriangleID TriangleID,TArray<FVertexID> & OutVertexIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464553)

Комментарий исходника

```
Returns the vertices which define this triangle
```

<a id="sym-1465323"></a>

## UMeshDescriptionBase::GetTriangleEdges

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 410 · prototype

```
void UMeshDescriptionBase::GetTriangleEdges(FTriangleID TriangleID,TArray<FEdgeID> & OutEdgeIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464554)

Комментарий исходника

```
Returns the edges which define this triangle
```

<a id="sym-1465324"></a>

## UMeshDescriptionBase::GetTriangleAdjacentTriangles

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 414 · prototype

```
void UMeshDescriptionBase::GetTriangleAdjacentTriangles(FTriangleID TriangleID,TArray<FTriangleID> & OutTriangleIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464555)

Комментарий исходника

```
Returns the adjacent triangles to this triangle
```

<a id="sym-1465325"></a>

## UMeshDescriptionBase::GetVertexInstanceForTriangleVertex

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 418 · prototype

```
FVertexInstanceID UMeshDescriptionBase::GetVertexInstanceForTriangleVertex(FTriangleID TriangleID,FVertexID VertexID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464556)

Комментарий исходника

```
Return the vertex instance which corresponds to the given vertex on the given triangle, or INDEX_NONE
```

<a id="sym-1465326"></a>

## UMeshDescriptionBase::GetPolygonTriangles

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 426 · prototype

```
void UMeshDescriptionBase::GetPolygonTriangles(FPolygonID PolygonID,TArray<FTriangleID> & OutTriangleIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464557)

Комментарий исходника

```
Return reference to an array of triangle IDs which comprise this polygon
```

<a id="sym-1465327"></a>

## UMeshDescriptionBase::GetNumPolygonTriangles

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 430 · prototype

```
int32 UMeshDescriptionBase::GetNumPolygonTriangles(FPolygonID PolygonID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464558)

Комментарий исходника

```
Return the number of triangles which comprise this polygon
```

<a id="sym-1465328"></a>

## UMeshDescriptionBase::GetPolygonVertexInstances

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 434 · prototype

```
void UMeshDescriptionBase::GetPolygonVertexInstances(FPolygonID PolygonID,TArray<FVertexInstanceID> & OutVertexInstanceIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464559)

Комментарий исходника

```
Returns reference to an array of VertexInstance IDs forming the perimeter of this polygon
```

<a id="sym-1465329"></a>

## UMeshDescriptionBase::GetNumPolygonVertices

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 438 · prototype

```
int32 UMeshDescriptionBase::GetNumPolygonVertices(FPolygonID PolygonID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464560)

Комментарий исходника

```
Returns the number of vertices this polygon has
```

<a id="sym-1465330"></a>

## UMeshDescriptionBase::GetPolygonVertices

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 442 · prototype

```
void UMeshDescriptionBase::GetPolygonVertices(FPolygonID PolygonID,TArray<FVertexID> & OutVertexIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464561)

Комментарий исходника

```
Returns the vertices which form the polygon perimeter
```

<a id="sym-1465331"></a>

## UMeshDescriptionBase::GetPolygonPerimeterEdges

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 446 · prototype

```
void UMeshDescriptionBase::GetPolygonPerimeterEdges(FPolygonID PolygonID,TArray<FEdgeID> & OutEdgeIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464562)

Комментарий исходника

```
Returns the edges which form the polygon perimeter
```

<a id="sym-1465332"></a>

## UMeshDescriptionBase::GetPolygonInternalEdges

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 451 · prototype

```
void UMeshDescriptionBase::GetPolygonInternalEdges(FPolygonID PolygonID,TArray<FEdgeID> & OutEdgeIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464563)

Комментарий исходника

```
Populate the provided array with a list of edges which are internal to the polygon, i.e. those which separate
constituent triangles.
```

<a id="sym-1465333"></a>

## UMeshDescriptionBase::GetNumPolygonInternalEdges

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 455 · prototype

```
int32 UMeshDescriptionBase::GetNumPolygonInternalEdges(FPolygonID PolygonID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464564)

Комментарий исходника

```
Return the number of internal edges in this polygon
```

<a id="sym-1465334"></a>

## UMeshDescriptionBase::GetPolygonAdjacentPolygons

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 459 · prototype

```
void UMeshDescriptionBase::GetPolygonAdjacentPolygons(FPolygonID PolygonID,TArray<FPolygonID> & OutPolygonIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464565)

Комментарий исходника

```
Populates the passed array with adjacent polygons
```

<a id="sym-1465335"></a>

## UMeshDescriptionBase::GetPolygonPolygonGroup

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 463 · prototype

```
FPolygonGroupID UMeshDescriptionBase::GetPolygonPolygonGroup(FPolygonID PolygonID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464566)

Комментарий исходника

```
Return the polygon group associated with a polygon
```

<a id="sym-1465336"></a>

## UMeshDescriptionBase::GetVertexInstanceForPolygonVertex

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 467 · prototype

```
FVertexInstanceID UMeshDescriptionBase::GetVertexInstanceForPolygonVertex(FPolygonID PolygonID,FVertexID VertexID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464567)

Комментарий исходника

```
Return the vertex instance which corresponds to the given vertex on the given polygon, or INDEX_NONE
```

<a id="sym-1465337"></a>

## UMeshDescriptionBase::SetPolygonVertexInstances

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 471 · prototype

```
void UMeshDescriptionBase::SetPolygonVertexInstances(FPolygonID PolygonID,const TArray<FVertexInstanceID> & VertexInstanceIDs)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464568)

Комментарий исходника

```
Set the vertex instance at the given index around the polygon to the new value
```

<a id="sym-1465338"></a>

## UMeshDescriptionBase::SetPolygonPolygonGroup

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 475 · prototype

```
void UMeshDescriptionBase::SetPolygonPolygonGroup(FPolygonID PolygonID,FPolygonGroupID PolygonGroupID)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464569)

Комментарий исходника

```
Sets the polygon group associated with a polygon
```

<a id="sym-1465339"></a>

## UMeshDescriptionBase::ReversePolygonFacing

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 479 · prototype

```
void UMeshDescriptionBase::ReversePolygonFacing(FPolygonID PolygonID)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464570)

Комментарий исходника

```
Reverse the winding order of the vertices of this polygon
```

<a id="sym-1465340"></a>

## UMeshDescriptionBase::ComputePolygonTriangulation

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 483 · prototype

```
void UMeshDescriptionBase::ComputePolygonTriangulation(FPolygonID PolygonID)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464571)

Комментарий исходника

```
Generates triangles and internal edges for the given polygon
```

<a id="sym-1465341"></a>

## UMeshDescriptionBase::GetPolygonGroupPolygons

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 491 · prototype

```
void UMeshDescriptionBase::GetPolygonGroupPolygons(FPolygonGroupID PolygonGroupID,TArray<FPolygonID> & OutPolygonIDs) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464572)

Комментарий исходника

```
Returns the polygons associated with the given polygon group
```

<a id="sym-1465342"></a>

## UMeshDescriptionBase::GetNumPolygonGroupPolygons

Source/Runtime/MeshDescription/Public/MeshDescriptionBase.h, строка 495 · prototype

```
int32 UMeshDescriptionBase::GetNumPolygonGroupPolygons(FPolygonGroupID PolygonGroupID) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464573)

Комментарий исходника

```
Returns the number of polygons in this polygon group
```

<a id="sym-1465343"></a>

## UMeshDescriptionBaseBulkData::UMeshDescriptionBaseBulkData

Source/Runtime/MeshDescription/Public/MeshDescriptionBaseBulkData.h, строка 29 · prototype

```
UMeshDescriptionBaseBulkData::UMeshDescriptionBaseBulkData()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464574)

<a id="sym-1465344"></a>

## UMeshDescriptionBaseBulkData::Serialize

Source/Runtime/MeshDescription/Public/MeshDescriptionBaseBulkData.h, строка 30 · prototype

```
void UMeshDescriptionBaseBulkData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464575)

<a id="sym-1465345"></a>

## UMeshDescriptionBaseBulkData::IsEditorOnly

Source/Runtime/MeshDescription/Public/MeshDescriptionBaseBulkData.h, строка 31 · prototype

```
bool UMeshDescriptionBaseBulkData::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464576)

<a id="sym-1465346"></a>

## UMeshDescriptionBaseBulkData::NeedsLoadForClient

Source/Runtime/MeshDescription/Public/MeshDescriptionBaseBulkData.h, строка 32 · prototype

```
bool UMeshDescriptionBaseBulkData::NeedsLoadForClient() const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464577)

<a id="sym-1465347"></a>

## UMeshDescriptionBaseBulkData::NeedsLoadForServer

Source/Runtime/MeshDescription/Public/MeshDescriptionBaseBulkData.h, строка 33 · prototype

```
bool UMeshDescriptionBaseBulkData::NeedsLoadForServer() const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464578)

<a id="sym-1465348"></a>

## UMeshDescriptionBaseBulkData::NeedsLoadForEditorGame

Source/Runtime/MeshDescription/Public/MeshDescriptionBaseBulkData.h, строка 34 · prototype

```
bool UMeshDescriptionBaseBulkData::NeedsLoadForEditorGame() const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464579)

<a id="sym-1465349"></a>

## UMeshDescriptionBaseBulkData::Empty

Source/Runtime/MeshDescription/Public/MeshDescriptionBaseBulkData.h, строка 38 · prototype

```
void UMeshDescriptionBaseBulkData::Empty()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464580)

<a id="sym-1465350"></a>

## UMeshDescriptionBaseBulkData::CreateMeshDescription

Source/Runtime/MeshDescription/Public/MeshDescriptionBaseBulkData.h, строка 39 · prototype

```
UMeshDescriptionBase * UMeshDescriptionBaseBulkData::CreateMeshDescription()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464581)

<a id="sym-1465351"></a>

## UMeshDescriptionBaseBulkData::GetMeshDescription

Source/Runtime/MeshDescription/Public/MeshDescriptionBaseBulkData.h, строка 40 · prototype

```
UMeshDescriptionBase * UMeshDescriptionBaseBulkData::GetMeshDescription() const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464582)

<a id="sym-1465352"></a>

## UMeshDescriptionBaseBulkData::HasCachedMeshDescription

Source/Runtime/MeshDescription/Public/MeshDescriptionBaseBulkData.h, строка 41 · prototype

```
bool UMeshDescriptionBaseBulkData::HasCachedMeshDescription() const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464583)

<a id="sym-1465353"></a>

## UMeshDescriptionBaseBulkData::CacheMeshDescription

Source/Runtime/MeshDescription/Public/MeshDescriptionBaseBulkData.h, строка 42 · prototype

```
bool UMeshDescriptionBaseBulkData::CacheMeshDescription()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464584)

<a id="sym-1465354"></a>

## UMeshDescriptionBaseBulkData::CommitMeshDescription

Source/Runtime/MeshDescription/Public/MeshDescriptionBaseBulkData.h, строка 43 · prototype

```
void UMeshDescriptionBaseBulkData::CommitMeshDescription(bool bUseHashAsGuid)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464585)

<a id="sym-1465355"></a>

## UMeshDescriptionBaseBulkData::RemoveMeshDescription

Source/Runtime/MeshDescription/Public/MeshDescriptionBaseBulkData.h, строка 44 · prototype

```
void UMeshDescriptionBaseBulkData::RemoveMeshDescription()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464586)

<a id="sym-1465356"></a>

## UMeshDescriptionBaseBulkData::IsBulkDataValid

Source/Runtime/MeshDescription/Public/MeshDescriptionBaseBulkData.h, строка 45 · prototype

```
bool UMeshDescriptionBaseBulkData::IsBulkDataValid() const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464587)

<a id="sym-1465357"></a>

## UMeshDescriptionBaseBulkData::GetBulkData

Source/Runtime/MeshDescription/Public/MeshDescriptionBaseBulkData.h, строка 47 · prototype

```
const FMeshDescriptionBulkData & UMeshDescriptionBaseBulkData::GetBulkData() const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464588)

<a id="sym-1465358"></a>

## UMeshDescriptionBaseBulkData::GetBulkData

Source/Runtime/MeshDescription/Public/MeshDescriptionBaseBulkData.h, строка 48 · prototype

```
FMeshDescriptionBulkData & UMeshDescriptionBaseBulkData::GetBulkData()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464589)

<a id="sym-1465359"></a>

## operator <<

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 24 · function

```
FArchive & operator <<(FArchive & Ar,TMeshElementArrayBase & Array)
```

Границы Ctags · строки 24–72

```
26 Вызывает Array.Container.CountBytes( Ar )
28 Если ( Ar.IsLoading() )
31   Объявляет — TBitArray<> AllocatedIndices;
32   Операция — Ar << AllocatedIndices
34   Вызывает Array.Container.Empty( AllocatedIndices.Num() )
35   Цикл — for( auto It = TConstSetBitIterator<>( AllocatedIndices ); It; ++It )
37     Вызывает Array.Container.Insert( It.GetIndex(), ElementType() )
38     Операция — Ar << Array.Container[ It.GetIndex() ]
41 Иначе
44   Объявляет — const int32 MaxIndex = Array.Container.GetMaxIndex();
48   Объявляет — TBitArray<> AllocatedIndices( false, MaxIndex );
49   Объявляет — int32 MaxAllocatedIndex = 0;
51   Цикл — for( int32 Index = 0; Index < MaxIndex; ++Index )
53     Если ( Array.Container.IsAllocated( Index ) )
55       Записывает в AllocatedIndices[ Index ] значение true
56       Записывает в MaxAllocatedIndex значение Index
61   Вызывает AllocatedIndices.SetNumUninitialized(MaxAllocatedIndex + 1)
63   Операция — Ar << AllocatedIndices
65   Цикл — for( auto It = Array.Container.CreateIterator(); It; ++It )
67     Операция — Ar << *It
71 Возвращает Ar
```

<a id="sym-1465360"></a>

## TMeshElementArrayBase::Compact

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 75 · prototype

```
void TMeshElementArrayBase::Compact(TSparseArray<int32> & OutIndexRemap)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465388)

Комментарий исходника

```
Compacts elements and returns a remapping table
```

<a id="sym-1465361"></a>

## TMeshElementArrayBase::Remap

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 78 · prototype

```
void TMeshElementArrayBase::Remap(const TSparseArray<int32> & IndexRemap)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465389)

Комментарий исходника

```
Remaps elements according to the passed remapping table
```

<a id="sym-1465362"></a>

## TMeshElementArray::Reset

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 102 · function

```
void TMeshElementArray::Reset(const int32 Elements=0)
```

AST · строки 102–106

```
104 Вызывает Container.Reset()
105 Вызывает Container.Reserve( Elements )
```

<a id="sym-1465363"></a>

## TMeshElementArray::Reserve

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 109 · function

```
void TMeshElementArray::Reserve(const int32 Elements)
```

Передаёт управление Container.Reserve с аргументами  Elements . Сам вызов записан как отдельная инструкция.

AST · строки 109–109

```
109 Вызывает Container.Reserve( Elements )
```

<a id="sym-1465364"></a>

## TMeshElementArray::Add

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 112 · function

```
ElementIDType TMeshElementArray::Add()
```

AST · строки 112–112

```
112 Возвращает ElementIDType( Container.Add( ElementType() ) )
```

<a id="sym-1465365"></a>

## TMeshElementArray::Add

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 115 · function

```
ElementIDType TMeshElementArray::Add(typename TTypeTraits<ElementType>::ConstInitType Element)
```

AST · строки 115–115

```
115 Возвращает ElementIDType( Container.Add( Element ) )
```

<a id="sym-1465366"></a>

## TMeshElementArray::Add

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 118 · function

```
ElementIDType TMeshElementArray::Add(ElementType && Element)
```

AST · строки 118–118

```
118 Возвращает ElementIDType( Container.Add( Forward<ElementType>( Element ) ) )
```

<a id="sym-1465367"></a>

## TMeshElementArray::Insert

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 121 · function

```
ElementType & TMeshElementArray::Insert(const ElementIDType ID)
```

Границы Ctags · строки 121–125

```
123 Вызывает Container.Insert( ID.GetValue(), ElementType() )
124 Возвращает Container[ ID.GetValue() ]
```

<a id="sym-1465368"></a>

## TMeshElementArray::Insert

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 128 · function

```
ElementType & TMeshElementArray::Insert(const ElementIDType ID,typename TTypeTraits<ElementType>::ConstInitType Element)
```

Границы Ctags · строки 128–132

```
130 Вызывает Container.Insert( ID.GetValue(), Element )
131 Возвращает Container[ ID.GetValue() ]
```

<a id="sym-1465369"></a>

## TMeshElementArray::Insert

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 135 · function

```
ElementType & TMeshElementArray::Insert(const ElementIDType ID,ElementType && Element)
```

Границы Ctags · строки 135–139

```
137 Вызывает Container.Insert( ID.GetValue(), Forward<ElementType>( Element ) )
138 Возвращает Container[ ID.GetValue() ]
```

<a id="sym-1465370"></a>

## TMeshElementArray::Remove

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 142 · function

```
void TMeshElementArray::Remove(const ElementIDType ID)
```

AST · строки 142–146

```
144 Вызывает checkSlow( Container.IsAllocated( ID.GetValue() ) )
145 Вызывает Container.RemoveAt( ID.GetValue() )
```

<a id="sym-1465371"></a>

## TMeshElementArray::operator []

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 149 · function

```
ElementType & TMeshElementArray::operator [](const ElementIDType ID)
```

Границы Ctags · строки 149–153

```
151 Вызывает checkSlow( Container.IsAllocated( ID.GetValue() ) )
152 Возвращает Container[ ID.GetValue() ]
```

<a id="sym-1465372"></a>

## TMeshElementArray::operator []

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 155 · function

```
const ElementType & TMeshElementArray::operator [](const ElementIDType ID) const
```

Границы Ctags · строки 155–159

```
157 Вызывает checkSlow( Container.IsAllocated( ID.GetValue() ) )
158 Возвращает Container[ ID.GetValue() ]
```

<a id="sym-1465373"></a>

## TMeshElementArray::Num

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 162 · function

```
int32 TMeshElementArray::Num() const
```

Возвращает результат Container.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает Container.Num()
```

<a id="sym-1465374"></a>

## TMeshElementArray::GetArraySize

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 165 · function

```
int32 TMeshElementArray::GetArraySize() const
```

Возвращает результат Container.GetMaxIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает Container.GetMaxIndex()
```

<a id="sym-1465375"></a>

## TMeshElementArray::GetFirstValidID

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 168 · function

```
ElementIDType TMeshElementArray::GetFirstValidID() const
```

AST с фрагментами · строки 168–173

```
170 Возвращает Container.Num() > 0 ? ElementIDType( typename TSparseArray<ElementType>::TConstIterator( Container ).GetIndex() ) : INDEX_NONE
```

<a id="sym-1465376"></a>

## TMeshElementArray::IsValid

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 176 · function

```
bool TMeshElementArray::IsValid(const ElementIDType ID) const
```

AST · строки 176–179

```
178 Возвращает ID.GetValue() >= 0 && ID.GetValue() < Container.GetMaxIndex() && Container.IsAllocated( ID.GetValue() )
```

<a id="sym-1465377"></a>

## operator <<

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 182 · function

```
FArchive & operator <<(FArchive & Ar,TMeshElementArray & Array)
```

Границы Ctags · строки 182–186

```
184 Операция — Ar << static_cast<TMeshElementArrayBase<ElementType>&>( Array )
185 Возвращает Ar
```

<a id="sym-1465378"></a>

## TMeshElementArray::TElementIDs::TElementIDs

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 202 · function

```
TMeshElementArray::TElementIDs::TElementIDs(const TSparseArray<ElementType> & InArray)
```

AST · строки 202–204

```
203 Инициализирует — : Array( InArray )
204 Пустое тело функции.
```

<a id="sym-1465379"></a>

## TMeshElementArray::TElementIDs::TConstIterator::TConstIterator

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 210 · function

```
TMeshElementArray::TElementIDs::TConstIterator::TConstIterator(typename TSparseArray<ElementType>::TConstIterator && It)
```

AST · строки 210–212

```
211 Инициализирует — : Iterator( MoveTemp( It ) )
212 Пустое тело функции.
```

<a id="sym-1465380"></a>

## TMeshElementArray::TElementIDs::TConstIterator::operator ++

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 214 · function

```
TConstIterator & TMeshElementArray::TElementIDs::TConstIterator::operator ++()
```

Границы Ctags · строки 214–218

```
216 Операция — ++Iterator
217 Возвращает *this
```

<a id="sym-1465381"></a>

## TMeshElementArray::TElementIDs::TConstIterator::operator *

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 220 · function

```
ElementIDType TMeshElementArray::TElementIDs::TConstIterator::operator *() const
```

AST · строки 220–223

```
222 Возвращает Iterator ? ElementIDType( Iterator.GetIndex() ) : INDEX_NONE
```

<a id="sym-1465382"></a>

## TMeshElementArray::TElementIDs::operator ==

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 225 · function

```
bool TMeshElementArray::TElementIDs::operator ==(const TConstIterator & Lhs,const TConstIterator & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.Iterator и правого операнда Rhs.Iterator.

AST · строки 225–228

```
227 Возвращает Lhs.Iterator == Rhs.Iterator
```

<a id="sym-1465383"></a>

## TMeshElementArray::TElementIDs::operator !=

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 230 · function

```
bool TMeshElementArray::TElementIDs::operator !=(const TConstIterator & Lhs,const TConstIterator & Rhs)
```

Результат определяет оператор != для левого операнда Lhs.Iterator и правого операнда Rhs.Iterator.

AST · строки 230–233

```
232 Возвращает Lhs.Iterator != Rhs.Iterator
```

<a id="sym-1465384"></a>

## TMeshElementArray::TElementIDs::CreateConstIterator

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 240 · function

```
TConstIterator TMeshElementArray::TElementIDs::CreateConstIterator() const
```

AST с фрагментами · строки 240–243

```
242 Возвращает TConstIterator( typename TSparseArray<ElementType>::TConstIterator( Array ) )
```

<a id="sym-1465385"></a>

## TMeshElementArray::TElementIDs::begin

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 247 · function

```
TConstIterator TMeshElementArray::TElementIDs::begin() const
```

AST · строки 247–250

```
249 Возвращает TConstIterator( Array.begin() )
```

<a id="sym-1465386"></a>

## TMeshElementArray::TElementIDs::end

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 252 · function

```
TConstIterator TMeshElementArray::TElementIDs::end() const
```

AST · строки 252–255

```
254 Возвращает TConstIterator( Array.end() )
```

<a id="sym-1465387"></a>

## TMeshElementArray::GetElementIDs

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 263 · function

```
TElementIDs TMeshElementArray::GetElementIDs() const
```

Возвращает результат TElementIDs с аргументами  Container . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает TElementIDs( Container )
```

<a id="sym-1465388"></a>

## TMeshElementArrayBase::Compact

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 268 · function

```
void TMeshElementArrayBase::Compact(TSparseArray<int32> & OutIndexRemap)
```

AST · строки 268–289

```
270 Объявляет — TSparseArray<ElementType> NewContainer;
271 Вызывает NewContainer.Reserve( Container.Num() )
273 Вызывает OutIndexRemap.Empty( Container.GetMaxIndex() )
276 Цикл — for( typename TSparseArray<ElementType>::TIterator It( Container ); It; ++It )
278   Объявляет — const int32 OldElementIndex = It.GetIndex();
281   Объявляет — const int32 NewElementIndex = NewContainer.Add( ElementType() );
282   Записывает в NewContainer[ NewElementIndex ] значение MoveTemp( *It )
285   Вызывает OutIndexRemap.Insert( OldElementIndex, NewElementIndex )
288 Записывает в Container значение MoveTemp( NewContainer )
```

<a id="sym-1465389"></a>

## TMeshElementArrayBase::Remap

Source/Runtime/MeshDescription/Public/MeshElementArray.h, строка 293 · function

```
void TMeshElementArrayBase::Remap(const TSparseArray<int32> & IndexRemap)
```

AST · строки 293–312

```
295 Объявляет — TSparseArray<ElementType> NewContainer;
296 Вызывает NewContainer.Reserve( IndexRemap.GetMaxIndex() )
299 Цикл — for( typename TSparseArray<ElementType>::TIterator It( Container ); It; ++It )
301   Объявляет — const int32 OldElementIndex = It.GetIndex();
303   Вызывает check( IndexRemap.IsAllocated( OldElementIndex ) )
304   Объявляет — const int32 NewElementIndex = IndexRemap[ OldElementIndex ];
307   Вызывает NewContainer.Insert( NewElementIndex, ElementType() )
308   Записывает в NewContainer[ NewElementIndex ] значение MoveTemp( *It )
311 Записывает в Container значение MoveTemp( NewContainer )
```

<a id="sym-1465390"></a>

## FMeshElementContainer::FMeshElementContainer

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 27 · prototype

```
FMeshElementContainer::FMeshElementContainer()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1465391"></a>

## FMeshElementContainer::FMeshElementContainer

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 28 · prototype

```
FMeshElementContainer::FMeshElementContainer(const FMeshElementContainer &)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1465392"></a>

## FMeshElementContainer::operator =

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 29 · prototype

```
FMeshElementContainer & FMeshElementContainer::operator =(const FMeshElementContainer &)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1465393"></a>

## FMeshElementContainer::FMeshElementContainer

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 32 · function

```
FMeshElementContainer::FMeshElementContainer(FMeshElementContainer && Other)
```

AST · строки 32–38

```
34 Записывает в BitArray значение MoveTemp(Other.BitArray)
35 Записывает в Attributes значение MoveTemp(Other.Attributes)
36 Записывает в NumHoles значение Other.NumHoles
37 Записывает в Other.NumHoles значение 0
```

<a id="sym-1465394"></a>

## FMeshElementContainer::operator =

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 41 · function

```
FMeshElementContainer & FMeshElementContainer::operator =(FMeshElementContainer && Other)
```

Границы Ctags · строки 41–51

```
43 Если (this != &Other)
45   Записывает в BitArray значение MoveTemp(Other.BitArray)
46   Записывает в Attributes значение MoveTemp(Other.Attributes)
47   Записывает в NumHoles значение Other.NumHoles
48   Записывает в Other.NumHoles значение 0
50 Возвращает *this
```

<a id="sym-1465395"></a>

## FMeshElementContainer::Reset

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 54 · function

```
void FMeshElementContainer::Reset(const int32 Elements=0)
```

AST · строки 54–59

```
56 Вызывает BitArray.Empty(Elements)
57 Вызывает Attributes.Initialize(0)
58 Записывает в NumHoles значение 0
```

<a id="sym-1465396"></a>

## FMeshElementContainer::Reserve

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 62 · function

```
void FMeshElementContainer::Reserve(const int32 Elements)
```

Передаёт управление BitArray.Reserve с аргументами Elements. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает BitArray.Reserve(Elements)
```

<a id="sym-1465397"></a>

## FMeshElementContainer::Add

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 65 · function

```
int32 FMeshElementContainer::Add()
```

AST · строки 65–82

```
67 Если (NumHoles > 0)
70   Объявляет — const int32 Index = BitArray.FindAndSetFirstZeroBit();
71   Вызывает check(Index != INDEX_NONE)
72   Операция — NumHoles--
73   Возвращает Index
75 Иначе
78   Объявляет — const int32 Index = BitArray.Add(true);
79   Вызывает Attributes.Insert(Index)
80   Возвращает Index
```

<a id="sym-1465398"></a>

## FMeshElementContainer::Insert

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 85 · function

```
void FMeshElementContainer::Insert(const int32 Index)
```

AST · строки 85–107

```
87 Вызывает checkSlow(Index >= 0)
88 Если (Index >= BitArray.Num())
91   Объявляет — const int32 FirstNewIndex = BitArray.Num();
92   Объявляет — const int32 NumNewHoles = Index - FirstNewIndex;
93   Вызывает BitArray.SetNumUninitialized(Index + 1)
94   Вызывает BitArray.SetRange(FirstNewIndex, NumNewHoles, false)
95   Записывает в BitArray[Index] значение true
96   Обновляет NumHoles операцией += с NumNewHoles
97   Вызывает Attributes.Insert(Index)
99 Иначе
103   Вызывает checkSlow(!BitArray[Index])
104   Записывает в BitArray[Index] значение true
105   Операция — NumHoles--
```

<a id="sym-1465399"></a>

## FMeshElementContainer::Remove

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 110 · function

```
void FMeshElementContainer::Remove(const int32 Index)
```

AST · строки 110–117

```
113 Вызывает checkSlow(BitArray[Index])
114 Записывает в BitArray[Index] значение false
115 Операция — NumHoles++
116 Вызывает Attributes.Remove(Index)
```

<a id="sym-1465400"></a>

## FMeshElementContainer::Num

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 120 · function

```
int32 FMeshElementContainer::Num() const
```

AST · строки 120–120

```
120 Возвращает BitArray.Num() - NumHoles
```

<a id="sym-1465401"></a>

## FMeshElementContainer::GetArraySize

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 123 · function

```
int32 FMeshElementContainer::GetArraySize() const
```

Возвращает результат BitArray.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает BitArray.Num()
```

<a id="sym-1465402"></a>

## FMeshElementContainer::GetFirstValidID

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 126 · function

```
int32 FMeshElementContainer::GetFirstValidID() const
```

Возвращает результат BitArray.Find с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает BitArray.Find(true)
```

<a id="sym-1465403"></a>

## FMeshElementContainer::IsValid

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 132 · function

```
bool FMeshElementContainer::IsValid(const int32 Index) const
```

AST · строки 132–135

```
134 Возвращает Index >= 0 && Index < BitArray.Num() && BitArray[Index]
```

<a id="sym-1465404"></a>

## FMeshElementContainer::GetAttributes

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 138 · function

```
FAttributesSetBase & FMeshElementContainer::GetAttributes()
```

Границы Ctags · строки 138–138

```
138 Возвращает Attributes
```

<a id="sym-1465405"></a>

## FMeshElementContainer::GetAttributes

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 139 · function

```
const FAttributesSetBase & FMeshElementContainer::GetAttributes() const
```

Границы Ctags · строки 139–139

```
139 Возвращает Attributes
```

<a id="sym-1465406"></a>

## FMeshElementContainer::Compact

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 142 · prototype

```
void FMeshElementContainer::Compact(TSparseArray<int32> & OutIndexRemap)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464594)

Комментарий исходника

```
Compacts elements and returns a remapping table
```

<a id="sym-1465407"></a>

## FMeshElementContainer::Remap

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 145 · prototype

```
void FMeshElementContainer::Remap(const TSparseArray<int32> & IndexRemap)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464595)

Комментарий исходника

```
Remaps elements according to the passed remapping table
```

<a id="sym-1465408"></a>

## operator <<

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 148 · function

```
FArchive & operator <<(FArchive & Ar,FMeshElementContainer & Container)
```

Границы Ctags · строки 148–155

```
150 Операция — Ar << Container.BitArray
152 Операция — Ar << Container.NumHoles
153 Операция — Ar << Container.Attributes
154 Возвращает Ar
```

<a id="sym-1465409"></a>

## FMeshElementContainer::FElementIDs::FElementIDs

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 170 · function

```
FMeshElementContainer::FElementIDs::FElementIDs(const TBitArray<> & InArray)
```

AST · строки 170–172

```
171 Инициализирует — : Array(InArray)
172 Пустое тело функции.
```

<a id="sym-1465410"></a>

## FMeshElementContainer::FElementIDs::FConstIterator::FConstIterator

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 177 · function

```
FMeshElementContainer::FElementIDs::FConstIterator::FConstIterator(TConstSetBitIterator<> && It)
```

AST · строки 177–179

```
178 Инициализирует — : Iterator(MoveTemp(It))
179 Пустое тело функции.
```

<a id="sym-1465411"></a>

## FMeshElementContainer::FElementIDs::FConstIterator::operator ++

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 181 · function

```
FConstIterator & FMeshElementContainer::FElementIDs::FConstIterator::operator ++()
```

Границы Ctags · строки 181–185

```
183 Операция — ++Iterator
184 Возвращает *this
```

<a id="sym-1465412"></a>

## FMeshElementContainer::FElementIDs::FConstIterator::operator *

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 187 · function

```
int32 FMeshElementContainer::FElementIDs::FConstIterator::operator *() const
```

AST · строки 187–190

```
189 Возвращает Iterator ? Iterator.GetIndex() : INDEX_NONE
```

<a id="sym-1465413"></a>

## FMeshElementContainer::FElementIDs::operator ==

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 192 · function

```
bool FMeshElementContainer::FElementIDs::operator ==(const FConstIterator & Lhs,const FConstIterator & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.Iterator и правого операнда Rhs.Iterator.

AST · строки 192–195

```
194 Возвращает Lhs.Iterator == Rhs.Iterator
```

<a id="sym-1465414"></a>

## FMeshElementContainer::FElementIDs::operator !=

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 197 · function

```
bool FMeshElementContainer::FElementIDs::operator !=(const FConstIterator & Lhs,const FConstIterator & Rhs)
```

Результат определяет оператор != для левого операнда Lhs.Iterator и правого операнда Rhs.Iterator.

AST · строки 197–200

```
199 Возвращает Lhs.Iterator != Rhs.Iterator
```

<a id="sym-1465415"></a>

## FMeshElementContainer::FElementIDs::CreateConstIterator

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 206 · function

```
FConstIterator FMeshElementContainer::FElementIDs::CreateConstIterator() const
```

AST · строки 206–209

```
208 Возвращает FConstIterator(TConstSetBitIterator<>(Array))
```

<a id="sym-1465416"></a>

## FMeshElementContainer::FElementIDs::begin

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 212 · function

```
FConstIterator FMeshElementContainer::FElementIDs::begin() const
```

AST · строки 212–215

```
214 Возвращает FConstIterator(TConstSetBitIterator<>(Array))
```

<a id="sym-1465417"></a>

## FMeshElementContainer::FElementIDs::end

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 217 · function

```
FConstIterator FMeshElementContainer::FElementIDs::end() const
```

AST · строки 217–220

```
219 Возвращает FConstIterator(TConstSetBitIterator<>(Array, Array.Num()))
```

<a id="sym-1465418"></a>

## FMeshElementContainer::GetElementIDs

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 227 · function

```
FElementIDs FMeshElementContainer::GetElementIDs() const
```

Возвращает результат FElementIDs с аргументами BitArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает FElementIDs(BitArray)
```

<a id="sym-1465419"></a>

## TMeshElementContainer::Add

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 249 · function

```
ElementIDType TMeshElementContainer::Add()
```

AST · строки 249–252

```
251 Возвращает ElementIDType(FMeshElementContainer::Add())
```

<a id="sym-1465420"></a>

## TMeshElementContainer::Insert

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 255 · function

```
void TMeshElementContainer::Insert(const ElementIDType Index)
```

AST · строки 255–258

```
257 Вызывает FMeshElementContainer::Insert(Index.GetValue())
```

<a id="sym-1465421"></a>

## TMeshElementContainer::Remove

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 261 · function

```
void TMeshElementContainer::Remove(const ElementIDType Index)
```

AST · строки 261–264

```
263 Вызывает FMeshElementContainer::Remove(Index.GetValue())
```

<a id="sym-1465422"></a>

## TMeshElementContainer::GetFirstValidID

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 267 · function

```
ElementIDType TMeshElementContainer::GetFirstValidID() const
```

AST · строки 267–270

```
269 Возвращает ElementIDType(FMeshElementContainer::GetFirstValidID())
```

<a id="sym-1465423"></a>

## TMeshElementContainer::IsValid

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 273 · function

```
bool TMeshElementContainer::IsValid(const ElementIDType Index) const
```

AST · строки 273–276

```
275 Возвращает FMeshElementContainer::IsValid(Index.GetValue())
```

<a id="sym-1465424"></a>

## TMeshElementContainer::GetAttributes

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 279 · function

```
TAttributesSet<ElementIDType> & TMeshElementContainer::GetAttributes()
```

Границы Ctags · строки 279–279

```
279 Возвращает static_cast<TAttributesSet<ElementIDType>&>(Attributes)
```

<a id="sym-1465425"></a>

## TMeshElementContainer::GetAttributes

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 280 · function

```
const TAttributesSet<ElementIDType> & TMeshElementContainer::GetAttributes() const
```

Границы Ctags · строки 280–280

```
280 Возвращает static_cast<const TAttributesSet<ElementIDType>&>(Attributes)
```

<a id="sym-1465426"></a>

## operator <<

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 283 · function

```
FArchive & operator <<(FArchive & Ar,TMeshElementContainer & Container)
```

Границы Ctags · строки 283–287

```
285 Операция — Ar << static_cast<FMeshElementContainer&>(Container)
286 Возвращает Ar
```

<a id="sym-1465427"></a>

## TMeshElementContainer::TElementIDs::TElementIDs

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 302 · function

```
TMeshElementContainer::TElementIDs::TElementIDs(const TBitArray<> & InArray)
```

AST · строки 302–304

```
303 Инициализирует — : Array(InArray)
304 Пустое тело функции.
```

<a id="sym-1465428"></a>

## TMeshElementContainer::TElementIDs::TConstIterator::TConstIterator

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 309 · function

```
TMeshElementContainer::TElementIDs::TConstIterator::TConstIterator(TConstSetBitIterator<> && It)
```

AST · строки 309–311

```
310 Инициализирует — : Iterator(MoveTemp(It))
311 Пустое тело функции.
```

<a id="sym-1465429"></a>

## TMeshElementContainer::TElementIDs::TConstIterator::operator ++

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 313 · function

```
TConstIterator & TMeshElementContainer::TElementIDs::TConstIterator::operator ++()
```

Границы Ctags · строки 313–317

```
315 Операция — ++Iterator
316 Возвращает *this
```

<a id="sym-1465430"></a>

## TMeshElementContainer::TElementIDs::TConstIterator::operator *

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 319 · function

```
ElementIDType TMeshElementContainer::TElementIDs::TConstIterator::operator *() const
```

AST · строки 319–322

```
321 Возвращает ElementIDType{Iterator ? Iterator.GetIndex() : INDEX_NONE}
```

<a id="sym-1465431"></a>

## TMeshElementContainer::TElementIDs::operator ==

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 324 · function

```
bool TMeshElementContainer::TElementIDs::operator ==(const TConstIterator & Lhs,const TConstIterator & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.Iterator и правого операнда Rhs.Iterator.

AST · строки 324–327

```
326 Возвращает Lhs.Iterator == Rhs.Iterator
```

<a id="sym-1465432"></a>

## TMeshElementContainer::TElementIDs::operator !=

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 329 · function

```
bool TMeshElementContainer::TElementIDs::operator !=(const TConstIterator & Lhs,const TConstIterator & Rhs)
```

Результат определяет оператор != для левого операнда Lhs.Iterator и правого операнда Rhs.Iterator.

AST · строки 329–332

```
331 Возвращает Lhs.Iterator != Rhs.Iterator
```

<a id="sym-1465433"></a>

## TMeshElementContainer::TElementIDs::CreateConstIterator

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 338 · function

```
TConstIterator TMeshElementContainer::TElementIDs::CreateConstIterator() const
```

AST · строки 338–341

```
340 Возвращает TConstIterator(TConstSetBitIterator<>(Array))
```

<a id="sym-1465434"></a>

## TMeshElementContainer::TElementIDs::begin

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 344 · function

```
TConstIterator TMeshElementContainer::TElementIDs::begin() const
```

AST · строки 344–347

```
346 Возвращает TConstIterator(TConstSetBitIterator<>(Array))
```

<a id="sym-1465435"></a>

## TMeshElementContainer::TElementIDs::end

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 349 · function

```
TConstIterator TMeshElementContainer::TElementIDs::end() const
```

AST · строки 349–352

```
351 Возвращает TConstIterator(TConstSetBitIterator<>(Array, Array.Num()))
```

<a id="sym-1465436"></a>

## TMeshElementContainer::GetElementIDs

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 359 · function

```
TElementIDs TMeshElementContainer::GetElementIDs() const
```

Возвращает результат TElementIDs с аргументами BitArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–359

```
359 Возвращает TElementIDs(BitArray)
```

<a id="sym-1465437"></a>

## FMeshElementChannels::FMeshElementChannels

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 370 · function

```
FMeshElementChannels::FMeshElementChannels(const int32 NumberOfIndices=1)
```

Передаёт управление Channels.SetNum с аргументами NumberOfIndices. Сам вызов записан как отдельная инструкция.

AST · строки 370–373

```
372 Вызывает Channels.SetNum(NumberOfIndices)
```

<a id="sym-1465438"></a>

## FMeshElementChannels::Get

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 376 · function

```
const FMeshElementContainer & FMeshElementChannels::Get(const int32 Index=0) const
```

Возвращает результат индексирования Channels значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Channels.

Границы Ctags · строки 376–376

```
376 Возвращает Channels[Index]
```

<a id="sym-1465439"></a>

## FMeshElementChannels::operator []

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 377 · function

```
const FMeshElementContainer & FMeshElementChannels::operator [](const int32 Index) const
```

Возвращает результат индексирования Channels значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Channels.

Границы Ctags · строки 377–377

```
377 Возвращает Channels[Index]
```

<a id="sym-1465440"></a>

## FMeshElementChannels::operator *

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 378 · function

```
const FMeshElementContainer & FMeshElementChannels::operator *() const
```

Возвращает результат индексирования Channels значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Channels.

Границы Ctags · строки 378–378

```
378 Возвращает Channels[0]
```

<a id="sym-1465441"></a>

## FMeshElementChannels::operator ->

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 379 · function

```
const FMeshElementContainer * FMeshElementChannels::operator ->() const
```

AST · строки 379–379

```
379 Возвращает &Channels[0]
```

<a id="sym-1465442"></a>

## FMeshElementChannels::Get

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 380 · function

```
FMeshElementContainer & FMeshElementChannels::Get(const int32 Index=0)
```

Возвращает результат индексирования Channels значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Channels.

Границы Ctags · строки 380–380

```
380 Возвращает Channels[Index]
```

<a id="sym-1465443"></a>

## FMeshElementChannels::operator []

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 381 · function

```
FMeshElementContainer & FMeshElementChannels::operator [](const int32 Index)
```

Возвращает результат индексирования Channels значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Channels.

Границы Ctags · строки 381–381

```
381 Возвращает Channels[Index]
```

<a id="sym-1465444"></a>

## FMeshElementChannels::operator *

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 382 · function

```
FMeshElementContainer & FMeshElementChannels::operator *()
```

Возвращает результат индексирования Channels значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Channels.

Границы Ctags · строки 382–382

```
382 Возвращает Channels[0]
```

<a id="sym-1465445"></a>

## FMeshElementChannels::operator ->

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 383 · function

```
FMeshElementContainer * FMeshElementChannels::operator ->()
```

AST · строки 383–383

```
383 Возвращает &Channels[0]
```

<a id="sym-1465446"></a>

## FMeshElementChannels::SetNumChannels

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 386 · function

```
void FMeshElementChannels::SetNumChannels(const int32 NumIndices)
```

Передаёт управление Channels.SetNum с аргументами NumIndices. Сам вызов записан как отдельная инструкция.

AST · строки 386–386

```
386 Вызывает Channels.SetNum(NumIndices)
```

<a id="sym-1465447"></a>

## FMeshElementChannels::GetNumChannels

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 389 · function

```
int32 FMeshElementChannels::GetNumChannels() const
```

Возвращает результат Channels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–389

```
389 Возвращает Channels.Num()
```

<a id="sym-1465448"></a>

## FMeshElementChannels::Reset

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 392 · function

```
void FMeshElementChannels::Reset()
```

AST · строки 392–398

```
394 Перебор — for (FMeshElementContainer& Channel : Channels)
396   Вызывает Channel.Reset()
```

<a id="sym-1465449"></a>

## FMeshElementChannels::IsEmpty

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 401 · function

```
bool FMeshElementChannels::IsEmpty() const
```

AST · строки 401–409

```
403 Перебор — for (const FMeshElementContainer& Channel : Channels)
405   Если (Channel.GetArraySize() != 0)
405     Возвращает false
408 Возвращает true
```

<a id="sym-1465450"></a>

## operator <<

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 412 · function

```
FArchive & operator <<(FArchive & Ar,FMeshElementChannels & ElementType)
```

Границы Ctags · строки 412–416

```
414 Операция — Ar << ElementType.Channels
415 Возвращает Ar
```

<a id="sym-1465451"></a>

## FMeshElementTypeWrapper::FMeshElementTypeWrapper

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 432 · function

```
FMeshElementTypeWrapper::FMeshElementTypeWrapper(const int32 NumberOfChannels=1)
```

AST · строки 432–436

```
434 Вызывает check(NumberOfChannels > 0)
435 Записывает в Ptr значение MakeUnique<FMeshElementChannels>(NumberOfChannels)
```

<a id="sym-1465452"></a>

## FMeshElementTypeWrapper::FMeshElementTypeWrapper

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 439 · function

```
FMeshElementTypeWrapper::FMeshElementTypeWrapper(const FMeshElementTypeWrapper & Other)
```

AST · строки 439–443

```
441 Вызывает check(Other.Ptr.IsValid())
442 Записывает в Ptr значение MakeUnique<FMeshElementChannels>(*Other.Ptr)
```

<a id="sym-1465453"></a>

## FMeshElementTypeWrapper::operator =

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 446 · function

```
FMeshElementTypeWrapper & FMeshElementTypeWrapper::operator =(const FMeshElementTypeWrapper & Other)
```

Границы Ctags · строки 446–451

```
448 Объявляет — FMeshElementTypeWrapper Temp(Other);
449 Вызывает Swap(*this, Temp)
450 Возвращает *this
```

<a id="sym-1465454"></a>

## FMeshElementTypeWrapper::FMeshElementTypeWrapper

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 454 · prototype

```
FMeshElementTypeWrapper::FMeshElementTypeWrapper(FMeshElementTypeWrapper &&)
```

Явное объявление · строки 454–454

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1465455"></a>

## FMeshElementTypeWrapper::operator =

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 457 · prototype

```
FMeshElementTypeWrapper & FMeshElementTypeWrapper::operator =(FMeshElementTypeWrapper &&)
```

Явное объявление · строки 457–457

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1465456"></a>

## FMeshElementTypeWrapper::Get

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 460 · function

```
const FMeshElementChannels * FMeshElementTypeWrapper::Get() const
```

Возвращает результат Ptr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–460

```
460 Возвращает Ptr.Get()
```

<a id="sym-1465457"></a>

## FMeshElementTypeWrapper::operator ->

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 461 · function

```
const FMeshElementChannels * FMeshElementTypeWrapper::operator ->() const
```

Возвращает результат Ptr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–461

```
461 Возвращает Ptr.Get()
```

<a id="sym-1465458"></a>

## FMeshElementTypeWrapper::operator *

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 462 · function

```
const FMeshElementChannels & FMeshElementTypeWrapper::operator *() const
```

Границы Ctags · строки 462–462

```
462 Возвращает *Ptr
```

<a id="sym-1465459"></a>

## FMeshElementTypeWrapper::Get

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 463 · function

```
FMeshElementChannels * FMeshElementTypeWrapper::Get()
```

Возвращает результат Ptr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–463

```
463 Возвращает Ptr.Get()
```

<a id="sym-1465460"></a>

## FMeshElementTypeWrapper::operator ->

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 464 · function

```
FMeshElementChannels * FMeshElementTypeWrapper::operator ->()
```

Возвращает результат Ptr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–464

```
464 Возвращает Ptr.Get()
```

<a id="sym-1465461"></a>

## FMeshElementTypeWrapper::operator *

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 465 · function

```
FMeshElementChannels & FMeshElementTypeWrapper::operator *()
```

Границы Ctags · строки 465–465

```
465 Возвращает *Ptr
```

<a id="sym-1465462"></a>

## operator <<

Source/Runtime/MeshDescription/Public/MeshElementContainer.h, строка 468 · function

```
FArchive & operator <<(FArchive & Ar,FMeshElementTypeWrapper & Wrapper)
```

Границы Ctags · строки 468–472

```
470 Операция — Ar << *Wrapper.Ptr
471 Возвращает Ar
```

<a id="sym-1465463"></a>

## FMeshElementIndexer::FMeshElementIndexer

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 50 · prototype

```
FMeshElementIndexer::FMeshElementIndexer()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1465464"></a>

## FMeshElementIndexer::FMeshElementIndexer

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 51 · prototype

```
FMeshElementIndexer::FMeshElementIndexer(const FMeshElementChannels * Key,const FMeshElementChannels * Referencer,FName AttributeName,int32 ReferencerChannelIndex=0)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464596)

<a id="sym-1465465"></a>

## FMeshElementIndexer::FMeshElementIndexer

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 54 · prototype

```
FMeshElementIndexer::FMeshElementIndexer(const FMeshElementIndexer &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1465466"></a>

## FMeshElementIndexer::operator =

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 55 · prototype

```
FMeshElementIndexer & FMeshElementIndexer::operator =(const FMeshElementIndexer &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1465467"></a>

## FMeshElementIndexer::FMeshElementIndexer

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 58 · prototype

```
FMeshElementIndexer::FMeshElementIndexer(FMeshElementIndexer &&)
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1465468"></a>

## FMeshElementIndexer::operator =

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 59 · prototype

```
FMeshElementIndexer & FMeshElementIndexer::operator =(FMeshElementIndexer &&)
```

Явное объявление · строки 59–59

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1465469"></a>

## FMeshElementIndexer::Set

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 64 · prototype

```
void FMeshElementIndexer::Set(const FMeshElementChannels * Key,const FMeshElementChannels * Referencer,FName AttributeName,int32 ReferencerChannelIndex=0)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464597)

Комментарий исходника

```
Set the parameters of this mesh element indexer
```

<a id="sym-1465470"></a>

## FMeshElementIndexer::SetInitialNumReferences

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 69 · function

```
void FMeshElementIndexer::SetInitialNumReferences(int InInitialSize)
```

Выполняет присваивание InitialSize из InInitialSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в InitialSize значение InInitialSize
```

<a id="sym-1465471"></a>

## FMeshElementIndexer::SetChunkSize

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 75 · function

```
void FMeshElementIndexer::SetChunkSize(int InChunkSize)
```

AST · строки 75–79

```
77 Записывает в ChunkBits значение FMath::CeilLogTwo(InChunkSize)
78 Записывает в ChunkMask значение (1U << ChunkBits) - 1
```

<a id="sym-1465472"></a>

## FMeshElementIndexer::SetUnchunked

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 85 · function

```
void FMeshElementIndexer::SetUnchunked()
```

AST · строки 85–90

```
87 Вызывает SetChunkSize(1)
88 Вызывает check(ChunkBits == 0)
89 Вызывает check(ChunkMask == 0)
```

<a id="sym-1465473"></a>

## FMeshElementIndexer::Reset

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 95 · prototype

```
void FMeshElementIndexer::Reset()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464598)

Комментарий исходника

```
Resets the indexer
```

<a id="sym-1465474"></a>

## FMeshElementIndexer::Find

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 101 · function

```
TArrayView<const int32> FMeshElementIndexer::Find(int32 KeyIndex,int32 KeyChannelIndex=0)
```

AST · строки 101–114

```
103 Вызывает check(!bSuspended)
104 Вызывает ConditionalBuild(KeyIndex, KeyChannelIndex)
105 Объявляет — int32 Chunk = GetChunkForKey(KeyIndex);
106 Объявляет — int32 ChunkElement = GetChunkElementForKey(KeyIndex);
108 Вызывает check(KeyChannelIndex < PerChannelIndices.Num())
109 Если (PerChannelIndices[KeyChannelIndex].Chunks.Num() == 0)
111   Возвращает TArrayView<const int32>()
113 Возвращает PerChannelIndices[KeyChannelIndex].Chunks[Chunk].Get(ChunkElement)
```

<a id="sym-1465475"></a>

## FMeshElementIndexer::Find

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 118 · function

```
TArrayView<const ElementIDType> FMeshElementIndexer::Find(int32 KeyIndex,int32 KeyChannelIndex=0)
```

AST · строки 118–132

```
120 Вызывает check(!bSuspended)
121 Вызывает check(KeyIndex != INDEX_NONE)
122 Вызывает ConditionalBuild(KeyIndex, KeyChannelIndex)
123 Объявляет — int32 Chunk = GetChunkForKey(KeyIndex);
124 Объявляет — int32 ChunkElement = GetChunkElementForKey(KeyIndex);
127 Если (Chunk >= PerChannelIndices[KeyChannelIndex].Chunks.Num())
129   Возвращает TArrayView<const ElementIDType>()
131 Возвращает PerChannelIndices[KeyChannelIndex].Chunks[Chunk].Get<ElementIDType>(ChunkElement)
```

<a id="sym-1465476"></a>

## FMeshElementIndexer::RemoveKey

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 138 · prototype

```
void FMeshElementIndexer::RemoveKey(int32 KeyIndex,int32 KeyChannelIndex=0)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464600)

Комментарий исходника

```
Remove the specified key from the indexer
```

<a id="sym-1465477"></a>

## FMeshElementIndexer::RemoveReferenceFromKey

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 144 · prototype

```
void FMeshElementIndexer::RemoveReferenceFromKey(int32 KeyIndex,int32 ReferenceIndex,int32 KeyChannelIndex=0)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464601)

Комментарий исходника

```
Remove reference from key.
This will take immediate effect.
```

<a id="sym-1465478"></a>

## FMeshElementIndexer::AddReferenceToKey

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 151 · prototype

```
void FMeshElementIndexer::AddReferenceToKey(int32 KeyIndex,int32 ReferenceIndex,int32 KeyChannelIndex=0)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464602)

Комментарий исходника

```
Add a reference to a key.
This will be queued and take effect in batch when an affected key is looked up.
This is preferable to regenerating the index entirely.
```

<a id="sym-1465479"></a>

## FMeshElementIndexer::Suspend

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 156 · function

```
void FMeshElementIndexer::Suspend()
```

Выполняет присваивание bSuspended из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–156

```
156 Записывает в bSuspended значение true
```

<a id="sym-1465480"></a>

## FMeshElementIndexer::Resume

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 161 · function

```
void FMeshElementIndexer::Resume()
```

AST · строки 161–165

```
163 Записывает в bSuspended значение false
164 Записывает в bEverythingStale значение true
```

<a id="sym-1465481"></a>

## FMeshElementIndexer::ForceRebuild

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 170 · prototype

```
void FMeshElementIndexer::ForceRebuild()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464599)

Комментарий исходника

```
Force the indexer to be completely rebuilt.
```

<a id="sym-1465482"></a>

## FMeshElementIndexer::Build

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 175 · prototype

```
void FMeshElementIndexer::Build()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464605)

Комментарий исходника

```
Build any stale indices
```

<a id="sym-1465483"></a>

## FMeshElementIndexer::UpdatePerChannelIndices

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 179 · prototype

```
void FMeshElementIndexer::UpdatePerChannelIndices()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464604)

Комментарий исходника

```
Ensure that the right number of per channel indices are allocated
```

<a id="sym-1465484"></a>

## FMeshElementIndexer::BuildIndex

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 182 · prototype

```
void FMeshElementIndexer::BuildIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464607)

Комментарий исходника

```
Incrementally builds the index based on the lists of stale keys and referencers
```

<a id="sym-1465485"></a>

## FMeshElementIndexer::RebuildIndex

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 185 · prototype

```
void FMeshElementIndexer::RebuildIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464606)

Комментарий исходника

```
Does a full rebuild of the index from scratch, directly from referencing attributes
```

<a id="sym-1465486"></a>

## FMeshElementIndexer::ConditionalBuild

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 188 · prototype

```
void FMeshElementIndexer::ConditionalBuild(int32 KeyIndex,int32 KeyChannelIndex)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464603)

Комментарий исходника

```
Performs an incremental build if the specified key is stale
```

<a id="sym-1465487"></a>

## FMeshElementIndexer::AddUnchunked

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 191 · prototype

```
void FMeshElementIndexer::AddUnchunked(int32 KeyIndex,int32 ReferenceIndex,int32 KeyChannelIndex=0)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464608)

Комментарий исходника

```
Add a reference to a key in unchunked mode
```

<a id="sym-1465488"></a>

## FMeshElementIndexer::GetChunkForKey

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 194 · function

```
int32 FMeshElementIndexer::GetChunkForKey(int32 ElementIndex) const
```

AST · строки 194–198

```
196 Вызывает checkSlow(ElementIndex != INDEX_NONE)
197 Возвращает ElementIndex >> ChunkBits
```

<a id="sym-1465489"></a>

## FMeshElementIndexer::GetChunkElementForKey

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 201 · function

```
int32 FMeshElementIndexer::GetChunkElementForKey(int32 ElementIndex) const
```

AST · строки 201–205

```
203 Вызывает checkSlow(ElementIndex != INDEX_NONE)
204 Возвращает ElementIndex & ChunkMask
```

<a id="sym-1465490"></a>

## FMeshElementIndexer::GetChunkSize

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 208 · function

```
int32 FMeshElementIndexer::GetChunkSize() const
```

AST · строки 208–208

```
208 Возвращает (1 << ChunkBits)
```

<a id="sym-1465491"></a>

## FMeshElementIndexer::GetNumChunksForKeys

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 211 · function

```
int32 FMeshElementIndexer::GetNumChunksForKeys(int32 NumElements) const
```

AST · строки 211–211

```
211 Возвращает (NumElements + ChunkMask) >> ChunkBits
```

<a id="sym-1465492"></a>

## FMeshElementIndexer::FChunk::FChunk

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 223 · function

```
FMeshElementIndexer::FChunk::FChunk(int32 InitialSize,int32 ChunkSize)
```

AST · строки 223–246

```
226 Вызывает Data.SetNumUninitialized(ChunkSize * InitialSize, EAllowShrinking::No)
229 Вызывает StartIndex.SetNumUninitialized(ChunkSize)
230 Вызывает Count.SetNumUninitialized(ChunkSize)
231 Вызывает MaxCount.SetNumUninitialized(ChunkSize)
233 Объявляет — int32 N = 0;
234 Цикл — for (int I = 0; I < ChunkSize; I++)
236   Записывает в StartIndex[I] значение N
237   Обновляет N операцией += с InitialSize
240 Цикл — for (int I = 0; I < ChunkSize; I++)
242   Записывает в MaxCount[I] значение InitialSize
245 Вызывает FMemory::Memzero(Count.GetData(), sizeof(int32) * ChunkSize)
```

<a id="sym-1465493"></a>

## FMeshElementIndexer::FChunk::Add

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 249 · prototype

```
bool FMeshElementIndexer::FChunk::Add(int32 Index,int32 Value)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464609)

Комментарий исходника

```
Add a value to the chunk at the given index
```

<a id="sym-1465494"></a>

## FMeshElementIndexer::FChunk::AddUnsorted

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 252 · prototype

```
bool FMeshElementIndexer::FChunk::AddUnsorted(int32 Index,int32 Value)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464610)

Комментарий исходника

```
Add a value to the chunk at the given index, without inserting it in sorted order
```

<a id="sym-1465495"></a>

## FMeshElementIndexer::FChunk::Remove

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 255 · prototype

```
bool FMeshElementIndexer::FChunk::Remove(int32 Index,int32 Value)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464612)

Комментарий исходника

```
Remove a value from the chunk at the given index
```

<a id="sym-1465496"></a>

## FMeshElementIndexer::FChunk::Contains

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 258 · prototype

```
bool FMeshElementIndexer::FChunk::Contains(int32 Index,int32 Value) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464613)

Комментарий исходника

```
Determine whether a value exists at the given index
```

<a id="sym-1465497"></a>

## FMeshElementIndexer::FChunk::Sort

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 261 · prototype

```
void FMeshElementIndexer::FChunk::Sort(int32 Index)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464611)

Комментарий исходника

```
Sort values at the given index
```

<a id="sym-1465498"></a>

## FMeshElementIndexer::FChunk::Get

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 264 · function

```
TArrayView<const int32> FMeshElementIndexer::FChunk::Get(int32 Index) const
```

AST · строки 264–269

```
267 Объявляет — const int32* Ptr = Data.GetData() + StartIndex[Index];
268 Возвращает TArrayView<const int32>(Ptr, Count[Index])
```

<a id="sym-1465499"></a>

## FMeshElementIndexer::FChunk::Get

Source/Runtime/MeshDescription/Public/MeshElementIndexer.h, строка 272 · function

```
TArrayView<const ElementIDType> FMeshElementIndexer::FChunk::Get(int32 Index) const
```

AST · строки 272–278

```
275 Операция — static_assert(sizeof(ElementIDType) == sizeof(int32), "ElementIDType must be 32 bits long");
276 Объявляет — const ElementIDType* Ptr = reinterpret_cast<const ElementIDType*>(Data.GetData()) + StartIndex[Index];
277 Возвращает TArrayView<const ElementIDType>(Ptr, Count[Index])
```

<a id="sym-1465500"></a>

## FElementIDRemappings::GetRemappedVertexID

Source/Runtime/MeshDescription/Public/MeshElementRemappings.h, строка 21 · function

```
FVertexID FElementIDRemappings::GetRemappedVertexID(FVertexID VertexID) const
```

AST · строки 21–25

```
23 Вызывает checkSlow( NewVertexIndexLookup.IsAllocated( VertexID.GetValue() ) )
24 Возвращает FVertexID( NewVertexIndexLookup[ VertexID.GetValue() ] )
```

<a id="sym-1465501"></a>

## FElementIDRemappings::GetRemappedVertexInstanceID

Source/Runtime/MeshDescription/Public/MeshElementRemappings.h, строка 27 · function

```
FVertexInstanceID FElementIDRemappings::GetRemappedVertexInstanceID(FVertexInstanceID VertexInstanceID) const
```

AST · строки 27–31

```
29 Вызывает checkSlow( NewVertexInstanceIndexLookup.IsAllocated( VertexInstanceID.GetValue() ) )
30 Возвращает FVertexInstanceID( NewVertexInstanceIndexLookup[ VertexInstanceID.GetValue() ] )
```

<a id="sym-1465502"></a>

## FElementIDRemappings::GetRemappedEdgeID

Source/Runtime/MeshDescription/Public/MeshElementRemappings.h, строка 33 · function

```
FEdgeID FElementIDRemappings::GetRemappedEdgeID(FEdgeID EdgeID) const
```

AST · строки 33–37

```
35 Вызывает checkSlow( NewEdgeIndexLookup.IsAllocated( EdgeID.GetValue() ) )
36 Возвращает FEdgeID( NewEdgeIndexLookup[ EdgeID.GetValue() ] )
```

<a id="sym-1465503"></a>

## FElementIDRemappings::GetRemappedUVID

Source/Runtime/MeshDescription/Public/MeshElementRemappings.h, строка 39 · function

```
FUVID FElementIDRemappings::GetRemappedUVID(FUVID UVID) const
```

AST · строки 39–43

```
41 Вызывает checkSlow( NewUVIndexLookup.IsAllocated( UVID.GetValue() ) )
42 Возвращает FUVID( NewUVIndexLookup[ UVID.GetValue() ] )
```

<a id="sym-1465504"></a>

## FElementIDRemappings::GetRemappedTriangleID

Source/Runtime/MeshDescription/Public/MeshElementRemappings.h, строка 45 · function

```
FTriangleID FElementIDRemappings::GetRemappedTriangleID(FTriangleID TriangleID) const
```

AST · строки 45–49

```
47 Вызывает checkSlow( NewTriangleIndexLookup.IsAllocated( TriangleID.GetValue() ) )
48 Возвращает FTriangleID( NewTriangleIndexLookup[ TriangleID.GetValue() ] )
```

<a id="sym-1465505"></a>

## FElementIDRemappings::GetRemappedPolygonID

Source/Runtime/MeshDescription/Public/MeshElementRemappings.h, строка 51 · function

```
FPolygonID FElementIDRemappings::GetRemappedPolygonID(FPolygonID PolygonID) const
```

AST · строки 51–55

```
53 Вызывает checkSlow( NewPolygonIndexLookup.IsAllocated( PolygonID.GetValue() ) )
54 Возвращает FPolygonID( NewPolygonIndexLookup[ PolygonID.GetValue() ] )
```

<a id="sym-1465506"></a>

## FElementIDRemappings::GetRemappedPolygonGroupID

Source/Runtime/MeshDescription/Public/MeshElementRemappings.h, строка 57 · function

```
FPolygonGroupID FElementIDRemappings::GetRemappedPolygonGroupID(FPolygonGroupID PolygonGroupID) const
```

AST · строки 57–61

```
59 Вызывает checkSlow( NewPolygonGroupIndexLookup.IsAllocated( PolygonGroupID.GetValue() ) )
60 Возвращает FPolygonGroupID( NewPolygonGroupIndexLookup[ PolygonGroupID.GetValue() ] )
```

<a id="sym-1465507"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMeshDescription,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1465508"></a>

## FElementID::FElementID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 25 · function

```
FElementID::FElementID()
```

AST · строки 25–28

```
26 Инициализирует — : IDValue(INDEX_NONE)
27 Пустое тело функции.
```

<a id="sym-1465509"></a>

## FElementID::FElementID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 30 · function

```
FElementID::FElementID(const int32 InitIDValue)
```

AST · строки 30–33

```
31 Инициализирует — : IDValue( InitIDValue )
32 Пустое тело функции.
```

<a id="sym-1465510"></a>

## FElementID::GetValue

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 35 · function

```
int32 FElementID::GetValue() const
```

AST · строки 35–38

```
37 Возвращает IDValue
```

<a id="sym-1465511"></a>

## FElementID::operator int32

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 40 · function

```
FElementID::operator int32() const
```

Границы Ctags · строки 40–43

```
42 Возвращает IDValue
```

<a id="sym-1465512"></a>

## FElementID::operator ==

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 45 · function

```
bool FElementID::operator ==(const FElementID & Other) const
```

Результат определяет оператор == для левого операнда IDValue и правого операнда Other.IDValue.

AST · строки 45–48

```
47 Возвращает IDValue == Other.IDValue
```

<a id="sym-1465513"></a>

## FElementID::operator ==

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 50 · function

```
bool FElementID::operator ==(const int32 Other) const
```

Результат определяет оператор == для левого операнда IDValue и правого операнда Other.

AST · строки 50–53

```
52 Возвращает IDValue == Other
```

<a id="sym-1465514"></a>

## FElementID::operator !=

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 55 · function

```
bool FElementID::operator !=(const FElementID & Other) const
```

Результат определяет оператор != для левого операнда IDValue и правого операнда Other.IDValue.

AST · строки 55–58

```
57 Возвращает IDValue != Other.IDValue
```

<a id="sym-1465515"></a>

## FElementID::operator !=

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 60 · function

```
bool FElementID::operator !=(const int32 Other) const
```

Результат определяет оператор != для левого операнда IDValue и правого операнда Other.

AST · строки 60–63

```
62 Возвращает IDValue != Other
```

<a id="sym-1465516"></a>

## FElementID::ToString

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 65 · function

```
FString FElementID::ToString() const
```

AST · строки 65–68

```
67 Возвращает ( IDValue == INDEX_NONE ) ? TEXT( "Invalid" ) : FString::Printf( TEXT( "%d" ), IDValue )
```

<a id="sym-1465517"></a>

## operator <<

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 70 · function

```
FArchive & operator <<(FArchive & Ar,FElementID & Element)
```

Границы Ctags · строки 70–74

```
72 Операция — Ar << Element.IDValue
73 Возвращает Ar
```

<a id="sym-1465518"></a>

## FVertexID::FVertexID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 93 · function

```
FVertexID::FVertexID()
```

AST · строки 93–95

```
94 Пустое тело функции.
```

<a id="sym-1465519"></a>

## FVertexID::FVertexID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 97 · function

```
FVertexID::FVertexID(const FElementID InitElementID)
```

AST · строки 97–100

```
98 Инициализирует — : FElementID( InitElementID.GetValue() )
99 Пустое тело функции.
```

<a id="sym-1465520"></a>

## FVertexID::FVertexID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 102 · function

```
FVertexID::FVertexID(const int32 InitIDValue)
```

AST · строки 102–105

```
103 Инициализирует — : FElementID( InitIDValue )
104 Пустое тело функции.
```

<a id="sym-1465521"></a>

## GetTypeHash

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 107 · function

```
uint32 GetTypeHash(const FVertexID & Other)
```

Возвращает результат GetTypeHash с аргументами  Other.IDValue . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает GetTypeHash( Other.IDValue )
```

<a id="sym-1465522"></a>

## FVertexInstanceID::FVertexInstanceID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 123 · function

```
FVertexInstanceID::FVertexInstanceID()
```

AST · строки 123–125

```
124 Пустое тело функции.
```

<a id="sym-1465523"></a>

## FVertexInstanceID::FVertexInstanceID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 127 · function

```
FVertexInstanceID::FVertexInstanceID(const FElementID InitElementID)
```

AST · строки 127–130

```
128 Инициализирует — : FElementID( InitElementID.GetValue() )
129 Пустое тело функции.
```

<a id="sym-1465524"></a>

## FVertexInstanceID::FVertexInstanceID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 132 · function

```
FVertexInstanceID::FVertexInstanceID(const int32 InitIDValue)
```

AST · строки 132–135

```
133 Инициализирует — : FElementID( InitIDValue )
134 Пустое тело функции.
```

<a id="sym-1465525"></a>

## GetTypeHash

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 137 · function

```
uint32 GetTypeHash(const FVertexInstanceID & Other)
```

Возвращает результат GetTypeHash с аргументами  Other.IDValue . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает GetTypeHash( Other.IDValue )
```

<a id="sym-1465526"></a>

## FEdgeID::FEdgeID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 153 · function

```
FEdgeID::FEdgeID()
```

AST · строки 153–155

```
154 Пустое тело функции.
```

<a id="sym-1465527"></a>

## FEdgeID::FEdgeID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 157 · function

```
FEdgeID::FEdgeID(const FElementID InitElementID)
```

AST · строки 157–160

```
158 Инициализирует — : FElementID( InitElementID.GetValue() )
159 Пустое тело функции.
```

<a id="sym-1465528"></a>

## FEdgeID::FEdgeID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 162 · function

```
FEdgeID::FEdgeID(const int32 InitIDValue)
```

AST · строки 162–165

```
163 Инициализирует — : FElementID( InitIDValue )
164 Пустое тело функции.
```

<a id="sym-1465529"></a>

## GetTypeHash

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 167 · function

```
uint32 GetTypeHash(const FEdgeID & Other)
```

Возвращает результат GetTypeHash с аргументами  Other.IDValue . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает GetTypeHash( Other.IDValue )
```

<a id="sym-1465530"></a>

## FUVID::FUVID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 183 · function

```
FUVID::FUVID()
```

AST · строки 183–185

```
184 Пустое тело функции.
```

<a id="sym-1465531"></a>

## FUVID::FUVID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 187 · function

```
FUVID::FUVID(const FElementID InitElementID)
```

AST · строки 187–190

```
188 Инициализирует — : FElementID( InitElementID.GetValue() )
189 Пустое тело функции.
```

<a id="sym-1465532"></a>

## FUVID::FUVID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 192 · function

```
FUVID::FUVID(const int32 InitIDValue)
```

AST · строки 192–195

```
193 Инициализирует — : FElementID( InitIDValue )
194 Пустое тело функции.
```

<a id="sym-1465533"></a>

## GetTypeHash

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 197 · function

```
uint32 GetTypeHash(const FUVID & Other)
```

Возвращает результат GetTypeHash с аргументами  Other.IDValue . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает GetTypeHash( Other.IDValue )
```

<a id="sym-1465534"></a>

## FTriangleID::FTriangleID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 209 · function

```
FTriangleID::FTriangleID()
```

AST · строки 209–211

```
210 Пустое тело функции.
```

<a id="sym-1465535"></a>

## FTriangleID::FTriangleID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 213 · function

```
FTriangleID::FTriangleID(const FElementID InitElementID)
```

AST · строки 213–216

```
214 Инициализирует — : FElementID(InitElementID.GetValue())
215 Пустое тело функции.
```

<a id="sym-1465536"></a>

## FTriangleID::FTriangleID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 218 · function

```
FTriangleID::FTriangleID(const int32 InitIDValue)
```

AST · строки 218–221

```
219 Инициализирует — : FElementID( InitIDValue )
220 Пустое тело функции.
```

<a id="sym-1465537"></a>

## GetTypeHash

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 223 · function

```
uint32 GetTypeHash(const FTriangleID & Other)
```

Возвращает результат GetTypeHash с аргументами Other.IDValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает GetTypeHash(Other.IDValue)
```

<a id="sym-1465538"></a>

## FPolygonGroupID::FPolygonGroupID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 239 · function

```
FPolygonGroupID::FPolygonGroupID()
```

AST · строки 239–241

```
240 Пустое тело функции.
```

<a id="sym-1465539"></a>

## FPolygonGroupID::FPolygonGroupID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 243 · function

```
FPolygonGroupID::FPolygonGroupID(const FElementID InitElementID)
```

AST · строки 243–246

```
244 Инициализирует — : FElementID( InitElementID.GetValue() )
245 Пустое тело функции.
```

<a id="sym-1465540"></a>

## FPolygonGroupID::FPolygonGroupID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 248 · function

```
FPolygonGroupID::FPolygonGroupID(const int32 InitIDValue)
```

AST · строки 248–251

```
249 Инициализирует — : FElementID( InitIDValue )
250 Пустое тело функции.
```

<a id="sym-1465541"></a>

## GetTypeHash

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 253 · function

```
uint32 GetTypeHash(const FPolygonGroupID & Other)
```

Возвращает результат GetTypeHash с аргументами  Other.IDValue . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает GetTypeHash( Other.IDValue )
```

<a id="sym-1465542"></a>

## FPolygonID::FPolygonID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 269 · function

```
FPolygonID::FPolygonID()
```

AST · строки 269–271

```
270 Пустое тело функции.
```

<a id="sym-1465543"></a>

## FPolygonID::FPolygonID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 273 · function

```
FPolygonID::FPolygonID(const FElementID InitElementID)
```

AST · строки 273–276

```
274 Инициализирует — : FElementID( InitElementID.GetValue() )
275 Пустое тело функции.
```

<a id="sym-1465544"></a>

## FPolygonID::FPolygonID

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 278 · function

```
FPolygonID::FPolygonID(const int32 InitIDValue)
```

AST · строки 278–281

```
279 Инициализирует — : FElementID( InitIDValue )
280 Пустое тело функции.
```

<a id="sym-1465545"></a>

## GetTypeHash

Source/Runtime/MeshDescription/Public/MeshTypes.h, строка 283 · function

```
uint32 GetTypeHash(const FPolygonID & Other)
```

Возвращает результат GetTypeHash с аргументами  Other.IDValue . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает GetTypeHash( Other.IDValue )
```

<a id="sym-1465546"></a>

## FAllocator2D::FAllocator2D

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 8 · function

```
FAllocator2D::FAllocator2D(FAllocator2D::EMode InMode,uint32 InWidth,uint32 InHeight,ELightmapUVVersion InLayoutVersion)
```

AST · строки 8–40

```
9 Инициализирует — : Mode( InMode ) , Width( InWidth ) , Height( InHeight ) , Pitch( ( InWidth + 63 ) / 64 ) , LayoutVersion(InLayoutVersion) , RasterWidth(0) , RasterHeight(0)
17 Вызывает check(Width <= MAX_uint16)
18 Вызывает check(Height <= MAX_uint16)
20 Вызывает Bits.SetNumZeroed(Pitch * Height + 1)
22 Вызывает Rows.SetNum( Height )
23 Вызывает SortedRowsIndex.SetNum(Height)
24 Цикл — for (uint32 Index = 0; Index < Height; ++Index)
26   Записывает в SortedRowsIndex[Index] значение (uint16)Index
29 Если (LayoutVersion >= ELightmapUVVersion::Segments2D)
31   Вызывает Columns.SetNum( Width )
32   Вызывает SortedColumnsIndex.SetNum(Width)
33   Цикл — for (uint32 Index = 0; Index < Width; ++Index)
35     Записывает в SortedColumnsIndex[Index] значение (uint16)Index
39 Вызывает Clear()
```

<a id="sym-1465547"></a>

## FAllocator2D::Clear

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 42 · function

```
void FAllocator2D::Clear()
```

AST · строки 42–51

```
44 Вызывает InitSegments()
47 Вызывает FPlatformMemory::Memzero(Bits.GetData(), Pitch * RasterHeight * Bits.GetTypeSize())
49 Записывает в RasterWidth значение 0
50 Записывает в RasterHeight значение 0
```

<a id="sym-1465548"></a>

## FAllocator2D::CopyRuns

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 53 · function

```
void FAllocator2D::CopyRuns(TArray<FRun> & Runs,const TArray<FRun> & OtherRuns,int32 MaxSize)
```

AST · строки 53–65

```
55 Вызывает Runs.SetNum(OtherRuns.Num(), EAllowShrinking::No)
57 Записывает в MaxSize значение FMath::Min(Runs.Num(), MaxSize)
59 Объявляет — FRun* RunsPtr = Runs.GetData();
60 Объявляет — const FRun* OtherRunsPtr = OtherRuns.GetData();
61 Цикл — for (int32 Index = 0; Index < MaxSize; ++Index, ++RunsPtr, ++OtherRunsPtr)
63   Записывает в *RunsPtr значение *OtherRunsPtr
```

<a id="sym-1465549"></a>

## FAllocator2D::operator =

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 68 · function

```
FAllocator2D & FAllocator2D::operator =(const FAllocator2D & Other)
```

Границы Ctags · строки 68–101

```
70 Если (&Other == this)
72   Возвращает *this
75 Вызывает check(Mode == Other.Mode)
76 Вызывает check(Width == Other.Width)
77 Вызывает check(Height == Other.Height)
78 Вызывает check(Pitch == Other.Pitch)
80 Вызывает FPlatformMemory::Memcpy(Bits.GetData(), Other.Bits.GetData(), Pitch * Other.RasterHeight * Bits.GetTypeSize())
83 Если (RasterHeight > Other.RasterHeight)
85   Вызывает FPlatformMemory::Memzero(Bits.GetData() + Pitch * Other.RasterHeight, Pitch * (RasterHeight - Other.RasterHeight) * Bits.GetTypeSize())
88 Записывает в RasterWidth значение Other.RasterWidth
89 Записывает в RasterHeight значение Other.RasterHeight
91 Вызывает CopyRuns(Rows, Other.Rows, Other.RasterHeight)
92 Записывает в SortedRowsIndex значение Other.SortedRowsIndex
94 Если (LayoutVersion >= ELightmapUVVersion::Segments2D)
96   Вызывает CopyRuns(Columns, Other.Columns, Other.RasterWidth)
97   Записывает в SortedColumnsIndex значение Other.SortedColumnsIndex
100 Возвращает *this
```

<a id="sym-1465550"></a>

## FAllocator2D::GetRasterMD5

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 103 · function

```
FMD5Hash FAllocator2D::GetRasterMD5() const
```

AST · строки 103–122

```
105 Объявляет — FMD5 MD5;
107 Объявляет — const FRun* RowPtr = Rows.GetData();
108 Объявляет — const FRun* RowPtrEnd = RowPtr + RasterHeight;
110 Цикл — for (; RowPtr < RowPtrEnd; ++RowPtr)
112   Объявляет — uint32 SegmentsNum = RowPtr->Segments.Num();
115   Вызывает MD5.Update((const uint8*)&SegmentsNum, sizeof(SegmentsNum))
116   Вызывает MD5.Update((const uint8*)RowPtr->Segments.GetData(), SegmentsNum * RowPtr->Segments.GetTypeSize() )
119 Объявляет — FMD5Hash MD5Hash;
120 Вызывает MD5Hash.Set(MD5)
121 Возвращает MD5Hash
```

<a id="sym-1465551"></a>

## FAllocator2D::Find

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 124 · function

```
bool FAllocator2D::Find(FRect & Rect)
```

AST · строки 124–140

```
126 Объявляет — FRect TestRect = Rect;
127 Цикл — for( TestRect.X = 0; TestRect.X <= Width - TestRect.W; TestRect.X++ )
129   Цикл — for( TestRect.Y = 0; TestRect.Y <= Height - TestRect.H; TestRect.Y++ )
131     Если ( Test( TestRect ) )
133       Записывает в Rect значение TestRect
134       Возвращает true
139 Возвращает false
```

<a id="sym-1465552"></a>

## FAllocator2D::ToString

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 142 · function

```
FString FAllocator2D::ToString() const
```

AST · строки 142–194

```
144 Объявляет — TArray<TCHAR> Text;
145 Вызывает Text.SetNum(Width+2)
148 Объявляет — int32 lastRow = 1;
149 Перебор — for (const FRun& Row : Rows)
151   Если ((Mode == EMode::FreeSegments && Row.Segments.Num() > 1) || (Mode == EMode::UsedSegments && Row.Segments.Num() != 0))
154     Операция — lastRow++
158 Объявляет — FString Output;
159 Вызывает Output.Append(TEXT("BEGIN -----------------------\n"))
161 Объявляет — const TCHAR FillChar = Mode == EMode::FreeSegments ? TEXT('-') : TEXT(' ');
162 Объявляет — const TCHAR UsedChar = Mode == EMode::FreeSegments ? TEXT(' ') : TEXT('+');
164 Перебор — for (const FRun& Row : Rows)
166   Цикл — for (uint32 x = 0; x < Width; ++x)
168     Записывает в Text[x] значение FillChar
171   Перебор — for (const FSegment& Segment : Row.Segments)
173     Цикл — for (uint32 x = Segment.StartPos; x < Segment.StartPos + Segment.Length; ++x)
175       Записывает в Text[x] значение UsedChar
179   Записывает в Text[Text.Num()-2] значение TEXT('\n')
180   Записывает в Text[Text.Num()-1] значение TEXT('\0')
182   Вызывает Output.Append(Text.GetData())
184   Если (--lastRow == 0)
186     Выходит из ближайшего цикла или switch — break;
190 Вызывает Output.Appendf(TEXT("MD5 %s\n"), *LexToString(GetRasterMD5()))
191 Вызывает Output.Append(TEXT("END -----------------------\n"))
193 Возвращает Output
```

<a id="sym-1465553"></a>

## FAllocator2D::FindBitByBit

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 196 · function

```
bool FAllocator2D::FindBitByBit(FRect & Rect,const FAllocator2D & Other)
```

AST · строки 196–212

```
198 Объявляет — FRect TestRect = Rect;
199 Цикл — for( TestRect.X = 0; TestRect.X <= Width - TestRect.W; TestRect.X++ )
201   Цикл — for( TestRect.Y = 0; TestRect.Y <= Height - TestRect.H; TestRect.Y++ )
203     Если ( Test( TestRect, Other ) )
205       Записывает в Rect значение TestRect
206       Возвращает true
211 Возвращает false
```

<a id="sym-1465554"></a>

## FAllocator2D::FindWithSegments

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 214 · function

```
bool FAllocator2D::FindWithSegments(FRect & Rect,const FAllocator2D & Other,TFunctionRef<bool (const FRect &)> IsBestRect) const
```

AST · строки 214–284

```
216 Объявляет — FRect TestRect = Rect;
218 Объявляет — const uint32 MaxWidth = Width - TestRect.W;
219 Объявляет — const uint32 MaxHeight = Height - TestRect.H;
226 Если (LayoutVersion >= ELightmapUVVersion::Segments2D && TestRect.H > TestRect.W)
229   Цикл — for( ; TestRect.X <= MaxWidth; ++TestRect.X)
231     Операция — Stats.FindWithSegmentsIterationsX++
234     Объявляет — uint32 FailedLength = 1;
235     Цикл — for( TestRect.Y = 0; TestRect.Y <= MaxHeight; TestRect.Y += FailedLength)
237       Операция — Stats.FindWithSegmentsIterationsY++
240       Если ( !IsBestRect(Rect) )
242         Операция — Stats.FindWithSegmentsMovedPastPreviousBest++
243         Возвращает false
246       Если ( TestAllColumns( TestRect, Other, FailedLength ) )
248         Записывает в Rect значение TestRect
249         Возвращает true
254 Иначе
257   Цикл — for( ; TestRect.Y <= MaxHeight; ++TestRect.Y)
259     Операция — Stats.FindWithSegmentsIterationsY++
262     Объявляет — uint32 FailedLength = 1;
263     Цикл — for( TestRect.X = 0; TestRect.X <= MaxWidth; TestRect.X += FailedLength)
265       Операция — Stats.FindWithSegmentsIterationsX++
268       Если ( !IsBestRect(Rect) )
270         Операция — Stats.FindWithSegmentsMovedPastPreviousBest++
271         Возвращает false
274       Если ( TestAllRows( TestRect, Other, FailedLength ) )
276         Записывает в Rect значение TestRect
277         Возвращает true
283 Возвращает false
```

<a id="sym-1465555"></a>

## FAllocator2D::GetUsedTexels

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 286 · function

```
uint32 FAllocator2D::GetUsedTexels() const
```

AST · строки 286–303

```
288 Объявляет — uint32 Texels = 0;
289 Перебор — for (const FRun& Row : Rows)
291   Перебор — for (const FSegment& Segment : Row.Segments)
293     Обновляет Texels операцией += с Segment.Length
297 Если (Mode == EMode::FreeSegments)
299   Записывает в Texels значение Width * Height - Texels
302 Возвращает Texels
```

<a id="sym-1465556"></a>

## FAllocator2D::Alloc

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 305 · function

```
void FAllocator2D::Alloc(FRect Rect)
```

AST · строки 305–314

```
307 Цикл — for( uint32 y = Rect.Y; y < Rect.Y + Rect.H; y++ )
309   Цикл — for( uint32 x = Rect.X; x < Rect.X + Rect.W; x++ )
311     Вызывает SetBit( x, y )
```

<a id="sym-1465557"></a>

## FAllocator2D::Alloc

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 316 · function

```
void FAllocator2D::Alloc(FRect Rect,const FAllocator2D & Other)
```

AST · строки 316–330

```
318 Цикл — for( uint32 y = 0; y < Rect.H; y++ )
320   Цикл — for( uint32 x = 0; x < Rect.W; x++ )
322     Если ( Other.GetBit( x, y ) )
324       Вызывает SetBit( x + Rect.X, y + Rect.Y )
329 Вызывает MergeSegments( Rect, Other )
```

<a id="sym-1465558"></a>

## FAllocator2D::TestAllRows

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 332 · function

```
bool FAllocator2D::TestAllRows(const FRect & Rect,const FAllocator2D & Other,uint32 & OutFailedLength) const
```

AST · строки 332–351

```
334 Цикл — for ( uint32 Index = 0; Index < Other.RasterHeight; ++Index)
336   Операция — Stats.TestAllRowsIterationsY++
339   Объявляет — const uint16 y = Other.SortedRowsIndex.GetData()[Index];
341   Объявляет — const FRun& ThisRow = Rows.GetData()[ Rect.Y + y ];
342   Объявляет — const FRun& OtherRow = Other.Rows.GetData()[ y ];
344   Если (!TestOneRun(ThisRow, OtherRow, Rect.X, Rect.W, Width, OutFailedLength))
346     Возвращает false
350 Возвращает true
```

<a id="sym-1465559"></a>

## FAllocator2D::TestAllColumns

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 353 · function

```
bool FAllocator2D::TestAllColumns(const FRect & Rect,const FAllocator2D & Other,uint32 & OutFailedLength) const
```

AST · строки 353–370

```
355 Цикл — for ( uint32 Index = 0; Index < Other.RasterWidth; ++Index)
358   Объявляет — const uint16 x = Other.SortedColumnsIndex.GetData()[Index];
360   Объявляет — const FRun& ThisColumn = Columns.GetData()[ Rect.X + x ];
361   Объявляет — const FRun& OtherColumn = Other.Columns.GetData()[ x ];
363   Если (!TestOneRun(ThisColumn, OtherColumn, Rect.Y, Rect.H, Height, OutFailedLength))
365     Возвращает false
369 Возвращает true
```

<a id="sym-1465560"></a>

## FAllocator2D::TestOneRun

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 372 · function

```
bool FAllocator2D::TestOneRun(const FRun & ThisRun,const FRun & OtherRun,uint32 RectOffset,uint32 RectLength,uint32 PrimaryResolution,uint32 & OutFailedLength) const
```

AST · строки 372–456

```
375 Если ( ThisRun.LongestSegment < OtherRun.LongestSegment )
377   Записывает в OutFailedLength значение PrimaryResolution
378   Возвращает false
382 Объявляет — const int32 LoopkupThreshold = 16;
383 Объявляет — const FSegment* FreeSegments = ThisRun.Segments.GetData();
384 Объявляет — const FSegment* FreeSegmentsEnd = ThisRun.Segments.GetData() + ThisRun.Segments.Num();
385 Объявляет — const uint16* FreeSegmentLookup = ThisRun.Segments.Num() > LoopkupThreshold ? ThisRun.FreeSegmentsLookup.GetData() : nullptr;
386 Объявляет — const FSegment* UsedSegments = OtherRun.Segments.GetData();
387 Объявляет — const FSegment* UsedSegmentsEnd = OtherRun.Segments.GetData() + OtherRun.Segments.Num();
390 Объявляет — const FSegment* UsedSegment = UsedSegments;
391 Цикл — for ( ; UsedSegment < UsedSegmentsEnd; ++UsedSegment)
395   Если ( UsedSegment->StartPos >= RectLength )
397     Выходит из ближайшего цикла или switch — break;
400   Объявляет — const uint32 StartPos = RectOffset + UsedSegment->StartPos;
401   Объявляет — const uint32 EndPos = RectOffset + FMath::Min( UsedSegment->StartPos + UsedSegment->Length, RectLength );
404   Объявляет — const FSegment* FreeSegment = FreeSegments;
407   Если (FreeSegmentLookup)
409     Обновляет FreeSegment операцией += с FreeSegmentLookup[StartPos]
410     Операция — Stats.FreeSegmentLookupCount++
415   Объявляет — bool bFoundSpaceForSegment = false;
416   Цикл — for (; FreeSegment < FreeSegmentsEnd && StartPos >= FreeSegment->StartPos; ++FreeSegment)
418     Операция — Stats.FreeSegmentRangeIterations++
421     Если (EndPos <= FreeSegment->StartPos + FreeSegment->Length)
423       Записывает в bFoundSpaceForSegment значение true
424       Выходит из ближайшего цикла или switch — break;
430   Если (!bFoundSpaceForSegment)
432     Цикл — for (; FreeSegment < FreeSegmentsEnd; ++FreeSegment)
434       Операция — Stats.FreeSegmentFutureIterations++
435       Если (UsedSegment->Length <= FreeSegment->Length)
437         Записывает в OutFailedLength значение FreeSegment->StartPos - StartPos
439         Операция — Stats.FreeSegmentFutureHit++
440         Обновляет Stats.FreeSegmentFutureHitStep операцией += с OutFailedLength
441         Возвращает false
447     Записывает в OutFailedLength значение PrimaryResolution
449     Операция — Stats.FreeSegmentFutureMiss++
450     Обновляет Stats.FreeSegmentFutureMissStep операцией += с OutFailedLength
451     Возвращает false
455 Возвращает true
```

<a id="sym-1465561"></a>

## FAllocator2D::FlipX

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 458 · function

```
void FAllocator2D::FlipX(const FRect & Rect)
```

AST · строки 458–503

```
461 Объявляет — uint32 MaxX = 0;
462 Объявляет — uint32 MaxY = RasterHeight - 1;
464 Если ( LayoutVersion >= ELightmapUVVersion::Allocator2DFlipFix )
466   Записывает в MaxX значение RasterWidth - 1
468 Иначе
470   Записывает в MaxX значение Rect.W - 1
473 Цикл — for ( uint32 Y = 0; Y <= MaxY; ++Y )
475   Цикл — for ( uint32 LowX = 0; LowX < ( MaxX + 1 ) / 2; ++LowX )
477     Объявляет — uint32 HighX = MaxX - LowX;
479     Объявляет — const uint64 BitLow = GetBit( LowX, Y );
480     Объявляет — const uint64 BitHigh = GetBit( HighX, Y );
482     Если ( BitLow != 0ull )
484       Вызывает SetBit( HighX, Y )
486     Иначе
488       Вызывает ClearBit( HighX, Y )
491     Если ( BitHigh != 0ull )
493       Вызывает SetBit( LowX, Y )
495     Иначе
497       Вызывает ClearBit( LowX, Y )
502 Вызывает CreateUsedSegments()
```

<a id="sym-1465562"></a>

## FAllocator2D::FlipY

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 505 · function

```
void FAllocator2D::FlipY(const FRect & Rect)
```

AST · строки 505–540

```
507 Объявляет — uint32 MinY = 0;
508 Объявляет — uint32 MaxY = RasterHeight - 1;
510 Цикл — for ( uint32 LowY = 0; LowY < ( MaxY + 1 ) / 2; ++LowY )
512   Цикл — for ( uint32 X = 0; X < RasterWidth; ++X )
514     Объявляет — uint32 HighY = MaxY - LowY;
516     Объявляет — const uint64 BitLow = GetBit( X, LowY );
517     Объявляет — const uint64 BitHigh = GetBit( X, HighY );
519     Если ( BitLow != 0ull )
521       Вызывает SetBit( X, HighY )
523     Иначе
525       Вызывает ClearBit( X, HighY )
528     Если ( BitHigh != 0ull )
530       Вызывает SetBit( X, LowY )
532     Иначе
534       Вызывает ClearBit( X, LowY )
539 Вызывает CreateUsedSegments()
```

<a id="sym-1465563"></a>

## FAllocator2D::InitRuns

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 542 · function

```
void FAllocator2D::InitRuns(TArray<FRun> & Runs,uint32 PrimaryResolution,uint32 PerpendicularRasterSize)
```

AST · строки 542–568

```
544 Если (Mode == EMode::FreeSegments)
546   Объявляет — FSegment FreeSegment;
547   Записывает в FreeSegment.StartPos значение 0
548   Записывает в FreeSegment.Length значение PrimaryResolution
550   Перебор — for ( FRun& Run : Runs )
552     Вызывает Run.Segments.Reset()
553     Вызывает Run.Segments.Add( FreeSegment )
554     Записывает в Run.LongestSegment значение PrimaryResolution
555     Вызывает Run.FreeSegmentsLookup.Reset()
558 Иначе
561   Объявляет — FRun* Run = Runs.GetData();
562   Цикл — for ( uint32 Index = 0; Index < PerpendicularRasterSize; ++Index )
564     Вызывает Run[Index].Segments.Reset()
565     Записывает в Run[Index].LongestSegment значение 0
```

<a id="sym-1465564"></a>

## FAllocator2D::InitSegments

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 570 · function

```
void FAllocator2D::InitSegments()
```

AST · строки 570–578

```
572 Вызывает InitRuns(Rows, Width, RasterHeight)
574 Если (LayoutVersion >= ELightmapUVVersion::Segments2D)
576   Вызывает InitRuns(Columns, Height, RasterWidth)
```

<a id="sym-1465565"></a>

## FAllocator2D::CreateUsedSegments

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 580 · function

```
void FAllocator2D::CreateUsedSegments()
```

AST · строки 580–697

```
582 Вызывает check(Mode == EMode::UsedSegments)
584 Вызывает SortedRowsIndex.SetNum(RasterHeight, EAllowShrinking::No)
586 Объявляет — uint64* BitsData = Bits.GetData();
589 Цикл — for ( uint32 y = 0; y < RasterHeight; ++y )
591   Записывает в SortedRowsIndex[y] значение y
593   Объявляет — FRun& CurrentRow = Rows[y];
594   Записывает в CurrentRow.LongestSegment значение 0
595   Вызывает CurrentRow.Segments.Reset()
597   Объявляет — int32 FirstUsedX = -1;
598   Цикл — for ( uint32 k = 0; k < Pitch; ++k, ++BitsData )
600     Объявляет — const uint32 x = k * 64;
601     Объявляет — const uint64 BitsValue = *BitsData;
604     Если ( BitsValue == ~0ull )
606       Если ( FirstUsedX < 0 )
608         Записывает в FirstUsedX значение x
611       Если ( k == Pitch - 1 )
613         Вызывает AddUsedSegment( CurrentRow, FirstUsedX, x + 64 - FirstUsedX )
614         Записывает в FirstUsedX значение -1
618     Иначе
618       Если ( BitsValue == 0ull )
620         Если ( FirstUsedX >= 0 )
622           Вызывает AddUsedSegment( CurrentRow, FirstUsedX, x - FirstUsedX )
623           Записывает в FirstUsedX значение -1
627       Иначе
629         Цикл — for ( uint32 i = 0; i < 64; ++i )
631           Объявляет — const uint32 SubX = x + i;
633           Если ( BitsValue & ( 1ull << i ) )
635             Если ( FirstUsedX < 0 )
637               Записывает в FirstUsedX значение SubX
640             Если ( SubX == Width - 1 )
642               Вызывает AddUsedSegment( CurrentRow, FirstUsedX, SubX + 1 - FirstUsedX )
643               Записывает в FirstUsedX значение -1
646           Иначе
646             Если ( FirstUsedX >= 0 )
648               Вызывает AddUsedSegment( CurrentRow, FirstUsedX, SubX - FirstUsedX )
649               Записывает в FirstUsedX значение -1
656 Вызывает SortedRowsIndex.Sort([this](uint32 a, uint32 b) { return Rows[b].LongestSegment < Rows[a].LongestSegment;})
659 Если (LayoutVersion >= ELightmapUVVersion::Segments2D)
661   Вызывает SortedColumnsIndex.SetNum(RasterWidth, EAllowShrinking::No)
663   Цикл — for ( uint32 x = 0; x < RasterWidth; ++x )
665     Записывает в SortedColumnsIndex[x] значение x
667     Объявляет — FRun& CurrentColumn = Columns[x];
668     Записывает в CurrentColumn.LongestSegment значение 0
669     Вызывает CurrentColumn.Segments.Reset()
671     Объявляет — int32 FirstUsedY = -1;
672     Цикл — for ( uint32 y = 0; y < RasterHeight; ++y )
674       Если (GetBit(x, y))
676         Если ( FirstUsedY < 0 )
678           Записывает в FirstUsedY значение y
681         Если ( y == RasterHeight - 1 )
683           Вызывает AddUsedSegment( CurrentColumn, FirstUsedY, y + 1 - FirstUsedY )
684           Записывает в FirstUsedY значение -1
687       Иначе
687         Если ( FirstUsedY >= 0 )
689           Вызывает AddUsedSegment( CurrentColumn, FirstUsedY, y - FirstUsedY )
690           Записывает в FirstUsedY значение -1
695   Вызывает SortedColumnsIndex.Sort([this](uint32 a, uint32 b) { return Columns[b].LongestSegment < Columns[a].LongestSegment;})
```

<a id="sym-1465566"></a>

## FAllocator2D::CreateUsedSegments::__anon471f4ccb0102

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 656 · function

```
FAllocator2D::CreateUsedSegments::__anon471f4ccb0102(uint32 a, uint32 b)
```

Лямбда AST · строки 656–656

```
656 Захват лямбды — [this]
656 Возвращает Rows[b].LongestSegment < Rows[a].LongestSegment
```

<a id="sym-1465567"></a>

## FAllocator2D::CreateUsedSegments::__anon471f4ccb0202

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 695 · function

```
FAllocator2D::CreateUsedSegments::__anon471f4ccb0202(uint32 a, uint32 b)
```

Лямбда AST · строки 695–695

```
695 Захват лямбды — [this]
695 Возвращает Columns[b].LongestSegment < Columns[a].LongestSegment
```

<a id="sym-1465568"></a>

## FAllocator2D::AddUsedSegment

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 699 · function

```
void FAllocator2D::AddUsedSegment(FRun & Row,uint32 StartPos,uint32 Length)
```

AST · строки 699–710

```
701 Объявляет — FSegment UsedSegment;
702 Записывает в UsedSegment.StartPos значение StartPos
703 Записывает в UsedSegment.Length значение Length
704 Вызывает Row.Segments.Add(UsedSegment)
706 Если ( UsedSegment.Length > Row.LongestSegment )
708   Записывает в Row.LongestSegment значение UsedSegment.Length
```

<a id="sym-1465569"></a>

## FAllocator2D::MergeRun

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 712 · function

```
void FAllocator2D::MergeRun(FRun & ThisRun,const FRun & OtherRun,uint32 RectOffset,uint32 RectLength,uint32 PrimaryResolution,uint32 PerpendicularResolution)
```

AST · строки 712–796

```
717 Перебор — for ( const FSegment& OtherUsedSegment : OtherRun.Segments )
719   Цикл — for ( int32 Index = 0; Index < ThisRun.Segments.Num(); ++Index )
721     Объявляет — FSegment& ThisFreeSegment = ThisRun.Segments[Index];
723     Объявляет — uint32 StartPos = RectOffset + OtherUsedSegment.StartPos;
725     Если ( StartPos >= ThisFreeSegment.StartPos && StartPos < ThisFreeSegment.StartPos + ThisFreeSegment.Length )
728       Если ( ThisFreeSegment.Length == 1 )
730         Вызывает ThisRun.Segments.RemoveAtSwap(Index)
731         Выходит из ближайшего цикла или switch — break;
734       Объявляет — FSegment FirstSegment;
735       Записывает в FirstSegment.StartPos значение ThisFreeSegment.StartPos
736       Записывает в FirstSegment.Length значение StartPos - ThisFreeSegment.StartPos
738       Объявляет — uint32 EndPos = RectOffset + FMath::Min( OtherUsedSegment.StartPos + OtherUsedSegment.Length, RectLength ) - 1;
740       Объявляет — FSegment SecondSegment;
741       Записывает в SecondSegment.StartPos значение EndPos + 1
742       Записывает в SecondSegment.Length значение ThisFreeSegment.StartPos + ThisFreeSegment.Length - SecondSegment.StartPos
744       Вызывает ThisRun.Segments.RemoveAtSwap(Index)
746       Если ( FirstSegment.Length > 0 )
748         Вызывает ThisRun.Segments.Add( FirstSegment )
751       Если ( SecondSegment.Length > 0 )
753         Вызывает ThisRun.Segments.Add( SecondSegment )
756       Выходит из ближайшего цикла или switch — break;
761 Вызывает ThisRun.Segments.Sort()
764 Вызывает ThisRun.FreeSegmentsLookup.SetNum(PerpendicularResolution)
765 Записывает в ThisRun.LongestSegment значение 0
767 Объявляет — uint32 LastIndex = 0;
770 Объявляет — FSegment* SegmentsPtr = ThisRun.Segments.GetData();
771 Объявляет — uint16* FreeSegmentsLookupPtr = ThisRun.FreeSegmentsLookup.GetData();
773 Объявляет — int32 SegmentIndex = 0;
774 Цикл — for ( ; SegmentIndex < ThisRun.Segments.Num(); ++SegmentIndex )
776   Объявляет — FSegment& Segment = SegmentsPtr[SegmentIndex];
778   Если (Segment.Length > ThisRun.LongestSegment)
780     Записывает в ThisRun.LongestSegment значение Segment.Length
783   Объявляет — uint32 StopIndex = Segment.StartPos + Segment.Length;
784   Цикл — for (uint32 LookupIndex = LastIndex; LookupIndex < StopIndex; ++LookupIndex)
786     Записывает в FreeSegmentsLookupPtr[LookupIndex] значение SegmentIndex
789   Записывает в LastIndex значение StopIndex
792 Цикл — for (uint32 Index = LastIndex; Index < PerpendicularResolution; ++Index)
794   Записывает в FreeSegmentsLookupPtr[Index] значение SegmentIndex
```

<a id="sym-1465570"></a>

## FAllocator2D::MergeSegments

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 798 · function

```
void FAllocator2D::MergeSegments(const FRect & Rect,const FAllocator2D & Other)
```

AST · строки 798–815

```
800 Вызывает check(Mode == EMode::FreeSegments)
801 Вызывает check(Other.Mode == EMode::UsedSegments)
803 Цикл — for ( uint32 y = 0; y < Other.RasterHeight; ++y )
805   Вызывает MergeRun(Rows[Rect.Y + y], Other.Rows[y], Rect.X, Rect.W, Width, Height)
808 Если (LayoutVersion >= ELightmapUVVersion::Segments2D)
810   Цикл — for ( uint32 x = 0; x < Other.RasterWidth; ++x )
812     Вызывает MergeRun(Columns[Rect.X + x], Other.Columns[x], Rect.Y, Rect.H, Height, Width)
```

<a id="sym-1465571"></a>

## FAllocator2D::ResetStats

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 817 · function

```
void FAllocator2D::ResetStats()
```

AST · строки 817–822

```
819 Ветка препроцессора — #if DEBUG_LAYOUT_STATS
820   Вызывает Stats.Reset()
```

<a id="sym-1465572"></a>

## FAllocator2D::PublishStats

Source/Runtime/MeshUtilitiesCommon/Private/Allocator2D.cpp, строка 824 · function

```
void FAllocator2D::PublishStats(int32 ChartIndex,int32 Orientation,bool bFound,const FRect & Rect,const FRect & BestRect,const FMD5Hash & ChartMD5,TFunctionRef<bool (const FAllocator2D::FRect &)> IsBestRect)
```

AST · строки 824–881

```
829 Ветка препроцессора — #if DEBUG_LAYOUT_STATS
830   Объявляет — const bool bTrace = true;
831   Ветка препроцессора — #else
832     Объявляет — const bool bTrace = false;
835 Если (bTrace)
837   Вызывает TRACE_BOOKMARK( TEXT( "C:%d O:%d R:%d X:%d Y:%d W:%d H:%d\n" "MD5: %s\n" "BestRect  X:%d Y:%d W:%d H:%d\n" "BestRectBeaten %d\n" "FindWithSegmentsIterationsY %llu\n" "FindWithSegmentsIterationsX %llu\n" "FindWithSegmentsPastBestRect %llu\n" "TestAllRowsIterationsY %llu\n" "FreeSegmentLookupCount %llu\n" "FreeSegmentRangeIterations %llu\n" "FreeSegmentFutureIterations %llu\n" "FreeSegmentFutureHit %llu\n" "FreeSegmentFutureHitStep %llu\n" "FreeSegmentFutureMiss %llu\n" "FreeSegmentFutureMissStep %llu\n" ), ChartIndex, Orientation, bFound ? 1 : 0, Rect.X, Rect.Y, Rect.W, Rect.H, *LexToString(ChartMD5), BestRect.X, BestRect.Y, BestRect.W, BestRect.H, (bFound && IsBestRect(Rect)) ? 1 : 0, Stats.FindWithSegmentsIterationsY.GetValue(), Stats.FindWithSegmentsIterationsX.GetValue(), Stats.FindWithSegmentsMovedPastPreviousBest.GetValue(), Stats.TestAllRowsIterationsY.GetValue(), Stats.FreeSegmentLookupCount.GetValue(), Stats.FreeSegmentRangeIterations.GetValue(), Stats.FreeSegmentFutureIterations.GetValue(), Stats.FreeSegmentFutureHit.GetValue(), Stats.FreeSegmentFutureHitStep.GetValue(), Stats.FreeSegmentFutureMiss.GetValue(), Stats.FreeSegmentFutureMissStep.GetValue() )
```

<a id="sym-1465573"></a>

## IMPLEMENT_MODULE

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 13 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,MeshUtilitiesCommon)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1465574"></a>

## FLayoutUV::FLayoutUV

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 27 · function

```
FLayoutUV::FLayoutUV(IMeshView & InMeshView)
```

AST · строки 27–31

```
28 Инициализирует — : MeshView( InMeshView ) , LayoutVersion( ELightmapUVVersion::Latest ) , PackedTextureResolution(0)
31 Пустое тело функции.
```

<a id="sym-1465575"></a>

## FLayoutUV::FChartFinder::FChartFinder

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 37 · prototype

```
FLayoutUV::FChartFinder::FChartFinder(IMeshView & InMeshView,ELightmapUVVersion InLayoutVersion)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465592)

<a id="sym-1465576"></a>

## FLayoutUV::FChartFinder::FindCharts

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 39 · prototype

```
int32 FLayoutUV::FChartFinder::FindCharts(const FOverlappingCorners & OverlappingCorners,TArray<FVector2f> & TexCoords,TArray<uint32> & SortedTris,TArray<FMeshChart> & Charts)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465593)

<a id="sym-1465577"></a>

## FLayoutUV::FChartFinder::PositionsMatch

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 42 · prototype

```
bool FLayoutUV::FChartFinder::PositionsMatch(uint32 a,uint32 b) const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465612)

<a id="sym-1465578"></a>

## FLayoutUV::FChartFinder::NormalsMatch

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 43 · prototype

```
bool FLayoutUV::FChartFinder::NormalsMatch(uint32 a,uint32 b) const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465613)

<a id="sym-1465579"></a>

## FLayoutUV::FChartFinder::UVsMatch

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 44 · prototype

```
bool FLayoutUV::FChartFinder::UVsMatch(uint32 a,uint32 b) const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465614)

<a id="sym-1465580"></a>

## FLayoutUV::FChartFinder::VertsMatch

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 45 · prototype

```
bool FLayoutUV::FChartFinder::VertsMatch(uint32 a,uint32 b) const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465615)

<a id="sym-1465581"></a>

## FLayoutUV::FChartFinder::TriangleUVArea

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 46 · prototype

```
float FLayoutUV::FChartFinder::TriangleUVArea(uint32 Tri) const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465616)

<a id="sym-1465582"></a>

## FLayoutUV::FChartFinder::DisconnectChart

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 47 · prototype

```
void FLayoutUV::FChartFinder::DisconnectChart(TArray<FMeshChart> & Charts,FMeshChart & Chart,uint32 Side)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465617)

<a id="sym-1465583"></a>

## FLayoutUV::FChartFinder::GetUVEqualityThreshold

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 48 · prototype

```
float FLayoutUV::FChartFinder::GetUVEqualityThreshold() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465618)

<a id="sym-1465584"></a>

## FLayoutUV::FChartPacker::FChartPacker

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 61 · prototype

```
FLayoutUV::FChartPacker::FChartPacker(IMeshView & InMeshView,ELightmapUVVersion InLayoutVersion,uint32 TextureResolution)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465590)

<a id="sym-1465585"></a>

## FLayoutUV::FChartPacker::FindBestPacking

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 63 · prototype

```
bool FLayoutUV::FChartPacker::FindBestPacking(const TArray<FVector2f> & TexCoords,const TArray<uint32> & SortedTris,TArray<FMeshChart> & AllCharts)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465596)

<a id="sym-1465586"></a>

## FLayoutUV::FChartPacker::ScaleCharts

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 66 · prototype

```
void FLayoutUV::FChartPacker::ScaleCharts(TArray<FMeshChart> & Charts,float UVScale)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465600)

<a id="sym-1465587"></a>

## FLayoutUV::FChartPacker::PackCharts

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 67 · prototype

```
bool FLayoutUV::FChartPacker::PackCharts(TArray<FMeshChart> & Charts,float UVScale,const TArray<FVector2f> & TexCoords,const TArray<uint32> & SortedTris,float & OutEfficiency,TAtomic<bool> & bAbort,bool bTrace)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465604)

<a id="sym-1465588"></a>

## FLayoutUV::FChartPacker::OrientChart

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 68 · prototype

```
void FLayoutUV::FChartPacker::OrientChart(FMeshChart & Chart,int32 Orientation)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465607)

<a id="sym-1465589"></a>

## FLayoutUV::FChartPacker::RasterizeChart

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 69 · prototype

```
void FLayoutUV::FChartPacker::RasterizeChart(const FMeshChart & Chart,const TArray<FVector2f> & TexCoords,const TArray<uint32> & SortedTris,uint32 RectW,uint32 RectH,FAllocator2D & OutChartRaster)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465609)

<a id="sym-1465590"></a>

## FLayoutUV::FChartPacker::FChartPacker

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 79 · function

```
FLayoutUV::FChartPacker::FChartPacker(IMeshView & InMeshView,ELightmapUVVersion InLayoutVersion,uint32 TextureResolution)
```

Границы Ctags · строки 79–85

```
84 Пустое тело функции.
```

<a id="sym-1465591"></a>

## FLayoutUV::FindCharts

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 87 · function

```
int32 FLayoutUV::FindCharts(const FOverlappingCorners & OverlappingCorners)
```

AST · строки 87–91

```
89 Объявляет — FChartFinder Finder(MeshView, LayoutVersion);
90 Возвращает Finder.FindCharts(OverlappingCorners, MeshTexCoords, MeshSortedTris, MeshCharts)
```

<a id="sym-1465592"></a>

## FLayoutUV::FChartFinder::FChartFinder

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 93 · function

```
FLayoutUV::FChartFinder::FChartFinder(IMeshView & InMeshView,ELightmapUVVersion InLayoutVersion)
```

Границы Ctags · строки 93–97

```
97 Пустое тело функции.
```

<a id="sym-1465593"></a>

## FLayoutUV::FChartFinder::FindCharts

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 99 · function

```
int32 FLayoutUV::FChartFinder::FindCharts(const FOverlappingCorners & OverlappingCorners,TArray<FVector2f> & TexCoords,TArray<uint32> & SortedTris,TArray<FMeshChart> & Charts)
```

Границы Ctags с фрагментами · строки 99–676

```
101 Объявляет — double Begin = FPlatformTime::Seconds();
103 Объявляет — uint32 NumIndexes = MeshView.GetNumIndices();
104 Объявляет — uint32 NumTris = NumIndexes / 3;
106 Объявляет — TArray< int32 > TranslatedMatches;
107 Вызывает TranslatedMatches.SetNumUninitialized( NumIndexes )
108 Вызывает TexCoords.SetNumUninitialized( NumIndexes )
109 Цикл — for( uint32 i = 0; i < NumIndexes; i++ )
111   Записывает в TranslatedMatches[i] значение -1
112   Записывает в TexCoords[i] значение MeshView.GetInputTexcoord(i)
116 Объявляет — FDisjointSet DisjointSet( NumTris );
117 Цикл — for( uint32 i = 0; i < NumIndexes; i++ )
119   Объявляет — const TArray<int32>& Overlapping = OverlappingCorners.FindIfOverlapping(i);
120   Перебор — for (int32 It : Overlapping)
122     Объявляет — uint32 j = It;
123     Если ( j > i )
125       Объявляет — const uint32 TriI = i/3;
126       Объявляет — const uint32 TriJ = j/3;
128       Объявляет — bool bUnion = false;
130       Ветка препроцессора — #if CHART_JOINING
131         Объявляет — bool bPositionMatch = PositionsMatch( i, j );
132         Если ( bPositionMatch )
134           Объявляет — uint32 i1 = 3 * TriI + (i + 1) % 3;
135           Объявляет — uint32 i2 = 3 * TriI + (i + 2) % 3;
136           Объявляет — uint32 j1 = 3 * TriJ + (j + 1) % 3;
137           Объявляет — uint32 j2 = 3 * TriJ + (j + 2) % 3;
139           Объявляет — bool bEdgeMatch21 = PositionsMatch( i2, j1 );
140           Объявляет — bool bEdgeMatch12 = PositionsMatch( i1, j2 );
141           Если ( bEdgeMatch21 || bEdgeMatch12 )
143             Объявляет — uint32 ie = bEdgeMatch21 ? i2 : i1;
144             Объявляет — uint32 je = bEdgeMatch21 ? j1 : j2;
146             Объявляет — bool bUVMatch = UVsMatch( i, j ) && UVsMatch( ie, je );
147             Объявляет — bool bUVWindingMatch = TriangleUVArea( TriI ) * TriangleUVArea( TriJ ) >= 0.0f;
148             Если ( bUVMatch && bUVWindingMatch )
150               Записывает в bUnion значение true
152             Иначе
152               Если ( NormalsMatch( i, j ) && NormalsMatch( ie, je ) )
155                 Объявляет — FVector2f EdgeUVi = TexCoords[ie] - TexCoords[i];
156                 Объявляет — FVector2f EdgeUVj = TexCoords[je] - TexCoords[j];
159                 Объявляет — bool bTranslatedUVMatch = ( EdgeUVi - EdgeUVj ).IsNearlyZero(UVLAYOUT_THRESH_UVS_ARE_SAME);
160                 Если ( bTranslatedUVMatch )
165                   Объявляет — uint32 EdgeI = bEdgeMatch21 ? i2 : i;
166                   Объявляет — uint32 EdgeJ = bEdgeMatch21 ? j : j2;
169                   Если ( TranslatedMatches[ EdgeI ] < 0 && TranslatedMatches[ EdgeJ ] < 0 )
172                     Записывает в TranslatedMatches[ EdgeI ] значение EdgeJ
173                     Записывает в TranslatedMatches[ EdgeJ ] значение EdgeI
179         Ветка препроцессора — #else
180           Если ( VertsMatch( i, j ) )
183             Если ( VertsMatch( 3 * TriI + (i - 1) % 3, 3 * TriJ + (j + 1) % 3 ) || VertsMatch( 3 * TriI + (i + 1) % 3, 3 * TriJ + (j - 1) % 3 ) )
187               Если ( TriangleUVArea( TriI ) * TriangleUVArea( TriJ ) >= 0.0f )
189                 Записывает в bUnion значение true
195       Если ( bUnion )
198         Вызывает DisjointSet.Union( TriI, TriJ )
205 Вызывает SortedTris.SetNumUninitialized( NumTris )
206 Цикл — for( uint32 i = 0; i < NumTris; i++ )
209   Вызывает DisjointSet.Find(i)
210   Записывает в SortedTris[i] значение i
213 Операция — struct FCompareTris { FDisjointSet* DisjointSet; FCompareTris( FDisjointSet* InDisjointSet ) : DisjointSet( InDisjointSet ) {} FORCEINLINE bool operator()( uint32 A, uint32 B ) const { return (*DisjointSet)[A] < (*DisjointSet)[B]; } }
227 Вызывает Algo::IntroSort( SortedTris, FCompareTris( &DisjointSet ) )
229 Объявляет — TMap< uint32, int32 > DisjointSetToChartMap;
232 Цикл — for( uint32 Tri = 0; Tri < NumTris; )
234   Объявляет — int32 i = Charts.AddUninitialized();
235   Объявляет — FMeshChart& Chart = Charts[i];
236   Записывает в Chart.Id значение NextMeshChartId++
238   Записывает в Chart.MinUV значение FVector2f( FLT_MAX, FLT_MAX )
239   Записывает в Chart.MaxUV значение FVector2f( -FLT_MAX, -FLT_MAX )
240   Записывает в Chart.UVArea значение 0.0f
241   Записывает в Chart.WorldScale значение FVector2f::ZeroVector
242   Записывает в Chart.UVLengthSum значение 0.0f
243   Записывает в Chart.WorldLengthSum значение 0.0f
244   Вызывает FMemory::Memset( Chart.Join, 0xff )
246   Записывает в Chart.FirstTri значение Tri
248   Объявляет — uint32 ChartID = DisjointSet[ SortedTris[ Tri ] ];
249   Вызывает DisjointSetToChartMap.Add( ChartID, i )
251   Цикл — for( ; Tri < NumTris && DisjointSet[ SortedTris[ Tri ] ] == ChartID; Tri++ )
254     Объявляет — FVector3f Positions[3];
255     Объявляет — FVector2f UVs[3];
256     Цикл — for( int k = 0; k < 3; k++ )
258       Объявляет — uint32 Index = 3 * SortedTris[ Tri ] + k;
260       Записывает в Positions[k] значение MeshView.GetPosition( Index )
261       Записывает в UVs[k] значение TexCoords[ Index ]
263       Записывает в Chart.MinUV.X значение FMath::Min( Chart.MinUV.X, UVs[k].X )
264       Записывает в Chart.MinUV.Y значение FMath::Min( Chart.MinUV.Y, UVs[k].Y )
265       Записывает в Chart.MaxUV.X значение FMath::Max( Chart.MaxUV.X, UVs[k].X )
266       Записывает в Chart.MaxUV.Y значение FMath::Max( Chart.MaxUV.Y, UVs[k].Y )
269     Объявляет — FVector3f Edge1 = Positions[1] - Positions[0];
270     Объявляет — FVector3f Edge2 = Positions[2] - Positions[0];
271     Объявляет — FVector3f Edge3 = Positions[2] - Positions[1];
273     Объявляет — FVector2f EdgeUV1 = UVs[1] - UVs[0];
274     Объявляет — FVector2f EdgeUV2 = UVs[2] - UVs[0];
275     Объявляет — FVector2f EdgeUV3 = UVs[2] - UVs[1];
277     Объявляет — float UVArea = 0.5f * FMath::Abs(EdgeUV1.X * EdgeUV2.Y - EdgeUV1.Y * EdgeUV2.X);
278     Обновляет Chart.UVArea операцией += с UVArea
280     Если (LayoutVersion >= ELightmapUVVersion::ScaleByEdgesLength)
282       Объявляет — float WorldLength = Edge1.Length() + Edge2.Length() + Edge3.Length();
283       Объявляет — float UVLength = EdgeUV1.Length() + EdgeUV2.Length() + EdgeUV3.Length();
285       Обновляет Chart.UVLengthSum операцией += с UVLength
286       Обновляет Chart.WorldLengthSum операцией += с WorldLength
288     Иначе
290       Объявляет — FVector2f UVLength;
291       Записывает в UVLength.X значение (EdgeUV2.Y * Edge1 - EdgeUV1.Y * Edge2).Size()
292       Записывает в UVLength.Y значение (-EdgeUV2.X * Edge1 + EdgeUV1.X * Edge2).Size()
294       Обновляет Chart.WorldScale операцией += с UVLength
298   Записывает в Chart.LastTri значение Tri
300   Ветка препроцессора — #if !CHART_JOINING
301     Если (LayoutVersion >= ELightmapUVVersion::ScaleByEdgesLength)
303       Если (Chart.UVLengthSum < UE_SMALL_NUMBER)
305         Записывает в Chart.WorldScale значение FVector2f(1.0f)
307       Иначе
309         Записывает в Chart.WorldScale значение FVector2f(Chart.WorldLengthSum / Chart.UVLengthSum)
312     Иначе
312       Если (LayoutVersion >= ELightmapUVVersion::SmallChartPacking)
314         Обновляет Chart.WorldScale операцией /= с FMath::Max(Chart.UVArea, UE_SMALL_NUMBER)
316       Иначе
318         Если (Chart.UVArea > UE_KINDA_SMALL_NUMBER)
320           Обновляет Chart.WorldScale операцией /= с Chart.UVArea
322         Иначе
324           Записывает в Chart.WorldScale значение FVector2f::ZeroVector
330 Ветка препроцессора — #if CHART_JOINING
331   Цикл — for( int32 i = 0; i < Charts.Num(); i++ )
333     Объявляет — FMeshChart& Chart = Charts[i];
335     Цикл — for( uint32 Tri = Chart.FirstTri; Tri < Chart.LastTri; Tri++ )
337       Цикл — for( int k = 0; k < 3; k++ )
339         Объявляет — uint32 Index = 3 * SortedTris[ Tri ] + k;
341         Если ( TranslatedMatches[ Index ] >= 0 )
343           Вызывает checkSlow( TranslatedMatches[ TranslatedMatches[ Index ] ] == Index )
345           Объявляет — uint32 V0i = Index;
346           Объявляет — uint32 V0j = TranslatedMatches[ Index ];
348           Объявляет — uint32 TriI = V0i / 3;
349           Объявляет — uint32 TriJ = V0j / 3;
351           Если ( TriJ <= TriI )
354             Переходит к следующей итерации — continue;
357           Объявляет — uint32 V1i = 3 * TriI + (V0i + 1) % 3;
358           Объявляет — uint32 V1j = 3 * TriJ + (V0j + 1) % 3;
360           Объявляет — int32 ChartI = i;
361           Объявляет — int32 ChartJ = DisjointSetToChartMap[ DisjointSet[ TriJ ] ];
363           Объявляет — FVector2f UV0i = TexCoords[ V0i ];
364           Объявляет — FVector2f UV1i = TexCoords[ V1i ];
365           Объявляет — FVector2f UV0j = TexCoords[ V0j ];
366           Объявляет — FVector2f UV1j = TexCoords[ V1j ];
368           Объявляет — FVector2f EdgeUVi = UV1i - UV0i;
369           Объявляет — FVector2f EdgeUVj = UV1j - UV0j;
371           Объявляет — bool bMirrored = TriangleUVArea( TriI ) * TriangleUVArea( TriJ ) < 0.0f;
373           Объявляет — FVector2f EdgeOffset0 = UV0i - UV1j;
374           Объявляет — FVector2f EdgeOffset1 = UV1i - UV0j;
376           Объявляет — FVector2f Translation = EdgeOffset0;
378           Объявляет — FMeshChart& ChartA = Charts[ ChartI ];
379           Объявляет — FMeshChart& ChartB = Charts[ ChartJ ];
381           Цикл — for( uint32 Side = 0; Side < 4; Side++ )
386             Если ( bMirrored )
387               Переходит к следующей итерации — continue;
389             Если ( ChartA.Join[ Side ^ 0 ] != -1 || ChartB.Join[ Side ^ 1 ] != -1 )
393               Переходит к следующей итерации — continue;
396             Объявляет — uint32 Sign = Side & 1;
397             Объявляет — uint32 Axis = Side >> 1;
399             Объявляет — bool bAxisAligned = FMath::Abs( EdgeUVi[ Axis ] ) < UVLAYOUT_THRESH_UVS_ARE_SAME;
400             Объявляет — bool bBorderA = FMath::Abs( UV0i[ Axis ] - ( Sign ^ 0 ? Chart.MaxUV[ Axis ] : Chart.MinUV[ Axis ] ) ) < UVLAYOUT_THRESH_UVS_ARE_SAME;
401             Объявляет — bool bBorderB = FMath::Abs( UV0j[ Axis ] - ( Sign ^ 1 ? Chart.MaxUV[ Axis ] : Chart.MinUV[ Axis ] ) ) < UVLAYOUT_THRESH_UVS_ARE_SAME;
404             Если ( !bAxisAligned || !bBorderA || !bBorderB )
407               Переходит к следующей итерации — continue;
410             Объявляет — FVector2f CenterA = 0.5f * ( ChartA.MinUV + ChartA.MaxUV );
411             Объявляет — FVector2f CenterB = 0.5f * ( ChartB.MinUV + ChartB.MaxUV );
413             Объявляет — FVector2f ExtentA = 0.5f * ( ChartA.MaxUV - ChartA.MinUV );
414             Объявляет — FVector2f ExtentB = 0.5f * ( ChartB.MaxUV - ChartB.MinUV );
417             Обновляет CenterB операцией += с Translation
419             Объявляет — FVector2f CenterDiff = CenterA - CenterB;
420             Объявляет — FVector2f ExtentDiff = ExtentA - ExtentB;
421             Объявляет — FVector2f Separation = ExtentA + ExtentB + CenterDiff * ( Sign ? 1.0f : -1.0f );
423             Объявляет — bool bCenterMatch = FMath::Abs( CenterDiff[ Axis ^ 1 ] ) < UVLAYOUT_THRESH_UVS_ARE_SAME;
424             Объявляет — bool bExtentMatch = FMath::Abs( ExtentDiff[ Axis ^ 1 ] ) < UVLAYOUT_THRESH_UVS_ARE_SAME;
425             Объявляет — bool bSeparate = FMath::Abs( Separation[ Axis ^ 0 ] ) < UVLAYOUT_THRESH_UVS_ARE_SAME;
427             Если ( !bCenterMatch || !bExtentMatch || !bSeparate )
430               Переходит к следующей итерации — continue;
434             Записывает в ChartA.Join[ Side ^ 0 ] значение ChartJ
435             Записывает в ChartB.Join[ Side ^ 1 ] значение ChartI
436             Выходит из ближайшего цикла или switch — break;
443   Объявляет — TArray< uint32 > JoinedSortedTris;
444   Вызывает JoinedSortedTris.Reserve( NumTris )
447   Цикл — for( uint32 Axis = 0; Axis < 2; Axis++ )
449     Объявляет — uint32 Side = Axis << 1;
451     Цикл — for( int32 i = 0; i < Charts.Num(); i++ )
453       Объявляет — int32 j = Charts[i].Join[ Side ^ 1 ];
454       Цикл с условием — while( j != -1 )
456         Объявляет — int32 Next = Charts[j].Join[ Side ^ 1 ];
457         Если ( Next == i )
460           Записывает в Charts[i].Join[ Side ^ 0 ] значение -1
461           Записывает в Charts[j].Join[ Side ^ 1 ] значение -1
462           Выходит из ближайшего цикла или switch — break;
464         Записывает в j значение Next
470   Цикл — for( uint32 Axis = 0; Axis < 2; Axis++ )
472     Цикл — for( int32 i = 0; i < Charts.Num(); i++ )
474       Объявляет — FMeshChart& ChartA = Charts[i];
476       Если ( ChartA.FirstTri == ChartA.LastTri )
479         Переходит к следующей итерации — continue;
482       Цикл — for( uint32 Side = 0; Side < 4; Side++ )
484         Если ( ChartA.Join[ Side ] != -1 )
486           Объявляет — FMeshChart& ChartB = Charts[ ChartA.Join[ Side ] ];
488           Вызывает check( ChartB.Join[ Side ^ 1 ] == i )
489           Вызывает check( ChartB.FirstTri != ChartB.LastTri )
494     Записывает в NumTris значение 0
496     Цикл — for( int32 i = 0; i < Charts.Num(); i++ )
498       Объявляет — FMeshChart& Chart = Charts[i];
499       Обновляет NumTris операцией += с Chart.LastTri - Chart.FirstTri
501     Вызывает check( NumTris == SortedTris.Num() )
503     Записывает в NumTris значение 0
504     Цикл — for( int32 i = 0; i < Charts.Num(); i++ )
506       Объявляет — FMeshChart& ChartA = Charts[i];
508       Если ( ChartA.FirstTri == ChartA.LastTri )
511         Переходит к следующей итерации — continue;
514       Объявляет — uint32 Side = Axis << 1;
517       Если ( ChartA.Join[ Side ^ 0 ] == -1 )
520         Обновляет NumTris операцией += с ChartA.LastTri - ChartA.FirstTri
523         Объявляет — int32 Next = ChartA.Join[ Side ^ 1 ];
524         Цикл с условием — while( Next != -1 )
526           Объявляет — FMeshChart& ChartB = Charts[ Next ];
528           Обновляет NumTris операцией += с ChartB.LastTri - ChartB.FirstTri
529           Записывает в Next значение ChartB.Join[ Side ^ 1 ]
533     Вызывает check( NumTris == SortedTris.Num() )
535     Ветка препроцессора — #if 1
536       Записывает в NumTris значение 0
537       Цикл — for( int32 i = 0; i < Charts.Num(); i++ )
539         Объявляет — FMeshChart& ChartA = Charts[i];
541         Если ( ChartA.FirstTri == ChartA.LastTri )
544           Переходит к следующей итерации — continue;
549         Объявляет — uint32 Side = Axis << 1;
552         Если ( ChartA.Join[ Side ^ 0 ] == -1 )
554           Объявляет — uint32 FirstTri = JoinedSortedTris.Num();
557           Цикл — for( uint32 Tri = ChartA.FirstTri; Tri < ChartA.LastTri; Tri++ )
559             Вызывает JoinedSortedTris.Add( SortedTris[ Tri ] )
561           Обновляет NumTris операцией += с ChartA.LastTri - ChartA.FirstTri
564           Цикл с условием — while( ChartA.Join[ Side ^ 1 ] != -1 )
566             Объявляет — FMeshChart& ChartB = Charts[ ChartA.Join[ Side ^ 1 ] ];
568             Вызывает check( ChartB.FirstTri != ChartB.LastTri )
570             Объявляет — FVector2f Translation = ChartA.MinUV - ChartB.MinUV;
571             Обновляет Translation[ Axis ] операцией += с ChartA.MaxUV[ Axis ] - ChartA.MinUV[ Axis ]
573             Цикл — for( uint32 Tri = ChartB.FirstTri; Tri < ChartB.LastTri; Tri++ )
575               Вызывает JoinedSortedTris.Add( SortedTris[ Tri ] )
576               Цикл — for( int k = 0; k < 3; k++ )
578                 Обновляет TexCoords[ 3 * SortedTris[ Tri ] + k ] операцией += с Translation
581             Обновляет NumTris операцией += с ChartB.LastTri - ChartB.FirstTri
583             Записывает в ChartA.Join[ Side ^ 1 ] значение ChartB.Join[ Side ^ 1 ]
584             Обновляет ChartA.MaxUV[ Axis ] операцией += с ChartB.MaxUV[ Axis ] - ChartB.MinUV[ Axis ]
585             Если ( LayoutVersion >= ELightmapUVVersion::ChartJoiningLFix )
588               Записывает в ChartA.MaxUV[ Axis ^ 1 ] значение FMath::Max( ChartA.MaxUV[ Axis ^ 1 ], ChartA.MinUV[ Axis ^ 1 ] + ( ChartB.MaxUV[ Axis ^ 1 ] - ChartB.MinUV[ Axis ^ 1 ] ) )
590             Обновляет ChartA.UVLengthSum операцией += с ChartB.UVLengthSum
591             Обновляет ChartA.WorldLengthSum операцией += с ChartB.WorldLengthSum
592             Обновляет ChartA.WorldScale операцией += с ChartB.WorldScale
593             Обновляет ChartA.UVArea операцией += с ChartB.UVArea
595             Записывает в ChartB.FirstTri значение 0
596             Записывает в ChartB.LastTri значение 0
597             Записывает в ChartB.UVLengthSum значение 0.0f
598             Записывает в ChartB.WorldLengthSum значение 0.0f
599             Записывает в ChartB.UVArea значение 0.0f
601             Вызывает DisconnectChart( Charts, ChartB, Side ^ 2 )
602             Вызывает DisconnectChart( Charts, ChartB, Side ^ 3 )
605           Записывает в ChartA.FirstTri значение FirstTri
606           Записывает в ChartA.LastTri значение JoinedSortedTris.Num()
608         Иначе
611           Объявляет — FMeshChart& ChartB = Charts[ ChartA.Join[ Side ^ 0 ] ];
612           Вызывает check( ChartB.Join[ Side ^ 1 ] == i )
613           Вызывает check( ChartB.FirstTri != ChartB.LastTri )
616       Вызывает check( NumTris == SortedTris.Num() )
618       Вызывает check( SortedTris.Num() == JoinedSortedTris.Num() )
619       Вызывает Exchange( SortedTris, JoinedSortedTris )
620       Вызывает JoinedSortedTris.Reset()
625   Цикл — for( int32 i = 0; i < Charts.Num(); )
627     Если ( Charts[i].FirstTri == Charts[i].LastTri )
629       Вызывает Charts.RemoveAtSwap(i)
631     Иначе
633       Операция — i++
637   Цикл — for( int32 i = 0; i < Charts.Num(); i++ )
639     Объявляет — FMeshChart& Chart = Charts[i];
641     Если (LayoutVersion >= ELightmapUVVersion::ScaleByEdgesLength)
643       Если (Chart.UVLengthSum < UE_SMALL_NUMBER)
645         Записывает в Chart.WorldScale значение FVector2f(1.0f)
647       Иначе
649         Записывает в Chart.WorldScale значение FVector2f(Chart.WorldLengthSum / Chart.UVLengthSum)
652     Иначе
653       Если (LayoutVersion >= ELightmapUVVersion::SmallChartPacking)
655         Обновляет Chart.WorldScale операцией /= с FMath::Max(Chart.UVArea, UE_SMALL_NUMBER)
657       Иначе
659         Если (Chart.UVArea > UE_KINDA_SMALL_NUMBER)
661           Обновляет Chart.WorldScale операцией /= с Chart.UVArea
663         Иначе
665           Записывает в Chart.WorldScale значение FVector2f::ZeroVector
671 Объявляет — double End = FPlatformTime::Seconds();
673 Вызывает UE_LOGF(LogLayoutUV, VeryVerbose, "FindCharts: %ls", *FPlatformTime::PrettyTime(End - Begin) )
675 Возвращает Charts.Num()
```

<a id="sym-1465594"></a>

## FLayoutUV::FChartFinder::FindCharts::FCompareTris::FCompareTris

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 217 · function

```
FLayoutUV::FChartFinder::FindCharts::FCompareTris::FCompareTris(FDisjointSet * InDisjointSet)
```

AST · строки 217–219

```
218 Инициализирует — : DisjointSet( InDisjointSet )
219 Пустое тело функции.
```

<a id="sym-1465595"></a>

## FLayoutUV::FChartFinder::FindCharts::FCompareTris::operator ()

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 221 · function

```
bool FLayoutUV::FChartFinder::FindCharts::FCompareTris::operator ()(uint32 A,uint32 B) const
```

AST · строки 221–224

```
223 Возвращает (*DisjointSet)[A] < (*DisjointSet)[B]
```

<a id="sym-1465596"></a>

## FLayoutUV::FChartPacker::FindBestPacking

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 686 · function

```
bool FLayoutUV::FChartPacker::FindBestPacking(const TArray<FVector2f> & TexCoords,const TArray<uint32> & SortedTris,TArray<FMeshChart> & Charts)
```

Границы Ctags с фрагментами · строки 686–898

```
688 Если ( (uint32)Charts.Num() > TextureResolution * TextureResolution )
691   Возвращает false
694 Записывает в TotalUVArea значение 0.0f
695 Перебор — for (const FMeshChart& Chart : Charts)
697   Обновляет TotalUVArea операцией += с Chart.UVArea * Chart.WorldScale.X * Chart.WorldScale.Y
700 Если ( TotalUVArea <= 0.0f )
702   Возвращает false
705 Объявляет — uint64 StartCycles = FPlatformTime::Cycles64();
706 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FChartPacker::FindBestPacking)
709 Перебор — for (FMeshChart& Chart : Charts)
711   Записывает в Chart.PackingBias значение FVector2f::ZeroVector
712   Записывает в Chart.PackingScaleU значение FVector2f::ZeroVector
713   Записывает в Chart.PackingScaleV значение FVector2f::ZeroVector
714   Записывает в Chart.UVScale значение FVector2f::ZeroVector
717 Объявляет — FString InputHash = FMD5::HashBytes((uint8*)Charts.GetData(), Charts.Num() * Charts.GetTypeSize());
719 Ветка препроцессора — #if UE_EDITOR && (UE_BUILD_DEVELOPMENT || UE_BUILD_DEBUG)
723   Объявляет — FString InputHashTrace = CVarLayoutUVTracePackingForInputHash.GetValueOnAnyThread().TrimStartAndEnd();
724   Объявляет — const bool bTrace = InputHashTrace.Len() > 0 && InputHash.StartsWith(InputHashTrace);
725   Ветка препроцессора — #else
726     Объявляет — const bool bTrace = false;
730 Объявляет — const int32 MultithreadChartsCountThreshold = 100*1000;
731 Объявляет — const int32 MultithreadTextureResolutionThreshold = 1000;
732 Объявляет — const int32 MultithreadAheadWorkCount = 3;
734 Объявляет — const float LinearSearchStart = 0.5f;
735 Объявляет — const float LinearSearchStep = 0.5f;
736 Объявляет — const int32 BinarySearchSteps = 6;
738 Объявляет — float UVScaleFail = TextureResolution * FMath::Sqrt( 1.0f / TotalUVArea );
739 Объявляет — float UVScalePass = TextureResolution * FMath::Sqrt( LinearSearchStart / TotalUVArea );
742 Объявляет — TArray<FMeshChart> LastPassCharts;
743 Объявляет — TAtomic<bool> bAbort(false);
745 Операция — struct FThreadContext { TArray<FMeshChart> Charts; TFuture<bool> Result; float Efficiency = 0.0f; }
752 Объявляет — TArray<FThreadContext> ThreadContexts;
754 Объявляет — bool bShouldUseMultipleThreads = FApp::ShouldUseThreadingForPerformance() && !bTrace && Charts.Num() >= MultithreadChartsCountThreshold && TextureResolution >= MultithreadTextureResolutionThreshold;
760 Если ( bShouldUseMultipleThreads )
763   Вызывает ThreadContexts.SetNum(MultithreadAheadWorkCount)
767 Объявляет — float LastEfficiency = 0.0f;
769 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LinearSearch)
771 Цикл с условием — while(!bAbort)
774   Цикл — for (int32 Index = 0; Index < ThreadContexts.Num(); ++Index)
776     Записывает в ThreadContexts[Index].Charts значение Charts
777     Объявляет — float ThreadUVScale = UVScalePass * FMath::Pow(LinearSearchStep, Index + 1);
778     Записывает в ThreadContexts[Index].Result значение Async( EAsyncExecution::ThreadPool, [this, &ThreadContexts, &SortedTris, &TexCoords, &bAbort, ThreadUVScale, Index]() { TRACE_CPUPROFILER_EVENT_SCOPE(SearchStep); return PackCharts(ThreadContexts[Index].Charts, ThreadUVScale, TexCoords, SortedTris, ThreadContexts[Index].Efficiency, bAbort, false); } )
789   Если (bTrace)
791     Вызывает UE_LOGF(LogLayoutUV, Log, "[LAYOUTUV_TRACE] Scale %f", UVScalePass)
795   Объявляет — bool bFit = false;
797   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SearchStep)
798   Записывает в bFit значение PackCharts(Charts, UVScalePass, TexCoords, SortedTris, LastEfficiency, bAbort, bTrace)
802   Цикл — for (int32 Index = 0; Index < ThreadContexts.Num() + 1; ++Index)
805     Записывает в bFit значение Index == 0 ? bFit : ThreadContexts[Index - 1].Result.Get()
806     Если (bFit && !bAbort)
809       Записывает в bAbort значение true
811       Если (Index > 0)
813         Записывает в Charts значение ThreadContexts[Index - 1].Charts
814         Записывает в LastEfficiency значение ThreadContexts[Index - 1].Efficiency
817       Записывает в LastPassCharts значение Charts
820     Если (!bAbort)
822       Записывает в UVScaleFail значение UVScalePass
823       Обновляет UVScalePass операцией *= с LinearSearchStep
831 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BinarySearch)
833 Записывает в bAbort значение false
834 Цикл — for( int32 i = 0; i < BinarySearchSteps; i++ )
836   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SearchStep)
838   Объявляет — float UVScale = 0.5f * ( UVScaleFail + UVScalePass );
840   Если (bTrace)
842     Вызывает UE_LOGF(LogLayoutUV, Log, "[LAYOUTUV_TRACE] Scale %f", UVScale)
845   Объявляет — float Efficiency = 0.0f;
846   Объявляет — bool bFit = PackCharts(Charts, UVScale, TexCoords, SortedTris, Efficiency, bAbort, bTrace);
847   Если ( bFit )
849     Записывает в LastPassCharts значение Charts
850     Объявляет — float EfficiencyGainPercent = 100.0f * FMath::Abs(Efficiency - LastEfficiency);
851     Записывает в LastEfficiency значение Efficiency
854     Если (LayoutVersion >= ELightmapUVVersion::Segments2D && EfficiencyGainPercent <= 1.0f)
856       Выходит из ближайшего цикла или switch — break;
859     Записывает в UVScalePass значение UVScale
861   Иначе
863     Записывает в UVScaleFail значение UVScale
868 Если (LayoutVersion < ELightmapUVVersion::ScaleChartsOrderingFix)
876   Вызывает PackCharts(Charts, UVScalePass, TexCoords, SortedTris, LastEfficiency, bAbort, bTrace)
878 Иначе
881   Записывает в Charts значение LastPassCharts
884 Объявляет — FString OutputHash = FMD5::HashBytes((uint8*)Charts.GetData(), Charts.Num() * Charts.GetTypeSize());
887 Вызывает UE_LOGF(LogLayoutUV, Verbose, "FindBestPacking (Input Data MD5: %ls, Output Data MD5: %ls, LayoutVersion: %d, Efficiency: %0.2f %%)", *InputHash, *OutputHash, int(LayoutVersion), LastEfficiency*100)
889 Объявляет — static TAtomic<uint64> Count(0);
890 Объявляет — static TAtomic<uint64> TotalCycles(0);
891 Объявляет — static TAtomic<uint64> Efficiency(0);
893 Операция — FindBestPackingCount++
894 Обновляет FindBestPackingEfficiency операцией += с LastEfficiency*100000
895 Обновляет FindBestPackingCycles операцией += с FPlatformTime::Cycles64() - StartCycles
897 Возвращает true
```

<a id="sym-1465597"></a>

## FLayoutUV::FChartPacker::FindBestPacking::__anon6eec5c7d0102

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 782 · function

```
FLayoutUV::FChartPacker::FindBestPacking::__anon6eec5c7d0102()
```

Лямбда AST · строки 782–785

```
781 Захват лямбды — [this, &ThreadContexts, &SortedTris, &TexCoords, &bAbort, ThreadUVScale, Index]
783 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SearchStep)
784 Возвращает PackCharts(ThreadContexts[Index].Charts, ThreadUVScale, TexCoords, SortedTris, ThreadContexts[Index].Efficiency, bAbort, false)
```

<a id="sym-1465598"></a>

## FLayoutUV::ResetStats

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 900 · function

```
void FLayoutUV::ResetStats()
```

AST · строки 900–905

```
902 Записывает в FindBestPackingCount значение 0
903 Записывает в FindBestPackingEfficiency значение 0
904 Записывает в FindBestPackingCycles значение 0
```

<a id="sym-1465599"></a>

## FLayoutUV::LogStats

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 907 · function

```
void FLayoutUV::LogStats()
```

AST · строки 907–910

```
909 Вызывает UE_LOGF(LogLayoutUV, Log, "FindBestPacking (Total Time: %ls, Avg Efficiency: %f)", *FPlatformTime::PrettyTime(FPlatformTime::ToSeconds64(FindBestPackingCycles.Load())), double(FindBestPackingEfficiency.Load()) / (FindBestPackingCount.Load()*1000))
```

<a id="sym-1465600"></a>

## FLayoutUV::FChartPacker::ScaleCharts

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 912 · function

```
void FLayoutUV::FChartPacker::ScaleCharts(TArray<FMeshChart> & Charts,float UVScale)
```

Границы Ctags с фрагментами · строки 912–1055

```
914 Цикл — for( int32 i = 0; i < Charts.Num(); i++ )
916   Объявляет — FMeshChart& Chart = Charts[i];
917   Записывает в Chart.UVScale значение Chart.WorldScale * UVScale
920 Если ( LayoutVersion >= ELightmapUVVersion::ScaleChartsOrderingFix )
923   Вызывает Algo::IntroSort( Charts, []( const FMeshChart& A, const FMeshChart& B ) { return A.Id < B.Id; })
930 Ветка препроцессора — #if 1
931   Объявляет — float UniformScale = 1.0f;
932   Цикл — for( int i = 0; i < 1000; i++ )
934     Объявляет — uint32 NumMaxedOut = 0;
935     Объявляет — float ScaledUVArea = 0.0f;
936     Цикл — for( int32 ChartIndex = 0; ChartIndex < Charts.Num(); ChartIndex++ )
938       Объявляет — FMeshChart& Chart = Charts[ChartIndex];
940       Объявляет — FVector2f ChartSize = Chart.MaxUV - Chart.MinUV;
941       Объявляет — FVector2f ChartSizeScaled = ChartSize * Chart.UVScale * UniformScale;
943       Объявляет — const float MaxChartEdge = TextureResolution - 1.0f;
944       Объявляет — const float LongestChartEdge = FMath::Max( ChartSizeScaled.X, ChartSizeScaled.Y );
946       Объявляет — const float Epsilon = 0.01f;
947       Если ( LongestChartEdge + Epsilon > MaxChartEdge )
950         Записывает в Chart.UVScale.X значение MaxChartEdge / FMath::Max( ChartSize.X, ChartSize.Y )
951         Записывает в Chart.UVScale.Y значение MaxChartEdge / FMath::Max( ChartSize.X, ChartSize.Y )
952         Операция — NumMaxedOut++
954       Иначе
956         Обновляет Chart.UVScale.X операцией *= с UniformScale
957         Обновляет Chart.UVScale.Y операцией *= с UniformScale
960       Обновляет ScaledUVArea операцией += с Chart.UVArea * Chart.UVScale.X * Chart.UVScale.Y
963     Если ( NumMaxedOut == 0 )
966       Выходит из ближайшего цикла или switch — break;
969     Если ( NumMaxedOut == Charts.Num() )
972       Выходит из ближайшего цикла или switch — break;
977     Объявляет — float RebalanceScale = UVScale * FMath::Sqrt( TotalUVArea / ScaledUVArea );
978     Если ( RebalanceScale < 1.01f )
981       Выходит из ближайшего цикла или switch — break;
983     Записывает в UniformScale значение RebalanceScale
987 Ветка препроцессора — #if 1
988   Объявляет — float NonuniformScale = 1.0f;
989   Цикл — for( int i = 0; i < 1000; i++ )
991     Объявляет — uint32 NumMaxedOut = 0;
992     Объявляет — float ScaledUVArea = 0.0f;
993     Цикл — for( int32 ChartIndex = 0; ChartIndex < Charts.Num(); ChartIndex++ )
995       Объявляет — FMeshChart& Chart = Charts[ChartIndex];
997       Цикл — for( int k = 0; k < 2; k++ )
999         Объявляет — const float MaximumChartSize = TextureResolution - 1.0f;
1000         Объявляет — const float ChartSize = Chart.MaxUV[k] - Chart.MinUV[k];
1001         Объявляет — const float ChartSizeScaled = ChartSize * Chart.UVScale[k] * NonuniformScale;
1003         Объявляет — const float Epsilon = 0.01f;
1004         Если ( ChartSizeScaled + Epsilon > MaximumChartSize )
1007           Записывает в Chart.UVScale[k] значение MaximumChartSize / ChartSize
1008           Операция — NumMaxedOut++
1010         Иначе
1012           Обновляет Chart.UVScale[k] операцией *= с NonuniformScale
1016       Обновляет ScaledUVArea операцией += с Chart.UVArea * Chart.UVScale.X * Chart.UVScale.Y
1019     Если ( NumMaxedOut == 0 )
1022       Выходит из ближайшего цикла или switch — break;
1025     Если ( NumMaxedOut == Charts.Num() * 2 )
1028       Выходит из ближайшего цикла или switch — break;
1033     Объявляет — float RebalanceScale = UVScale * FMath::Sqrt( TotalUVArea / ScaledUVArea );
1034     Если ( RebalanceScale < 1.01f )
1037       Выходит из ближайшего цикла или switch — break;
1039     Записывает в NonuniformScale значение RebalanceScale
1044 Операция — struct FCompareCharts { FORCEINLINE bool operator()( const FMeshChart& A, const FMeshChart& B ) const { // Rect area FVector2f ChartRectA = ( A.MaxUV - A.MinUV ) * A.UVScale; FVector2f ChartRectB = ( B.MaxUV - B.MinUV ) * B.UVScale; return ChartRectA.X * ChartRectA.Y > ChartRectB.X * ChartRectB.Y; } }
1054 Вызывает Algo::IntroSort( Charts, FCompareCharts() )
```

<a id="sym-1465601"></a>

## FLayoutUV::FChartPacker::ScaleCharts::__anon6eec5c7d0202

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 924 · function

```
FLayoutUV::FChartPacker::ScaleCharts::__anon6eec5c7d0202( const FMeshChart& A, const FMeshChart& B )
```

Лямбда AST · строки 924–926

```
923 Захват лямбды — []
925 Возвращает A.Id < B.Id
```

<a id="sym-1465602"></a>

## FLayoutUV::FChartPacker::ScaleCharts::FCompareCharts::operator ()

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 1046 · function

```
bool FLayoutUV::FChartPacker::ScaleCharts::FCompareCharts::operator ()(const FMeshChart & A,const FMeshChart & B) const
```

AST · строки 1046–1052

```
1049 Объявляет — FVector2f ChartRectA = ( A.MaxUV - A.MinUV ) * A.UVScale;
1050 Объявляет — FVector2f ChartRectB = ( B.MaxUV - B.MinUV ) * B.UVScale;
1051 Возвращает ChartRectA.X * ChartRectA.Y > ChartRectB.X * ChartRectB.Y
```

<a id="sym-1465603"></a>

## GetTypeHash

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 1058 · function

```
uint32 GetTypeHash(const FMD5Hash & Hash)
```

AST · строки 1058–1062

```
1060 Объявляет — uint32* HashAsInt32 = (uint32*)Hash.GetBytes();
1061 Возвращает HashAsInt32[0] ^ HashAsInt32[1] ^ HashAsInt32[2] ^ HashAsInt32[3]
```

<a id="sym-1465604"></a>

## FLayoutUV::FChartPacker::PackCharts

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 1064 · function

```
bool FLayoutUV::FChartPacker::PackCharts(TArray<FMeshChart> & Charts,float UVScale,const TArray<FVector2f> & TexCoords,const TArray<uint32> & SortedTris,float & OutEfficiency,TAtomic<bool> & bAbort,bool bTrace)
```

Границы Ctags с фрагментами · строки 1064–1313

```
1066 Вызывает ScaleCharts( Charts, UVScale )
1067 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FChartPacker::PackCharts)
1069 Объявляет — FAllocator2D BestChartRaster(FAllocator2D::EMode::UsedSegments, TextureResolution, TextureResolution, LayoutVersion);
1070 Объявляет — FAllocator2D ChartRaster (FAllocator2D::EMode::UsedSegments, TextureResolution, TextureResolution, LayoutVersion);
1071 Объявляет — FAllocator2D LayoutRaster (FAllocator2D::EMode::FreeSegments, TextureResolution, TextureResolution, LayoutVersion);
1073 Объявляет — uint64 RasterizeCycles = 0;
1074 Объявляет — uint64 FindCycles = 0;
1076 Объявляет — double BeginPackCharts = FPlatformTime::Seconds();
1078 Записывает в OutEfficiency значение 0.0f
1079 Вызывает LayoutRaster.Clear()
1088 Объявляет — TMap<FMD5Hash, FVector2f> BestStartPos;
1091 Объявляет — const int32 BatchSize = 1024;
1092 Цикл — for( int32 ChartIndex = 0; ChartIndex < Charts.Num() && !bAbort.Load(EMemoryOrder::Relaxed);)
1094   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChartBatch)
1095   Цикл — for( int32 BatchIndex = 0; BatchIndex < BatchSize && ChartIndex < Charts.Num() && !bAbort.Load(EMemoryOrder::Relaxed); ++ChartIndex, ++BatchIndex)
1097     Объявляет — FMeshChart& Chart = Charts[ChartIndex];
1100     Объявляет — int32 BestOrientation = -1;
1101     Объявляет — FAllocator2D::FRect BestRect = { ~0u, ~0u, ~0u, ~0u };
1104     Объявляет — TFunction<bool (const FAllocator2D::FRect&)> IsBestRect;
1105     Если ( LayoutVersion >= ELightmapUVVersion::OptimalSurfaceArea )
1109       Записывает в IsBestRect значение [&BestRect](const FAllocator2D::FRect& Rect) { return ((Rect.X+Rect.W) + (Rect.Y+Rect.H)) < ((BestRect.X+BestRect.W) + (BestRect.Y+BestRect.H)); }
1115     Иначе
1117       Записывает в IsBestRect значение [this, &BestRect](const FAllocator2D::FRect& Rect) { return Rect.X + Rect.Y * TextureResolution < BestRect.X + BestRect.Y * TextureResolution; }
1124     Цикл — for( int32 Orientation = 0; Orientation < 8; Orientation++ )
1128       Вызывает OrientChart( Chart, Orientation)
1130       Объявляет — FVector2f ChartSize = Chart.MaxUV - Chart.MinUV;
1131       Записывает в ChartSize значение ChartSize.X * Chart.PackingScaleU + ChartSize.Y * Chart.PackingScaleV
1134       Объявляет — FAllocator2D::FRect Rect;
1135       Записывает в Rect.X значение 0
1136       Записывает в Rect.Y значение 0
1137       Записывает в Rect.W значение FMath::CeilToInt( FMath::Abs( ChartSize.X ) + 1.0f )
1138       Записывает в Rect.H значение FMath::CeilToInt( FMath::Abs( ChartSize.Y ) + 1.0f )
1141       Записывает в Rect.W значение FMath::Min( TextureResolution, Rect.W )
1142       Записывает в Rect.H значение FMath::Min( TextureResolution, Rect.H )
1144       Объявляет — const bool bRectPack = false;
1146       Если ( bRectPack )
1148         Если ( LayoutRaster.Find( Rect ) )
1150           Если ( IsBestRect(Rect) )
1152             Записывает в BestOrientation значение Orientation
1153             Записывает в BestRect значение Rect
1156         Иначе
1158           Переходит к следующей итерации — continue;
1161       Иначе
1163         Если ( LayoutVersion >= ELightmapUVVersion::Segments && Orientation % 4 == 1 )
1165           Вызывает ChartRaster.FlipX( Rect )
1167         Иначе
1167           Если ( LayoutVersion >= ELightmapUVVersion::Segments && Orientation % 4 == 3 )
1169             Вызывает ChartRaster.FlipY( Rect )
1171           Иначе
1173             Объявляет — int32 BeginRasterize = FPlatformTime::Cycles();
1174             Вызывает RasterizeChart( Chart, TexCoords, SortedTris, Rect.W , Rect.H, ChartRaster)
1175             Обновляет RasterizeCycles операцией += с FPlatformTime::Cycles() - BeginRasterize
1178         Объявляет — bool bFound = false;
1180         Объявляет — uint32 BeginFind = FPlatformTime::Cycles();
1181         Если ( LayoutVersion == ELightmapUVVersion::BitByBit )
1183           Записывает в bFound значение LayoutRaster.FindBitByBit( Rect, ChartRaster )
1185         Иначе
1185           Если ( LayoutVersion >= ELightmapUVVersion::Segments )
1188             Объявляет — FAllocator2D::FRect RasterRect = Rect;
1189             Записывает в RasterRect.W значение ChartRaster.GetRasterWidth()
1190             Записывает в RasterRect.H значение ChartRaster.GetRasterHeight()
1196             Если (RasterRect.H == 0 && RasterRect.W == 0)
1198               Записывает в Rect.X значение 0
1199               Записывает в Rect.Y значение 0
1200               Записывает в bFound значение true
1202             Иначе
1204               Объявляет — FMD5Hash RasterMD5 = ChartRaster.GetRasterMD5();
1205               Объявляет — FVector2f* StartPos = BestStartPos.Find(RasterMD5);
1207               Если (StartPos)
1209                 Записывает в RasterRect.X значение StartPos->X
1210                 Записывает в RasterRect.Y значение StartPos->Y
1213               Вызывает LayoutRaster.ResetStats()
1214               Записывает в bFound значение LayoutRaster.FindWithSegments(RasterRect, ChartRaster, IsBestRect)
1215               Если (bFound)
1218                 Вызывает BestStartPos.Add(RasterMD5, FVector2f(RasterRect.X, RasterRect.Y))
1226                 Если (LayoutVersion < ELightmapUVVersion::Segments2D && (Rect.X != RasterRect.X || Rect.Y != RasterRect.Y))
1228                   Записывает в Rect.X значение RasterRect.X
1229                   Записывает в Rect.Y значение RasterRect.Y
1231                   Записывает в bFound значение LayoutRaster.FindWithSegments(Rect, ChartRaster, IsBestRect)
1233                 Иначе
1236                   Записывает в Rect.X значение RasterRect.X
1237                   Записывает в Rect.Y значение RasterRect.Y
1241               Вызывает LayoutRaster.PublishStats(ChartIndex, Orientation, bFound, Rect, BestRect, RasterMD5, IsBestRect)
1245         Обновляет FindCycles операцией += с FPlatformTime::Cycles() - BeginFind
1247         Если (bTrace)
1249           Вызывает UE_LOGF(LogLayoutUV, Log, "[LAYOUTUV_TRACE] Chart %d Orientation %d Found = %d Rect = %d,%d,%d,%d\n", ChartIndex, Orientation, bFound ? 1 : 0, Rect.X, Rect.Y, Rect.W, Rect.H)
1252         Если ( bFound )
1254           Если ( IsBestRect(Rect) )
1256             Записывает в BestChartRaster значение ChartRaster
1258             Записывает в BestOrientation значение Orientation
1259             Записывает в BestRect значение Rect
1261             Если ( BestRect.X == 0 && BestRect.Y == 0 )
1264               Выходит из ближайшего цикла или switch — break;
1268         Иначе
1270           Переходит к следующей итерации — continue;
1275     Если ( BestOrientation >= 0 )
1278       Вызывает OrientChart( Chart, BestOrientation )
1280       Вызывает LayoutRaster.Alloc( BestRect, BestChartRaster )
1282       Обновляет Chart.PackingBias.X операцией += с BestRect.X
1283       Обновляет Chart.PackingBias.Y операцией += с BestRect.Y
1285     Иначе
1287       Если (bTrace)
1289         Вызывает UE_LOGF(LogLayoutUV, Log, "[LAYOUTUV_TRACE] Chart %d Found no orientation that fit\n", ChartIndex)
1292       Возвращает false
1297 Если (bAbort)
1299   Возвращает false
1302 Объявляет — const uint32 TotalTexels = TextureResolution * TextureResolution;
1303 Объявляет — const uint32 UsedTexels = LayoutRaster.GetUsedTexels();
1305 Записывает в OutEfficiency значение float( UsedTexels ) / TotalTexels
1306 Объявляет — double EndPackCharts = FPlatformTime::Seconds();
1308 Вызывает UE_LOGF(LogLayoutUV, VeryVerbose, "PackCharts: %ls", *FPlatformTime::PrettyTime(EndPackCharts - BeginPackCharts))
1309 Вызывает UE_LOGF(LogLayoutUV, VeryVerbose, "  Rasterize: %llu", RasterizeCycles)
1310 Вызывает UE_LOGF(LogLayoutUV, VeryVerbose, "  Find: %llu", FindCycles)
1312 Возвращает true
```

<a id="sym-1465605"></a>

## FLayoutUV::FChartPacker::PackCharts::__anon6eec5c7d0302

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 1111 · function

```
FLayoutUV::FChartPacker::PackCharts::__anon6eec5c7d0302(const FAllocator2D::FRect& Rect)
```

Лямбда AST · строки 1111–1113

```
1110 Захват лямбды — [&BestRect]
1112 Возвращает ((Rect.X+Rect.W) + (Rect.Y+Rect.H)) < ((BestRect.X+BestRect.W) + (BestRect.Y+BestRect.H))
```

<a id="sym-1465606"></a>

## FLayoutUV::FChartPacker::PackCharts::__anon6eec5c7d0402

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 1119 · function

```
FLayoutUV::FChartPacker::PackCharts::__anon6eec5c7d0402(const FAllocator2D::FRect& Rect)
```

Лямбда AST · строки 1119–1121

```
1118 Захват лямбды — [this, &BestRect]
1120 Возвращает Rect.X + Rect.Y * TextureResolution < BestRect.X + BestRect.Y * TextureResolution
```

<a id="sym-1465607"></a>

## FLayoutUV::FChartPacker::OrientChart

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 1315 · function

```
void FLayoutUV::FChartPacker::OrientChart(FMeshChart & Chart,int32 Orientation)
```

Границы Ctags · строки 1315–1368

```
1317 Выбор ветви — switch( Orientation )
1319   Ветка 0
1321     Записывает в Chart.PackingScaleU значение FVector2f( Chart.UVScale.X, 0 )
1322     Записывает в Chart.PackingScaleV значение FVector2f( 0, Chart.UVScale.Y )
1323     Записывает в Chart.PackingBias значение -Chart.MinUV.X * Chart.PackingScaleU - Chart.MinUV.Y * Chart.PackingScaleV + 0.5f
1324     Выходит из ближайшего цикла или switch — break;
1325   Ветка 1
1327     Записывает в Chart.PackingScaleU значение FVector2f( -Chart.UVScale.X, 0 )
1328     Записывает в Chart.PackingScaleV значение FVector2f( 0, Chart.UVScale.Y )
1329     Записывает в Chart.PackingBias значение -Chart.MaxUV.X * Chart.PackingScaleU - Chart.MinUV.Y * Chart.PackingScaleV + 0.5f
1330     Выходит из ближайшего цикла или switch — break;
1331   Ветка 2
1333     Записывает в Chart.PackingScaleU значение FVector2f( 0, -Chart.UVScale.X )
1334     Записывает в Chart.PackingScaleV значение FVector2f( Chart.UVScale.Y, 0 )
1335     Записывает в Chart.PackingBias значение -Chart.MaxUV.X * Chart.PackingScaleU - Chart.MinUV.Y * Chart.PackingScaleV + 0.5f
1336     Выходит из ближайшего цикла или switch — break;
1337   Ветка 3
1339     Записывает в Chart.PackingScaleU значение FVector2f( 0, Chart.UVScale.X )
1340     Записывает в Chart.PackingScaleV значение FVector2f( Chart.UVScale.Y, 0 )
1341     Записывает в Chart.PackingBias значение -Chart.MinUV.X * Chart.PackingScaleU - Chart.MinUV.Y * Chart.PackingScaleV + 0.5f
1342     Выходит из ближайшего цикла или switch — break;
1343   Ветка 4
1345     Записывает в Chart.PackingScaleU значение FVector2f( -Chart.UVScale.X, 0 )
1346     Записывает в Chart.PackingScaleV значение FVector2f( 0, -Chart.UVScale.Y )
1347     Записывает в Chart.PackingBias значение -Chart.MaxUV.X * Chart.PackingScaleU - Chart.MaxUV.Y * Chart.PackingScaleV + 0.5f
1348     Выходит из ближайшего цикла или switch — break;
1349   Ветка 5
1351     Записывает в Chart.PackingScaleU значение FVector2f( Chart.UVScale.X, 0 )
1352     Записывает в Chart.PackingScaleV значение FVector2f( 0, -Chart.UVScale.Y )
1353     Записывает в Chart.PackingBias значение -Chart.MinUV.X * Chart.PackingScaleU - Chart.MaxUV.Y * Chart.PackingScaleV + 0.5f
1354     Выходит из ближайшего цикла или switch — break;
1355   Ветка 6
1357     Записывает в Chart.PackingScaleU значение FVector2f( 0, Chart.UVScale.X )
1358     Записывает в Chart.PackingScaleV значение FVector2f( -Chart.UVScale.Y, 0 )
1359     Записывает в Chart.PackingBias значение -Chart.MinUV.X * Chart.PackingScaleU - Chart.MaxUV.Y * Chart.PackingScaleV + 0.5f
1360     Выходит из ближайшего цикла или switch — break;
1361   Ветка 7
1363     Записывает в Chart.PackingScaleU значение FVector2f( 0, -Chart.UVScale.X )
1364     Записывает в Chart.PackingScaleV значение FVector2f( -Chart.UVScale.Y, 0 )
1365     Записывает в Chart.PackingBias значение -Chart.MaxUV.X * Chart.PackingScaleU - Chart.MaxUV.Y * Chart.PackingScaleV + 0.5f
1366     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1465608"></a>

## RasterizeTriangle

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 1374 · function

```
void RasterizeTriangle(FAllocator2D & Shader,const FVector2f Points[3],int32 ScissorWidth,int32 ScissorHeight)
```

AST · строки 1374–1449

```
1376 Объявляет — const FVector2f HalfPixel( 0.5f, 0.5f );
1377 Объявляет — FVector2f p0 = Points[0] - HalfPixel;
1378 Объявляет — FVector2f p1 = Points[1] - HalfPixel;
1379 Объявляет — FVector2f p2 = Points[2] - HalfPixel;
1382 Объявляет — float Facing = ( p0.X - p1.X ) * ( p2.Y - p0.Y ) - ( p0.Y - p1.Y ) * ( p2.X - p0.X );
1383 Если ( Facing < 0.0f )
1385   Вызывает Swap( p0, p2 )
1389 Объявляет — const int32 X0 = (int32)( 16.0f * p0.X + 0.5f );
1390 Объявляет — const int32 X1 = (int32)( 16.0f * p1.X + 0.5f );
1391 Объявляет — const int32 X2 = (int32)( 16.0f * p2.X + 0.5f );
1393 Объявляет — const int32 Y0 = (int32)( 16.0f * p0.Y + 0.5f );
1394 Объявляет — const int32 Y1 = (int32)( 16.0f * p1.Y + 0.5f );
1395 Объявляет — const int32 Y2 = (int32)( 16.0f * p2.Y + 0.5f );
1398 Объявляет — int32 MinX = ( FMath::Min3( X0, X1, X2 ) - Dilate + 15 ) / 16;
1399 Объявляет — int32 MaxX = ( FMath::Max3( X0, X1, X2 ) + Dilate + 15 ) / 16;
1400 Объявляет — int32 MinY = ( FMath::Min3( Y0, Y1, Y2 ) - Dilate + 15 ) / 16;
1401 Объявляет — int32 MaxY = ( FMath::Max3( Y0, Y1, Y2 ) + Dilate + 15 ) / 16;
1404 Записывает в MinX значение FMath::Clamp( MinX, 0, ScissorWidth )
1405 Записывает в MaxX значение FMath::Clamp( MaxX, 0, ScissorWidth )
1406 Записывает в MinY значение FMath::Clamp( MinY, 0, ScissorHeight )
1407 Записывает в MaxY значение FMath::Clamp( MaxY, 0, ScissorHeight )
1410 Объявляет — const int32 DX01 = X0 - X1;
1411 Объявляет — const int32 DX12 = X1 - X2;
1412 Объявляет — const int32 DX20 = X2 - X0;
1414 Объявляет — const int32 DY01 = Y0 - Y1;
1415 Объявляет — const int32 DY12 = Y1 - Y2;
1416 Объявляет — const int32 DY20 = Y2 - Y0;
1419 Объявляет — int32 C0 = DY01 * X0 - DX01 * Y0;
1420 Объявляет — int32 C1 = DY12 * X1 - DX12 * Y1;
1421 Объявляет — int32 C2 = DY20 * X2 - DX20 * Y2;
1424 Обновляет C0 операцией += с ( DY01 < 0 || ( DY01 == 0 && DX01 > 0 ) ) ? 0 : -1
1425 Обновляет C1 операцией += с ( DY12 < 0 || ( DY12 == 0 && DX12 > 0 ) ) ? 0 : -1
1426 Обновляет C2 операцией += с ( DY20 < 0 || ( DY20 == 0 && DX20 > 0 ) ) ? 0 : -1
1429 Обновляет C0 операцией += с ( abs(DX01) + abs(DY01) ) * Dilate
1430 Обновляет C1 операцией += с ( abs(DX12) + abs(DY12) ) * Dilate
1431 Обновляет C2 операцией += с ( abs(DX20) + abs(DY20) ) * Dilate
1433 Цикл — for( int32 y = MinY; y < MaxY; y++ )
1435   Цикл — for( int32 x = MinX; x < MaxX; x++ )
1438     Объявляет — int32 IsInside;
1439     Записывает в IsInside значение C0 + (DX01 * y - DY01 * x) * 16
1440     Обновляет IsInside операцией |= с C1 + (DX12 * y - DY12 * x) * 16
1441     Обновляет IsInside операцией |= с C2 + (DX20 * y - DY20 * x) * 16
1443     Если ( IsInside >= 0 )
1445       Вызывает Shader.SetBit( x, y )
```

<a id="sym-1465609"></a>

## FLayoutUV::FChartPacker::RasterizeChart

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 1451 · function

```
void FLayoutUV::FChartPacker::RasterizeChart(const FMeshChart & Chart,const TArray<FVector2f> & TexCoords,const TArray<uint32> & SortedTris,uint32 RectW,uint32 RectH,FAllocator2D & OutChartRaster)
```

Границы Ctags · строки 1451–1476

```
1458 Вызывает OutChartRaster.Clear()
1460 Цикл — for( uint32 Tri = Chart.FirstTri; Tri < Chart.LastTri; Tri++ )
1462   Объявляет — FVector2f Points[3];
1463   Цикл — for ( int k = 0; k < 3; k++ )
1465     Объявляет — const FVector2f& UV = TexCoords[ 3 * SortedTris[ Tri ] + k ];
1466     Записывает в Points[k] значение UV.X * Chart.PackingScaleU + UV.Y * Chart.PackingScaleV + Chart.PackingBias
1469   Вызывает RasterizeTriangle< 16 >( OutChartRaster, Points, RectW, RectH )
1472 Если ( LayoutVersion >= ELightmapUVVersion::Segments )
1474   Вызывает OutChartRaster.CreateUsedSegments()
```

<a id="sym-1465610"></a>

## FLayoutUV::FindBestPacking

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 1478 · function

```
bool FLayoutUV::FindBestPacking(uint32 InTextureResolution)
```

AST · строки 1478–1484

```
1480 Объявляет — FChartPacker Packer(MeshView, LayoutVersion, InTextureResolution);
1481 Объявляет — bool bPackingFound = Packer.FindBestPacking(MeshTexCoords, MeshSortedTris, MeshCharts);
1482 Записывает в PackedTextureResolution значение bPackingFound ? InTextureResolution : 0
1483 Возвращает bPackingFound
```

<a id="sym-1465611"></a>

## FLayoutUV::CommitPackedUVs

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 1486 · function

```
void FLayoutUV::CommitPackedUVs()
```

AST с фрагментами · строки 1486–1518

```
1488 Если (PackedTextureResolution == 0)
1490   Завершает вызов без значения
1493 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLayoutUV::CommitPackedUVs) // Alloc new UV channel MeshView.InitOutputTexcoords(MeshTexCoords.Num())
1499 Цикл — for( int32 i = 0; i < MeshCharts.Num(); i++ )
1501   Объявляет — FMeshChart& Chart = MeshCharts[i];
1503   Обновляет Chart.PackingScaleU операцией /= с PackedTextureResolution
1504   Обновляет Chart.PackingScaleV операцией /= с PackedTextureResolution
1505   Обновляет Chart.PackingBias операцией /= с PackedTextureResolution
1507   Цикл — for( uint32 Tri = Chart.FirstTri; Tri < Chart.LastTri; Tri++ )
1509     Цикл — for( int k = 0; k < 3; k++ )
1511       Объявляет — uint32 Index = 3 * MeshSortedTris[ Tri ] + k;
1512       Объявляет — const FVector2f& UV = MeshTexCoords[ Index ];
1513       Объявляет — FVector2f TransformedUV = UV.X * Chart.PackingScaleU + UV.Y * Chart.PackingScaleV + Chart.PackingBias;
1514       Вызывает MeshView.SetOutputTexcoord(Index, TransformedUV)
```

<a id="sym-1465612"></a>

## FLayoutUV::FChartFinder::PositionsMatch

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 1520 · function

```
bool FLayoutUV::FChartFinder::PositionsMatch(uint32 a,uint32 b) const
```

Границы Ctags · строки 1520–1523

```
1522 Возвращает ( MeshView.GetPosition(a) - MeshView.GetPosition(b) ).IsNearlyZero( THRESH_POINTS_ARE_SAME )
```

<a id="sym-1465613"></a>

## FLayoutUV::FChartFinder::NormalsMatch

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 1525 · function

```
bool FLayoutUV::FChartFinder::NormalsMatch(uint32 a,uint32 b) const
```

Границы Ctags · строки 1525–1528

```
1527 Возвращает ( MeshView.GetNormal(a) - MeshView.GetNormal(b) ).IsNearlyZero( THRESH_NORMALS_ARE_SAME )
```

<a id="sym-1465614"></a>

## FLayoutUV::FChartFinder::UVsMatch

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 1530 · function

```
bool FLayoutUV::FChartFinder::UVsMatch(uint32 a,uint32 b) const
```

Границы Ctags · строки 1530–1533

```
1532 Возвращает ( MeshView.GetInputTexcoord(a) - MeshView.GetInputTexcoord(b) ).IsNearlyZero(UVLAYOUT_THRESH_UVS_ARE_SAME)
```

<a id="sym-1465615"></a>

## FLayoutUV::FChartFinder::VertsMatch

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 1535 · function

```
bool FLayoutUV::FChartFinder::VertsMatch(uint32 a,uint32 b) const
```

Границы Ctags · строки 1535–1538

```
1537 Возвращает PositionsMatch( a, b ) && UVsMatch( a, b )
```

<a id="sym-1465616"></a>

## FLayoutUV::FChartFinder::TriangleUVArea

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 1541 · function

```
float FLayoutUV::FChartFinder::TriangleUVArea(uint32 Tri) const
```

Границы Ctags · строки 1541–1552

```
1543 Объявляет — FVector2f UVs[3];
1544 Цикл — for( int k = 0; k < 3; k++ )
1546   Записывает в UVs[k] значение MeshView.GetInputTexcoord(3 * Tri + k)
1549 Объявляет — FVector2f EdgeUV1 = UVs[1] - UVs[0];
1550 Объявляет — FVector2f EdgeUV2 = UVs[2] - UVs[0];
1551 Возвращает 0.5f * ( EdgeUV1.X * EdgeUV2.Y - EdgeUV1.Y * EdgeUV2.X )
```

<a id="sym-1465617"></a>

## FLayoutUV::FChartFinder::DisconnectChart

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 1554 · function

```
void FLayoutUV::FChartFinder::DisconnectChart(TArray<FMeshChart> & Charts,FMeshChart & Chart,uint32 Side)
```

Границы Ctags · строки 1554–1561

```
1556 Если ( Chart.Join[ Side ] != -1 )
1558   Записывает в Charts[ Chart.Join[ Side ] ].Join[ Side ^ 1 ] значение -1
1559   Записывает в Chart.Join[ Side ] значение -1
```

<a id="sym-1465618"></a>

## FLayoutUV::FChartFinder::GetUVEqualityThreshold

Source/Runtime/MeshUtilitiesCommon/Private/LayoutUV.cpp, строка 1563 · function

```
float FLayoutUV::FChartFinder::GetUVEqualityThreshold() const
```

Границы Ctags · строки 1563–1566

```
1565 Возвращает LayoutVersion >= ELightmapUVVersion::SmallChartPacking ? NEW_UVS_ARE_SAME : LEGACY_UVS_ARE_SAME
```

<a id="sym-1465619"></a>

## FOverlappingCornersArrayMeshView::FOverlappingCornersArrayMeshView

Source/Runtime/MeshUtilitiesCommon/Private/OverlappingCorners.cpp, строка 12 · function

```
FOverlappingCornersArrayMeshView::FOverlappingCornersArrayMeshView(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices)
```

AST · строки 12–16

```
13 Инициализирует — : Vertices(InVertices) , Indices(InIndices)
15 Пустое тело функции.
```

<a id="sym-1465620"></a>

## FOverlappingCornersArrayMeshView::GetNumIndices

Source/Runtime/MeshUtilitiesCommon/Private/OverlappingCorners.cpp, строка 19 · function

```
uint32 FOverlappingCornersArrayMeshView::GetNumIndices() const
```

Возвращает результат Indices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает Indices.Num()
```

<a id="sym-1465621"></a>

## FOverlappingCornersArrayMeshView::GetPosition

Source/Runtime/MeshUtilitiesCommon/Private/OverlappingCorners.cpp, строка 20 · function

```
FVector3f FOverlappingCornersArrayMeshView::GetPosition(uint32 Index) const
```

AST · строки 20–20

```
20 Возвращает Vertices[Indices[Index]]
```

<a id="sym-1465622"></a>

## FOverlappingCornersArrayMeshView::GetNormal

Source/Runtime/MeshUtilitiesCommon/Private/OverlappingCorners.cpp, строка 22 · function

```
FVector3f FOverlappingCornersArrayMeshView::GetNormal(uint32 Index) const
```

AST · строки 22–22

```
22 Вызывает check(0)
22 Возвращает FVector3f()
```

<a id="sym-1465623"></a>

## FOverlappingCornersArrayMeshView::GetInputTexcoord

Source/Runtime/MeshUtilitiesCommon/Private/OverlappingCorners.cpp, строка 23 · function

```
FVector2f FOverlappingCornersArrayMeshView::GetInputTexcoord(uint32 Index) const
```

AST · строки 23–23

```
23 Вызывает check(0)
23 Возвращает FVector2f()
```

<a id="sym-1465624"></a>

## FOverlappingCornersArrayMeshView::InitOutputTexcoords

Source/Runtime/MeshUtilitiesCommon/Private/OverlappingCorners.cpp, строка 24 · function

```
void FOverlappingCornersArrayMeshView::InitOutputTexcoords(uint32 Num)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 24–24

```
24 Вызывает check(0)
```

<a id="sym-1465625"></a>

## FOverlappingCornersArrayMeshView::SetOutputTexcoord

Source/Runtime/MeshUtilitiesCommon/Private/OverlappingCorners.cpp, строка 25 · function

```
void FOverlappingCornersArrayMeshView::SetOutputTexcoord(uint32 Index,const FVector2f & Value)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 25–25

```
25 Вызывает check(0)
```

<a id="sym-1465626"></a>

## FOverlappingCorners::FOverlappingCorners

Source/Runtime/MeshUtilitiesCommon/Private/OverlappingCorners.cpp, строка 29 · function

```
FOverlappingCorners::FOverlappingCorners(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,float ComparisonThreshold)
```

AST · строки 29–32

```
30 Инициализирует — : FOverlappingCorners(FOverlappingCornersArrayMeshView(InVertices, InIndices), ComparisonThreshold)
31 Пустое тело функции.
```

<a id="sym-1465627"></a>

## FOverlappingCorners::FOverlappingCorners

Source/Runtime/MeshUtilitiesCommon/Private/OverlappingCorners.cpp, строка 34 · function

```
FOverlappingCorners::FOverlappingCorners(const FLayoutUV::IMeshView & MeshView,float ComparisonThreshold)
```

AST · строки 34–71

```
36 Объявляет — const int32 NumWedges = MeshView.GetNumIndices();
39 Объявляет — TArray<FIndexAndZ> VertIndexAndZ;
40 Вызывает VertIndexAndZ.Reserve(NumWedges)
41 Цикл — for (int32 WedgeIndex = 0; WedgeIndex < NumWedges; WedgeIndex++)
43   Вызывает VertIndexAndZ.Emplace(WedgeIndex, MeshView.GetPosition(WedgeIndex))
47 Вызывает VertIndexAndZ.Sort(FCompareIndexAndZ())
49 Вызывает Init(NumWedges)
52 Цикл — for (int32 i = 0; i < VertIndexAndZ.Num(); i++)
55   Цикл — for (int32 j = i + 1; j < VertIndexAndZ.Num(); j++)
57     Если (FMath::Abs(VertIndexAndZ[j].Z - VertIndexAndZ[i].Z) > ComparisonThreshold)
58       Выходит из ближайшего цикла или switch — break;
60     Объявляет — const FVector3f& PositionA = MeshView.GetPosition(VertIndexAndZ[i].Index);
61     Объявляет — const FVector3f& PositionB = MeshView.GetPosition(VertIndexAndZ[j].Index);
63     Если (PointsEqual(PositionA, PositionB, ComparisonThreshold))
65       Вызывает Add(VertIndexAndZ[i].Index, VertIndexAndZ[j].Index)
70 Вызывает FinishAdding()
```

<a id="sym-1465628"></a>

## FOverlappingCorners::Init

Source/Runtime/MeshUtilitiesCommon/Private/OverlappingCorners.cpp, строка 73 · function

```
void FOverlappingCorners::Init(int32 NumIndices)
```

AST · строки 73–82

```
75 Вызывает Arrays.Reset()
76 Вызывает Sets.Reset()
77 Записывает в bFinishedAdding значение false
79 Вызывает IndexBelongsTo.Reset(NumIndices)
80 Вызывает IndexBelongsTo.AddUninitialized(NumIndices)
81 Вызывает FMemory::Memset(IndexBelongsTo.GetData(), 0xFF, NumIndices * sizeof(int32))
```

<a id="sym-1465629"></a>

## FOverlappingCorners::Add

Source/Runtime/MeshUtilitiesCommon/Private/OverlappingCorners.cpp, строка 84 · function

```
void FOverlappingCorners::Add(int32 Key,int32 Value)
```

AST · строки 84–129

```
86 Вызывает check(Key != Value)
87 Вызывает check(bFinishedAdding == false)
89 Объявляет — int32 ContainerIndex = IndexBelongsTo[Key];
90 Если (ContainerIndex == INDEX_NONE)
92   Записывает в ContainerIndex значение Arrays.Num()
93   Объявляет — TArray<int32>& Container = Arrays.AddDefaulted_GetRef();
94   Вызывает Container.Reserve(6)
95   Вызывает Container.Add(Key)
96   Вызывает Container.Add(Value)
97   Записывает в IndexBelongsTo[Key] значение ContainerIndex
98   Записывает в IndexBelongsTo[Value] значение ContainerIndex
100 Иначе
102   Записывает в IndexBelongsTo[Value] значение ContainerIndex
104   Объявляет — TArray<int32>& ArrayContainer = Arrays[ContainerIndex];
105   Если (ArrayContainer.Num() == 1)
108     Вызывает Sets[ArrayContainer.Last()].Add(Value)
110   Иначе
113     Вызывает ArrayContainer.AddUnique(Value)
116     Если (ArrayContainer.Num() > 12)
118       Объявляет — int32 SetIndex = Sets.Num();
119       Объявляет — TSet<int32>& Set = Sets.AddDefaulted_GetRef();
120       Вызывает Set.Append(ArrayContainer)
124       Вызывает ArrayContainer.Reset(1)
125       Вызывает ArrayContainer.Add(SetIndex)
```

<a id="sym-1465630"></a>

## FOverlappingCorners::FinishAdding

Source/Runtime/MeshUtilitiesCommon/Private/OverlappingCorners.cpp, строка 131 · function

```
void FOverlappingCorners::FinishAdding()
```

AST · строки 131–156

```
133 Вызывает check(bFinishedAdding == false)
135 Перебор — for (TArray<int32>& Array : Arrays)
139   Если (Array.Num() == 1)
141     Объявляет — TSet<int32>& Set = Sets[Array.Last()];
142     Вызывает Array.Reset(Set.Num())
143     Перебор — for (int32 i : Set)
145       Вызывает Array.Add(i)
150   Вызывает Array.Sort()
153 Вызывает Sets.Empty()
155 Записывает в bFinishedAdding значение true
```

<a id="sym-1465631"></a>

## FOverlappingCorners::GetAllocatedSize

Source/Runtime/MeshUtilitiesCommon/Private/OverlappingCorners.cpp, строка 158 · function

```
uint32 FOverlappingCorners::GetAllocatedSize(void) const
```

AST · строки 158–175

```
160 Объявляет — uint32 BaseMemoryAllocated = IndexBelongsTo.GetAllocatedSize() + Arrays.GetAllocatedSize() + Sets.GetAllocatedSize();
162 Объявляет — uint32 ArraysMemory = 0;
163 Перебор — for (const TArray<int32>& ArrayIt : Arrays)
165   Обновляет ArraysMemory операцией += с ArrayIt.GetAllocatedSize()
168 Объявляет — uint32 SetsMemory = 0;
169 Перебор — for (const TSet<int32>& SetsIt : Sets)
171   Обновляет SetsMemory операцией += с SetsIt.GetAllocatedSize()
174 Возвращает BaseMemoryAllocated + ArraysMemory + SetsMemory
```

<a id="sym-1465632"></a>

## FAllocator2D::FSegment::operator <

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 45 · function

```
bool FAllocator2D::FSegment::operator <(const FSegment & Other) const
```

Результат определяет оператор < для левого операнда StartPos и правого операнда Other.StartPos.

AST · строки 45–45

```
45 Возвращает StartPos < Other.StartPos
```

<a id="sym-1465633"></a>

## FAllocator2D::FAllocator2D

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 64 · prototype

```
FAllocator2D::FAllocator2D(EMode Mode,uint32 Width,uint32 Height,ELightmapUVVersion LayoutVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1465634"></a>

## FAllocator2D::Clear

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 67 · prototype

```
void FAllocator2D::Clear()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465547)

Комментарий исходника

```
Must clear before using
```

<a id="sym-1465635"></a>

## FAllocator2D::Find

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 69 · prototype

```
bool FAllocator2D::Find(FRect & Rect)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465551)

<a id="sym-1465636"></a>

## FAllocator2D::Test

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 70 · prototype

```
bool FAllocator2D::Test(FRect Rect)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465673)

<a id="sym-1465637"></a>

## FAllocator2D::Alloc

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 71 · prototype

```
void FAllocator2D::Alloc(FRect Rect)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465556)

<a id="sym-1465638"></a>

## FAllocator2D::FindBitByBit

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 73 · prototype

```
bool FAllocator2D::FindBitByBit(FRect & Rect,const FAllocator2D & Other)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465553)

<a id="sym-1465639"></a>

## FAllocator2D::FindWithSegments

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 74 · prototype

```
bool FAllocator2D::FindWithSegments(FRect & Rect,const FAllocator2D & Other,TFunctionRef<bool (const FAllocator2D::FRect &)> IsBestRect) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1465640"></a>

## FAllocator2D::Test

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 75 · prototype

```
bool FAllocator2D::Test(FRect Rect,const FAllocator2D & Other)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465674)

<a id="sym-1465641"></a>

## FAllocator2D::Alloc

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 76 · prototype

```
void FAllocator2D::Alloc(FRect Rect,const FAllocator2D & Other)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465557)

<a id="sym-1465642"></a>

## FAllocator2D::GetBit

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 78 · prototype

```
uint64 FAllocator2D::GetBit(uint32 x,uint32 y) const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465670)

<a id="sym-1465643"></a>

## FAllocator2D::SetBit

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 79 · prototype

```
void FAllocator2D::SetBit(uint32 x,uint32 y)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465671)

<a id="sym-1465644"></a>

## FAllocator2D::ClearBit

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 80 · prototype

```
void FAllocator2D::ClearBit(uint32 x,uint32 y)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465672)

<a id="sym-1465645"></a>

## FAllocator2D::CreateUsedSegments

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 82 · prototype

```
void FAllocator2D::CreateUsedSegments()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465565)

<a id="sym-1465646"></a>

## FAllocator2D::MergeRun

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 83 · prototype

```
void FAllocator2D::MergeRun(FRun & Run,const FRun & OtherRun,uint32 RectOffset,uint32 RectLength,uint32 PrimaryResolution,uint32 PerpendicularResolution)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465569)

<a id="sym-1465647"></a>

## FAllocator2D::MergeSegments

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 84 · prototype

```
void FAllocator2D::MergeSegments(const FRect & Rect,const FAllocator2D & Other)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465570)

<a id="sym-1465648"></a>

## FAllocator2D::FlipX

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 86 · prototype

```
void FAllocator2D::FlipX(const FRect & Rect)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465561)

<a id="sym-1465649"></a>

## FAllocator2D::FlipY

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 87 · prototype

```
void FAllocator2D::FlipY(const FRect & Rect)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465562)

<a id="sym-1465650"></a>

## FAllocator2D::GetUsedTexels

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 89 · prototype

```
uint32 FAllocator2D::GetUsedTexels() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465555)

<a id="sym-1465651"></a>

## FAllocator2D::CopyRuns

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 91 · prototype

```
void FAllocator2D::CopyRuns(TArray<FRun> & Runs,const TArray<FRun> & OtherRuns,int32 MaxSize)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465548)

<a id="sym-1465652"></a>

## FAllocator2D::FAllocator2D

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 94 · prototype

```
FAllocator2D::FAllocator2D(const FAllocator2D & Other)
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1465653"></a>

## FAllocator2D::operator =

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 95 · prototype

```
FAllocator2D & FAllocator2D::operator =(const FAllocator2D & Other)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465549)

<a id="sym-1465654"></a>

## FAllocator2D::ToString

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 98 · prototype

```
FString FAllocator2D::ToString() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465552)

Комментарий исходника

```
Allow to visualize the content in ascii for debugging purpose. (i.e Watch or Immediate window).
```

<a id="sym-1465655"></a>

## FAllocator2D::GetRasterMD5

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 101 · prototype

```
FMD5Hash FAllocator2D::GetRasterMD5() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465550)

Комментарий исходника

```
Get the MD5 hash of the rasterized content
```

<a id="sym-1465656"></a>

## FAllocator2D::GetRasterWidth

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 103 · function

```
uint32 FAllocator2D::GetRasterWidth() const
```

AST · строки 103–103

```
103 Возвращает RasterWidth
```

<a id="sym-1465657"></a>

## FAllocator2D::GetRasterHeight

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 104 · function

```
uint32 FAllocator2D::GetRasterHeight() const
```

AST · строки 104–104

```
104 Возвращает RasterHeight
```

<a id="sym-1465658"></a>

## FAllocator2D::ResetStats

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 106 · prototype

```
void FAllocator2D::ResetStats()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465571)

<a id="sym-1465659"></a>

## FAllocator2D::PublishStats

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 107 · prototype

```
void FAllocator2D::PublishStats(int32 ChartIndex,int32 Orientation,bool bFound,const FRect & Rect,const FRect & BestRect,const FMD5Hash & ChartMD5,TFunctionRef<bool (const FAllocator2D::FRect &)> IsBestRect)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465572)

<a id="sym-1465660"></a>

## FAllocator2D::TestOneRun

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 110 · prototype

```
bool FAllocator2D::TestOneRun(const FRun & Run,const FRun & OtherRun,uint32 RectOffset,uint32 RectLength,uint32 PrimaryResolution,uint32 & OutFailedLength) const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465560)

<a id="sym-1465661"></a>

## FAllocator2D::TestAllRows

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 111 · prototype

```
bool FAllocator2D::TestAllRows(const FRect & Rect,const FAllocator2D & Other,uint32 & FailedLength) const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465558)

<a id="sym-1465662"></a>

## FAllocator2D::TestAllColumns

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 112 · prototype

```
bool FAllocator2D::TestAllColumns(const FRect & Rect,const FAllocator2D & Other,uint32 & FailedLength) const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465559)

<a id="sym-1465663"></a>

## FAllocator2D::InitRuns

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 113 · prototype

```
void FAllocator2D::InitRuns(TArray<FRun> & Runs,uint32 PrimaryResolution,uint32 PerpendicularRasterSize)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465563)

<a id="sym-1465664"></a>

## FAllocator2D::InitSegments

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 114 · prototype

```
void FAllocator2D::InitSegments()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465564)

<a id="sym-1465665"></a>

## FAllocator2D::AddUsedSegment

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 115 · prototype

```
void FAllocator2D::AddUsedSegment(FRun & Run,uint32 StartPos,uint32 Length)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465568)

<a id="sym-1465666"></a>

## FAllocator2D::FStats::FStat::operator ++

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 142 · function

```
void FAllocator2D::FStats::FStat::operator ++(int)
```

AST · строки 142–142

```
142 Операция — Value++
```

<a id="sym-1465667"></a>

## FAllocator2D::FStats::FStat::operator +=

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 143 · function

```
void FAllocator2D::FStats::FStat::operator +=(uint64 InValue)
```

AST · строки 143–143

```
143 Обновляет Value операцией += с InValue
```

<a id="sym-1465668"></a>

## FAllocator2D::FStats::FStat::GetValue

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 144 · function

```
uint64 FAllocator2D::FStats::FStat::GetValue() const
```

AST · строки 144–144

```
144 Возвращает Value
```

<a id="sym-1465669"></a>

## FAllocator2D::FStats::Reset

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 167 · function

```
void FAllocator2D::FStats::Reset()
```

AST · строки 167–170

```
169 Вызывает FPlatformMemory::Memzero(this, sizeof(FStats))
```

<a id="sym-1465670"></a>

## FAllocator2D::GetBit

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 177 · function

```
uint64 FAllocator2D::GetBit(uint32 x,uint32 y) const
```

AST · строки 177–180

```
179 Возвращает Bits[ (x >> 6) + y * Pitch ] & ( 1ull << ( x & 63 ) )
```

<a id="sym-1465671"></a>

## FAllocator2D::SetBit

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 182 · function

```
void FAllocator2D::SetBit(uint32 x,uint32 y)
```

AST · строки 182–196

```
184 Обновляет Bits[ (x >> 6) + y * Pitch ] операцией |= с ( 1ull << ( x & 63 ) )
187 Если (y >= RasterHeight)
189   Записывает в RasterHeight значение y + 1
192 Если (x >= RasterWidth)
194   Записывает в RasterWidth значение x + 1
```

<a id="sym-1465672"></a>

## FAllocator2D::ClearBit

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 198 · function

```
void FAllocator2D::ClearBit(uint32 x,uint32 y)
```

AST · строки 198–201

```
200 Обновляет Bits[ (x >> 6) + y * Pitch ] операцией &= с ~( 1ull << ( x & 63 ) )
```

<a id="sym-1465673"></a>

## FAllocator2D::Test

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 203 · function

```
bool FAllocator2D::Test(FRect Rect)
```

AST · строки 203–217

```
205 Цикл — for( uint32 y = Rect.Y; y < Rect.Y + Rect.H; y++ )
207   Цикл — for( uint32 x = Rect.X; x < Rect.X + Rect.W; x++ )
209     Если ( GetBit( x, y ) )
211       Возвращает false
216 Возвращает true
```

<a id="sym-1465674"></a>

## FAllocator2D::Test

Source/Runtime/MeshUtilitiesCommon/Public/Allocator2D.h, строка 219 · function

```
bool FAllocator2D::Test(FRect Rect,const FAllocator2D & Other)
```

AST · строки 219–260

```
221 Объявляет — const uint32 LowShift = Rect.X & 63;
222 Объявляет — const uint32 HighShift = 64 - LowShift;
224 Цикл — for( uint32 y = 0; y < Rect.H; y++ )
226   Ветка препроцессора — #if 1
227     Объявляет — uint32 ThisIndex = (Rect.X >> 6) + (y + Rect.Y) * Pitch;
228     Объявляет — uint32 OtherIndex = y * Pitch;
231     Цикл — for( uint32 x = 0; x < Rect.W; x += 64 )
234       Объявляет — uint64 LowInt = Bits[ ThisIndex ];
235       Объявляет — uint64 HighInt = Bits[ ThisIndex + 1 ];
237       Объявляет — uint64 ThisInt = (HighInt << HighShift) | (LowInt >> LowShift);
238       Объявляет — uint64 OtherInt = Other.Bits[ OtherIndex ];
240       Если ( ThisInt & OtherInt )
242         Возвращает false
245       Операция — ThisIndex++
246       Операция — OtherIndex++
248     Ветка препроцессора — #else
249       Цикл — for( uint32 x = 0; x < Rect.W; x++ )
251         Если ( Other.GetBit( x, y ) && GetBit( x + Rect.X, y + Rect.Y ) )
253           Возвращает false
259 Возвращает true
```

<a id="sym-1465675"></a>

## FDisjointSet::FDisjointSet

Source/Runtime/MeshUtilitiesCommon/Public/DisjointSet.h, строка 10 · function

```
FDisjointSet::FDisjointSet()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-1465676"></a>

## FDisjointSet::FDisjointSet

Source/Runtime/MeshUtilitiesCommon/Public/DisjointSet.h, строка 11 · prototype

```
FDisjointSet::FDisjointSet(const uint32 Size)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465684)

<a id="sym-1465677"></a>

## FDisjointSet::Init

Source/Runtime/MeshUtilitiesCommon/Public/DisjointSet.h, строка 13 · prototype

```
void FDisjointSet::Init(uint32 Size)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465685)

<a id="sym-1465678"></a>

## FDisjointSet::Reset

Source/Runtime/MeshUtilitiesCommon/Public/DisjointSet.h, строка 14 · prototype

```
void FDisjointSet::Reset()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465686)

<a id="sym-1465679"></a>

## FDisjointSet::AddDefaulted

Source/Runtime/MeshUtilitiesCommon/Public/DisjointSet.h, строка 15 · prototype

```
void FDisjointSet::AddDefaulted(uint32 Num=1)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465687)

<a id="sym-1465680"></a>

## FDisjointSet::Union

Source/Runtime/MeshUtilitiesCommon/Public/DisjointSet.h, строка 17 · prototype

```
void FDisjointSet::Union(uint32 x,uint32 y)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465688)

<a id="sym-1465681"></a>

## FDisjointSet::UnionSequential

Source/Runtime/MeshUtilitiesCommon/Public/DisjointSet.h, строка 18 · prototype

```
void FDisjointSet::UnionSequential(uint32 x,uint32 y)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465689)

<a id="sym-1465682"></a>

## FDisjointSet::Find

Source/Runtime/MeshUtilitiesCommon/Public/DisjointSet.h, строка 19 · prototype

```
uint32 FDisjointSet::Find(uint32 i)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465690)

<a id="sym-1465683"></a>

## FDisjointSet::operator []

Source/Runtime/MeshUtilitiesCommon/Public/DisjointSet.h, строка 21 · function

```
uint32 FDisjointSet::operator [](uint32 i) const
```

Возвращает результат индексирования Parents значением i. Проверка допустимости индекса внутри оператора [] зависит от типа Parents.

AST · строки 21–21

```
21 Возвращает Parents[i]
```

<a id="sym-1465684"></a>

## FDisjointSet::FDisjointSet

Source/Runtime/MeshUtilitiesCommon/Public/DisjointSet.h, строка 27 · function

```
FDisjointSet::FDisjointSet(const uint32 Size)
```

Передаёт управление Init с аргументами  Size . Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Init( Size )
```

<a id="sym-1465685"></a>

## FDisjointSet::Init

Source/Runtime/MeshUtilitiesCommon/Public/DisjointSet.h, строка 32 · function

```
void FDisjointSet::Init(uint32 Size)
```

AST · строки 32–39

```
34 Вызывает Parents.SetNumUninitialized( Size, EAllowShrinking::No)
35 Цикл — for( uint32 i = 0; i < Size; i++ )
37   Записывает в Parents[i] значение i
```

<a id="sym-1465686"></a>

## FDisjointSet::Reset

Source/Runtime/MeshUtilitiesCommon/Public/DisjointSet.h, строка 41 · function

```
void FDisjointSet::Reset()
```

Передаёт управление Parents.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает Parents.Reset()
```

<a id="sym-1465687"></a>

## FDisjointSet::AddDefaulted

Source/Runtime/MeshUtilitiesCommon/Public/DisjointSet.h, строка 46 · function

```
void FDisjointSet::AddDefaulted(uint32 Num)
```

AST · строки 46–54

```
48 Объявляет — uint32 Start = Parents.AddUninitialized( Num );
50 Цикл — for( uint32 i = Start; i < Start + Num; i++ )
52   Записывает в Parents[i] значение i
```

<a id="sym-1465688"></a>

## FDisjointSet::Union

Source/Runtime/MeshUtilitiesCommon/Public/DisjointSet.h, строка 57 · function

```
void FDisjointSet::Union(uint32 x,uint32 y)
```

AST · строки 57–86

```
59 Объявляет — uint32 px = Parents[x];
60 Объявляет — uint32 py = Parents[y];
62 Цикл с условием — while( px != py )
65   Если ( px < py )
67     Записывает в Parents[x] значение py
68     Если ( x == px )
70       Завершает вызов без значения
72     Записывает в x значение px
73     Записывает в px значение Parents[x]
75   Иначе
77     Записывает в Parents[y] значение px
78     Если ( y == py )
80       Завершает вызов без значения
82     Записывает в y значение py
83     Записывает в py значение Parents[y]
```

<a id="sym-1465689"></a>

## FDisjointSet::UnionSequential

Source/Runtime/MeshUtilitiesCommon/Public/DisjointSet.h, строка 90 · function

```
void FDisjointSet::UnionSequential(uint32 x,uint32 y)
```

AST · строки 90–107

```
92 Вызывает checkSlow( x >= y )
93 Вызывает checkSlow( x == Parents[x] )
95 Объявляет — uint32 px = x;
96 Объявляет — uint32 py = Parents[y];
97 Цикл с условием — while( px != py )
99   Записывает в Parents[y] значение px
100   Если ( y == py )
102     Завершает вызов без значения
104   Записывает в y значение py
105   Записывает в py значение Parents[y]
```

<a id="sym-1465690"></a>

## FDisjointSet::Find

Source/Runtime/MeshUtilitiesCommon/Public/DisjointSet.h, строка 110 · function

```
uint32 FDisjointSet::Find(uint32 i)
```

AST · строки 110–132

```
113 Объявляет — uint32 Start = i;
114 Объявляет — uint32 Root = Parents[i];
115 Цикл с условием — while( Root != i )
117   Записывает в i значение Root
118   Записывает в Root значение Parents[i]
122 Записывает в i значение Start
123 Объявляет — uint32 Parent = Parents[i];
124 Цикл с условием — while( Parent != Root )
126   Записывает в Parents[i] значение Root
127   Записывает в i значение Parent
128   Записывает в Parent значение Parents[i]
131 Возвращает Root
```

<a id="sym-1465691"></a>

## FLayoutUV::IMeshView::~IMeshView

Source/Runtime/MeshUtilitiesCommon/Public/LayoutUV.h, строка 53 · prototype

```
FLayoutUV::IMeshView::~IMeshView()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1465692"></a>

## FLayoutUV::IMeshView::GetNumIndices

Source/Runtime/MeshUtilitiesCommon/Public/LayoutUV.h, строка 55 · prototype

```
uint32 FLayoutUV::IMeshView::GetNumIndices() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1465693"></a>

## FLayoutUV::IMeshView::GetPosition

Source/Runtime/MeshUtilitiesCommon/Public/LayoutUV.h, строка 56 · prototype

```
FVector3f FLayoutUV::IMeshView::GetPosition(uint32 Index) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1465694"></a>

## FLayoutUV::IMeshView::GetNormal

Source/Runtime/MeshUtilitiesCommon/Public/LayoutUV.h, строка 57 · prototype

```
FVector3f FLayoutUV::IMeshView::GetNormal(uint32 Index) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1465695"></a>

## FLayoutUV::IMeshView::GetInputTexcoord

Source/Runtime/MeshUtilitiesCommon/Public/LayoutUV.h, строка 58 · prototype

```
FVector2f FLayoutUV::IMeshView::GetInputTexcoord(uint32 Index) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1465696"></a>

## FLayoutUV::IMeshView::InitOutputTexcoords

Source/Runtime/MeshUtilitiesCommon/Public/LayoutUV.h, строка 60 · prototype

```
void FLayoutUV::IMeshView::InitOutputTexcoords(uint32 Num)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1465697"></a>

## FLayoutUV::IMeshView::SetOutputTexcoord

Source/Runtime/MeshUtilitiesCommon/Public/LayoutUV.h, строка 61 · prototype

```
void FLayoutUV::IMeshView::SetOutputTexcoord(uint32 Index,const FVector2f & Value)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1465698"></a>

## FLayoutUV::FLayoutUV

Source/Runtime/MeshUtilitiesCommon/Public/LayoutUV.h, строка 64 · prototype

```
FLayoutUV::FLayoutUV(IMeshView & InMeshView)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465574)

<a id="sym-1465699"></a>

## FLayoutUV::SetVersion

Source/Runtime/MeshUtilitiesCommon/Public/LayoutUV.h, строка 65 · function

```
void FLayoutUV::SetVersion(ELightmapUVVersion Version)
```

Выполняет присваивание LayoutVersion из Version. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–65

```
65 Записывает в LayoutVersion значение Version
```

<a id="sym-1465700"></a>

## FLayoutUV::FindCharts

Source/Runtime/MeshUtilitiesCommon/Public/LayoutUV.h, строка 66 · prototype

```
int32 FLayoutUV::FindCharts(const FOverlappingCorners & OverlappingCorners)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465591)

<a id="sym-1465701"></a>

## FLayoutUV::FindBestPacking

Source/Runtime/MeshUtilitiesCommon/Public/LayoutUV.h, строка 67 · prototype

```
bool FLayoutUV::FindBestPacking(uint32 InTextureResolution)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465610)

<a id="sym-1465702"></a>

## FLayoutUV::CommitPackedUVs

Source/Runtime/MeshUtilitiesCommon/Public/LayoutUV.h, строка 68 · prototype

```
void FLayoutUV::CommitPackedUVs()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465611)

<a id="sym-1465703"></a>

## FLayoutUV::LogStats

Source/Runtime/MeshUtilitiesCommon/Public/LayoutUV.h, строка 70 · prototype

```
void FLayoutUV::LogStats()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465599)

<a id="sym-1465704"></a>

## FLayoutUV::ResetStats

Source/Runtime/MeshUtilitiesCommon/Public/LayoutUV.h, строка 71 · prototype

```
void FLayoutUV::ResetStats()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465598)

<a id="sym-1465705"></a>

## FIndexAndZ::FIndexAndZ

Source/Runtime/MeshUtilitiesCommon/Public/MeshUtilitiesCommon.h, строка 41 · function

```
FIndexAndZ::FIndexAndZ()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1465706"></a>

## FIndexAndZ::FIndexAndZ

Source/Runtime/MeshUtilitiesCommon/Public/MeshUtilitiesCommon.h, строка 44 · function

```
FIndexAndZ::FIndexAndZ(int32 InIndex,FVector3f V)
```

AST · строки 44–48

```
46 Записывает в Z значение 0.30f * V.X + 0.33f * V.Y + 0.37f * V.Z
47 Записывает в Index значение InIndex
```

<a id="sym-1465707"></a>

## FCompareIndexAndZ::operator ()

Source/Runtime/MeshUtilitiesCommon/Public/MeshUtilitiesCommon.h, строка 54 · function

```
bool FCompareIndexAndZ::operator ()(FIndexAndZ const & A,FIndexAndZ const & B) const
```

Результат определяет оператор < для левого операнда A.Z и правого операнда B.Z.

AST · строки 54–54

```
54 Возвращает A.Z < B.Z
```

<a id="sym-1465708"></a>

## PointsEqual

Source/Runtime/MeshUtilitiesCommon/Public/MeshUtilitiesCommon.h, строка 60 · function

```
bool PointsEqual(const FVector3f & V1,const FVector3f & V2,float ComparisonThreshold)
```

AST · строки 60–69

```
62 Если (FMath::Abs(V1.X - V2.X) > ComparisonThreshold || FMath::Abs(V1.Y - V2.Y) > ComparisonThreshold || FMath::Abs(V1.Z - V2.Z) > ComparisonThreshold)
66   Возвращает false
68 Возвращает true
```

<a id="sym-1465709"></a>

## TriangleUtilities::ComputeTriangleArea

Source/Runtime/MeshUtilitiesCommon/Public/MeshUtilitiesCommon.h, строка 76 · function

```
float TriangleUtilities::ComputeTriangleArea(const FVector3f & PointA,const FVector3f & PointB,const FVector3f & PointC)
```

AST · строки 76–79

```
78 Возвращает FVector3f::CrossProduct((PointB - PointA), (PointC - PointA)).Size() / 2.0f
```

<a id="sym-1465710"></a>

## TriangleUtilities::ComputeTriangleCornerAngle

Source/Runtime/MeshUtilitiesCommon/Public/MeshUtilitiesCommon.h, строка 84 · function

```
float TriangleUtilities::ComputeTriangleCornerAngle(const FVector3f & PointA,const FVector3f & PointB,const FVector3f & PointC)
```

AST · строки 84–96

```
86 Объявляет — FVector3f E1 = (PointB - PointA);
87 Объявляет — FVector3f E2 = (PointC - PointA);
89 Если (!E1.Normalize() || !E2.Normalize())
92   Возвращает 0.0f
94 Объявляет — float DotProduct = FVector3f::DotProduct(E1, E2);
95 Возвращает FMath::Acos(DotProduct)
```

<a id="sym-1465711"></a>

## GetTangentBasisFrisvad

Source/Runtime/MeshUtilitiesCommon/Public/MeshUtilitiesCommon.h, строка 102 · function

```
FMatrix44f GetTangentBasisFrisvad(FVector3f TangentZ)
```

AST · строки 102–126

```
104 Объявляет — FVector3f TangentX;
105 Объявляет — FVector3f TangentY;
107 Если (TangentZ.Z < -0.9999999f)
109   Записывает в TangentX значение FVector3f(0, -1, 0)
110   Записывает в TangentY значение FVector3f(-1, 0, 0)
112 Иначе
114   Объявляет — float A = 1.0f / (1.0f + TangentZ.Z);
115   Объявляет — float B = -TangentZ.X * TangentZ.Y * A;
116   Записывает в TangentX значение FVector3f(1.0f - TangentZ.X * TangentZ.X * A, B, -TangentZ.X)
117   Записывает в TangentY значение FVector3f(B, 1.0f - TangentZ.Y * TangentZ.Y * A, -TangentZ.Y)
120 Объявляет — FMatrix44f LocalBasis;
121 Вызывает LocalBasis.SetIdentity()
122 Вызывает LocalBasis.SetAxis(0, TangentX)
123 Вызывает LocalBasis.SetAxis(1, TangentY)
124 Вызывает LocalBasis.SetAxis(2, TangentZ)
125 Возвращает LocalBasis
```

<a id="sym-1465712"></a>

## FOverlappingCorners::FOverlappingCorners

Source/Runtime/MeshUtilitiesCommon/Public/OverlappingCorners.h, строка 17 · function

```
FOverlappingCorners::FOverlappingCorners()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1465713"></a>

## FOverlappingCorners::FOverlappingCorners

Source/Runtime/MeshUtilitiesCommon/Public/OverlappingCorners.h, строка 19 · prototype

```
FOverlappingCorners::FOverlappingCorners(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,float ComparisonThreshold)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465626)

<a id="sym-1465714"></a>

## FOverlappingCorners::FOverlappingCorners

Source/Runtime/MeshUtilitiesCommon/Public/OverlappingCorners.h, строка 20 · prototype

```
FOverlappingCorners::FOverlappingCorners(const FLayoutUV::IMeshView & MeshView,float ComparisonThreshold)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465627)

<a id="sym-1465715"></a>

## FOverlappingCorners::Init

Source/Runtime/MeshUtilitiesCommon/Public/OverlappingCorners.h, строка 23 · prototype

```
void FOverlappingCorners::Init(int32 NumIndices)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465628)

Комментарий исходника

```
Resets, pre-allocates memory, marks all indices as not overlapping in preperation for calls to Add()
```

<a id="sym-1465716"></a>

## FOverlappingCorners::Add

Source/Runtime/MeshUtilitiesCommon/Public/OverlappingCorners.h, строка 26 · prototype

```
void FOverlappingCorners::Add(int32 Key,int32 Value)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465629)

Комментарий исходника

```
Add overlapping indices pair
```

<a id="sym-1465717"></a>

## FOverlappingCorners::FinishAdding

Source/Runtime/MeshUtilitiesCommon/Public/OverlappingCorners.h, строка 29 · prototype

```
void FOverlappingCorners::FinishAdding()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465630)

Комментарий исходника

```
Sorts arrays, converts sets to arrays for sorting and to allow simple iterating code, prevents additional adding
```

<a id="sym-1465718"></a>

## FOverlappingCorners::GetAllocatedSize

Source/Runtime/MeshUtilitiesCommon/Public/OverlappingCorners.h, строка 32 · prototype

```
uint32 FOverlappingCorners::GetAllocatedSize(void) const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465631)

Комментарий исходника

```
Estimate memory allocated
```

<a id="sym-1465719"></a>

## FOverlappingCorners::FindIfOverlapping

Source/Runtime/MeshUtilitiesCommon/Public/OverlappingCorners.h, строка 37 · function

```
const TArray<int32> & FOverlappingCorners::FindIfOverlapping(int32 Key) const
```

Границы Ctags · строки 37–42

```
39 Вызывает check(bFinishedAdding)
40 Объявляет — int32 ContainerIndex = IndexBelongsTo[Key];
41 Возвращает (ContainerIndex != INDEX_NONE) ? Arrays[ContainerIndex] : EmptyArray
```

<a id="sym-1465720"></a>

## FMessageAddressBook::FMessageAddressBook

Source/Runtime/Messaging/Private/Bridge/MessageAddressBook.h, строка 18 · function

```
FMessageAddressBook::FMessageAddressBook()
```

AST · строки 18–21

```
20 Записывает в CriticalSection значение new FCriticalSection()
```

<a id="sym-1465721"></a>

## FMessageAddressBook::~FMessageAddressBook

Source/Runtime/Messaging/Private/Bridge/MessageAddressBook.h, строка 24 · function

```
FMessageAddressBook::~FMessageAddressBook()
```

AST · строки 24–27

```
26 Операция — delete CriticalSection
```

<a id="sym-1465722"></a>

## FMessageAddressBook::Add

Source/Runtime/Messaging/Private/Bridge/MessageAddressBook.h, строка 37 · function

```
void FMessageAddressBook::Add(const FMessageAddress & Address,const FGuid & NodeId)
```

AST · строки 37–42

```
39 Объявляет — FScopeLock Lock(CriticalSection);
41 Записывает в Entries.FindOrAdd(Address) значение NodeId
```

<a id="sym-1465723"></a>

## FMessageAddressBook::Clear

Source/Runtime/Messaging/Private/Bridge/MessageAddressBook.h, строка 45 · function

```
void FMessageAddressBook::Clear()
```

AST · строки 45–50

```
47 Объявляет — FScopeLock Lock(CriticalSection);
49 Вызывает Entries.Reset()
```

<a id="sym-1465724"></a>

## FMessageAddressBook::Contains

Source/Runtime/Messaging/Private/Bridge/MessageAddressBook.h, строка 58 · function

```
bool FMessageAddressBook::Contains(const FMessageAddress & Address)
```

AST · строки 58–63

```
60 Объявляет — FScopeLock Lock(CriticalSection);
62 Возвращает Entries.Contains(Address)
```

<a id="sym-1465725"></a>

## FMessageAddressBook::GetNodesFor

Source/Runtime/Messaging/Private/Bridge/MessageAddressBook.h, строка 71 · function

```
TArray<FGuid> FMessageAddressBook::GetNodesFor(const TArray<FMessageAddress> & Addresses)
```

AST · строки 71–88

```
73 Объявляет — TArray<FGuid> FoundNodes;
75 Объявляет — FScopeLock Lock(CriticalSection);
77 Перебор — for (const auto& Address : Addresses)
79   Объявляет — FGuid* NodeId = Entries.Find(Address);
81   Если (NodeId != nullptr)
83     Вызывает FoundNodes.AddUnique(*NodeId)
87 Возвращает FoundNodes
```

<a id="sym-1465726"></a>

## FMessageAddressBook::RemoveAll

Source/Runtime/Messaging/Private/Bridge/MessageAddressBook.h, строка 99 · function

```
void FMessageAddressBook::RemoveAll(TArray<FMessageAddress> & OutRemovedAddresses)
```

AST · строки 99–107

```
101 Вызывает OutRemovedAddresses.Reset()
103 Объявляет — FScopeLock Lock(CriticalSection);
105 Вызывает Entries.GenerateKeyArray(OutRemovedAddresses)
106 Вызывает Entries.Reset()
```

<a id="sym-1465727"></a>

## FMessageAddressBook::RemoveNode

Source/Runtime/Messaging/Private/Bridge/MessageAddressBook.h, строка 116 · function

```
void FMessageAddressBook::RemoveNode(const FGuid & NodeId,TArray<FMessageAddress> & OutRemovedAddresses)
```

AST · строки 116–134

```
118 Вызывает OutRemovedAddresses.Reset()
120 Объявляет — FScopeLock Lock(CriticalSection);
122 Перебор — for (const auto& EntryPair : Entries)
124   Если (EntryPair.Value == NodeId)
126     Вызывает OutRemovedAddresses.Add(EntryPair.Key)
130 Перебор — for (const auto& Address : OutRemovedAddresses)
132   Вызывает Entries.Remove(Address)
```

<a id="sym-1465728"></a>

## FMessageBridge::FMessageBridge

Source/Runtime/Messaging/Private/Bridge/MessageBridge.cpp, строка 13 · function

```
FMessageBridge::FMessageBridge(const FMessageAddress InAddress,const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & InBus,const TSharedRef<IMessageTransport,ESPMode::ThreadSafe> & InTransport)
```

AST · строки 13–25

```
18 Инициализирует — : Address(InAddress) , Bus(InBus) , Enabled(false) , Id(FGuid::NewGuid()) , Transport(InTransport)
24 Вызывает Bus->OnShutdown().AddRaw(this, &FMessageBridge::HandleMessageBusShutdown)
```

<a id="sym-1465729"></a>

## FMessageBridge::~FMessageBridge

Source/Runtime/Messaging/Private/Bridge/MessageBridge.cpp, строка 28 · function

```
FMessageBridge::~FMessageBridge()
```

AST · строки 28–45

```
30 Вызывает Disable()
32 Если (Bus.IsValid())
34   Вызывает Bus->OnShutdown().RemoveAll(this)
35   Вызывает Bus->Unregister(Address)
37   Объявляет — TArray<FMessageAddress> RemovedAddresses;
38   Вызывает AddressBook.RemoveAll(RemovedAddresses)
40   Перебор — for (const auto& RemovedAddress : RemovedAddresses)
42     Вызывает Bus->Unregister(RemovedAddress)
```

<a id="sym-1465730"></a>

## FMessageBridge::Disable

Source/Runtime/Messaging/Private/Bridge/MessageBridge.cpp, строка 51 · function

```
void FMessageBridge::Disable()
```

AST · строки 51–70

```
53 Если (!Enabled)
55   Завершает вызов без значения
59 Если (MessageSubscription.IsValid())
61   Вызывает MessageSubscription->Disable()
64 Если (Transport.IsValid())
66   Вызывает Transport->StopTransport()
69 Записывает в Enabled значение false
```

<a id="sym-1465731"></a>

## FMessageBridge::Enable

Source/Runtime/Messaging/Private/Bridge/MessageBridge.cpp, строка 73 · function

```
void FMessageBridge::Enable()
```

AST · строки 73–98

```
75 Если (Enabled || !Bus.IsValid() || !Transport.IsValid())
77   Завершает вызов без значения
81 Если (!Transport->StartTransport(*this))
83   Завершает вызов без значения
86 Вызывает Bus->Register(Address, AsShared())
88 Если (MessageSubscription.IsValid())
90   Вызывает MessageSubscription->Enable()
92 Иначе
94   Записывает в MessageSubscription значение Bus->Subscribe(AsShared(), IMessageBus::PATHNAME_All, FMessageScopeRange::AtLeast(EMessageScope::Network))
97 Записывает в Enabled значение true
```

<a id="sym-1465732"></a>

## FMessageBridge::IsEnabled

Source/Runtime/Messaging/Private/Bridge/MessageBridge.cpp, строка 101 · function

```
bool FMessageBridge::IsEnabled() const
```

AST · строки 101–104

```
103 Возвращает Enabled
```

<a id="sym-1465733"></a>

## FMessageBridge::LookupAddress

Source/Runtime/Messaging/Private/Bridge/MessageBridge.cpp, строка 106 · function

```
FGuid FMessageBridge::LookupAddress(const FMessageAddress & InAddress)
```

AST · строки 106–118

```
108 Если (InAddress.IsValid())
110   Объявляет — TArray<FGuid> RemoteNodes = AddressBook.GetNodesFor({InAddress});
111   Вызывает ensure(RemoteNodes.Num() <= 1)
112   Если (RemoteNodes.Num()>0 && RemoteNodes[0].IsValid())
114     Возвращает RemoteNodes[0]
117 Возвращает {}
```

<a id="sym-1465734"></a>

## FMessageBridge::IsSubscribed

Source/Runtime/Messaging/Private/Bridge/MessageBridge.cpp, строка 120 · function

```
bool FMessageBridge::IsSubscribed(const FTopLevelAssetPath & MessageType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 120–124

```
123 Возвращает true
```

<a id="sym-1465735"></a>

## FMessageBridge::GetDebugName

Source/Runtime/Messaging/Private/Bridge/MessageBridge.cpp, строка 129 · function

```
FName FMessageBridge::GetDebugName() const
```

AST · строки 129–132

```
131 Возвращает *FString::Printf(TEXT("FMessageBridge (%s)"), *Transport->GetDebugName().ToString())
```

<a id="sym-1465736"></a>

## FMessageBridge::GetRecipientId

Source/Runtime/Messaging/Private/Bridge/MessageBridge.cpp, строка 135 · function

```
const FGuid & FMessageBridge::GetRecipientId() const
```

Границы Ctags · строки 135–138

```
137 Возвращает Id
```

<a id="sym-1465737"></a>

## FMessageBridge::GetRecipientThread

Source/Runtime/Messaging/Private/Bridge/MessageBridge.cpp, строка 141 · function

```
ENamedThreads::Type FMessageBridge::GetRecipientThread() const
```

AST · строки 141–144

```
143 Возвращает ENamedThreads::AnyThread
```

<a id="sym-1465738"></a>

## FMessageBridge::IsLocal

Source/Runtime/Messaging/Private/Bridge/MessageBridge.cpp, строка 147 · function

```
bool FMessageBridge::IsLocal() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 147–150

```
149 Возвращает false
```

<a id="sym-1465739"></a>

## FMessageBridge::ReceiveMessage

Source/Runtime/Messaging/Private/Bridge/MessageBridge.cpp, строка 153 · function

```
void FMessageBridge::ReceiveMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 153–177

```
155 Вызывает UE_LOGF(LogMessaging, Verbose, "Received %ls message from %ls", *Context->GetMessageTypePathName().ToString(), *Context->GetSender().ToString())
157 Если (!Enabled)
159   Завершает вызов без значения
163 Объявляет — TArray<FGuid> RemoteNodes;
165 Если (Context->GetRecipients().Num() > 0)
167   Записывает в RemoteNodes значение AddressBook.GetNodesFor(Context->GetRecipients())
169   Если (RemoteNodes.Num() == 0)
171     Завершает вызов без значения
176 Вызывает Transport->TransportMessage(Context, RemoteNodes)
```

<a id="sym-1465740"></a>

## FMessageBridge::GetSenderAddress

Source/Runtime/Messaging/Private/Bridge/MessageBridge.cpp, строка 183 · function

```
FMessageAddress FMessageBridge::GetSenderAddress()
```

AST · строки 183–186

```
185 Возвращает Address
```

<a id="sym-1465741"></a>

## FMessageBridge::NotifyMessageError

Source/Runtime/Messaging/Private/Bridge/MessageBridge.cpp, строка 189 · function

```
void FMessageBridge::NotifyMessageError(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FString & Error)
```

AST · строки 189–192

```
190 Пустое тело функции.
```

<a id="sym-1465742"></a>

## FMessageBridge::DiscoverTransportNode

Source/Runtime/Messaging/Private/Bridge/MessageBridge.cpp, строка 198 · function

```
void FMessageBridge::DiscoverTransportNode(const FGuid & NodeId)
```

AST · строки 198–201

```
199 Пустое тело функции.
```

<a id="sym-1465743"></a>

## FMessageBridge::ForgetTransportNode

Source/Runtime/Messaging/Private/Bridge/MessageBridge.cpp, строка 204 · function

```
void FMessageBridge::ForgetTransportNode(const FGuid & NodeId)
```

AST · строки 204–219

```
206 Объявляет — TArray<FMessageAddress> RemovedAddresses;
209 Вызывает AddressBook.RemoveNode(NodeId, RemovedAddresses)
212 Если (Bus.IsValid())
214   Перебор — for (const auto& RemovedAddress : RemovedAddresses)
216     Вызывает Bus->Unregister(RemovedAddress)
```

<a id="sym-1465744"></a>

## FMessageBridge::ReceiveTransportMessage

Source/Runtime/Messaging/Private/Bridge/MessageBridge.cpp, строка 222 · function

```
void FMessageBridge::ReceiveTransportMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FGuid & NodeId)
```

AST · строки 222–258

```
224 Ветка препроцессора — #if !NO_LOGGING
225   Если (UE_GET_LOG_VERBOSITY(LogMessaging) >= ELogVerbosity::Verbose)
227     Объявляет — FString RecipientStr = FString::JoinBy(Context->GetRecipients(), TEXT("+"), &FMessageAddress::ToString);
228     Вызывает UE_LOGF(LogMessaging, Verbose, "FMessageBridge::ReceiveTransportMessage: Received %ls from %ls for %ls", *Context->GetMessageTypePathName().ToString(), *Context->GetSender().ToString(), *RecipientStr)
235 Если (!Enabled || !Bus.IsValid())
237   Завершает вызов без значения
241 Если (Context->GetExpiration() < FDateTime::UtcNow())
243   Вызывает UE_LOGF(LogMessaging, Verbose, "FMessageBridge::ReceiveTransportMessage: Message expired. Discarding")
244   Завершает вызов без значения
248 Если (!AddressBook.Contains(Context->GetSender()))
250   Вызывает UE_LOGF(LogMessaging, Verbose, "FMessageBridge::ReceiveTransportMessage: Registering new sender %ls", *Context->GetMessageTypePathName().ToString())
252   Вызывает AddressBook.Add(Context->GetSender(), NodeId)
253   Вызывает Bus->Register(Context->GetSender(), AsShared())
257 Вызывает Bus->Forward(Context, Context->GetRecipients(), FTimespan::Zero(), AsShared())
```

<a id="sym-1465745"></a>

## FMessageBridge::HandleMessageBusShutdown

Source/Runtime/Messaging/Private/Bridge/MessageBridge.cpp, строка 264 · function

```
void FMessageBridge::HandleMessageBusShutdown()
```

AST · строки 264–268

```
266 Вызывает Disable()
267 Вызывает Bus.Reset()
```

<a id="sym-1465746"></a>

## FMessageBridge::FMessageBridge

Source/Runtime/Messaging/Private/Bridge/MessageBridge.h, строка 50 · prototype

```
FMessageBridge::FMessageBridge(const FMessageAddress InAddress,const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & InBus,const TSharedRef<IMessageTransport,ESPMode::ThreadSafe> & InTransport)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465728)

Комментарий исходника

```
Creates and initializes a new instance.

@param InAddress The message address for this bridge.
@param InBus The message bus that this node is connected to.
@param InTransport The transport mechanism to use.
```

<a id="sym-1465747"></a>

## FMessageBridge::~FMessageBridge

Source/Runtime/Messaging/Private/Bridge/MessageBridge.h, строка 57 · prototype

```
FMessageBridge::~FMessageBridge()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465729)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1465748"></a>

## FMessageBridge::Disable

Source/Runtime/Messaging/Private/Bridge/MessageBridge.h, строка 63 · prototype

```
void FMessageBridge::Disable()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465730)

<a id="sym-1465749"></a>

## FMessageBridge::Enable

Source/Runtime/Messaging/Private/Bridge/MessageBridge.h, строка 64 · prototype

```
void FMessageBridge::Enable()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465731)

<a id="sym-1465750"></a>

## FMessageBridge::IsEnabled

Source/Runtime/Messaging/Private/Bridge/MessageBridge.h, строка 65 · prototype

```
bool FMessageBridge::IsEnabled() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465732)

<a id="sym-1465751"></a>

## FMessageBridge::LookupAddress

Source/Runtime/Messaging/Private/Bridge/MessageBridge.h, строка 66 · prototype

```
FGuid FMessageBridge::LookupAddress(const FMessageAddress & InAddress)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465733)

<a id="sym-1465752"></a>

## FMessageBridge::IsSubscribed

Source/Runtime/Messaging/Private/Bridge/MessageBridge.h, строка 67 · prototype

```
bool FMessageBridge::IsSubscribed(const FTopLevelAssetPath & MessageType) const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465734)

<a id="sym-1465753"></a>

## FMessageBridge::GetDebugName

Source/Runtime/Messaging/Private/Bridge/MessageBridge.h, строка 71 · prototype

```
FName FMessageBridge::GetDebugName() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465735)

<a id="sym-1465754"></a>

## FMessageBridge::GetRecipientId

Source/Runtime/Messaging/Private/Bridge/MessageBridge.h, строка 72 · prototype

```
const FGuid & FMessageBridge::GetRecipientId() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465736)

<a id="sym-1465755"></a>

## FMessageBridge::GetRecipientThread

Source/Runtime/Messaging/Private/Bridge/MessageBridge.h, строка 73 · prototype

```
ENamedThreads::Type FMessageBridge::GetRecipientThread() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465737)

<a id="sym-1465756"></a>

## FMessageBridge::IsLocal

Source/Runtime/Messaging/Private/Bridge/MessageBridge.h, строка 74 · prototype

```
bool FMessageBridge::IsLocal() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465738)

<a id="sym-1465757"></a>

## FMessageBridge::ReceiveMessage

Source/Runtime/Messaging/Private/Bridge/MessageBridge.h, строка 75 · prototype

```
void FMessageBridge::ReceiveMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465739)

<a id="sym-1465758"></a>

## FMessageBridge::GetSenderAddress

Source/Runtime/Messaging/Private/Bridge/MessageBridge.h, строка 81 · prototype

```
FMessageAddress FMessageBridge::GetSenderAddress()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465740)

<a id="sym-1465759"></a>

## FMessageBridge::NotifyMessageError

Source/Runtime/Messaging/Private/Bridge/MessageBridge.h, строка 82 · prototype

```
void FMessageBridge::NotifyMessageError(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FString & Error)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465741)

<a id="sym-1465760"></a>

## FMessageBridge::DiscoverTransportNode

Source/Runtime/Messaging/Private/Bridge/MessageBridge.h, строка 88 · prototype

```
void FMessageBridge::DiscoverTransportNode(const FGuid & NodeId)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465742)

<a id="sym-1465761"></a>

## FMessageBridge::ForgetTransportNode

Source/Runtime/Messaging/Private/Bridge/MessageBridge.h, строка 89 · prototype

```
void FMessageBridge::ForgetTransportNode(const FGuid & NodeId)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465743)

<a id="sym-1465762"></a>

## FMessageBridge::ReceiveTransportMessage

Source/Runtime/Messaging/Private/Bridge/MessageBridge.h, строка 90 · prototype

```
void FMessageBridge::ReceiveTransportMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FGuid & NodeId)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465744)

<a id="sym-1465763"></a>

## FMessageBridge::HandleMessageBusShutdown

Source/Runtime/Messaging/Private/Bridge/MessageBridge.h, строка 95 · prototype

```
void FMessageBridge::HandleMessageBusShutdown()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465745)

Комментарий исходника

```
Callback for message bus shutdowns.
```

<a id="sym-1465764"></a>

## FMessageBus::FMessageBus

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 20 · function

```
FMessageBus::FMessageBus(FString InName,const TSharedPtr<IAuthorizeMessageRecipients> & InRecipientAuthorizer)
```

AST · строки 20–28

```
21 Инициализирует — : Name(MoveTemp(InName)) , RecipientAuthorizer(InRecipientAuthorizer)
24 Записывает в Router значение new FMessageRouter()
25 Записывает в RouterThread значение FRunnableThread::Create(Router, *FString::Printf(TEXT("FMessageBus.%s.Router"), *Name), 128 * 1024, TPri_Normal, FPlatformAffinity::GetPoolThreadMask())
27 Вызывает check(Router != nullptr)
```

<a id="sym-1465765"></a>

## FMessageBus::~FMessageBus

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 31 · function

```
FMessageBus::~FMessageBus()
```

AST · строки 31–36

```
33 Вызывает Shutdown()
35 Операция — delete Router
```

<a id="sym-1465766"></a>

## FMessageBus::Forward

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 42 · function

```
void FMessageBus::Forward(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const TArray<FMessageAddress> & Recipients,const FTimespan & Delay,const TSharedRef<IMessageSender,ESPMode::ThreadSafe> & Forwarder)
```

AST · строки 42–68

```
49 Ветка препроцессора — #if !NO_LOGGING
50   Если (UE_GET_LOG_VERBOSITY(LogMessaging) >= ELogVerbosity::Verbose)
52     Объявляет — FString RecipientStr = FString::JoinBy(Context->GetRecipients(), TEXT("+"), &FMessageAddress::ToString);
54     Вызывает UE_LOGF(LogMessaging, Verbose, "Forwarding %ls from %ls to %ls", *Context->GetMessageTypePathName().ToString(), *Context->GetSender().ToString(), *RecipientStr)
60 Вызывает Router->RouteMessage(MakeShareable(new FMessageContext( Context, Forwarder->GetSenderAddress(), Recipients, EMessageScope::Process, FDateTime::UtcNow() + Delay, FTaskGraphInterface::Get().GetCurrentThreadIfKnown() )))
```

<a id="sym-1465767"></a>

## FMessageBus::GetTracer

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 71 · function

```
TSharedRef<IMessageTracer,ESPMode::ThreadSafe> FMessageBus::GetTracer()
```

Возвращает результат Router->GetTracer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает Router->GetTracer()
```

<a id="sym-1465768"></a>

## FMessageBus::Intercept

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 77 · function

```
void FMessageBus::Intercept(const TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> & Interceptor,const FTopLevelAssetPath & MessageType)
```

AST · строки 77–89

```
79 Если (MessageType.IsNull())
81   Завершает вызов без значения
84 Если (!RecipientAuthorizer.IsValid() || RecipientAuthorizer->AuthorizeInterceptor(Interceptor, MessageType))
86   Вызывает UE_LOGF(LogMessaging, Verbose, "Adding invterceptor %ls", *Interceptor->GetDebugName().ToString())
87   Вызывает Router->AddInterceptor(Interceptor, MessageType)
```

<a id="sym-1465769"></a>

## FMessageBus::OnShutdown

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 92 · function

```
FOnMessageBusShutdown & FMessageBus::OnShutdown()
```

Границы Ctags · строки 92–95

```
94 Возвращает ShutdownDelegate
```

<a id="sym-1465770"></a>

## FMessageBus::Publish

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 98 · function

```
void FMessageBus::Publish(void * Message,UScriptStruct * TypeInfo,EMessageScope Scope,const TMap<FName,FString> & Annotations,const FTimespan & Delay,const FDateTime & Expiration,const TSharedRef<IMessageSender,ESPMode::ThreadSafe> & Publisher)
```

AST · строки 98–123

```
108 Вызывает UE_LOGF(LogMessaging, Verbose, "Publishing %ls from sender %ls", *TypeInfo->GetName(), *Publisher->GetSenderAddress().ToString())
110 Вызывает Router->RouteMessage(MakeShared<FMessageContext, ESPMode::ThreadSafe>( Message, TypeInfo, Annotations, nullptr, Publisher->GetSenderAddress(), TArray<FMessageAddress>(), Scope, EMessageFlags::None, FDateTime::UtcNow() + Delay, Expiration, FTaskGraphInterface::Get().GetCurrentThreadIfKnown() ))
```

<a id="sym-1465771"></a>

## FMessageBus::Register

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 126 · function

```
void FMessageBus::Register(const FMessageAddress & Address,const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Recipient)
```

AST · строки 126–130

```
128 Вызывает UE_LOGF(LogMessaging, Verbose, "Registering %ls", *Address.ToString())
129 Вызывает Router->AddRecipient(Address, Recipient)
```

<a id="sym-1465772"></a>

## FMessageBus::Send

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 133 · function

```
void FMessageBus::Send(void * Message,UScriptStruct * TypeInfo,EMessageFlags Flags,const TMap<FName,FString> & Annotations,const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & Attachment,const TArray<FMessageAddress> & Recipients,const FTimespan & Delay,const FDateTime & Expiration,const TSharedRef<IMessageSender,ESPMode::ThreadSafe> & Sender)
```

AST · строки 133–160

```
145 Вызывает UE_LOGF(LogMessaging, Verbose, "Sending %ls to %d recipients", *TypeInfo->GetName(), Recipients.Num())
147 Вызывает Router->RouteMessage(MakeShared<FMessageContext, ESPMode::ThreadSafe>( Message, TypeInfo, Annotations, Attachment, Sender->GetSenderAddress(), Recipients, EMessageScope::Network, Flags, FDateTime::UtcNow() + Delay, Expiration, FTaskGraphInterface::Get().GetCurrentThreadIfKnown() ))
```

<a id="sym-1465773"></a>

## FMessageBus::Shutdown

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 163 · function

```
void FMessageBus::Shutdown()
```

AST · строки 163–173

```
165 Если (RouterThread != nullptr)
167   Вызывает ShutdownDelegate.Broadcast()
169   Вызывает RouterThread->Kill(true)
170   Операция — delete RouterThread
171   Записывает в RouterThread значение nullptr
```

<a id="sym-1465774"></a>

## FMessageBus::Subscribe

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 176 · function

```
TSharedPtr<IMessageSubscription,ESPMode::ThreadSafe> FMessageBus::Subscribe(const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Subscriber,const FTopLevelAssetPath & MessageType,const FMessageScopeRange & ScopeRange)
```

AST · строки 176–195

```
182 Если (!MessageType.IsNull())
184   Если (!RecipientAuthorizer.IsValid() || RecipientAuthorizer->AuthorizeSubscription(Subscriber, MessageType))
186     Вызывает UE_LOGF(LogMessaging, Verbose, "Subscribing %ls", *Subscriber->GetDebugName().ToString())
187     Объявляет — TSharedRef<IMessageSubscription, ESPMode::ThreadSafe> Subscription = MakeShareable(new FMessageSubscription(Subscriber, MessageType, ScopeRange));
188     Вызывает Router->AddSubscription(Subscription)
190     Возвращает Subscription
194 Возвращает nullptr
```

<a id="sym-1465775"></a>

## FMessageBus::Unintercept

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 198 · function

```
void FMessageBus::Unintercept(const TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> & Interceptor,const FTopLevelAssetPath & MessageType)
```

AST · строки 198–205

```
200 Если (!MessageType.IsNull())
202   Вызывает UE_LOGF(LogMessaging, Verbose, "Unintercepting %ls", *Interceptor->GetDebugName().ToString())
203   Вызывает Router->RemoveInterceptor(Interceptor, MessageType)
```

<a id="sym-1465776"></a>

## FMessageBus::Unregister

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 208 · function

```
void FMessageBus::Unregister(const FMessageAddress & Address)
```

AST · строки 208–216

```
210 Вызывает UE_LOGF(LogMessaging, Verbose, "Attempting to unregister %ls", *Address.ToString())
211 Если (!RecipientAuthorizer.IsValid() || RecipientAuthorizer->AuthorizeUnregistration(Address))
213   Вызывает UE_LOGF(LogMessaging, Verbose, "Unregistered %ls", *Address.ToString())
214   Вызывает Router->RemoveRecipient(Address)
```

<a id="sym-1465777"></a>

## FMessageBus::Unsubscribe

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 219 · function

```
void FMessageBus::Unsubscribe(const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Subscriber,const FTopLevelAssetPath & MessageType)
```

AST · строки 219–229

```
221 Если (!MessageType.IsNull())
223   Если (!RecipientAuthorizer.IsValid() || RecipientAuthorizer->AuthorizeUnsubscription(Subscriber, MessageType))
225     Вызывает UE_LOGF(LogMessaging, Verbose, "Unsubscribing %ls", *Subscriber->GetDebugName().ToString())
226     Вызывает Router->RemoveSubscription(Subscriber, MessageType)
```

<a id="sym-1465778"></a>

## FMessageBus::AddNotificationListener

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 231 · function

```
void FMessageBus::AddNotificationListener(const TSharedRef<IBusListener,ESPMode::ThreadSafe> & Listener)
```

Передаёт управление Router->AddNotificationListener с аргументами Listener. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает Router->AddNotificationListener(Listener)
```

<a id="sym-1465779"></a>

## FMessageBus::RemoveNotificationListener

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 236 · function

```
void FMessageBus::RemoveNotificationListener(const TSharedRef<IBusListener,ESPMode::ThreadSafe> & Listener)
```

Передаёт управление Router->RemoveNotificationListener с аргументами Listener. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает Router->RemoveNotificationListener(Listener)
```

<a id="sym-1465780"></a>

## FMessageBus::GetName

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 241 · function

```
const FString & FMessageBus::GetName() const
```

Границы Ctags · строки 241–244

```
243 Возвращает Name
```

<a id="sym-1465781"></a>

## IMessageBus::Intercept

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 248 · function

```
void IMessageBus::Intercept(const TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> & Interceptor,const FName & MessageType)
```

AST · строки 248–251

```
250 Вызывает Intercept(Interceptor, UClass::TryConvertShortTypeNameToPathName<UStruct>(MessageType.ToString()))
```

<a id="sym-1465782"></a>

## IMessageBus::Subscribe

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 253 · function

```
TSharedPtr<IMessageSubscription,ESPMode::ThreadSafe> IMessageBus::Subscribe(const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Subscriber,const FName & MessageType,const TRange<EMessageScope> & ScopeRange)
```

AST · строки 253–256

```
255 Возвращает Subscribe(Subscriber, UClass::TryConvertShortTypeNameToPathName<UStruct>(MessageType.ToString()), ScopeRange)
```

<a id="sym-1465783"></a>

## IMessageBus::Unintercept

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 258 · function

```
void IMessageBus::Unintercept(const TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> & Interceptor,const FName & MessageType)
```

AST · строки 258–261

```
260 Вызывает Unintercept(Interceptor, UClass::TryConvertShortTypeNameToPathName<UStruct>(MessageType.ToString()))
```

<a id="sym-1465784"></a>

## IMessageBus::Unsubscribe

Source/Runtime/Messaging/Private/Bus/MessageBus.cpp, строка 263 · function

```
void IMessageBus::Unsubscribe(const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Subscriber,const FName & MessageType)
```

AST · строки 263–266

```
265 Вызывает Unsubscribe(Subscriber, UClass::TryConvertShortTypeNameToPathName<UStruct>(MessageType.ToString()))
```

<a id="sym-1465785"></a>

## FMessageBus::FMessageBus

Source/Runtime/Messaging/Private/Bus/MessageBus.h, строка 33 · prototype

```
FMessageBus::FMessageBus(FString InName,const TSharedPtr<IAuthorizeMessageRecipients> & InRecipientAuthorizer)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465764)

Комментарий исходника

```
Creates and initializes a new instance.

@param InDebugName The debug name of this message bus.
@param InRecipientAuthorizer An optional recipient authorizer.
```

<a id="sym-1465786"></a>

## FMessageBus::~FMessageBus

Source/Runtime/Messaging/Private/Bus/MessageBus.h, строка 36 · prototype

```
FMessageBus::~FMessageBus()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465765)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1465787"></a>

## FMessageBus::Forward

Source/Runtime/Messaging/Private/Bus/MessageBus.h, строка 42 · prototype

```
void FMessageBus::Forward(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const TArray<FMessageAddress> & Recipients,const FTimespan & Delay,const TSharedRef<IMessageSender,ESPMode::ThreadSafe> & Forwarder)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465766)

<a id="sym-1465788"></a>

## FMessageBus::GetTracer

Source/Runtime/Messaging/Private/Bus/MessageBus.h, строка 43 · prototype

```
TSharedRef<IMessageTracer,ESPMode::ThreadSafe> FMessageBus::GetTracer()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465767)

<a id="sym-1465789"></a>

## FMessageBus::Intercept

Source/Runtime/Messaging/Private/Bus/MessageBus.h, строка 44 · prototype

```
void FMessageBus::Intercept(const TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> & Interceptor,const FTopLevelAssetPath & MessageType)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465768)

<a id="sym-1465790"></a>

## FMessageBus::OnShutdown

Source/Runtime/Messaging/Private/Bus/MessageBus.h, строка 45 · prototype

```
FOnMessageBusShutdown & FMessageBus::OnShutdown()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465769)

<a id="sym-1465791"></a>

## FMessageBus::Publish

Source/Runtime/Messaging/Private/Bus/MessageBus.h, строка 46 · prototype

```
void FMessageBus::Publish(void * Message,UScriptStruct * TypeInfo,EMessageScope Scope,const TMap<FName,FString> & Annotations,const FTimespan & Delay,const FDateTime & Expiration,const TSharedRef<IMessageSender,ESPMode::ThreadSafe> & Publisher)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465770)

<a id="sym-1465792"></a>

## FMessageBus::Register

Source/Runtime/Messaging/Private/Bus/MessageBus.h, строка 47 · prototype

```
void FMessageBus::Register(const FMessageAddress & Address,const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Recipient)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465771)

<a id="sym-1465793"></a>

## FMessageBus::Send

Source/Runtime/Messaging/Private/Bus/MessageBus.h, строка 48 · prototype

```
void FMessageBus::Send(void * Message,UScriptStruct * TypeInfo,EMessageFlags Flags,const TMap<FName,FString> & Annotations,const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & Attachment,const TArray<FMessageAddress> & Recipients,const FTimespan & Delay,const FDateTime & Expiration,const TSharedRef<IMessageSender,ESPMode::ThreadSafe> & Sender)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465772)

<a id="sym-1465794"></a>

## FMessageBus::Shutdown

Source/Runtime/Messaging/Private/Bus/MessageBus.h, строка 49 · prototype

```
void FMessageBus::Shutdown()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465773)

<a id="sym-1465795"></a>

## FMessageBus::Subscribe

Source/Runtime/Messaging/Private/Bus/MessageBus.h, строка 50 · prototype

```
TSharedPtr<IMessageSubscription,ESPMode::ThreadSafe> FMessageBus::Subscribe(const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Subscriber,const FTopLevelAssetPath & MessageType,const FMessageScopeRange & ScopeRange)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465774)

<a id="sym-1465796"></a>

## FMessageBus::Unintercept

Source/Runtime/Messaging/Private/Bus/MessageBus.h, строка 51 · prototype

```
void FMessageBus::Unintercept(const TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> & Interceptor,const FTopLevelAssetPath & MessageType)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465775)

<a id="sym-1465797"></a>

## FMessageBus::Unregister

Source/Runtime/Messaging/Private/Bus/MessageBus.h, строка 52 · prototype

```
void FMessageBus::Unregister(const FMessageAddress & Address)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465776)

<a id="sym-1465798"></a>

## FMessageBus::Unsubscribe

Source/Runtime/Messaging/Private/Bus/MessageBus.h, строка 53 · prototype

```
void FMessageBus::Unsubscribe(const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Subscriber,const FTopLevelAssetPath & MessageType)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465777)

<a id="sym-1465799"></a>

## FMessageBus::AddNotificationListener

Source/Runtime/Messaging/Private/Bus/MessageBus.h, строка 55 · prototype

```
void FMessageBus::AddNotificationListener(const TSharedRef<IBusListener,ESPMode::ThreadSafe> & Listener)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465778)

<a id="sym-1465800"></a>

## FMessageBus::RemoveNotificationListener

Source/Runtime/Messaging/Private/Bus/MessageBus.h, строка 56 · prototype

```
void FMessageBus::RemoveNotificationListener(const TSharedRef<IBusListener,ESPMode::ThreadSafe> & Listener)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465779)

<a id="sym-1465801"></a>

## FMessageBus::GetName

Source/Runtime/Messaging/Private/Bus/MessageBus.h, строка 57 · prototype

```
const FString & FMessageBus::GetName() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465780)

<a id="sym-1465802"></a>

## FMessageContext::~FMessageContext

Source/Runtime/Messaging/Private/Bus/MessageContext.cpp, строка 9 · function

```
FMessageContext::~FMessageContext()
```

AST · строки 9–20

```
11 Если (Message != nullptr)
13   Если (UScriptStruct* TypeInfoPtr = TypeInfo.Get())
15     Вызывает TypeInfoPtr->DestroyStruct(Message)
18   Вызывает FMemory::Free(Message)
```

<a id="sym-1465803"></a>

## FMessageContext::GetAnnotations

Source/Runtime/Messaging/Private/Bus/MessageContext.cpp, строка 26 · function

```
const TMap<FName,FString> & FMessageContext::GetAnnotations() const
```

Границы Ctags · строки 26–34

```
28 Если (OriginalContext.IsValid())
30   Возвращает OriginalContext->GetAnnotations()
33 Возвращает Annotations
```

<a id="sym-1465804"></a>

## FMessageContext::GetAttachment

Source/Runtime/Messaging/Private/Bus/MessageContext.cpp, строка 37 · function

```
TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> FMessageContext::GetAttachment() const
```

AST · строки 37–45

```
39 Если (OriginalContext.IsValid())
41   Возвращает OriginalContext->GetAttachment()
44 Возвращает Attachment
```

<a id="sym-1465805"></a>

## FMessageContext::GetExpiration

Source/Runtime/Messaging/Private/Bus/MessageContext.cpp, строка 48 · function

```
const FDateTime & FMessageContext::GetExpiration() const
```

Границы Ctags · строки 48–56

```
50 Если (OriginalContext.IsValid())
52   Возвращает OriginalContext->GetExpiration()
55 Возвращает Expiration
```

<a id="sym-1465806"></a>

## FMessageContext::GetMessage

Source/Runtime/Messaging/Private/Bus/MessageContext.cpp, строка 59 · function

```
const void * FMessageContext::GetMessage() const
```

AST · строки 59–67

```
61 Если (OriginalContext.IsValid())
63   Возвращает OriginalContext->GetMessage()
66 Возвращает Message
```

<a id="sym-1465807"></a>

## FMessageContext::GetMessageTypeInfo

Source/Runtime/Messaging/Private/Bus/MessageContext.cpp, строка 70 · function

```
const TWeakObjectPtr<UScriptStruct> & FMessageContext::GetMessageTypeInfo() const
```

Границы Ctags · строки 70–78

```
72 Если (OriginalContext.IsValid())
74   Возвращает OriginalContext->GetMessageTypeInfo()
77 Возвращает TypeInfo
```

<a id="sym-1465808"></a>

## FMessageContext::GetOriginalContext

Source/Runtime/Messaging/Private/Bus/MessageContext.cpp, строка 81 · function

```
TSharedPtr<IMessageContext,ESPMode::ThreadSafe> FMessageContext::GetOriginalContext() const
```

AST · строки 81–84

```
83 Возвращает OriginalContext
```

<a id="sym-1465809"></a>

## FMessageContext::GetRecipients

Source/Runtime/Messaging/Private/Bus/MessageContext.cpp, строка 86 · function

```
const TArray<FMessageAddress> & FMessageContext::GetRecipients() const
```

Границы Ctags · строки 86–89

```
88 Возвращает Recipients
```

<a id="sym-1465810"></a>

## FMessageContext::GetScope

Source/Runtime/Messaging/Private/Bus/MessageContext.cpp, строка 92 · function

```
EMessageScope FMessageContext::GetScope() const
```

AST · строки 92–95

```
94 Возвращает Scope
```

<a id="sym-1465811"></a>

## FMessageContext::GetFlags

Source/Runtime/Messaging/Private/Bus/MessageContext.cpp, строка 97 · function

```
EMessageFlags FMessageContext::GetFlags() const
```

AST · строки 97–105

```
99 Если (OriginalContext.IsValid())
101   Возвращает OriginalContext->GetFlags()
104 Возвращает Flags
```

<a id="sym-1465812"></a>

## FMessageContext::GetSender

Source/Runtime/Messaging/Private/Bus/MessageContext.cpp, строка 107 · function

```
const FMessageAddress & FMessageContext::GetSender() const
```

Границы Ctags · строки 107–115

```
109 Если (OriginalContext.IsValid())
111   Возвращает OriginalContext->GetSender()
114 Возвращает Sender
```

<a id="sym-1465813"></a>

## FMessageContext::GetForwarder

Source/Runtime/Messaging/Private/Bus/MessageContext.cpp, строка 118 · function

```
const FMessageAddress & FMessageContext::GetForwarder() const
```

Границы Ctags · строки 118–121

```
120 Возвращает Sender
```

<a id="sym-1465814"></a>

## FMessageContext::GetSenderThread

Source/Runtime/Messaging/Private/Bus/MessageContext.cpp, строка 124 · function

```
ENamedThreads::Type FMessageContext::GetSenderThread() const
```

AST · строки 124–127

```
126 Возвращает SenderThread
```

<a id="sym-1465815"></a>

## FMessageContext::GetTimeForwarded

Source/Runtime/Messaging/Private/Bus/MessageContext.cpp, строка 130 · function

```
const FDateTime & FMessageContext::GetTimeForwarded() const
```

Границы Ctags · строки 130–133

```
132 Возвращает TimeSent
```

<a id="sym-1465816"></a>

## FMessageContext::GetTimeSent

Source/Runtime/Messaging/Private/Bus/MessageContext.cpp, строка 136 · function

```
const FDateTime & FMessageContext::GetTimeSent() const
```

Границы Ctags · строки 136–144

```
138 Если (OriginalContext.IsValid())
140   Возвращает OriginalContext->GetTimeSent()
143 Возвращает TimeSent
```

<a id="sym-1465817"></a>

## FMessageContext::FMessageContext

Source/Runtime/Messaging/Private/Bus/MessageContext.h, строка 22 · function

```
FMessageContext::FMessageContext()
```

AST · строки 22–25

```
23 Инициализирует — : Message(nullptr) , TypeInfo(nullptr)
25 Пустое тело функции.
```

<a id="sym-1465818"></a>

## FMessageContext::FMessageContext

Source/Runtime/Messaging/Private/Bus/MessageContext.h, строка 44 · function

```
FMessageContext::FMessageContext(void * InMessage,UScriptStruct * InTypeInfo,const TMap<FName,FString> & InAnnotations,const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & InAttachment,const FMessageAddress & InSender,const TArray<FMessageAddress> & InRecipients,EMessageScope InScope,EMessageFlags InFlags,const FDateTime & InTimeSent,const FDateTime & InExpiration,ENamedThreads::Type InSenderThread)
```

AST · строки 44–68

```
57 Инициализирует — : Annotations(InAnnotations) , Attachment(InAttachment) , Expiration(InExpiration) , Message(InMessage) , Recipients(InRecipients) , Scope(InScope) , Flags(InFlags) , Sender(InSender) , SenderThread(InSenderThread) , TimeSent(InTimeSent) , TypeInfo(InTypeInfo)
68 Пустое тело функции.
```

<a id="sym-1465819"></a>

## FMessageContext::FMessageContext

Source/Runtime/Messaging/Private/Bus/MessageContext.h, строка 82 · function

```
FMessageContext::FMessageContext(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext,const FMessageAddress & InForwarder,const TArray<FMessageAddress> & NewRecipients,EMessageScope NewScope,const FDateTime & InTimeForwarded,ENamedThreads::Type InForwarderThread)
```

AST · строки 82–98

```
90 Инициализирует — : Message(nullptr) , OriginalContext(InContext) , Recipients(NewRecipients) , Scope(NewScope) , Flags(EMessageFlags::None) , Sender(InForwarder) , SenderThread(InForwarderThread) , TimeSent(InTimeForwarded)
98 Пустое тело функции.
```

<a id="sym-1465820"></a>

## FMessageContext::GetAnnotations

Source/Runtime/Messaging/Private/Bus/MessageContext.h, строка 107 · prototype

```
const TMap<FName,FString> & FMessageContext::GetAnnotations() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465803)

<a id="sym-1465821"></a>

## FMessageContext::GetAttachment

Source/Runtime/Messaging/Private/Bus/MessageContext.h, строка 108 · prototype

```
TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> FMessageContext::GetAttachment() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465804)

<a id="sym-1465822"></a>

## FMessageContext::GetExpiration

Source/Runtime/Messaging/Private/Bus/MessageContext.h, строка 109 · prototype

```
const FDateTime & FMessageContext::GetExpiration() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465805)

<a id="sym-1465823"></a>

## FMessageContext::GetMessage

Source/Runtime/Messaging/Private/Bus/MessageContext.h, строка 110 · prototype

```
const void * FMessageContext::GetMessage() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465806)

<a id="sym-1465824"></a>

## FMessageContext::GetMessageTypeInfo

Source/Runtime/Messaging/Private/Bus/MessageContext.h, строка 111 · prototype

```
const TWeakObjectPtr<UScriptStruct> & FMessageContext::GetMessageTypeInfo() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465807)

<a id="sym-1465825"></a>

## FMessageContext::GetOriginalContext

Source/Runtime/Messaging/Private/Bus/MessageContext.h, строка 112 · prototype

```
TSharedPtr<IMessageContext,ESPMode::ThreadSafe> FMessageContext::GetOriginalContext() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465808)

<a id="sym-1465826"></a>

## FMessageContext::GetRecipients

Source/Runtime/Messaging/Private/Bus/MessageContext.h, строка 113 · prototype

```
const TArray<FMessageAddress> & FMessageContext::GetRecipients() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465809)

<a id="sym-1465827"></a>

## FMessageContext::GetScope

Source/Runtime/Messaging/Private/Bus/MessageContext.h, строка 114 · prototype

```
EMessageScope FMessageContext::GetScope() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465810)

<a id="sym-1465828"></a>

## FMessageContext::GetFlags

Source/Runtime/Messaging/Private/Bus/MessageContext.h, строка 115 · prototype

```
EMessageFlags FMessageContext::GetFlags() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465811)

<a id="sym-1465829"></a>

## FMessageContext::GetSender

Source/Runtime/Messaging/Private/Bus/MessageContext.h, строка 116 · prototype

```
const FMessageAddress & FMessageContext::GetSender() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465812)

<a id="sym-1465830"></a>

## FMessageContext::GetForwarder

Source/Runtime/Messaging/Private/Bus/MessageContext.h, строка 117 · prototype

```
const FMessageAddress & FMessageContext::GetForwarder() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465813)

<a id="sym-1465831"></a>

## FMessageContext::GetSenderThread

Source/Runtime/Messaging/Private/Bus/MessageContext.h, строка 118 · prototype

```
ENamedThreads::Type FMessageContext::GetSenderThread() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465814)

<a id="sym-1465832"></a>

## FMessageContext::GetTimeForwarded

Source/Runtime/Messaging/Private/Bus/MessageContext.h, строка 119 · prototype

```
const FDateTime & FMessageContext::GetTimeForwarded() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465815)

<a id="sym-1465833"></a>

## FMessageContext::GetTimeSent

Source/Runtime/Messaging/Private/Bus/MessageContext.h, строка 120 · prototype

```
const FDateTime & FMessageContext::GetTimeSent() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465816)

<a id="sym-1465834"></a>

## FMessageDispatchTask::FMessageDispatchTask

Source/Runtime/Messaging/Private/Bus/MessageDispatchTask.cpp, строка 10 · function

```
FMessageDispatchTask::FMessageDispatchTask(ENamedThreads::Type InThread,TSharedRef<IMessageContext,ESPMode::ThreadSafe> InContext,TWeakPtr<IMessageReceiver,ESPMode::ThreadSafe> InRecipient,TSharedPtr<FMessageTracer,ESPMode::ThreadSafe> InTracer)
```

AST · строки 10–20

```
16 Инициализирует — : Context(InContext) , RecipientPtr(InRecipient) , Thread(InThread) , TracerPtr(InTracer)
20 Пустое тело функции.
```

<a id="sym-1465835"></a>

## FMessageDispatchTask::DoTask

Source/Runtime/Messaging/Private/Bus/MessageDispatchTask.cpp, строка 26 · function

```
void FMessageDispatchTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 26–48

```
28 Объявляет — TSharedPtr<IMessageReceiver, ESPMode::ThreadSafe> Recipient = RecipientPtr.Pin();
30 Если (!Recipient.IsValid())
32   Завершает вызов без значения
35 Объявляет — auto Tracer = TracerPtr.Pin();
37 Если (Tracer.IsValid())
39   Вызывает Tracer->TraceDispatchedMessage(Context, Recipient.ToSharedRef(), true)
42 Вызывает Recipient->ReceiveMessage(Context)
44 Если (TracerPtr.IsValid())
46   Вызывает Tracer->TraceHandledMessage(Context, Recipient.ToSharedRef())
```

<a id="sym-1465836"></a>

## FMessageDispatchTask::GetStatId

Source/Runtime/Messaging/Private/Bus/MessageDispatchTask.cpp, строка 50 · function

```
TStatId FMessageDispatchTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FMessageDispatchTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FMessageDispatchTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1465837"></a>

## FBusNotificationDispatchTask::DoTask

Source/Runtime/Messaging/Private/Bus/MessageDispatchTask.cpp, строка 58 · function

```
void FBusNotificationDispatchTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 58–68

```
60 Объявляет — TSharedPtr<IBusListener, ESPMode::ThreadSafe> Listener = ListenerPtr.Pin();
62 Если (!Listener.IsValid())
64   Завершает вызов без значения
67 Вызывает Listener->NotifyRegistration(Address, Notification)
```

<a id="sym-1465838"></a>

## FBusNotificationDispatchTask::GetStatId

Source/Runtime/Messaging/Private/Bus/MessageDispatchTask.cpp, строка 70 · function

```
TStatId FBusNotificationDispatchTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FBusNotificationDispatchTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FBusNotificationDispatchTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1465839"></a>

## FMessageDispatchTask::FMessageDispatchTask

Source/Runtime/Messaging/Private/Bus/MessageDispatchTask.h, строка 28 · prototype

```
FMessageDispatchTask::FMessageDispatchTask(ENamedThreads::Type InThread,TSharedRef<IMessageContext,ESPMode::ThreadSafe> InContext,TWeakPtr<IMessageReceiver,ESPMode::ThreadSafe> InRecipient,TSharedPtr<FMessageTracer,ESPMode::ThreadSafe> InTracer)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465834)

Комментарий исходника

```
Creates and initializes a new instance.

@param InThread The name of the thread to dispatch the message on.
@param InContext The context of the message to dispatch.
@param InRecipient The message recipient.
@param InTracer The message tracer to notify.
```

<a id="sym-1465840"></a>

## FMessageDispatchTask::DoTask

Source/Runtime/Messaging/Private/Bus/MessageDispatchTask.h, строка 42 · prototype

```
void FMessageDispatchTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465835)

Комментарий исходника

```
Performs the actual task.

@param CurrentThread The thread that this task is executing on.
@param MyCompletionGraphEvent The completion event.
```

<a id="sym-1465841"></a>

## FMessageDispatchTask::GetDesiredThread

Source/Runtime/Messaging/Private/Bus/MessageDispatchTask.h, строка 49 · function

```
ENamedThreads::Type FMessageDispatchTask::GetDesiredThread()
```

AST · строки 49–52

```
51 Возвращает Thread
```

<a id="sym-1465842"></a>

## FMessageDispatchTask::GetStatId

Source/Runtime/Messaging/Private/Bus/MessageDispatchTask.h, строка 59 · prototype

```
TStatId FMessageDispatchTask::GetStatId() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465836)

Комментарий исходника

```
Gets the task's stats tracking identifier.

@return Stats identifier.
```

<a id="sym-1465843"></a>

## FMessageDispatchTask::GetSubsequentsMode

Source/Runtime/Messaging/Private/Bus/MessageDispatchTask.h, строка 66 · function

```
ESubsequentsMode::Type FMessageDispatchTask::GetSubsequentsMode()
```

AST · строки 66–69

```
68 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1465844"></a>

## FBusNotificationDispatchTask::FBusNotificationDispatchTask

Source/Runtime/Messaging/Private/Bus/MessageDispatchTask.h, строка 102 · function

```
FBusNotificationDispatchTask::FBusNotificationDispatchTask(ENamedThreads::Type InThread,TWeakPtr<IBusListener,ESPMode::ThreadSafe> InListener,FMessageAddress InAddress,EMessageBusNotification InNotification)
```

AST · строки 102–111

```
107 Инициализирует — : Thread(InThread) , ListenerPtr(InListener) , Address(InAddress) , Notification(InNotification)
111 Пустое тело функции.
```

<a id="sym-1465845"></a>

## FBusNotificationDispatchTask::DoTask

Source/Runtime/Messaging/Private/Bus/MessageDispatchTask.h, строка 121 · prototype

```
void FBusNotificationDispatchTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465837)

Комментарий исходника

```
Performs the actual task.

@param CurrentThread The thread that this task is executing on.
@param MyCompletionGraphEvent The completion event.
```

<a id="sym-1465846"></a>

## FBusNotificationDispatchTask::GetDesiredThread

Source/Runtime/Messaging/Private/Bus/MessageDispatchTask.h, строка 128 · function

```
ENamedThreads::Type FBusNotificationDispatchTask::GetDesiredThread()
```

AST · строки 128–131

```
130 Возвращает Thread
```

<a id="sym-1465847"></a>

## FBusNotificationDispatchTask::GetStatId

Source/Runtime/Messaging/Private/Bus/MessageDispatchTask.h, строка 133 · prototype

```
TStatId FBusNotificationDispatchTask::GetStatId() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465838)

<a id="sym-1465848"></a>

## FBusNotificationDispatchTask::GetSubsequentsMode

Source/Runtime/Messaging/Private/Bus/MessageDispatchTask.h, строка 135 · function

```
ESubsequentsMode::Type FBusNotificationDispatchTask::GetSubsequentsMode()
```

AST · строки 135–138

```
137 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1465849"></a>

## FMessageRouter::FMessageRouter

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 18 · function

```
FMessageRouter::FMessageRouter()
```

AST · строки 18–28

```
19 Инициализирует — : DelayedMessagesSequence(0) , Stopping(false) , Tracer(MakeShared<FMessageTracer, ESPMode::ThreadSafe>()) , bAllowDelayedMessaging(false)
24 Вызывает ActiveSubscriptions.FindOrAdd(IMessageBus::PATHNAME_All)
25 Записывает в WorkEvent значение FPlatformProcess::GetSynchEventFromPool()
27 Вызывает GConfig->GetBool(TEXT("Messaging"), TEXT("bAllowDelayedMessaging"), bAllowDelayedMessaging, GEngineIni)
```

<a id="sym-1465850"></a>

## FMessageRouter::~FMessageRouter

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 31 · function

```
FMessageRouter::~FMessageRouter()
```

AST · строки 31–35

```
33 Вызывает FPlatformProcess::ReturnSynchEventToPool(WorkEvent)
34 Записывает в WorkEvent значение nullptr
```

<a id="sym-1465851"></a>

## FMessageRouter::GetSingleThreadInterface

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 41 · function

```
FSingleThreadRunnable * FMessageRouter::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 41–44

```
43 Возвращает this
```

<a id="sym-1465852"></a>

## FMessageRouter::Init

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 47 · function

```
bool FMessageRouter::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–50

```
49 Возвращает true
```

<a id="sym-1465853"></a>

## FMessageRouter::Run

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 53 · function

```
uint32 FMessageRouter::Run()
```

AST · строки 53–66

```
55 Цикл с условием — while (!Stopping)
57   Записывает в CurrentTime значение FDateTime::UtcNow()
59   Вызывает ProcessCommands()
60   Вызывает ProcessDelayedMessages()
62   Вызывает WorkEvent->Wait(CalculateWaitTime())
65 Возвращает 0
```

<a id="sym-1465854"></a>

## FMessageRouter::Stop

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 69 · function

```
void FMessageRouter::Stop()
```

AST · строки 69–74

```
71 Вызывает Tracer->Stop()
72 Записывает в Stopping значение true
73 Вызывает WorkEvent->Trigger()
```

<a id="sym-1465855"></a>

## FMessageRouter::Exit

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 77 · function

```
void FMessageRouter::Exit()
```

AST · строки 77–94

```
79 Объявляет — TArray<TWeakPtr<IMessageReceiver, ESPMode::ThreadSafe>> Recipients;
82 Перебор — for (const auto& RecipientPair : ActiveRecipients)
84   Вызывает Recipients.AddUnique(RecipientPair.Value)
87 Перебор — for (const auto& SubscriptionsPair : ActiveSubscriptions)
89   Перебор — for (const auto& Subscription : SubscriptionsPair.Value)
91     Вызывает Recipients.AddUnique(Subscription->GetSubscriber())
```

<a id="sym-1465856"></a>

## FMessageRouter::CalculateWaitTime

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 100 · function

```
FTimespan FMessageRouter::CalculateWaitTime()
```

AST · строки 100–115

```
102 Объявляет — FTimespan WaitTime = FTimespan::FromMilliseconds(100);
104 Если (DelayedMessages.Num() > 0)
106   Объявляет — FTimespan DelayedTime = DelayedMessages.HeapTop().Context->GetTimeSent() - CurrentTime;
108   Если (DelayedTime < WaitTime)
110     Возвращает DelayedTime
114 Возвращает WaitTime
```

<a id="sym-1465857"></a>

## FMessageRouter::DispatchMessage

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 118 · function

```
void FMessageRouter::DispatchMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 118–184

```
120 Если (Context->IsValid())
122   Объявляет — TArray<TSharedPtr<IMessageReceiver, ESPMode::ThreadSafe>> Recipients;
124   Объявляет — int32 RecipientCount = Context->GetRecipients().Num();
127   Если (RecipientCount > 0)
130     Ветка препроцессора — #if !NO_LOGGING
131       Если (UE_GET_LOG_VERBOSITY(LogMessaging) >= ELogVerbosity::Verbose)
133         Объявляет — FString RecipientStr = FString::JoinBy(Context->GetRecipients(), TEXT("+"), &FMessageAddress::ToString);
134         Вызывает UE_LOGF(LogMessaging, Verbose, "Dispatching %ls from %ls to %ls", *Context->GetMessageTypePathName().ToString(), *Context->GetSender().ToString(), *RecipientStr)
138     Вызывает FilterRecipients(Context, Recipients)
140     Если (Recipients.Num() < RecipientCount)
142       Вызывает UE_LOGF(LogMessaging, Verbose, "%d recipients were filtered out", RecipientCount - Recipients.Num())
146   Иначе
148     Вызывает FilterSubscriptions(ActiveSubscriptions.FindOrAdd(Context->GetMessageTypePathName()), Context, Recipients)
149     Вызывает FilterSubscriptions(ActiveSubscriptions.FindOrAdd(IMessageBus::PATHNAME_All), Context, Recipients)
151     Вызывает UE_SUPPRESS(LogMessaging, Verbose, { const FString RecipientStr = FString::JoinBy(Recipients, TEXT("+"), [](const TSharedPtr<IMessageReceiver>& Receiver) { return Receiver ? Receiver->GetRecipientId().ToString() : TEXT(""); }); UE_LOGF(LogMessaging, Verbose, "Dispatching %ls from %ls to %i subscriber(s): %ls" , *Context->GetMessageTypePathName().ToString() , *Context->GetSender().ToString() , Recipients.Num(), *RecipientStr); })
168   Перебор — for (auto& Recipient : Recipients)
170     Объявляет — ENamedThreads::Type RecipientThread = Recipient->GetRecipientThread();
172     Если (RecipientThread == ENamedThreads::AnyThread)
174       Вызывает Tracer->TraceDispatchedMessage(Context, Recipient.ToSharedRef(), false)
175       Вызывает Recipient->ReceiveMessage(Context)
176       Вызывает Tracer->TraceHandledMessage(Context, Recipient.ToSharedRef())
178     Иначе
180       Вызывает TGraphTask<FMessageDispatchTask>::CreateTask().ConstructAndDispatchWhenReady(RecipientThread, Context, Recipient, Tracer)
```

<a id="sym-1465858"></a>

## FMessageRouter::DispatchMessage::__anonb0b59cbf0102

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 155 · function

```
FMessageRouter::DispatchMessage::__anonb0b59cbf0102(const TSharedPtr<IMessageReceiver>& Receiver)
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — []
156 Возвращает Receiver ? Receiver->GetRecipientId().ToString() : TEXT("")
```

<a id="sym-1465859"></a>

## FMessageRouter::FilterSubscriptions

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 187 · function

```
void FMessageRouter::FilterSubscriptions(TArray<TSharedPtr<IMessageSubscription,ESPMode::ThreadSafe>> & Subscriptions,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,TArray<TSharedPtr<IMessageReceiver,ESPMode::ThreadSafe>> & OutRecipients)
```

AST · строки 187–227

```
193 Объявляет — EMessageScope MessageScope = Context->GetScope();
195 Цикл — for (int32 SubscriptionIndex = 0; SubscriptionIndex < Subscriptions.Num(); ++SubscriptionIndex)
197   Объявляет — const auto Subscription = Subscriptions[SubscriptionIndex];
199   Если (!Subscription->IsEnabled() || !Subscription->GetScopeRange().Contains(MessageScope))
201     Переходит к следующей итерации — continue;
204   Объявляет — auto Subscriber = Subscription->GetSubscriber().Pin();
206   Если (Subscriber.IsValid())
208     Если (MessageScope == EMessageScope::Thread)
210       Объявляет — ENamedThreads::Type RecipientThread = Subscriber->GetRecipientThread();
211       Объявляет — ENamedThreads::Type SenderThread = Context->GetSenderThread();
213       Если (RecipientThread != SenderThread)
215         Переходит к следующей итерации — continue;
219     Вызывает OutRecipients.AddUnique(Subscriber)
221   Иначе
223     Вызывает Subscriptions.RemoveAtSwap(SubscriptionIndex)
224     Операция — --SubscriptionIndex
```

<a id="sym-1465860"></a>

## FMessageRouter::FilterRecipients

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 230 · function

```
void FMessageRouter::FilterRecipients(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,TArray<TSharedPtr<IMessageReceiver,ESPMode::ThreadSafe>> & OutRecipients)
```

AST · строки 230–253

```
234 Объявляет — FMessageScopeRange IncludeNetwork = FMessageScopeRange::AtLeast(EMessageScope::Network);
235 Объявляет — const TArray<FMessageAddress>& RecipientList = Context->GetRecipients();
236 Перебор — for (const auto& RecipientAddress : RecipientList)
238   Объявляет — auto Recipient = ActiveRecipients.FindRef(RecipientAddress).Pin();
240   Если (Recipient.IsValid())
243     Если (Recipient->IsLocal() || IncludeNetwork.Contains(Context->GetScope()))
245       Вызывает OutRecipients.AddUnique(Recipient)
248   Иначе
250     Вызывает ActiveRecipients.Remove(RecipientAddress)
```

<a id="sym-1465861"></a>

## FMessageRouter::ProcessCommands

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 256 · function

```
void FMessageRouter::ProcessCommands()
```

AST · строки 256–264

```
258 Объявляет — CommandDelegate Command;
260 Цикл с условием — while (Commands.Dequeue(Command))
262   Вызывает Command.Execute()
```

<a id="sym-1465862"></a>

## FMessageRouter::ProcessDelayedMessages

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 267 · function

```
void FMessageRouter::ProcessDelayedMessages()
```

AST · строки 267–276

```
269 Объявляет — FDelayedMessage DelayedMessage;
271 Цикл с условием — while ((DelayedMessages.Num() > 0) && (DelayedMessages.HeapTop().Context->GetTimeSent() <= CurrentTime))
273   Вызывает DelayedMessages.HeapPop(DelayedMessage)
274   Вызывает DispatchMessage(DelayedMessage.Context.ToSharedRef())
```

<a id="sym-1465863"></a>

## FMessageRouter::Tick

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 282 · function

```
void FMessageRouter::Tick()
```

AST · строки 282–288

```
284 Записывает в CurrentTime значение FDateTime::UtcNow()
286 Вызывает ProcessDelayedMessages()
287 Вызывает ProcessCommands()
```

<a id="sym-1465864"></a>

## FMessageRouter::HandleAddInterceptor

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 294 · function

```
void FMessageRouter::HandleAddInterceptor(TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> Interceptor,FTopLevelAssetPath MessageType)
```

AST · строки 294–300

```
296 Вызывает UE_LOGF(LogMessaging, Verbose, "Adding %ls as intereceptor for %ls messages", *Interceptor->GetDebugName().ToString(), *MessageType.ToString())
298 Вызывает ActiveInterceptors.FindOrAdd(MessageType).AddUnique(Interceptor)
299 Вызывает Tracer->TraceAddedInterceptor(Interceptor, MessageType)
```

<a id="sym-1465865"></a>

## FMessageRouter::HandleAddRecipient

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 303 · function

```
void FMessageRouter::HandleAddRecipient(FMessageAddress Address,TWeakPtr<IMessageReceiver,ESPMode::ThreadSafe> RecipientPtr)
```

AST · строки 303–315

```
305 Объявляет — auto Recipient = RecipientPtr.Pin();
307 Если (Recipient.IsValid())
309   Вызывает UE_LOGF(LogMessaging, Verbose, "Adding %ls on %ls as recipient", *Recipient->GetDebugName().ToString(), *Address.ToString())
311   Записывает в ActiveRecipients.FindOrAdd(Address) значение Recipient
312   Вызывает Tracer->TraceAddedRecipient(Address, Recipient.ToSharedRef())
313   Вызывает NotifyRegistration(Address, EMessageBusNotification::Registered)
```

<a id="sym-1465866"></a>

## FMessageRouter::HandleAddSubscriber

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 318 · function

```
void FMessageRouter::HandleAddSubscriber(TSharedRef<IMessageSubscription,ESPMode::ThreadSafe> Subscription)
```

AST · строки 318–329

```
320 Объявляет — auto Subscriber = Subscription->GetSubscriber().Pin();
322 Если (Subscriber.IsValid())
324   Вызывает UE_LOGF(LogMessaging, Verbose, "Adding %ls as a subscriber for %ls messages", *Subscriber->GetDebugName().ToString(), *Subscription->GetMessageTypePathName().ToString())
327 Вызывает ActiveSubscriptions.FindOrAdd(Subscription->GetMessageTypePathName()).AddUnique(Subscription)
328 Вызывает Tracer->TraceAddedSubscription(Subscription)
```

<a id="sym-1465867"></a>

## FMessageRouter::HandleRemoveInterceptor

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 332 · function

```
void FMessageRouter::HandleRemoveInterceptor(TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> Interceptor,FTopLevelAssetPath MessageType)
```

AST · строки 332–350

```
334 Вызывает UE_LOGF(LogMessaging, Verbose, "Removing %ls as intereceptor for %ls messages", *Interceptor->GetDebugName().ToString(), *MessageType.ToString())
336 Если (MessageType == IMessageBus::PATHNAME_All)
338   Перебор — for (auto& InterceptorsPair : ActiveInterceptors)
340     Вызывает InterceptorsPair.Value.Remove(Interceptor)
343 Иначе
345   Объявляет — auto& Interceptors = ActiveInterceptors.FindOrAdd(MessageType);
346   Вызывает Interceptors.Remove(Interceptor)
349 Вызывает Tracer->TraceRemovedInterceptor(Interceptor, MessageType)
```

<a id="sym-1465868"></a>

## FMessageRouter::HandleRemoveRecipient

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 352 · function

```
void FMessageRouter::HandleRemoveRecipient(FMessageAddress Address)
```

AST · строки 352–364

```
354 Объявляет — auto Recipient = ActiveRecipients.FindRef(Address).Pin();
356 Если (Recipient.IsValid())
358   Вызывает UE_LOGF(LogMessaging, Verbose, "Removing %ls on %ls as recipient", *Recipient->GetDebugName().ToString(), *Address.ToString())
360   Вызывает ActiveRecipients.Remove(Address)
361   Вызывает Tracer->TraceRemovedRecipient(Address)
362   Вызывает NotifyRegistration(Address, EMessageBusNotification::Unregistered)
```

<a id="sym-1465869"></a>

## FMessageRouter::HandleRemoveSubscriber

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 367 · function

```
void FMessageRouter::HandleRemoveSubscriber(TWeakPtr<IMessageReceiver,ESPMode::ThreadSafe> SubscriberPtr,FTopLevelAssetPath MessageType)
```

AST · строки 367–400

```
369 Объявляет — auto Subscriber = SubscriberPtr.Pin();
371 Если (!Subscriber.IsValid())
373   Завершает вызов без значения
376 Перебор — for (auto& SubscriptionsPair : ActiveSubscriptions)
378   Если ((MessageType != IMessageBus::PATHNAME_All) && (MessageType != SubscriptionsPair.Key))
380     Переходит к следующей итерации — continue;
383   Объявляет — TArray<TSharedPtr<IMessageSubscription, ESPMode::ThreadSafe>>& Subscriptions = SubscriptionsPair.Value;
385   Цикл — for (int32 SubscriptionIndex = 0; SubscriptionIndex < Subscriptions.Num(); ++SubscriptionIndex)
387     Объявляет — const auto Subscription = Subscriptions[SubscriptionIndex];
389     Если (Subscription->GetSubscriber().Pin() == Subscriber)
391       Вызывает UE_LOGF(LogMessaging, Verbose, "Removing %ls as a subscriber for %ls messages", *Subscriber->GetDebugName().ToString(), *Subscription->GetMessageTypePathName().ToString())
393       Вызывает Subscriptions.RemoveAtSwap(SubscriptionIndex)
394       Вызывает Tracer->TraceRemovedSubscription(Subscription.ToSharedRef(), MessageType)
396       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1465870"></a>

## FMessageRouter::HandleRouteMessage

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 403 · function

```
void FMessageRouter::HandleRouteMessage(TSharedRef<IMessageContext,ESPMode::ThreadSafe> Context)
```

AST · строки 403–435

```
405 Вызывает UE_LOGF(LogMessaging, Verbose, "Routing %ls message from %ls", *Context->GetMessageTypePathName().ToString(), *Context->GetSender().ToString())
407 Вызывает Tracer->TraceRoutedMessage(Context)
410 Объявляет — auto& Interceptors = ActiveInterceptors.FindOrAdd(Context->GetMessageTypePathName());
412 Перебор — for (auto& Interceptor : Interceptors)
414   Если (Interceptor->InterceptMessage(Context))
416     Вызывает UE_LOGF(LogMessaging, Verbose, "Message was intercepted by %ls", *Interceptor->GetDebugName().ToString())
418     Вызывает Tracer->TraceInterceptedMessage(Context, Interceptor.ToSharedRef())
420     Завершает вызов без значения
425 Если (bAllowDelayedMessaging && (Context->GetTimeSent() > CurrentTime))
427   Вызывает UE_LOGF(LogMessaging, Verbose, "Queued message for dispatch")
429   Вызывает DelayedMessages.HeapPush(FDelayedMessage(Context, ++DelayedMessagesSequence))
431 Иначе
433   Вызывает DispatchMessage(Context)
```

<a id="sym-1465871"></a>

## FMessageRouter::HandleAddListener

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 437 · function

```
void FMessageRouter::HandleAddListener(TWeakPtr<IBusListener,ESPMode::ThreadSafe> ListenerPtr)
```

Передаёт управление ActiveRegistrationListeners.AddUnique с аргументами ListenerPtr. Сам вызов записан как отдельная инструкция.

AST · строки 437–440

```
439 Вызывает ActiveRegistrationListeners.AddUnique(ListenerPtr)
```

<a id="sym-1465872"></a>

## FMessageRouter::HandleRemoveListener

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 442 · function

```
void FMessageRouter::HandleRemoveListener(TWeakPtr<IBusListener,ESPMode::ThreadSafe> ListenerPtr)
```

Передаёт управление ActiveRegistrationListeners.Remove с аргументами ListenerPtr. Сам вызов записан как отдельная инструкция.

AST · строки 442–445

```
444 Вызывает ActiveRegistrationListeners.Remove(ListenerPtr)
```

<a id="sym-1465873"></a>

## FMessageRouter::NotifyRegistration

Source/Runtime/Messaging/Private/Bus/MessageRouter.cpp, строка 447 · function

```
void FMessageRouter::NotifyRegistration(const FMessageAddress & Address,EMessageBusNotification Notification)
```

AST · строки 447–470

```
449 Цикл — for (auto It = ActiveRegistrationListeners.CreateIterator(); It; ++It)
451   Объявляет — auto Listener = It->Pin();
452   Если (Listener.IsValid())
454     Объявляет — ENamedThreads::Type ListenerThread = Listener->GetListenerThread();
456     Если (ListenerThread == ENamedThreads::AnyThread)
458       Вызывает Listener->NotifyRegistration(Address, Notification)
460     Иначе
462       Вызывает TGraphTask<FBusNotificationDispatchTask>::CreateTask().ConstructAndDispatchWhenReady(ListenerThread, Listener, Address, Notification)
465   Иначе
467     Вызывает It.RemoveCurrent()
```

<a id="sym-1465874"></a>

## FMessageRouter::FMessageRouter

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 35 · prototype

```
FMessageRouter::FMessageRouter()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465849)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1465875"></a>

## FMessageRouter::~FMessageRouter

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 38 · prototype

```
FMessageRouter::~FMessageRouter()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465850)

Комментарий исходника

```
Destructor.
```

<a id="sym-1465876"></a>

## FMessageRouter::AddInterceptor

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 48 · function

```
void FMessageRouter::AddInterceptor(const TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> & Interceptor,const FTopLevelAssetPath & MessageType)
```

AST · строки 48–51

```
50 Вызывает EnqueueCommand(FSimpleDelegate::CreateRaw(this, &FMessageRouter::HandleAddInterceptor, Interceptor, MessageType))
```

<a id="sym-1465877"></a>

## FMessageRouter::AddRecipient

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 59 · function

```
void FMessageRouter::AddRecipient(const FMessageAddress & Address,const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Recipient)
```

AST · строки 59–62

```
61 Вызывает EnqueueCommand(FSimpleDelegate::CreateRaw(this, &FMessageRouter::HandleAddRecipient, Address, TWeakPtr<IMessageReceiver, ESPMode::ThreadSafe>(Recipient)))
```

<a id="sym-1465878"></a>

## FMessageRouter::AddSubscription

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 69 · function

```
void FMessageRouter::AddSubscription(const TSharedRef<IMessageSubscription,ESPMode::ThreadSafe> & Subscription)
```

AST · строки 69–72

```
71 Вызывает EnqueueCommand(FSimpleDelegate::CreateRaw(this, &FMessageRouter::HandleAddSubscriber, Subscription))
```

<a id="sym-1465879"></a>

## FMessageRouter::GetTracer

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 79 · function

```
TSharedRef<IMessageTracer,ESPMode::ThreadSafe> FMessageRouter::GetTracer()
```

AST · строки 79–82

```
81 Возвращает Tracer
```

<a id="sym-1465880"></a>

## FMessageRouter::RemoveInterceptor

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 90 · function

```
void FMessageRouter::RemoveInterceptor(const TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> & Interceptor,const FTopLevelAssetPath & MessageType)
```

AST · строки 90–93

```
92 Вызывает EnqueueCommand(FSimpleDelegate::CreateRaw(this, &FMessageRouter::HandleRemoveInterceptor, Interceptor, MessageType))
```

<a id="sym-1465881"></a>

## FMessageRouter::RemoveRecipient

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 100 · function

```
void FMessageRouter::RemoveRecipient(const FMessageAddress & Address)
```

AST · строки 100–103

```
102 Вызывает EnqueueCommand(FSimpleDelegate::CreateRaw(this, &FMessageRouter::HandleRemoveRecipient, Address))
```

<a id="sym-1465882"></a>

## FMessageRouter::RemoveSubscription

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 111 · function

```
void FMessageRouter::RemoveSubscription(const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Subscriber,const FTopLevelAssetPath & MessageType)
```

AST · строки 111–114

```
113 Вызывает EnqueueCommand(FSimpleDelegate::CreateRaw(this, &FMessageRouter::HandleRemoveSubscriber, TWeakPtr<IMessageReceiver, ESPMode::ThreadSafe>(Subscriber), MessageType))
```

<a id="sym-1465883"></a>

## FMessageRouter::RouteMessage

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 121 · function

```
void FMessageRouter::RouteMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 121–125

```
123 Вызывает Tracer->TraceSentMessage(Context)
124 Вызывает EnqueueCommand(FSimpleDelegate::CreateRaw(this, &FMessageRouter::HandleRouteMessage, Context))
```

<a id="sym-1465884"></a>

## FMessageRouter::AddNotificationListener

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 132 · function

```
void FMessageRouter::AddNotificationListener(const TSharedRef<IBusListener,ESPMode::ThreadSafe> & Listener)
```

AST · строки 132–135

```
134 Вызывает EnqueueCommand(FSimpleDelegate::CreateRaw(this, &FMessageRouter::HandleAddListener, TWeakPtr<IBusListener, ESPMode::ThreadSafe>(Listener)))
```

<a id="sym-1465885"></a>

## FMessageRouter::RemoveNotificationListener

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 142 · function

```
void FMessageRouter::RemoveNotificationListener(const TSharedRef<IBusListener,ESPMode::ThreadSafe> & Listener)
```

AST · строки 142–145

```
144 Вызывает EnqueueCommand(FSimpleDelegate::CreateRaw(this, &FMessageRouter::HandleRemoveListener, TWeakPtr<IBusListener, ESPMode::ThreadSafe>(Listener)))
```

<a id="sym-1465886"></a>

## FMessageRouter::GetSingleThreadInterface

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 151 · prototype

```
FSingleThreadRunnable * FMessageRouter::GetSingleThreadInterface()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465851)

<a id="sym-1465887"></a>

## FMessageRouter::Init

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 152 · prototype

```
bool FMessageRouter::Init()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465852)

<a id="sym-1465888"></a>

## FMessageRouter::Run

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 153 · prototype

```
uint32 FMessageRouter::Run()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465853)

<a id="sym-1465889"></a>

## FMessageRouter::Stop

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 154 · prototype

```
void FMessageRouter::Stop()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465854)

<a id="sym-1465890"></a>

## FMessageRouter::Exit

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 155 · prototype

```
void FMessageRouter::Exit()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465855)

<a id="sym-1465891"></a>

## FMessageRouter::CalculateWaitTime

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 164 · prototype

```
FTimespan FMessageRouter::CalculateWaitTime()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465856)

Комментарий исходника

```
Calculates the time that the thread will wait for new work.

@return Wait time.
```

<a id="sym-1465892"></a>

## FMessageRouter::EnqueueCommand

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 172 · function

```
bool FMessageRouter::EnqueueCommand(CommandDelegate Command)
```

AST · строки 172–178

```
174 Вызывает Commands.Enqueue(Command)
175 Вызывает WorkEvent->Trigger()
177 Возвращает true
```

<a id="sym-1465893"></a>

## FMessageRouter::FilterSubscriptions

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 187 · prototype

```
void FMessageRouter::FilterSubscriptions(TArray<TSharedPtr<IMessageSubscription,ESPMode::ThreadSafe>> & Subscriptions,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,TArray<TSharedPtr<IMessageReceiver,ESPMode::ThreadSafe>> & OutRecipients)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465859)

Комментарий исходника

```
Filters a collection of subscriptions using the given message context.

@param Subscriptions The subscriptions to filter.
@param Context The message context to filter by.
@param OutRecipients Will hold the collection of recipients.
```

<a id="sym-1465894"></a>

## FMessageRouter::FilterRecipients

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 198 · prototype

```
void FMessageRouter::FilterRecipients(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,TArray<TSharedPtr<IMessageReceiver,ESPMode::ThreadSafe>> & OutRecipients)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465860)

Комментарий исходника

```
Filters recipients from the given message context to gather actual recipients.

@param Context The message context to filter by.
@param OutRecipients Will hold the collection of recipients.
```

<a id="sym-1465895"></a>

## FMessageRouter::DispatchMessage

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 207 · prototype

```
void FMessageRouter::DispatchMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Message)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465857)

Комментарий исходника

```
Dispatches a single message to its recipients.

@param Message The message to dispatch.
```

<a id="sym-1465896"></a>

## FMessageRouter::ProcessCommands

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 214 · prototype

```
void FMessageRouter::ProcessCommands()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465861)

Комментарий исходника

```
Process all queued commands.

@see ProcessDelayedMessages
```

<a id="sym-1465897"></a>

## FMessageRouter::ProcessDelayedMessages

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 221 · prototype

```
void FMessageRouter::ProcessDelayedMessages()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465862)

Комментарий исходника

```
Processes all delayed messages.

@see ProcessCommands
```

<a id="sym-1465898"></a>

## FMessageRouter::Tick

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 227 · prototype

```
void FMessageRouter::Tick()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465863)

<a id="sym-1465899"></a>

## FMessageRouter::FDelayedMessage::FDelayedMessage

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 242 · function

```
FMessageRouter::FDelayedMessage::FDelayedMessage()
```

AST · строки 242–242

```
242 Пустое тело функции.
```

<a id="sym-1465900"></a>

## FMessageRouter::FDelayedMessage::FDelayedMessage

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 245 · function

```
FMessageRouter::FDelayedMessage::FDelayedMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext,int64 InSequence)
```

AST · строки 245–248

```
246 Инициализирует — : Context(InContext) , Sequence(InSequence)
248 Пустое тело функции.
```

<a id="sym-1465901"></a>

## FMessageRouter::FDelayedMessage::operator <

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 251 · function

```
bool FMessageRouter::FDelayedMessage::operator <(const FDelayedMessage & Other) const
```

AST · строки 251–261

```
253 Объявляет — const FTimespan Difference = Other.Context->GetTimeSent() - Context->GetTimeSent();
255 Если (Difference.IsZero())
257   Возвращает (Sequence < Other.Sequence)
260 Возвращает (Difference > FTimespan::Zero())
```

<a id="sym-1465902"></a>

## FMessageRouter::HandleAddInterceptor

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 267 · prototype

```
void FMessageRouter::HandleAddInterceptor(TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> Interceptor,FTopLevelAssetPath MessageType)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465864)

Комментарий исходника

```
Handles adding message interceptors.
```

<a id="sym-1465903"></a>

## FMessageRouter::HandleAddRecipient

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 270 · prototype

```
void FMessageRouter::HandleAddRecipient(FMessageAddress Address,TWeakPtr<IMessageReceiver,ESPMode::ThreadSafe> RecipientPtr)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465865)

Комментарий исходника

```
Handles adding message recipients.
```

<a id="sym-1465904"></a>

## FMessageRouter::HandleAddSubscriber

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 273 · prototype

```
void FMessageRouter::HandleAddSubscriber(TSharedRef<IMessageSubscription,ESPMode::ThreadSafe> Subscription)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465866)

Комментарий исходника

```
Handles adding of subscriptions.
```

<a id="sym-1465905"></a>

## FMessageRouter::HandleRemoveInterceptor

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 276 · prototype

```
void FMessageRouter::HandleRemoveInterceptor(TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> Interceptor,FTopLevelAssetPath MessageType)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465867)

Комментарий исходника

```
Handles the removal of message interceptors.
```

<a id="sym-1465906"></a>

## FMessageRouter::HandleRemoveRecipient

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 279 · prototype

```
void FMessageRouter::HandleRemoveRecipient(FMessageAddress Address)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465868)

Комментарий исходника

```
Handles the removal of message recipients.
```

<a id="sym-1465907"></a>

## FMessageRouter::HandleRemoveSubscriber

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 282 · prototype

```
void FMessageRouter::HandleRemoveSubscriber(TWeakPtr<IMessageReceiver,ESPMode::ThreadSafe> SubscriberPtr,FTopLevelAssetPath MessageType)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465869)

Комментарий исходника

```
Handles the removal of subscribers.
```

<a id="sym-1465908"></a>

## FMessageRouter::HandleRouteMessage

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 285 · prototype

```
void FMessageRouter::HandleRouteMessage(TSharedRef<IMessageContext,ESPMode::ThreadSafe> Context)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465870)

Комментарий исходника

```
Handles the routing of messages.
```

<a id="sym-1465909"></a>

## FMessageRouter::HandleAddListener

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 288 · prototype

```
void FMessageRouter::HandleAddListener(TWeakPtr<IBusListener,ESPMode::ThreadSafe> ListenerPtr)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465871)

Комментарий исходника

```
Handles the addition of a listener.
```

<a id="sym-1465910"></a>

## FMessageRouter::HandleRemoveListener

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 291 · prototype

```
void FMessageRouter::HandleRemoveListener(TWeakPtr<IBusListener,ESPMode::ThreadSafe> ListenerPtr)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465872)

Комментарий исходника

```
Handles the removal of a listener.
```

<a id="sym-1465911"></a>

## FMessageRouter::NotifyRegistration

Source/Runtime/Messaging/Private/Bus/MessageRouter.h, строка 294 · prototype

```
void FMessageRouter::NotifyRegistration(const FMessageAddress & Address,EMessageBusNotification Notification)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465873)

Комментарий исходника

```
Notify listeners about registration
```

<a id="sym-1465912"></a>

## FMessageSubscription::FMessageSubscription

Source/Runtime/Messaging/Private/Bus/MessageSubscription.h, строка 31 · function

```
FMessageSubscription::FMessageSubscription(const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & InSubscriber,const FTopLevelAssetPath & InMessageType,const FMessageScopeRange & InScopeRange)
```

AST · строки 31–36

```
32 Инициализирует — : Enabled(true) , MessageType(InMessageType) , ScopeRange(InScopeRange) , Subscriber(InSubscriber)
36 Пустое тело функции.
```

<a id="sym-1465913"></a>

## FMessageSubscription::Disable

Source/Runtime/Messaging/Private/Bus/MessageSubscription.h, строка 42 · function

```
void FMessageSubscription::Disable()
```

Выполняет присваивание Enabled из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в Enabled значение false
```

<a id="sym-1465914"></a>

## FMessageSubscription::Enable

Source/Runtime/Messaging/Private/Bus/MessageSubscription.h, строка 47 · function

```
void FMessageSubscription::Enable()
```

Выполняет присваивание Enabled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в Enabled значение true
```

<a id="sym-1465915"></a>

## FMessageSubscription::GetMessageTypePathName

Source/Runtime/Messaging/Private/Bus/MessageSubscription.h, строка 52 · function

```
FTopLevelAssetPath FMessageSubscription::GetMessageTypePathName()
```

AST · строки 52–55

```
54 Возвращает MessageType
```

<a id="sym-1465916"></a>

## FMessageSubscription::GetScopeRange

Source/Runtime/Messaging/Private/Bus/MessageSubscription.h, строка 57 · function

```
const FMessageScopeRange & FMessageSubscription::GetScopeRange()
```

Границы Ctags · строки 57–60

```
59 Возвращает ScopeRange
```

<a id="sym-1465917"></a>

## FMessageSubscription::GetSubscriber

Source/Runtime/Messaging/Private/Bus/MessageSubscription.h, строка 62 · function

```
const TWeakPtr<IMessageReceiver,ESPMode::ThreadSafe> & FMessageSubscription::GetSubscriber()
```

Границы Ctags · строки 62–65

```
64 Возвращает Subscriber
```

<a id="sym-1465918"></a>

## FMessageSubscription::IsEnabled

Source/Runtime/Messaging/Private/Bus/MessageSubscription.h, строка 67 · function

```
bool FMessageSubscription::IsEnabled()
```

AST · строки 67–70

```
69 Возвращает Enabled
```

<a id="sym-1465919"></a>

## FMessageTracer::FMessageTracer

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 13 · function

```
FMessageTracer::FMessageTracer()
```

AST · строки 13–20

```
14 Инициализирует — : Breaking(false) , ResetPending(false) , Running(false)
18 Записывает в ContinueEvent значение FPlatformProcess::GetSynchEventFromPool()
19 Записывает в TickDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FMessageTracer::Tick), 0.0f)
```

<a id="sym-1465920"></a>

## FMessageTracer::~FMessageTracer

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 23 · function

```
FMessageTracer::~FMessageTracer()
```

AST · строки 23–28

```
25 Вызывает FTSTicker::RemoveTicker(TickDelegateHandle)
26 Вызывает FPlatformProcess::ReturnSynchEventToPool(ContinueEvent)
27 Записывает в ContinueEvent значение nullptr
```

<a id="sym-1465921"></a>

## FMessageTracer::TraceAddedInterceptor

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 34 · function

```
void FMessageTracer::TraceAddedInterceptor(const TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> & Interceptor,const FTopLevelAssetPath & MessageType)
```

AST · строки 34–52

```
36 Объявляет — double Timestamp = FPlatformTime::Seconds();
38 Вызывает Traces.Enqueue([this, Interceptor, Timestamp]() { // create interceptor information auto& InterceptorInfo = Interceptors.FindOrAdd(Interceptor->GetInterceptorId()); if (!InterceptorInfo.IsValid()) { InterceptorInfo = MakeShareable(new FMessageTracerInterceptorInfo()); } // initialize interceptor information InterceptorInfo->Name = Interceptor->GetDebugName(); InterceptorInfo->TimeRegistered = Timestamp; InterceptorInfo->TimeUnregistered = 0; })
```

<a id="sym-1465922"></a>

## FMessageTracer::TraceAddedInterceptor::__anon847d679f0102

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 38 · function

```
FMessageTracer::TraceAddedInterceptor::__anon847d679f0102()
```

Лямбда AST · строки 38–51

```
38 Захват лямбды — [this, Interceptor, Timestamp]
40 Объявляет — auto& InterceptorInfo = Interceptors.FindOrAdd(Interceptor->GetInterceptorId());
42 Если (!InterceptorInfo.IsValid())
44   Записывает в InterceptorInfo значение MakeShareable(new FMessageTracerInterceptorInfo())
48 Записывает в InterceptorInfo->Name значение Interceptor->GetDebugName()
49 Записывает в InterceptorInfo->TimeRegistered значение Timestamp
50 Записывает в InterceptorInfo->TimeUnregistered значение 0
```

<a id="sym-1465923"></a>

## FMessageTracer::TraceAddedRecipient

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 55 · function

```
void FMessageTracer::TraceAddedRecipient(const FMessageAddress & Address,const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Recipient)
```

AST · строки 55–83

```
57 Объявляет — double Timestamp = FPlatformTime::Seconds();
59 Вызывает Traces.Enqueue([this, Address, Recipient, Timestamp]() { // create endpoint information TSharedPtr<FMessageTracerEndpointInfo>& EndpointInfo = RecipientsToEndpointInfos.FindOrAdd(Recipient->GetRecipientId()); if (!EndpointInfo.IsValid()) { EndpointInfo = MakeShareable(new FMessageTracerEndpointInfo()); } // initialize endpoint information TSharedRef<FMessageTracerAddressInfo> AddressInfo = MakeShareable(new FMessageTracerAddressInfo()); { AddressInfo->Address = Address; AddressInfo->TimeRegistered = Timestamp; AddressInfo->TimeUnregistered = 0; } EndpointInfo->AddressInfos.Add(Address, AddressInfo); EndpointInfo->Name = Recipient->GetDebugName(); EndpointInfo->Remote = Recipient->IsRemote(); // add to address table AddressesToEndpointInfos.Add(Address, EndpointInfo); })
```

<a id="sym-1465924"></a>

## FMessageTracer::TraceAddedRecipient::__anon847d679f0202

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 59 · function

```
FMessageTracer::TraceAddedRecipient::__anon847d679f0202()
```

Лямбда AST · строки 59–82

```
59 Захват лямбды — [this, Address, Recipient, Timestamp]
61 Объявляет — TSharedPtr<FMessageTracerEndpointInfo>& EndpointInfo = RecipientsToEndpointInfos.FindOrAdd(Recipient->GetRecipientId());
63 Если (!EndpointInfo.IsValid())
65   Записывает в EndpointInfo значение MakeShareable(new FMessageTracerEndpointInfo())
69 Объявляет — TSharedRef<FMessageTracerAddressInfo> AddressInfo = MakeShareable(new FMessageTracerAddressInfo());
71 Записывает в AddressInfo->Address значение Address
72 Записывает в AddressInfo->TimeRegistered значение Timestamp
73 Записывает в AddressInfo->TimeUnregistered значение 0
76 Вызывает EndpointInfo->AddressInfos.Add(Address, AddressInfo)
77 Записывает в EndpointInfo->Name значение Recipient->GetDebugName()
78 Записывает в EndpointInfo->Remote значение Recipient->IsRemote()
81 Вызывает AddressesToEndpointInfos.Add(Address, EndpointInfo)
```

<a id="sym-1465925"></a>

## FMessageTracer::TraceAddedSubscription

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 86 · function

```
void FMessageTracer::TraceAddedSubscription(const TSharedRef<IMessageSubscription,ESPMode::ThreadSafe> & Subscription)
```

AST · строки 86–98

```
88 Если (!Running)
90   Завершает вызов без значения
93 Объявляет — double Timestamp = FPlatformTime::Seconds();
95 Вызывает Traces.Enqueue([=]() { // @todo gmp: trace added subscriptions })
```

<a id="sym-1465926"></a>

## FMessageTracer::TraceAddedSubscription::__anon847d679f0302

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 95 · function

```
FMessageTracer::TraceAddedSubscription::__anon847d679f0302()
```

Лямбда AST · строки 95–97

```
95 Захват лямбды — [=]
95 Пустое тело функции.
```

<a id="sym-1465927"></a>

## FMessageTracer::TraceDispatchedMessage

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 101 · function

```
void FMessageTracer::TraceDispatchedMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Recipient,bool Async)
```

AST · строки 101–142

```
103 Если (!Running)
105   Завершает вызов без значения
108 Объявляет — double Timestamp = FPlatformTime::Seconds();
110 Вызывает Traces.Enqueue([this, Context, Recipient, Async, Timestamp]() { // look up message & endpoint info TSharedPtr<FMessageTracerMessageInfo> MessageInfo = MessageInfos.FindRef(Context); if (!MessageInfo.IsValid()) { return; } TSharedPtr<FMessageTracerEndpointInfo>& EndpointInfo = RecipientsToEndpointInfos.FindOrAdd(Recipient->GetRecipientId()); if (!EndpointInfo.IsValid()) { return; } // update message information TSharedRef<FMessageTracerDispatchState> DispatchState = MakeShareable(new FMessageTracerDispatchState()); { DispatchState->DispatchLatency = Timestamp - MessageInfo->TimeSent; DispatchState->DispatchType = Async ? EMessageTracerDispatchTypes::TaskGraph : EMessageTracerDispatchTypes::Direct; DispatchState->EndpointInfo = EndpointInfo; DispatchState->RecipientThread = Recipient->GetRecipientThread(); DispatchState->TimeDispatched = Timestamp; DispatchState->TimeHandled = 0.0; } MessageInfo->DispatchStates.Add(EndpointInfo, DispatchState); // update database EndpointInfo->ReceivedMessages.Add(MessageInfo); })
```

<a id="sym-1465928"></a>

## FMessageTracer::TraceDispatchedMessage::__anon847d679f0402

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 110 · function

```
FMessageTracer::TraceDispatchedMessage::__anon847d679f0402()
```

Лямбда AST · строки 110–141

```
110 Захват лямбды — [this, Context, Recipient, Async, Timestamp]
112 Объявляет — TSharedPtr<FMessageTracerMessageInfo> MessageInfo = MessageInfos.FindRef(Context);
114 Если (!MessageInfo.IsValid())
116   Завершает вызов без значения
119 Объявляет — TSharedPtr<FMessageTracerEndpointInfo>& EndpointInfo = RecipientsToEndpointInfos.FindOrAdd(Recipient->GetRecipientId());
121 Если (!EndpointInfo.IsValid())
123   Завершает вызов без значения
127 Объявляет — TSharedRef<FMessageTracerDispatchState> DispatchState = MakeShareable(new FMessageTracerDispatchState());
129 Записывает в DispatchState->DispatchLatency значение Timestamp - MessageInfo->TimeSent
130 Записывает в DispatchState->DispatchType значение Async ? EMessageTracerDispatchTypes::TaskGraph : EMessageTracerDispatchTypes::Direct
131 Записывает в DispatchState->EndpointInfo значение EndpointInfo
132 Записывает в DispatchState->RecipientThread значение Recipient->GetRecipientThread()
133 Записывает в DispatchState->TimeDispatched значение Timestamp
134 Записывает в DispatchState->TimeHandled значение 0.0
137 Вызывает MessageInfo->DispatchStates.Add(EndpointInfo, DispatchState)
140 Вызывает EndpointInfo->ReceivedMessages.Add(MessageInfo)
```

<a id="sym-1465929"></a>

## FMessageTracer::TraceHandledMessage

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 145 · function

```
void FMessageTracer::TraceHandledMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Recipient)
```

AST · строки 145–178

```
147 Если (!Running)
149   Завершает вызов без значения
152 Объявляет — double Timestamp = FPlatformTime::Seconds();
154 Вызывает Traces.Enqueue([this, Context, Recipient, Timestamp]() { // look up message & endpoint info TSharedPtr<FMessageTracerMessageInfo> MessageInfo = MessageInfos.FindRef(Context); if (!MessageInfo.IsValid()) { return; } TSharedPtr<FMessageTracerEndpointInfo> EndpointInfo = RecipientsToEndpointInfos.FindRef(Recipient->GetRecipientId()); if (!EndpointInfo.IsValid()) { return; } // update message information TSharedPtr<FMessageTracerDispatchState> DispatchState = MessageInfo->DispatchStates.FindRef(EndpointInfo); if (DispatchState.IsValid()) { DispatchState->TimeHandled = Timestamp; } })
```

<a id="sym-1465930"></a>

## FMessageTracer::TraceHandledMessage::__anon847d679f0502

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 154 · function

```
FMessageTracer::TraceHandledMessage::__anon847d679f0502()
```

Лямбда AST · строки 154–177

```
154 Захват лямбды — [this, Context, Recipient, Timestamp]
156 Объявляет — TSharedPtr<FMessageTracerMessageInfo> MessageInfo = MessageInfos.FindRef(Context);
158 Если (!MessageInfo.IsValid())
160   Завершает вызов без значения
163 Объявляет — TSharedPtr<FMessageTracerEndpointInfo> EndpointInfo = RecipientsToEndpointInfos.FindRef(Recipient->GetRecipientId());
165 Если (!EndpointInfo.IsValid())
167   Завершает вызов без значения
171 Объявляет — TSharedPtr<FMessageTracerDispatchState> DispatchState = MessageInfo->DispatchStates.FindRef(EndpointInfo);
173 Если (DispatchState.IsValid())
175   Записывает в DispatchState->TimeHandled значение Timestamp
```

<a id="sym-1465931"></a>

## FMessageTracer::TraceInterceptedMessage

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 181 · function

```
void FMessageTracer::TraceInterceptedMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> & Interceptor)
```

AST · строки 181–211

```
183 Если (!Running)
185   Завершает вызов без значения
188 Объявляет — double Timestamp = FPlatformTime::Seconds();
190 Вызывает Traces.Enqueue([this, Context, Interceptor, Timestamp]() { // look up message & interceptor info auto MessageInfo = MessageInfos.FindRef(Context); if (!MessageInfo.IsValid()) { return; } MessageInfo->Intercepted = true; auto InterceptorInfo = Interceptors.FindRef(Interceptor->GetInterceptorId()); if (!InterceptorInfo.IsValid()) { return; } // update interceptor information InterceptorInfo->InterceptedMessages.Add(MessageInfo); })
```

<a id="sym-1465932"></a>

## FMessageTracer::TraceInterceptedMessage::__anon847d679f0602

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 190 · function

```
FMessageTracer::TraceInterceptedMessage::__anon847d679f0602()
```

Лямбда AST · строки 190–210

```
190 Захват лямбды — [this, Context, Interceptor, Timestamp]
192 Объявляет — auto MessageInfo = MessageInfos.FindRef(Context);
194 Если (!MessageInfo.IsValid())
196   Завершает вызов без значения
199 Записывает в MessageInfo->Intercepted значение true
201 Объявляет — auto InterceptorInfo = Interceptors.FindRef(Interceptor->GetInterceptorId());
203 Если (!InterceptorInfo.IsValid())
205   Завершает вызов без значения
209 Вызывает InterceptorInfo->InterceptedMessages.Add(MessageInfo)
```

<a id="sym-1465933"></a>

## FMessageTracer::TraceRemovedInterceptor

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 214 · function

```
void FMessageTracer::TraceRemovedInterceptor(const TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> & Interceptor,const FTopLevelAssetPath & MessageType)
```

AST · строки 214–229

```
216 Объявляет — double Timestamp = FPlatformTime::Seconds();
218 Вызывает Traces.Enqueue([this, Interceptor, MessageType, Timestamp]() { auto InterceptorInfo = Interceptors.FindRef(Interceptor->GetInterceptorId()); if (!InterceptorInfo.IsValid()) { return; } // update interceptor information InterceptorInfo->TimeUnregistered = Timestamp; })
```

<a id="sym-1465934"></a>

## FMessageTracer::TraceRemovedInterceptor::__anon847d679f0702

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 218 · function

```
FMessageTracer::TraceRemovedInterceptor::__anon847d679f0702()
```

Лямбда AST · строки 218–228

```
218 Захват лямбды — [this, Interceptor, MessageType, Timestamp]
219 Объявляет — auto InterceptorInfo = Interceptors.FindRef(Interceptor->GetInterceptorId());
221 Если (!InterceptorInfo.IsValid())
223   Завершает вызов без значения
227 Записывает в InterceptorInfo->TimeUnregistered значение Timestamp
```

<a id="sym-1465935"></a>

## FMessageTracer::TraceRemovedRecipient

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 232 · function

```
void FMessageTracer::TraceRemovedRecipient(const FMessageAddress & Address)
```

AST · строки 232–252

```
234 Объявляет — double Timestamp = FPlatformTime::Seconds();
236 Вызывает Traces.Enqueue([this, Address, Timestamp]() { TSharedPtr<FMessageTracerEndpointInfo> EndpointInfo = AddressesToEndpointInfos.FindRef(Address); if (!EndpointInfo.IsValid()) { return; } // update endpoint information TSharedPtr<FMessageTracerAddressInfo> AddressInfo = EndpointInfo->AddressInfos.FindRef(Address); if (AddressInfo.IsValid()) { AddressInfo->TimeUnregistered = Timestamp; } })
```

<a id="sym-1465936"></a>

## FMessageTracer::TraceRemovedRecipient::__anon847d679f0802

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 236 · function

```
FMessageTracer::TraceRemovedRecipient::__anon847d679f0802()
```

Лямбда AST · строки 236–251

```
236 Захват лямбды — [this, Address, Timestamp]
237 Объявляет — TSharedPtr<FMessageTracerEndpointInfo> EndpointInfo = AddressesToEndpointInfos.FindRef(Address);
239 Если (!EndpointInfo.IsValid())
241   Завершает вызов без значения
245 Объявляет — TSharedPtr<FMessageTracerAddressInfo> AddressInfo = EndpointInfo->AddressInfos.FindRef(Address);
247 Если (AddressInfo.IsValid())
249   Записывает в AddressInfo->TimeUnregistered значение Timestamp
```

<a id="sym-1465937"></a>

## FMessageTracer::TraceRemovedSubscription

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 255 · function

```
void FMessageTracer::TraceRemovedSubscription(const TSharedRef<IMessageSubscription,ESPMode::ThreadSafe> & Subscription,const FTopLevelAssetPath & MessageType)
```

AST · строки 255–267

```
257 Если (!Running)
259   Завершает вызов без значения
262 Объявляет — double Timestamp = FPlatformTime::Seconds();
264 Вызывает Traces.Enqueue([this, Subscription, MessageType]() { // @todo gmp: trace removed message subscriptions })
```

<a id="sym-1465938"></a>

## FMessageTracer::TraceRemovedSubscription::__anon847d679f0902

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 264 · function

```
FMessageTracer::TraceRemovedSubscription::__anon847d679f0902()
```

Лямбда AST · строки 264–266

```
264 Захват лямбды — [this, Subscription, MessageType]
264 Пустое тело функции.
```

<a id="sym-1465939"></a>

## FMessageTracer::TraceRoutedMessage

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 270 · function

```
void FMessageTracer::TraceRoutedMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 270–294

```
272 Если (!Running)
274   Завершает вызов без значения
277 Если (ShouldBreak(Context))
279   Записывает в Breaking значение true
280   Вызывает ContinueEvent->Wait()
283 Объявляет — double Timestamp = FPlatformTime::Seconds();
285 Вызывает Traces.Enqueue([this, Context, Timestamp]() { // update message information TSharedPtr<FMessageTracerMessageInfo> MessageInfo = MessageInfos.FindRef(Context); if (MessageInfo.IsValid()) { MessageInfo->TimeRouted = Timestamp; } })
```

<a id="sym-1465940"></a>

## FMessageTracer::TraceRoutedMessage::__anon847d679f0a02

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 285 · function

```
FMessageTracer::TraceRoutedMessage::__anon847d679f0a02()
```

Лямбда AST · строки 285–293

```
285 Захват лямбды — [this, Context, Timestamp]
287 Объявляет — TSharedPtr<FMessageTracerMessageInfo> MessageInfo = MessageInfos.FindRef(Context);
289 Если (MessageInfo.IsValid())
291   Записывает в MessageInfo->TimeRouted значение Timestamp
```

<a id="sym-1465941"></a>

## FMessageTracer::TraceSentMessage

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 297 · function

```
void FMessageTracer::TraceSentMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 297–344

```
299 Если (!Running)
301   Завершает вызов без значения
304 Объявляет — double Timestamp = FPlatformTime::Seconds();
306 Вызывает Traces.Enqueue([this, Context, Timestamp]() { // look up endpoint info TSharedPtr<FMessageTracerEndpointInfo> EndpointInfo = AddressesToEndpointInfos.FindRef(Context->GetSender()); if (!EndpointInfo.IsValid()) { return; } // create message info TSharedRef<FMessageTracerMessageInfo> MessageInfo = MakeShareable(new FMessageTracerMessageInfo()); { MessageInfo->Context = Context; MessageInfo->Intercepted = false; MessageInfo->SenderInfo = EndpointInfo; MessageInfo->TimeRouted = 0.0; MessageInfo->TimeSent = Timestamp; MessageInfos.Add(Context, MessageInfo); } // add message type TSharedPtr<FMessageTracerTypeInfo>& TypeInfo = MessageTypes.FindOrAdd(Context->GetMessageTypePathName()); if (!TypeInfo.IsValid()) { TypeInfo = MakeShareable(new FMessageTracerTypeInfo()); TypeInfo->TypePathName = Context->GetMessageTypePathName(); TypeAddedDelegate.Broadcast(TypeInfo.ToSharedRef()); } TypeInfo->Messages.Add(MessageInfo); // update database EndpointInfo->SentMessages.Add(MessageInfo); MessageInfo->TypeInfo = TypeInfo; MessagesAddedDelegate.Broadcast(MessageInfo); })
```

<a id="sym-1465942"></a>

## FMessageTracer::TraceSentMessage::__anon847d679f0b02

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 306 · function

```
FMessageTracer::TraceSentMessage::__anon847d679f0b02()
```

Лямбда AST · строки 306–343

```
306 Захват лямбды — [this, Context, Timestamp]
308 Объявляет — TSharedPtr<FMessageTracerEndpointInfo> EndpointInfo = AddressesToEndpointInfos.FindRef(Context->GetSender());
310 Если (!EndpointInfo.IsValid())
312   Завершает вызов без значения
316 Объявляет — TSharedRef<FMessageTracerMessageInfo> MessageInfo = MakeShareable(new FMessageTracerMessageInfo());
318 Записывает в MessageInfo->Context значение Context
319 Записывает в MessageInfo->Intercepted значение false
320 Записывает в MessageInfo->SenderInfo значение EndpointInfo
321 Записывает в MessageInfo->TimeRouted значение 0.0
322 Записывает в MessageInfo->TimeSent значение Timestamp
323 Вызывает MessageInfos.Add(Context, MessageInfo)
327 Объявляет — TSharedPtr<FMessageTracerTypeInfo>& TypeInfo = MessageTypes.FindOrAdd(Context->GetMessageTypePathName());
329 Если (!TypeInfo.IsValid())
331   Записывает в TypeInfo значение MakeShareable(new FMessageTracerTypeInfo())
332   Записывает в TypeInfo->TypePathName значение Context->GetMessageTypePathName()
333   Вызывает TypeAddedDelegate.Broadcast(TypeInfo.ToSharedRef())
336 Вызывает TypeInfo->Messages.Add(MessageInfo)
339 Вызывает EndpointInfo->SentMessages.Add(MessageInfo)
340 Записывает в MessageInfo->TypeInfo значение TypeInfo
342 Вызывает MessagesAddedDelegate.Broadcast(MessageInfo)
```

<a id="sym-1465943"></a>

## FMessageTracer::Break

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 350 · function

```
void FMessageTracer::Break()
```

Выполняет присваивание Breaking из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 350–353

```
352 Записывает в Breaking значение true
```

<a id="sym-1465944"></a>

## FMessageTracer::Continue

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 356 · function

```
void FMessageTracer::Continue()
```

AST · строки 356–367

```
358 Если (!Running)
360   Записывает в Running значение true
362 Иначе
362   Если (Breaking)
364     Записывает в Breaking значение false
365     Вызывает ContinueEvent->Trigger()
```

<a id="sym-1465945"></a>

## FMessageTracer::GetEndpoints

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 370 · function

```
int32 FMessageTracer::GetEndpoints(TArray<TSharedPtr<FMessageTracerEndpointInfo>> & OutEndpoints) const
```

AST · строки 370–375

```
372 Вызывает RecipientsToEndpointInfos.GenerateValueArray(OutEndpoints)
374 Возвращает OutEndpoints.Num()
```

<a id="sym-1465946"></a>

## FMessageTracer::GetMessages

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 378 · function

```
int32 FMessageTracer::GetMessages(TArray<TSharedPtr<FMessageTracerMessageInfo>> & OutMessages) const
```

AST · строки 378–383

```
380 Вызывает MessageInfos.GenerateValueArray(OutMessages)
382 Возвращает OutMessages.Num()
```

<a id="sym-1465947"></a>

## FMessageTracer::GetMessageTypes

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 386 · function

```
int32 FMessageTracer::GetMessageTypes(TArray<TSharedPtr<FMessageTracerTypeInfo>> & OutTypes) const
```

AST · строки 386–391

```
388 Вызывает MessageTypes.GenerateValueArray(OutTypes)
390 Возвращает OutTypes.Num()
```

<a id="sym-1465948"></a>

## FMessageTracer::HasMessages

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 394 · function

```
bool FMessageTracer::HasMessages() const
```

AST · строки 394–397

```
396 Возвращает (MessageInfos.Num() > 0)
```

<a id="sym-1465949"></a>

## FMessageTracer::IsBreaking

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 400 · function

```
bool FMessageTracer::IsBreaking() const
```

AST · строки 400–403

```
402 Возвращает Breaking
```

<a id="sym-1465950"></a>

## FMessageTracer::IsRunning

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 406 · function

```
bool FMessageTracer::IsRunning() const
```

AST · строки 406–409

```
408 Возвращает Running
```

<a id="sym-1465951"></a>

## FMessageTracer::Reset

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 412 · function

```
void FMessageTracer::Reset()
```

Выполняет присваивание ResetPending из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 412–415

```
414 Записывает в ResetPending значение true
```

<a id="sym-1465952"></a>

## FMessageTracer::Step

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 418 · function

```
void FMessageTracer::Step()
```

AST · строки 418–426

```
420 Если (!Breaking)
422   Завершает вызов без значения
425 Вызывает ContinueEvent->Trigger()
```

<a id="sym-1465953"></a>

## FMessageTracer::Stop

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 429 · function

```
void FMessageTracer::Stop()
```

AST · строки 429–443

```
431 Если (!Running)
433   Завершает вызов без значения
436 Записывает в Running значение false
438 Если (Breaking)
440   Записывает в Breaking значение false
441   Вызывает ContinueEvent->Trigger()
```

<a id="sym-1465954"></a>

## FMessageTracer::Tick

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 446 · function

```
bool FMessageTracer::Tick(float DeltaTime)
```

AST · строки 446–468

```
448 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageTracer_Tick)
450 Если (ResetPending)
452   Вызывает ResetMessages()
453   Записывает в ResetPending значение false
457 Если (!Traces.IsEmpty())
459   Объявляет — TFunction<void()> Trace;
461   Цикл с условием — while (Traces.Dequeue(Trace))
463     Вызывает Trace()
467 Возвращает true
```

<a id="sym-1465955"></a>

## FMessageTracer::ResetMessages

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 474 · function

```
void FMessageTracer::ResetMessages()
```

AST · строки 474–489

```
476 Вызывает MessageInfos.Reset()
477 Вызывает MessageTypes.Reset()
479 Перебор — for (auto& EndpointInfoPair : AddressesToEndpointInfos)
481   Объявляет — TSharedPtr<FMessageTracerEndpointInfo>& EndpointInfo = EndpointInfoPair.Value;
483   Вызывает EndpointInfo->ReceivedMessages.Reset()
484   Вызывает EndpointInfo->SentMessages.Reset()
488 Вызывает MessagesResetDelegate.Broadcast()
```

<a id="sym-1465956"></a>

## FMessageTracer::ShouldBreak

Source/Runtime/Messaging/Private/Bus/MessageTracer.cpp, строка 492 · function

```
bool FMessageTracer::ShouldBreak(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context) const
```

AST · строки 492–511

```
494 Если (FPlatformProcess::SupportsMultithreading())
496   Если (Breaking)
498     Возвращает true
501   Перебор — for (const auto& Breakpoint : Breakpoints)
503     Если (Breakpoint->IsEnabled() && Breakpoint->ShouldBreak(Context))
505       Возвращает true
510 Возвращает false
```

<a id="sym-1465957"></a>

## FMessageTracer::FMessageTracer

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 26 · prototype

```
FMessageTracer::FMessageTracer()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465919)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1465958"></a>

## FMessageTracer::~FMessageTracer

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 29 · prototype

```
FMessageTracer::~FMessageTracer()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465920)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1465959"></a>

## FMessageTracer::TraceAddedInterceptor

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 39 · prototype

```
void FMessageTracer::TraceAddedInterceptor(const TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> & Interceptor,const FTopLevelAssetPath & MessageType)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465921)

Комментарий исходника

```
Notifies the tracer that a message interceptor has been added to the message bus.

@param Interceptor The added interceptor.
@param MessageType The type of messages being intercepted.
```

<a id="sym-1465960"></a>

## FMessageTracer::TraceAddedRecipient

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 47 · prototype

```
void FMessageTracer::TraceAddedRecipient(const FMessageAddress & Address,const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Recipient)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465923)

Комментарий исходника

```
Notifies the tracer that a message recipient has been added to the message bus.

@param Address The address of the added recipient.
@param Recipient The added recipient.
```

<a id="sym-1465961"></a>

## FMessageTracer::TraceAddedSubscription

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 54 · prototype

```
void FMessageTracer::TraceAddedSubscription(const TSharedRef<IMessageSubscription,ESPMode::ThreadSafe> & Subscription)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465925)

Комментарий исходника

```
Notifies the tracer that a message subscription has been added to the message bus.

@param Subscription The added subscription.
```

<a id="sym-1465962"></a>

## FMessageTracer::TraceDispatchedMessage

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 63 · prototype

```
void FMessageTracer::TraceDispatchedMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Recipient,bool Async)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465927)

Комментарий исходника

```
Notifies the tracer that a message has been dispatched.

@param Context The context of the dispatched message.
@param Recipient The message recipient.
@param Async Whether the message was dispatched asynchronously.
```

<a id="sym-1465963"></a>

## FMessageTracer::TraceHandledMessage

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 71 · prototype

```
void FMessageTracer::TraceHandledMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Recipient)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465929)

Комментарий исходника

```
Notifies the tracer that a message has been handled.

@param Context The context of the dispatched message.
@param Recipient The message recipient that handled the message.
```

<a id="sym-1465964"></a>

## FMessageTracer::TraceInterceptedMessage

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 79 · prototype

```
void FMessageTracer::TraceInterceptedMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> & Interceptor)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465931)

Комментарий исходника

```
Notifies the tracer that a message has been intercepted.

@param Context The context of the intercepted message.
@param Interceptor The interceptor.
```

<a id="sym-1465965"></a>

## FMessageTracer::TraceRemovedInterceptor

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 87 · prototype

```
void FMessageTracer::TraceRemovedInterceptor(const TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> & Interceptor,const FTopLevelAssetPath & MessageType)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465933)

Комментарий исходника

```
Notifies the tracer that a message interceptor has been removed from the message bus.

@param Interceptor The removed interceptor.
@param MessageType The type of messages that is no longer being intercepted.
```

<a id="sym-1465966"></a>

## FMessageTracer::TraceRemovedRecipient

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 94 · prototype

```
void FMessageTracer::TraceRemovedRecipient(const FMessageAddress & Address)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465935)

Комментарий исходника

```
Notifies the tracer that a recipient has been removed from the message bus.

@param Address The address of the removed recipient.
```

<a id="sym-1465967"></a>

## FMessageTracer::TraceRemovedSubscription

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 102 · prototype

```
void FMessageTracer::TraceRemovedSubscription(const TSharedRef<IMessageSubscription,ESPMode::ThreadSafe> & Subscription,const FTopLevelAssetPath & MessageType)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465937)

Комментарий исходника

```
Notifies the tracer that a message subscription has been removed from the message bus.

@param Subscriber The removed subscriber.
@param MessageType The type of messages no longer being subscribed to.
```

<a id="sym-1465968"></a>

## FMessageTracer::TraceRoutedMessage

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 109 · prototype

```
void FMessageTracer::TraceRoutedMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465939)

Комментарий исходника

```
Notifies the tracer that a message has been routed.

@param Context The context of the routed message.
```

<a id="sym-1465969"></a>

## FMessageTracer::TraceSentMessage

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 116 · prototype

```
void FMessageTracer::TraceSentMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465941)

Комментарий исходника

```
Notifies the tracer that a message has been sent.

@param Context The context of the sent message.
```

<a id="sym-1465970"></a>

## FMessageTracer::Break

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 122 · prototype

```
void FMessageTracer::Break()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465943)

<a id="sym-1465971"></a>

## FMessageTracer::Continue

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 123 · prototype

```
void FMessageTracer::Continue()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465944)

<a id="sym-1465972"></a>

## FMessageTracer::GetEndpoints

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 124 · prototype

```
int32 FMessageTracer::GetEndpoints(TArray<TSharedPtr<FMessageTracerEndpointInfo>> & OutEndpoints) const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465945)

<a id="sym-1465973"></a>

## FMessageTracer::GetMessages

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 125 · prototype

```
int32 FMessageTracer::GetMessages(TArray<TSharedPtr<FMessageTracerMessageInfo>> & OutMessages) const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465946)

<a id="sym-1465974"></a>

## FMessageTracer::GetMessageTypes

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 126 · prototype

```
int32 FMessageTracer::GetMessageTypes(TArray<TSharedPtr<FMessageTracerTypeInfo>> & OutTypes) const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465947)

<a id="sym-1465975"></a>

## FMessageTracer::HasMessages

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 127 · prototype

```
bool FMessageTracer::HasMessages() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465948)

<a id="sym-1465976"></a>

## FMessageTracer::IsBreaking

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 128 · prototype

```
bool FMessageTracer::IsBreaking() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465949)

<a id="sym-1465977"></a>

## FMessageTracer::IsRunning

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 129 · prototype

```
bool FMessageTracer::IsRunning() const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465950)

<a id="sym-1465978"></a>

## FMessageTracer::DECLARE_DERIVED_EVENT

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 131 · function

```
FMessageTracer::DECLARE_DERIVED_EVENT(FMessageTracer,IMessageTracer::FOnMessageAdded,FOnMessageAdded)
```

Границы Ctags · строки 131–135

```
134 Возвращает MessagesAddedDelegate
```

<a id="sym-1465979"></a>

## FMessageTracer::DECLARE_DERIVED_EVENT

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 137 · function

```
FMessageTracer::DECLARE_DERIVED_EVENT(FMessageTracer,IMessageTracer::FOnMessagesReset,FOnMessagesReset)
```

Границы Ctags · строки 137–141

```
140 Возвращает MessagesResetDelegate
```

<a id="sym-1465980"></a>

## FMessageTracer::DECLARE_DERIVED_EVENT

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 143 · function

```
FMessageTracer::DECLARE_DERIVED_EVENT(FMessageTracer,IMessageTracer::FOnTypeAdded,FOnTypeAdded)
```

Границы Ctags · строки 143–147

```
146 Возвращает TypeAddedDelegate
```

<a id="sym-1465981"></a>

## FMessageTracer::Reset

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 149 · prototype

```
void FMessageTracer::Reset()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465951)

<a id="sym-1465982"></a>

## FMessageTracer::Step

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 150 · prototype

```
void FMessageTracer::Step()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465952)

<a id="sym-1465983"></a>

## FMessageTracer::Stop

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 151 · prototype

```
void FMessageTracer::Stop()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465953)

<a id="sym-1465984"></a>

## FMessageTracer::Tick

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 152 · prototype

```
bool FMessageTracer::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465954)

<a id="sym-1465985"></a>

## FMessageTracer::ResetMessages

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 157 · prototype

```
void FMessageTracer::ResetMessages()
```

[Разбор связанной реализации](symbols-1466.md#sym-1465955)

Комментарий исходника

```
Resets traced messages.
```

<a id="sym-1465986"></a>

## FMessageTracer::ShouldBreak

Source/Runtime/Messaging/Private/Bus/MessageTracer.h, строка 164 · prototype

```
bool FMessageTracer::ShouldBreak(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context) const
```

[Разбор связанной реализации](symbols-1466.md#sym-1465956)

Комментарий исходника

```
Checks whether the tracer should break on the given message.

@param Context The context of the message to consider for breaking.
```

<a id="sym-1465987"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Messaging/Private/MessagingModule.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogMessaging)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1465988"></a>

## FMessagingModule::Exec_Runtime

Source/Runtime/Messaging/Private/MessagingModule.cpp, строка 41 · function

```
bool FMessagingModule::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 41–69

```
43 Если (!FParse::Command(&Cmd, TEXT("MESSAGING")))
45   Возвращает false
48 Если (FParse::Command(&Cmd, TEXT("STATUS")))
50   Если (DefaultBus.IsValid())
52     Вызывает Ar.Log(TEXT("Default message bus has been initialized."))
54   Иначе
56     Вызывает Ar.Log(TEXT("Default message bus has NOT been initialized yet."))
59 Иначе
62   Вызывает Ar.Log(TEXT("Usage: MESSAGING <Command>"))
63   Вызывает Ar.Log(TEXT(""))
64   Вызывает Ar.Log(TEXT("Command"))
65   Вызывает Ar.Log(TEXT("    STATUS = Displays the status of the default message bus"))
68 Возвращает true
```

<a id="sym-1465989"></a>

## FMessagingModule::OnMessageBusStartup

Source/Runtime/Messaging/Private/MessagingModule.cpp, строка 75 · function

```
FOnMessageBusStartupOrShutdown & FMessagingModule::OnMessageBusStartup()
```

Границы Ctags · строки 75–78

```
77 Возвращает OnMessageBusStartupDelegate
```

<a id="sym-1465990"></a>

## FMessagingModule::OnMessageBusShutdown

Source/Runtime/Messaging/Private/MessagingModule.cpp, строка 80 · function

```
FOnMessageBusStartupOrShutdown & FMessagingModule::OnMessageBusShutdown()
```

Границы Ctags · строки 80–83

```
82 Возвращает OnMessageBusShutdownDelegate
```

<a id="sym-1465991"></a>

## FMessagingModule::CreateBridge

Source/Runtime/Messaging/Private/MessagingModule.cpp, строка 85 · function

```
TSharedPtr<IMessageBridge,ESPMode::ThreadSafe> FMessagingModule::CreateBridge(const FMessageAddress & Address,const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & Bus,const TSharedRef<IMessageTransport,ESPMode::ThreadSafe> & Transport)
```

AST · строки 85–88

```
87 Возвращает MakeShared<FMessageBridge, ESPMode::ThreadSafe>(Address, Bus, Transport)
```

<a id="sym-1465992"></a>

## FMessagingModule::CreateBus

Source/Runtime/Messaging/Private/MessagingModule.cpp, строка 90 · function

```
TSharedPtr<IMessageBus,ESPMode::ThreadSafe> FMessagingModule::CreateBus(const TSharedPtr<IAuthorizeMessageRecipients> & RecipientAuthorizer)
```

AST · строки 90–93

```
92 Возвращает CreateBus(FGuid::NewGuid().ToString(), RecipientAuthorizer)
```

<a id="sym-1465993"></a>

## FMessagingModule::CreateBus

Source/Runtime/Messaging/Private/MessagingModule.cpp, строка 95 · function

```
TSharedPtr<IMessageBus,ESPMode::ThreadSafe> FMessagingModule::CreateBus(FString InName,const TSharedPtr<IAuthorizeMessageRecipients> & RecipientAuthorizer)
```

AST · строки 95–108

```
97 Объявляет — TSharedRef<IMessageBus, ESPMode::ThreadSafe> Bus = MakeShared<FMessageBus, ESPMode::ThreadSafe>(MoveTemp(InName), RecipientAuthorizer);
99 Вызывает Bus->OnShutdown().AddLambda([this, WeakBus = TWeakPtr<IMessageBus, ESPMode::ThreadSafe>(Bus)]() { WeakBuses.RemoveSwap(WeakBus); OnMessageBusShutdownDelegate.Broadcast(WeakBus); })
105 Вызывает WeakBuses.Add(Bus)
106 Вызывает OnMessageBusStartupDelegate.Broadcast(Bus)
107 Возвращает Bus
```

<a id="sym-1465994"></a>

## FMessagingModule::CreateBus::__anonc3eec4440102

Source/Runtime/Messaging/Private/MessagingModule.cpp, строка 100 · function

```
FMessagingModule::CreateBus::__anonc3eec4440102()
```

Лямбда AST · строки 100–103

```
99 Захват лямбды — [this, WeakBus = TWeakPtr<IMessageBus, ESPMode::ThreadSafe>(Bus)]
101 Вызывает WeakBuses.RemoveSwap(WeakBus)
102 Вызывает OnMessageBusShutdownDelegate.Broadcast(WeakBus)
```

<a id="sym-1465995"></a>

## FMessagingModule::GetDefaultBus

Source/Runtime/Messaging/Private/MessagingModule.cpp, строка 110 · function

```
TSharedPtr<IMessageBus,ESPMode::ThreadSafe> FMessagingModule::GetDefaultBus() const
```

AST · строки 110–113

```
112 Возвращает DefaultBus
```

<a id="sym-1465996"></a>

## FMessagingModule::GetAllBuses

Source/Runtime/Messaging/Private/MessagingModule.cpp, строка 115 · function

```
TArray<TSharedRef<IMessageBus,ESPMode::ThreadSafe>> FMessagingModule::GetAllBuses() const
```

AST · строки 115–126

```
117 Объявляет — TArray<TSharedRef<IMessageBus, ESPMode::ThreadSafe>> Buses;
118 Перебор — for (const TWeakPtr<IMessageBus, ESPMode::ThreadSafe>& WeakBus : WeakBuses)
120   Если (TSharedPtr<IMessageBus, ESPMode::ThreadSafe> Bus = WeakBus.Pin())
122     Вызывает Buses.Add(Bus.ToSharedRef())
125 Возвращает Buses
```

<a id="sym-1465997"></a>

## FMessagingModule::StartupModule

Source/Runtime/Messaging/Private/MessagingModule.cpp, строка 132 · function

```
void FMessagingModule::StartupModule()
```

AST · строки 132–138

```
134 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESSAGEBUS
135   Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FMessagingModule::HandleCorePreExit)
136   Записывает в DefaultBus значение CreateBus(TEXT("DefaultBus"), nullptr)
```

<a id="sym-1465998"></a>

## FMessagingModule::ShutdownModule

Source/Runtime/Messaging/Private/MessagingModule.cpp, строка 140 · function

```
void FMessagingModule::ShutdownModule()
```

AST · строки 140–147

```
142 Вызывает ShutdownDefaultBus()
144 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESSAGEBUS
145   Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
```

<a id="sym-1465999"></a>

## FMessagingModule::SupportsDynamicReloading

Source/Runtime/Messaging/Private/MessagingModule.cpp, строка 149 · function

```
bool FMessagingModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 149–152

```
151 Возвращает false
```

<a id="sym-1466000"></a>

## FMessagingModule::ShutdownDefaultBus

Source/Runtime/Messaging/Private/MessagingModule.cpp, строка 156 · function

```
void FMessagingModule::ShutdownDefaultBus()
```

AST · строки 156–190

```
158 Если (!DefaultBus.IsValid())
160   Завершает вызов без значения
163 Объявляет — TWeakPtr<IMessageBus, ESPMode::ThreadSafe> DefaultBusPtr = DefaultBus;
165 Вызывает DefaultBus->Shutdown()
166 Вызывает DefaultBus.Reset()
169 Объявляет — int32 SleepCount = 0;
170 Цикл с условием — while (DefaultBusPtr.IsValid())
172   Если (SleepCount > 10)
174     Вызывает check(!"Something is holding on the default message bus")
175     Выходит из ближайшего цикла или switch — break;
177   Операция — ++SleepCount
178   Вызывает FPlatformProcess::Sleep(0.1f)
182 Перебор — for (TWeakPtr<IMessageBus, ESPMode::ThreadSafe> WeakBus : WeakBuses)
184   Если (WeakBus.IsValid())
186     Вызывает check(!"Something is holding on a message bus")
187     Выходит из ближайшего цикла или switch — break;
```

