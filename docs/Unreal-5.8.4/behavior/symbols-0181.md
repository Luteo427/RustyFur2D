# Записи 180001–181000

[По модулям](README.md) · [Предыдущий том](symbols-0180.md) · [Следующий том](symbols-0182.md)

<a id="sym-180001"></a>

## Isochart::CVertIter::GetPrevFace

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/isochart/vertiter.h, строка 30 · function

```
uint32_t Isochart::CVertIter::GetPrevFace()
```

AST · строки 30–30

```
30 Возвращает m_dwPrevFaceID
```

<a id="sym-180002"></a>

## Isochart::CVertIter::GetPrevVertIdx

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/isochart/vertiter.h, строка 31 · function

```
uint32_t Isochart::CVertIter::GetPrevVertIdx()
```

AST · строки 31–31

```
31 Возвращает m_dwPrevVertIdx
```

<a id="sym-180003"></a>

## Isochart::CMaxHeapItem::CMaxHeapItem

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 46 · function

```
Isochart::CMaxHeapItem::CMaxHeapItem()
```

AST · строки 46–50

```
47 Инициализирует — :m_weight(0) ,m_position(NOT_IN_HEAP)
49 Пустое тело функции.
```

<a id="sym-180004"></a>

## Isochart::CMaxHeapItem::CMaxHeapItem

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 52 · function

```
Isochart::CMaxHeapItem::CMaxHeapItem(weight_type weight,data_type data)
```

AST · строки 52–57

```
53 Инициализирует — :m_weight(weight) ,m_position(NOT_IN_HEAP) ,m_data(data)
56 Пустое тело функции.
```

<a id="sym-180005"></a>

## Isochart::CMaxHeapItem::CMaxHeapItem

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 59 · function

```
Isochart::CMaxHeapItem::CMaxHeapItem(const CMaxHeapItem & item)
```

AST · строки 59–64

```
61 Записывает в m_weight значение item.m_weight
62 Записывает в m_position значение item.m_position
63 Записывает в m_data значение item.m_data
```

<a id="sym-180006"></a>

## Isochart::CMaxHeapItem::getPos

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 66 · function

```
pos_type Isochart::CMaxHeapItem::getPos()
```

AST · строки 66–69

```
68 Возвращает m_position
```

<a id="sym-180007"></a>

## Isochart::CMaxHeapItem::isItemInHeap

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 71 · function

```
bool Isochart::CMaxHeapItem::isItemInHeap()
```

Результат определяет оператор != для левого операнда m_position и правого операнда NOT_IN_HEAP.

AST · строки 71–74

```
73 Возвращает m_position != NOT_IN_HEAP
```

<a id="sym-180008"></a>

## Isochart::CMaxHeap::CMaxHeap

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 85 · function

```
Isochart::CMaxHeap::CMaxHeap()
```

AST · строки 85–87

```
85 Инициализирует — :m_size(0), m_bAutoMangeMemory(false)
86 Пустое тело функции.
```

<a id="sym-180009"></a>

## Isochart::CMaxHeap::CMaxHeap

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 88 · function

```
Isochart::CMaxHeap::CMaxHeap(size_t size)
```

AST · строки 88–91

```
88 Инициализирует — :m_size(0), m_bAutoMangeMemory(false)
90 Вызывает m_items.reserve(size)
```

<a id="sym-180010"></a>

## Isochart::CMaxHeap::~CMaxHeap

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 93 · function

```
Isochart::CMaxHeap::~CMaxHeap()
```

AST · строки 93–102

```
95 Если (m_bAutoMangeMemory)
97   Цикл с условием — while(m_size > 0)
99     Вызывает cutTopData()
```

<a id="sym-180011"></a>

## Isochart::CMaxHeap::resize

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 104 · function

```
bool Isochart::CMaxHeap::resize(size_t newsize)
```

AST · строки 104–115

```
106 Защищённый блок — try
108   Вызывает m_items.resize(newsize)
109   Возвращает true
111   Обработчик исключения — catch (std::bad_alloc&)
113     Возвращает false
```

<a id="sym-180012"></a>

## Isochart::CMaxHeap::insert

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 117 · function

```
bool Isochart::CMaxHeap::insert(item_type * pItem)
```

AST · строки 117–145

```
119 Если ( !pItem )
121   Возвращает false
124 Если ( m_items.size() > m_size)
126   Записывает в m_items[m_size] значение pItem
128 Иначе
130   Защищённый блок — try
132     Вызывает m_items.push_back(pItem)
134     Обработчик исключения — catch (std::bad_alloc&)
136       Возвращает false
140 Записывает в pItem->m_position значение m_size
141 Операция — m_size++
143 Вызывает upheap(pItem->m_position)
144 Возвращает true
```

<a id="sym-180013"></a>

## Isochart::CMaxHeap::insertData

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 147 · function

```
bool Isochart::CMaxHeap::insertData(data_type data,weight_type weight)
```

AST · строки 147–162

```
149 Если (!m_bAutoMangeMemory)
151   Возвращает false
153 Объявляет — item_type* pNewItem = new (std::nothrow) item_type;
154 Если (!pNewItem)
156   Возвращает false
159 Записывает в pNewItem->m_data значение data
160 Записывает в pNewItem->m_weight значение weight
161 Возвращает insert(pNewItem)
```

<a id="sym-180014"></a>

## Isochart::CMaxHeap::cutTopData

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 164 · function

```
data_type Isochart::CMaxHeap::cutTopData()
```

AST · строки 164–175

```
166 Объявляет — item_type* pTop = removeAt(0);
167 Если (!pTop)
169   Возвращает 0
172 Объявляет — data_type data = pTop->m_data;
173 Операция — delete pTop
174 Возвращает data
```

<a id="sym-180015"></a>

## Isochart::CMaxHeap::update

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 177 · function

```
void Isochart::CMaxHeap::update(item_type * pItem,weight_type newweight)
```

AST · строки 177–198

```
179 Если (!pItem)
181   Завершает вызов без значения
183 Объявляет — pos_type i = pItem->m_position;
184 Если (i>=m_size || i == NOT_IN_HEAP)
186   Завершает вызов без значения
188 Объявляет — weight_type oldweight = pItem->m_weight;
189 Записывает в pItem->m_weight значение newweight
190 Если (newweight<oldweight)
192   Вызывает downheap(i)
194 Иначе
196   Вызывает upheap(i)
```

<a id="sym-180016"></a>

## Isochart::CMaxHeap::cutTop

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 200 · function

```
item_type * Isochart::CMaxHeap::cutTop()
```

Возвращает результат removeAt с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает removeAt(0)
```

<a id="sym-180017"></a>

## Isochart::CMaxHeap::remove

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 204 · function

```
item_type * Isochart::CMaxHeap::remove(item_type * pItem)
```

AST · строки 204–209

```
206 Объявляет — pos_type i = pItem->getPos();
208 Возвращает removeAt(i)
```

<a id="sym-180018"></a>

## Isochart::CMaxHeap::size

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 211 · function

```
size_t Isochart::CMaxHeap::size()
```

AST · строки 211–214

```
213 Возвращает m_size
```

<a id="sym-180019"></a>

## Isochart::CMaxHeap::empty

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 216 · function

```
bool Isochart::CMaxHeap::empty()
```

AST · строки 216–219

```
218 Возвращает (m_size == 0)
```

<a id="sym-180020"></a>

## Isochart::CMaxHeap::SetManageMode

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 221 · function

```
void Isochart::CMaxHeap::SetManageMode(MANAGEMODE mode)
```

AST · строки 221–231

```
223 Если (mode == AUTOMATIC)
225   Записывает в m_bAutoMangeMemory значение true
227 Иначе
229   Записывает в m_bAutoMangeMemory значение false
```

<a id="sym-180021"></a>

## Isochart::CMaxHeap::removeAt

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 234 · function

```
item_type * Isochart::CMaxHeap::removeAt(pos_type i)
```

AST · строки 234–255

```
236 Если (m_size == 0 || i >= m_size)
238   Возвращает nullptr
241 Вызывает swapnode(i, m_size-1)
242 Операция — m_size--
243 Записывает в (m_items[m_size])->m_position значение NOT_IN_HEAP
245 Если ((m_items[i])->m_weight < (m_items[m_size])->m_weight )
247   Вызывает downheap(i)
249 Иначе
251   Вызывает upheap(i)
254 Возвращает m_items[m_size]
```

<a id="sym-180022"></a>

## Isochart::CMaxHeap::parent

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 257 · function

```
pos_type Isochart::CMaxHeap::parent(pos_type i)
```

AST · строки 257–260

```
259 Возвращает (i-1)>>1
```

<a id="sym-180023"></a>

## Isochart::CMaxHeap::leftChild

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 262 · function

```
pos_type Isochart::CMaxHeap::leftChild(pos_type i)
```

AST · строки 262–265

```
264 Возвращает (i<<1)+1
```

<a id="sym-180024"></a>

## Isochart::CMaxHeap::rightChild

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 267 · function

```
pos_type Isochart::CMaxHeap::rightChild(pos_type i)
```

AST · строки 267–270

```
269 Возвращает (i<<1)+2
```

<a id="sym-180025"></a>

## Isochart::CMaxHeap::swapnode

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 272 · function

```
void Isochart::CMaxHeap::swapnode(size_t i,size_t j)
```

AST · строки 272–280

```
274 Если ( i == j)
275   Завершает вызов без значения
277 Вызывает std::swap(m_items[i], m_items[j])
278 Записывает в (m_items[i])->m_position значение i
279 Записывает в (m_items[j])->m_position значение j
```

<a id="sym-180026"></a>

## Isochart::CMaxHeap::downheap

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 282 · function

```
void Isochart::CMaxHeap::downheap(pos_type i)
```

AST · строки 282–314

```
284 Цикл с условием — while (i<m_size)
286   Объявляет — pos_type larger = i;
288   Объявляет — pos_type left = leftChild(i);
289   Объявляет — pos_type right = rightChild(i);
291   Объявляет — weight_type maxweight = (m_items[i])->m_weight;
293   Если (left < m_size &&(m_items[left])->m_weight > maxweight)
295     Записывает в larger значение left
296     Записывает в maxweight значение (m_items[left])->m_weight
298   Если (right < m_size &&(m_items[right])->m_weight > maxweight)
301     Записывает в larger значение right
304   Если (larger != i)
306     Вызывает swapnode(i, larger)
307     Записывает в i значение larger
309   Иначе
311     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-180027"></a>

## Isochart::CMaxHeap::upheap

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/maxheap.hpp, строка 316 · function

```
void Isochart::CMaxHeap::upheap(pos_type i)
```

AST · строки 316–331

```
318 Цикл с условием — while (i >0)
320   Объявляет — pos_type parentPos = parent(i);
321   Если ((m_items[i])->m_weight > (m_items[parentPos])->m_weight)
323     Вызывает swapnode(i, parentPos)
324     Записывает в i значение parentPos
326   Иначе
328     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-180028"></a>

## UVAtlasDebugPrintf

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/pch.h, строка 53 · prototype

```
void __cdecl UVAtlasDebugPrintf(unsigned int lvl,_In_z_ _Printf_format_string_ LPCSTR szFormat,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-180029"></a>

## __anon77e8915a0211::handle_closer::operator ()

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.cpp, строка 26 · function

```
void __anon77e8915a0211::handle_closer::operator ()(HANDLE h)
```

AST · строки 26–26

```
26 Если (h)
26   Вызывает CloseHandle(h)
```

<a id="sym-180030"></a>

## Mesh::Mesh

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 38 · function

```
Mesh::Mesh()
```

AST · строки 38–38

```
38 Инициализирует — : mnFaces(0), mnVerts(0)
38 Пустое тело функции.
```

<a id="sym-180031"></a>

## Mesh::Mesh

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 39 · prototype

```
Mesh::Mesh(Mesh && moveFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-180032"></a>

## Mesh::operator =

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 40 · prototype

```
Mesh & Mesh::operator =(Mesh && moveFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-180033"></a>

## Mesh::Mesh

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 42 · prototype

```
Mesh::Mesh(Mesh const &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-180034"></a>

## Mesh::operator =

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 43 · prototype

```
Mesh & Mesh::operator =(Mesh const &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-180035"></a>

## Mesh::Clear

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 46 · prototype

```
void Mesh::Clear()
```

Комментарий исходника

```
Methods
```

<a id="sym-180036"></a>

## Mesh::SetVertexData

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 51 · prototype

```
HRESULT Mesh::SetVertexData(_Inout_ DirectX::VBReader & reader,_In_ size_t nVerts)
```

Реализация для этой записи пока не установлена.

<a id="sym-180037"></a>

## Mesh::Validate

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 53 · prototype

```
HRESULT Mesh::Validate(_In_ DWORD flags,_In_opt_ std::wstring * msgs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-180038"></a>

## Mesh::Clean

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 55 · prototype

```
HRESULT Mesh::Clean(_In_ bool breakBowties=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-180039"></a>

## Mesh::GenerateAdjacency

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 57 · prototype

```
HRESULT Mesh::GenerateAdjacency(_In_ float epsilon)
```

Реализация для этой записи пока не установлена.

<a id="sym-180040"></a>

## Mesh::ComputeNormals

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 59 · prototype

```
HRESULT Mesh::ComputeNormals(_In_ DWORD flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-180041"></a>

## Mesh::ComputeTangentFrame

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 61 · prototype

```
HRESULT Mesh::ComputeTangentFrame(_In_ bool bitangents)
```

Реализация для этой записи пока не установлена.

<a id="sym-180042"></a>

## Mesh::UpdateUVs

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 67 · prototype

```
HRESULT Mesh::UpdateUVs(_In_ size_t nVerts,_In_reads_ (nVerts)const DirectX::XMFLOAT2 * uvs)
```

Реализация для этой записи пока не установлена.

<a id="sym-180043"></a>

## Mesh::VertexRemap

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 69 · prototype

```
HRESULT Mesh::VertexRemap(_In_reads_ (nNewVerts)const uint32_t * remap,_In_ size_t nNewVerts)
```

Реализация для этой записи пока не установлена.

<a id="sym-180044"></a>

## Mesh::ReverseWinding

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 71 · prototype

```
HRESULT Mesh::ReverseWinding()
```

Реализация для этой записи пока не установлена.

<a id="sym-180045"></a>

## Mesh::InvertVTexCoord

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 73 · prototype

```
HRESULT Mesh::InvertVTexCoord()
```

Реализация для этой записи пока не установлена.

<a id="sym-180046"></a>

## Mesh::ReverseHandedness

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 75 · prototype

```
HRESULT Mesh::ReverseHandedness()
```

Реализация для этой записи пока не установлена.

<a id="sym-180047"></a>

## Mesh::VisualizeUVs

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 77 · prototype

```
HRESULT Mesh::VisualizeUVs()
```

Реализация для этой записи пока не установлена.

<a id="sym-180048"></a>

## Mesh::GetAttributeBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 80 · function

```
const uint32_t * Mesh::GetAttributeBuffer() const
```

Возвращает результат mAttributes.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает mAttributes.get()
```

<a id="sym-180049"></a>

## Mesh::GetAdjacencyBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 81 · function

```
const uint32_t * Mesh::GetAdjacencyBuffer() const
```

Возвращает результат mAdjacency.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает mAdjacency.get()
```

<a id="sym-180050"></a>

## Mesh::GetPositionBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 82 · function

```
const DirectX::XMFLOAT3 * Mesh::GetPositionBuffer() const
```

Возвращает результат mPositions.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает mPositions.get()
```

<a id="sym-180051"></a>

## Mesh::GetNormalBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 83 · function

```
const DirectX::XMFLOAT3 * Mesh::GetNormalBuffer() const
```

Возвращает результат mNormals.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает mNormals.get()
```

<a id="sym-180052"></a>

## Mesh::GetTexCoordBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 84 · function

```
const DirectX::XMFLOAT2 * Mesh::GetTexCoordBuffer() const
```

Возвращает результат mTexCoords.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает mTexCoords.get()
```

<a id="sym-180053"></a>

## Mesh::GetTangentBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 85 · function

```
const DirectX::XMFLOAT4 * Mesh::GetTangentBuffer() const
```

Возвращает результат mTangents.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает mTangents.get()
```

<a id="sym-180054"></a>

## Mesh::GetColorBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 86 · function

```
const DirectX::XMFLOAT4 * Mesh::GetColorBuffer() const
```

Возвращает результат mColors.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает mColors.get()
```

<a id="sym-180055"></a>

## Mesh::GetFaceCount

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 88 · function

```
size_t Mesh::GetFaceCount() const
```

AST · строки 88–88

```
88 Возвращает mnFaces
```

<a id="sym-180056"></a>

## Mesh::GetVertexCount

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 89 · function

```
size_t Mesh::GetVertexCount() const
```

AST · строки 89–89

```
89 Возвращает mnVerts
```

<a id="sym-180057"></a>

## Mesh::Is16BitIndexBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 91 · prototype

```
bool Mesh::Is16BitIndexBuffer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-180058"></a>

## Mesh::GetIndexBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 93 · function

```
const uint32_t * Mesh::GetIndexBuffer() const
```

Возвращает результат mIndices.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает mIndices.get()
```

<a id="sym-180059"></a>

## Mesh::GetIndexBuffer16

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 94 · prototype

```
std::unique_ptr<uint16_t[]> Mesh::GetIndexBuffer16() const
```

Реализация для этой записи пока не установлена.

<a id="sym-180060"></a>

## Mesh::GetVertexBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 96 · prototype

```
HRESULT Mesh::GetVertexBuffer(_Inout_ DirectX::VBWriter & writer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-180061"></a>

## Mesh::ExportToVBO

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 112 · prototype

```
HRESULT Mesh::ExportToVBO(_In_z_ const wchar_t * szFileName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-180062"></a>

## Mesh::ExportToCMO

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 113 · prototype

```
HRESULT Mesh::ExportToCMO(_In_z_ const wchar_t * szFileName,_In_ size_t nMaterials,_In_reads_opt_ (nMaterials)const Material * materials) const
```

Реализация для этой записи пока не установлена.

<a id="sym-180063"></a>

## Mesh::ExportToSDKMESH

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 114 · prototype

```
HRESULT Mesh::ExportToSDKMESH(_In_z_ const wchar_t * szFileName,_In_ size_t nMaterials,_In_reads_opt_ (nMaterials)const Material * materials) const
```

Реализация для этой записи пока не установлена.

<a id="sym-180064"></a>

## Mesh::CreateFromVBO

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/Mesh.h, строка 117 · prototype

```
HRESULT Mesh::CreateFromVBO(_In_z_ const wchar_t * szFileName,_Inout_ std::unique_ptr<Mesh> & result)
```

Комментарий исходника

```
Create mesh from file
```

<a id="sym-180065"></a>

## __anon7faf8e8d0211::safe_handle

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/UVAtlas.cpp, строка 160 · function

```
HANDLE __anon7faf8e8d0211::safe_handle(HANDLE h)
```

AST · строки 160–160

```
160 Возвращает (h == INVALID_HANDLE_VALUE) ? 0 : h
```

<a id="sym-180066"></a>

## __anon7faf8e8d0211::find_closer::operator ()

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlasTool/UVAtlas.cpp, строка 162 · function

```
void __anon7faf8e8d0211::find_closer::operator ()(HANDLE h)
```

AST · строки 162–162

```
162 Вызывает assert(h != INVALID_HANDLE_VALUE)
162 Если (h)
162   Вызывает FindClose(h)
```

<a id="sym-180067"></a>

## UCreateActorSampleToolBuilder::BuildTool

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/CreateActorSampleTool.cpp, строка 17 · function

```
UInteractiveTool * UCreateActorSampleToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 17–22

```
19 Объявляет — UCreateActorSampleTool* NewTool = NewObject<UCreateActorSampleTool>(SceneState.ToolManager);
20 Вызывает NewTool->SetWorld(SceneState.World)
21 Возвращает NewTool
```

<a id="sym-180068"></a>

## UCreateActorSampleToolProperties::UCreateActorSampleToolProperties

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/CreateActorSampleTool.cpp, строка 31 · function

```
UCreateActorSampleToolProperties::UCreateActorSampleToolProperties()
```

AST · строки 31–35

```
33 Записывает в PlaceOnObjects значение true
34 Записывает в GroundHeight значение 0.0f
```

<a id="sym-180069"></a>

## UCreateActorSampleTool::UCreateActorSampleTool

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/CreateActorSampleTool.cpp, строка 38 · function

```
UCreateActorSampleTool::UCreateActorSampleTool()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-180070"></a>

## UCreateActorSampleTool::SetWorld

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/CreateActorSampleTool.cpp, строка 43 · function

```
void UCreateActorSampleTool::SetWorld(UWorld * World)
```

Выполняет присваивание this->TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в this->TargetWorld значение World
```

<a id="sym-180071"></a>

## UCreateActorSampleTool::Setup

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/CreateActorSampleTool.cpp, строка 48 · function

```
void UCreateActorSampleTool::Setup()
```

AST · строки 48–54

```
50 Вызывает USingleClickTool::Setup()
52 Записывает в Properties значение NewObject<UCreateActorSampleToolProperties>(this)
53 Вызывает AddToolPropertySource(Properties)
```

<a id="sym-180072"></a>

## UCreateActorSampleTool::OnClicked

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/CreateActorSampleTool.cpp, строка 59 · function

```
void UCreateActorSampleTool::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 59–96

```
62 Объявляет — FVector NewActorPos = FVector::ZeroVector;
65 Объявляет — FVector RayStart = ClickPos.WorldRay.Origin;
66 Объявляет — FVector RayEnd = ClickPos.WorldRay.PointAt(999999);
67 Объявляет — FCollisionObjectQueryParams QueryParams(FCollisionObjectQueryParams::AllObjects);
68 Объявляет — FHitResult Result;
69 Объявляет — bool bHitWorld = TargetWorld->LineTraceSingleByObjectType(Result, RayStart, RayEnd, QueryParams);
70 Если (Properties->PlaceOnObjects && bHitWorld)
72   Записывает в NewActorPos значение Result.ImpactPoint
74 Иначе
77   Объявляет — FPlane GroundPlane(FVector(0,0,Properties->GroundHeight) , FVector(0, 0, 1));
78   Записывает в NewActorPos значение FMath::RayPlaneIntersection(ClickPos.WorldRay.Origin, ClickPos.WorldRay.Direction, GroundPlane)
82 Объявляет — FRotator Rotation(0.0f, 0.0f, 0.0f);
83 Объявляет — FActorSpawnParameters SpawnInfo;
84 Объявляет — AActor* NewActor = TargetWorld->SpawnActor<AActor>(FVector::ZeroVector, Rotation, SpawnInfo);
87 Объявляет — USceneComponent* RootComponent = NewObject<USceneComponent>(NewActor, USceneComponent::GetDefaultSceneRootVariableName(), RF_Transactional);
88 Записывает в RootComponent->Mobility значение EComponentMobility::Movable
89 Записывает в RootComponent->bVisualizeComponent значение true
90 Вызывает RootComponent->SetWorldTransform(FTransform(NewActorPos))
92 Вызывает NewActor->SetRootComponent(RootComponent)
93 Вызывает NewActor->AddInstanceComponent(RootComponent)
94 Вызывает RootComponent->RegisterComponent()
```

<a id="sym-180073"></a>

## UCreateActorSampleToolBuilder::CanBuildTool

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/CreateActorSampleTool.h, строка 18 · function

```
bool UCreateActorSampleToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-180074"></a>

## UCreateActorSampleToolBuilder::BuildTool

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/CreateActorSampleTool.h, строка 19 · prototype

```
UInteractiveTool * UCreateActorSampleToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180067)

<a id="sym-180075"></a>

## UCreateActorSampleToolProperties::UCreateActorSampleToolProperties

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/CreateActorSampleTool.h, строка 33 · prototype

```
UCreateActorSampleToolProperties::UCreateActorSampleToolProperties()
```

[Разбор связанной реализации](symbols-0181.md#sym-180068)

<a id="sym-180076"></a>

## UCreateActorSampleTool::UCreateActorSampleTool

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/CreateActorSampleTool.h, строка 58 · prototype

```
UCreateActorSampleTool::UCreateActorSampleTool()
```

[Разбор связанной реализации](symbols-0181.md#sym-180069)

<a id="sym-180077"></a>

## UCreateActorSampleTool::SetWorld

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/CreateActorSampleTool.h, строка 60 · prototype

```
void UCreateActorSampleTool::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0181.md#sym-180070)

<a id="sym-180078"></a>

## UCreateActorSampleTool::Setup

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/CreateActorSampleTool.h, строка 62 · prototype

```
void UCreateActorSampleTool::Setup()
```

[Разбор связанной реализации](symbols-0181.md#sym-180071)

<a id="sym-180079"></a>

## UCreateActorSampleTool::OnClicked

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/CreateActorSampleTool.h, строка 64 · prototype

```
void UCreateActorSampleTool::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0181.md#sym-180072)

<a id="sym-180080"></a>

## UDrawCurveOnMeshSampleToolBuilder::CreateNewTool

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/DrawCurveOnMeshSampleTool.cpp, строка 17 · function

```
UMeshSurfacePointTool * UDrawCurveOnMeshSampleToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 17–21

```
19 Объявляет — UDrawCurveOnMeshSampleTool* NewTool = NewObject<UDrawCurveOnMeshSampleTool>(SceneState.ToolManager);
20 Возвращает NewTool
```

<a id="sym-180081"></a>

## UDrawCurveOnMeshSampleToolProperties::UDrawCurveOnMeshSampleToolProperties

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/DrawCurveOnMeshSampleTool.cpp, строка 29 · function

```
UDrawCurveOnMeshSampleToolProperties::UDrawCurveOnMeshSampleToolProperties()
```

AST · строки 29–37

```
31 Записывает в Thickness значение 4.0f
32 Записывает в DepthBias значение 0.0f
33 Записывает в MinSpacing значение 1.0
34 Записывает в NormalOffset значение 0.25
35 Записывает в Color значение FLinearColor(255, 0, 0)
36 Записывает в bScreenSpace значение true
```

<a id="sym-180082"></a>

## UDrawCurveOnMeshSampleTool::UDrawCurveOnMeshSampleTool

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/DrawCurveOnMeshSampleTool.cpp, строка 40 · function

```
UDrawCurveOnMeshSampleTool::UDrawCurveOnMeshSampleTool()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-180083"></a>

## UDrawCurveOnMeshSampleTool::Setup

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/DrawCurveOnMeshSampleTool.cpp, строка 45 · function

```
void UDrawCurveOnMeshSampleTool::Setup()
```

AST · строки 45–52

```
47 Вызывает UMeshSurfacePointTool::Setup()
50 Записывает в Settings значение NewObject<UDrawCurveOnMeshSampleToolProperties>(this, TEXT("Settings"))
51 Вызывает AddToolPropertySource(Settings)
```

<a id="sym-180084"></a>

## UDrawCurveOnMeshSampleTool::Render

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/DrawCurveOnMeshSampleTool.cpp, строка 56 · function

```
void UDrawCurveOnMeshSampleTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 56–67

```
58 Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
60 Объявляет — int NumPts = Positions.Num();
61 Цикл — for (int i = 0; i < NumPts - 1; ++i)
63   Объявляет — FVector A = Positions[i] + Settings->NormalOffset*Normals[i];
64   Объявляет — FVector B = Positions[i+1] + Settings->NormalOffset*Normals[i+1];
65   Вызывает PDI->DrawLine(A, B, Settings->Color, 0, Settings->Thickness, Settings->DepthBias, Settings->bScreenSpace)
```

<a id="sym-180085"></a>

## UDrawCurveOnMeshSampleTool::OnBeginDrag

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/DrawCurveOnMeshSampleTool.cpp, строка 72 · function

```
void UDrawCurveOnMeshSampleTool::OnBeginDrag(const FRay & Ray)
```

AST · строки 72–84

```
74 Вызывает Positions.Reset()
75 Вызывает Normals.Reset()
77 Объявляет — FHitResult OutHit;
78 Если (HitTest(Ray, OutHit))
80   Вызывает Positions.Add(OutHit.ImpactPoint)
81   Вызывает Normals.Add(OutHit.ImpactNormal)
```

<a id="sym-180086"></a>

## UDrawCurveOnMeshSampleTool::OnUpdateDrag

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/DrawCurveOnMeshSampleTool.cpp, строка 86 · function

```
void UDrawCurveOnMeshSampleTool::OnUpdateDrag(const FRay & Ray)
```

AST · строки 86–97

```
88 Объявляет — FHitResult OutHit;
89 Если (HitTest(Ray, OutHit))
91   Если ( FVector::Dist(OutHit.ImpactPoint, Positions[Positions.Num()-1]) > Settings->MinSpacing)
93     Вызывает Positions.Add(OutHit.ImpactPoint)
94     Вызывает Normals.Add(OutHit.ImpactNormal)
```

<a id="sym-180087"></a>

## UDrawCurveOnMeshSampleTool::OnEndDrag

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/DrawCurveOnMeshSampleTool.cpp, строка 99 · function

```
void UDrawCurveOnMeshSampleTool::OnEndDrag(const FRay & Ray)
```

AST · строки 99–102

```
100 Пустое тело функции.
```

<a id="sym-180088"></a>

## UDrawCurveOnMeshSampleTool::OnCancelDrag

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/DrawCurveOnMeshSampleTool.cpp, строка 104 · function

```
void UDrawCurveOnMeshSampleTool::OnCancelDrag()
```

AST · строки 104–107

```
105 Пустое тело функции.
```

<a id="sym-180089"></a>

## UDrawCurveOnMeshSampleToolBuilder::CreateNewTool

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/DrawCurveOnMeshSampleTool.h, строка 18 · prototype

```
UMeshSurfacePointTool * UDrawCurveOnMeshSampleToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180080)

<a id="sym-180090"></a>

## UDrawCurveOnMeshSampleToolProperties::UDrawCurveOnMeshSampleToolProperties

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/DrawCurveOnMeshSampleTool.h, строка 31 · prototype

```
UDrawCurveOnMeshSampleToolProperties::UDrawCurveOnMeshSampleToolProperties()
```

[Разбор связанной реализации](symbols-0181.md#sym-180081)

<a id="sym-180091"></a>

## UDrawCurveOnMeshSampleTool::UDrawCurveOnMeshSampleTool

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/DrawCurveOnMeshSampleTool.h, строка 65 · prototype

```
UDrawCurveOnMeshSampleTool::UDrawCurveOnMeshSampleTool()
```

[Разбор связанной реализации](symbols-0181.md#sym-180082)

<a id="sym-180092"></a>

## UDrawCurveOnMeshSampleTool::Setup

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/DrawCurveOnMeshSampleTool.h, строка 69 · prototype

```
void UDrawCurveOnMeshSampleTool::Setup()
```

[Разбор связанной реализации](symbols-0181.md#sym-180083)

<a id="sym-180093"></a>

## UDrawCurveOnMeshSampleTool::Render

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/DrawCurveOnMeshSampleTool.h, строка 71 · prototype

```
void UDrawCurveOnMeshSampleTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0181.md#sym-180084)

<a id="sym-180094"></a>

## UDrawCurveOnMeshSampleTool::OnBeginDrag

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/DrawCurveOnMeshSampleTool.h, строка 74 · prototype

```
void UDrawCurveOnMeshSampleTool::OnBeginDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0181.md#sym-180085)

Комментарий исходника

```
UMeshSurfacePointTool API
```

<a id="sym-180095"></a>

## UDrawCurveOnMeshSampleTool::OnUpdateDrag

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/DrawCurveOnMeshSampleTool.h, строка 75 · prototype

```
void UDrawCurveOnMeshSampleTool::OnUpdateDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0181.md#sym-180086)

<a id="sym-180096"></a>

## UDrawCurveOnMeshSampleTool::OnEndDrag

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/DrawCurveOnMeshSampleTool.h, строка 76 · prototype

```
void UDrawCurveOnMeshSampleTool::OnEndDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0181.md#sym-180087)

<a id="sym-180097"></a>

## UDrawCurveOnMeshSampleTool::OnCancelDrag

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/DrawCurveOnMeshSampleTool.h, строка 77 · prototype

```
void UDrawCurveOnMeshSampleTool::OnCancelDrag()
```

[Разбор связанной реализации](symbols-0181.md#sym-180088)

<a id="sym-180098"></a>

## UMeasureDistanceSampleToolBuilder::CanBuildTool

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.cpp, строка 22 · function

```
bool UMeasureDistanceSampleToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–25

```
24 Возвращает true
```

<a id="sym-180099"></a>

## UMeasureDistanceSampleToolBuilder::BuildTool

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.cpp, строка 27 · function

```
UInteractiveTool * UMeasureDistanceSampleToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 27–32

```
29 Объявляет — UMeasureDistanceSampleTool* NewTool = NewObject<UMeasureDistanceSampleTool>(SceneState.ToolManager);
30 Вызывает NewTool->SetWorld(SceneState.World)
31 Возвращает NewTool
```

<a id="sym-180100"></a>

## UMeasureDistanceProperties::UMeasureDistanceProperties

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.cpp, строка 40 · function

```
UMeasureDistanceProperties::UMeasureDistanceProperties()
```

AST · строки 40–46

```
43 Записывает в StartPoint значение FVector(0,0,0)
44 Записывает в EndPoint значение FVector(0,0,100)
45 Записывает в Distance значение 100
```

<a id="sym-180101"></a>

## UMeasureDistanceSampleTool::SetWorld

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.cpp, строка 49 · function

```
void UMeasureDistanceSampleTool::SetWorld(UWorld * World)
```

AST · строки 49–53

```
51 Вызывает check(World)
52 Записывает в this->TargetWorld значение World
```

<a id="sym-180102"></a>

## UMeasureDistanceSampleTool::Setup

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.cpp, строка 58 · function

```
void UMeasureDistanceSampleTool::Setup()
```

AST · строки 58–76

```
60 Вызывает UInteractiveTool::Setup()
63 Объявляет — UClickDragInputBehavior* MouseBehavior = NewObject<UClickDragInputBehavior>();
66 Вызывает MouseBehavior->Modifiers.RegisterModifier(MoveSecondPointModifierID, FInputDeviceState::IsShiftKeyDown)
67 Вызывает MouseBehavior->Initialize(this)
68 Вызывает AddInputBehavior(MouseBehavior)
71 Записывает в Properties значение NewObject<UMeasureDistanceProperties>(this, "Measurement")
72 Вызывает AddToolPropertySource(Properties)
74 Записывает в bSecondPointModifierDown значение false
75 Записывает в bMoveSecondPoint значение false
```

<a id="sym-180103"></a>

## UMeasureDistanceSampleTool::OnUpdateModifierState

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.cpp, строка 79 · function

```
void UMeasureDistanceSampleTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 79–86

```
82 Если (ModifierID == MoveSecondPointModifierID)
84   Записывает в bSecondPointModifierDown значение bIsOn
```

<a id="sym-180104"></a>

## UMeasureDistanceSampleTool::CanBeginClickDragSequence

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.cpp, строка 90 · function

```
FInputRayHit UMeasureDistanceSampleTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 90–96

```
93 Объявляет — FVector Temp;
94 Объявляет — FInputRayHit Result = FindRayHit(PressPos.WorldRay, Temp);
95 Возвращает Result
```

<a id="sym-180105"></a>

## UMeasureDistanceSampleTool::OnClickPress

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.cpp, строка 98 · function

```
void UMeasureDistanceSampleTool::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 98–103

```
101 Записывает в bMoveSecondPoint значение bSecondPointModifierDown
102 Вызывает UpdatePosition(PressPos.WorldRay)
```

<a id="sym-180106"></a>

## UMeasureDistanceSampleTool::OnClickDrag

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.cpp, строка 105 · function

```
void UMeasureDistanceSampleTool::OnClickDrag(const FInputDeviceRay & DragPos)
```

Передаёт управление UpdatePosition с аргументами DragPos.WorldRay. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает UpdatePosition(DragPos.WorldRay)
```

<a id="sym-180107"></a>

## UMeasureDistanceSampleTool::FindRayHit

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.cpp, строка 112 · function

```
FInputRayHit UMeasureDistanceSampleTool::FindRayHit(const FRay & WorldRay,FVector & HitPos)
```

AST · строки 112–124

```
115 Объявляет — FCollisionObjectQueryParams QueryParams(FCollisionObjectQueryParams::AllObjects);
116 Объявляет — FHitResult Result;
117 Объявляет — bool bHitWorld = TargetWorld->LineTraceSingleByObjectType(Result, WorldRay.Origin, WorldRay.PointAt(999999), QueryParams);
118 Если (bHitWorld)
120   Записывает в HitPos значение Result.ImpactPoint
121   Возвращает FInputRayHit(Result.Distance)
123 Возвращает FInputRayHit()
```

<a id="sym-180108"></a>

## UMeasureDistanceSampleTool::UpdatePosition

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.cpp, строка 127 · function

```
void UMeasureDistanceSampleTool::UpdatePosition(const FRay & WorldRay)
```

AST · строки 127–134

```
129 Объявляет — FInputRayHit HitResult = FindRayHit(WorldRay, (bMoveSecondPoint) ? Properties->EndPoint : Properties->StartPoint);
130 Если (HitResult.bHit)
132   Вызывает UpdateDistance()
```

<a id="sym-180109"></a>

## UMeasureDistanceSampleTool::UpdateDistance

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.cpp, строка 137 · function

```
void UMeasureDistanceSampleTool::UpdateDistance()
```

AST · строки 137–140

```
139 Записывает в Properties->Distance значение FVector::Distance(Properties->StartPoint, Properties->EndPoint)
```

<a id="sym-180110"></a>

## UMeasureDistanceSampleTool::OnPropertyModified

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.cpp, строка 143 · function

```
void UMeasureDistanceSampleTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

Передаёт управление UpdateDistance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 143–147

```
146 Вызывает UpdateDistance()
```

<a id="sym-180111"></a>

## UMeasureDistanceSampleTool::Render

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.cpp, строка 151 · function

```
void UMeasureDistanceSampleTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 151–160

```
153 Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
155 Вызывает PDI->DrawLine(Properties->StartPoint, Properties->EndPoint, FColor(240, 16, 16), SDPG_Foreground, 2.0f, 0.0f, true)
158 Вызывает PDI->DrawLine(Properties->StartPoint, Properties->EndPoint, FColor(240, 16, 16), SDPG_World, 4.0f, 0.0f, true)
```

<a id="sym-180112"></a>

## UMeasureDistanceSampleToolBuilder::CanBuildTool

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.h, строка 20 · prototype

```
bool UMeasureDistanceSampleToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180098)

<a id="sym-180113"></a>

## UMeasureDistanceSampleToolBuilder::BuildTool

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.h, строка 21 · prototype

```
UInteractiveTool * UMeasureDistanceSampleToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180099)

<a id="sym-180114"></a>

## UMeasureDistanceProperties::UMeasureDistanceProperties

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.h, строка 34 · prototype

```
UMeasureDistanceProperties::UMeasureDistanceProperties()
```

[Разбор связанной реализации](symbols-0181.md#sym-180100)

<a id="sym-180115"></a>

## UMeasureDistanceSampleTool::SetWorld

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.h, строка 62 · prototype

```
void UMeasureDistanceSampleTool::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0181.md#sym-180101)

<a id="sym-180116"></a>

## UMeasureDistanceSampleTool::Setup

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.h, строка 66 · prototype

```
void UMeasureDistanceSampleTool::Setup()
```

[Разбор связанной реализации](symbols-0181.md#sym-180102)

<a id="sym-180117"></a>

## UMeasureDistanceSampleTool::Render

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.h, строка 67 · prototype

```
void UMeasureDistanceSampleTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0181.md#sym-180111)

<a id="sym-180118"></a>

## UMeasureDistanceSampleTool::OnPropertyModified

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.h, строка 68 · prototype

```
void UMeasureDistanceSampleTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0181.md#sym-180110)

<a id="sym-180119"></a>

## UMeasureDistanceSampleTool::CanBeginClickDragSequence

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.h, строка 72 · prototype

```
FInputRayHit UMeasureDistanceSampleTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0181.md#sym-180104)

<a id="sym-180120"></a>

## UMeasureDistanceSampleTool::OnClickPress

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.h, строка 73 · prototype

```
void UMeasureDistanceSampleTool::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0181.md#sym-180105)

<a id="sym-180121"></a>

## UMeasureDistanceSampleTool::OnClickDrag

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.h, строка 74 · prototype

```
void UMeasureDistanceSampleTool::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0181.md#sym-180106)

<a id="sym-180122"></a>

## UMeasureDistanceSampleTool::OnClickRelease

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.h, строка 76 · function

```
void UMeasureDistanceSampleTool::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-180123"></a>

## UMeasureDistanceSampleTool::OnTerminateDragSequence

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.h, строка 77 · function

```
void UMeasureDistanceSampleTool::OnTerminateDragSequence()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-180124"></a>

## UMeasureDistanceSampleTool::OnUpdateModifierState

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.h, строка 81 · prototype

```
void UMeasureDistanceSampleTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0181.md#sym-180103)

<a id="sym-180125"></a>

## UMeasureDistanceSampleTool::FindRayHit

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.h, строка 97 · prototype

```
FInputRayHit UMeasureDistanceSampleTool::FindRayHit(const FRay & WorldRay,FVector & HitPos)
```

[Разбор связанной реализации](symbols-0181.md#sym-180107)

<a id="sym-180126"></a>

## UMeasureDistanceSampleTool::UpdatePosition

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.h, строка 98 · prototype

```
void UMeasureDistanceSampleTool::UpdatePosition(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0181.md#sym-180108)

<a id="sym-180127"></a>

## UMeasureDistanceSampleTool::UpdateDistance

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleTools/MeasureDistanceSampleTool.h, строка 99 · prototype

```
void UMeasureDistanceSampleTool::UpdateDistance()
```

[Разбор связанной реализации](symbols-0181.md#sym-180109)

<a id="sym-180128"></a>

## USampleToolsEditorMode::USampleToolsEditorMode

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleToolsEditorMode.cpp, строка 26 · function

```
USampleToolsEditorMode::USampleToolsEditorMode()
```

AST · строки 26–32

```
28 Записывает в Info значение FEditorModeInfo(USampleToolsEditorMode::EM_SampleToolsEditorModeId, LOCTEXT("SampleToolsEditorModeName", "SampleToolsEditorMode"), FSlateIcon(), true)
```

<a id="sym-180129"></a>

## USampleToolsEditorMode::~USampleToolsEditorMode

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleToolsEditorMode.cpp, строка 35 · function

```
USampleToolsEditorMode::~USampleToolsEditorMode()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-180130"></a>

## USampleToolsEditorMode::ActorSelectionChangeNotify

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleToolsEditorMode.cpp, строка 40 · function

```
void USampleToolsEditorMode::ActorSelectionChangeNotify()
```

AST · строки 40–43

```
41 Пустое тело функции.
```

<a id="sym-180131"></a>

## USampleToolsEditorMode::Enter

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleToolsEditorMode.cpp, строка 45 · function

```
void USampleToolsEditorMode::Enter()
```

AST · строки 45–66

```
47 Вызывает UEdMode::Enter()
55 Объявляет — const FSampleToolsEditorModeCommands& SampleToolCommands = FSampleToolsEditorModeCommands::Get();
57 Объявляет — auto CreateActorSampleToolBuilder = NewObject< UCreateActorSampleToolBuilder>(this);
58 Вызывает RegisterTool(SampleToolCommands.CreateActorTool, TEXT("CreateActorSampleTool"), CreateActorSampleToolBuilder)
60 Вызывает RegisterTool(SampleToolCommands.DrawCurveOnMeshTool, TEXT("DrawCurveOnMeshSampleTool"), NewObject<UDrawCurveOnMeshSampleToolBuilder>(this))
61 Вызывает RegisterTool(SampleToolCommands.MeasureDistanceTool, TEXT("MeasureDistanceSampleTool"), NewObject<UMeasureDistanceSampleToolBuilder>(this))
62 Вызывает RegisterTool(SampleToolCommands.SurfacePointTool, TEXT("SurfacePointTool"), NewObject<UMeshSurfacePointToolBuilder>(this))
65 Вызывает GetToolManager()->SelectActiveToolType(EToolSide::Left, TEXT("SurfacePointTool"))
```

<a id="sym-180132"></a>

## USampleToolsEditorMode::CreateToolkit

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleToolsEditorMode.cpp, строка 68 · function

```
void USampleToolsEditorMode::CreateToolkit()
```

AST · строки 68–71

```
70 Записывает в Toolkit значение MakeShareable(new FSampleToolsEditorModeToolkit)
```

<a id="sym-180133"></a>

## USampleToolsEditorMode::GetModeCommands

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleToolsEditorMode.cpp, строка 73 · function

```
TMap<FName,TArray<TSharedPtr<FUICommandInfo>>> USampleToolsEditorMode::GetModeCommands() const
```

AST · строки 73–76

```
75 Возвращает FSampleToolsEditorModeCommands::Get().GetCommands()
```

<a id="sym-180134"></a>

## FSampleToolsEditorModeCommands::FSampleToolsEditorModeCommands

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleToolsEditorModeCommands.cpp, строка 8 · function

```
FSampleToolsEditorModeCommands::FSampleToolsEditorModeCommands()
```

AST · строки 8–14

```
9 Инициализирует — : TCommands<FSampleToolsEditorModeCommands>("SampleToolsEditorMode", NSLOCTEXT("SampleToolsEditorMode", "SampleToolsEditorModeCommands", "Sample Tools Editor Mode"), NAME_None, FAppStyle::GetAppStyleSetName())
13 Пустое тело функции.
```

<a id="sym-180135"></a>

## FSampleToolsEditorModeCommands::RegisterCommands

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleToolsEditorModeCommands.cpp, строка 16 · function

```
void FSampleToolsEditorModeCommands::RegisterCommands()
```

AST · строки 16–27

```
18 Объявляет — TArray <TSharedPtr<FUICommandInfo>>& ToolCommands = Commands.FindOrAdd(NAME_Default);
19 Вызывает UI_COMMAND(CreateActorTool, "Create Actor on Click", "Create Actor on Click", EUserInterfaceActionType::ToggleButton, FInputChord())
20 Вызывает ToolCommands.Add(CreateActorTool)
21 Вызывает UI_COMMAND(DrawCurveOnMeshTool, "Draw Curve On Mesh", "Draw Curve On Mesh", EUserInterfaceActionType::ToggleButton, FInputChord())
22 Вызывает ToolCommands.Add(DrawCurveOnMeshTool)
23 Вызывает UI_COMMAND(MeasureDistanceTool, "Measure Distance", "Measure Distance", EUserInterfaceActionType::ToggleButton, FInputChord())
24 Вызывает ToolCommands.Add(MeasureDistanceTool)
25 Вызывает UI_COMMAND(SurfacePointTool, "Surface Point Tool", "Surface Point Tool", EUserInterfaceActionType::ToggleButton, FInputChord())
26 Вызывает ToolCommands.Add(SurfacePointTool)
```

<a id="sym-180136"></a>

## FSampleToolsEditorModeCommands::GetCommands

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleToolsEditorModeCommands.cpp, строка 29 · function

```
TMap<FName,TArray<TSharedPtr<FUICommandInfo>>> FSampleToolsEditorModeCommands::GetCommands()
```

AST · строки 29–32

```
31 Возвращает FSampleToolsEditorModeCommands::Get().Commands
```

<a id="sym-180137"></a>

## FSampleToolsEditorModeModule::StartupModule

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleToolsEditorModeModule.cpp, строка 9 · function

```
void FSampleToolsEditorModeModule::StartupModule()
```

Передаёт управление FSampleToolsEditorModeCommands::Register без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9–14

```
13 Вызывает FSampleToolsEditorModeCommands::Register()
```

<a id="sym-180138"></a>

## FSampleToolsEditorModeModule::ShutdownModule

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleToolsEditorModeModule.cpp, строка 16 · function

```
void FSampleToolsEditorModeModule::ShutdownModule()
```

Передаёт управление FSampleToolsEditorModeCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–22

```
21 Вызывает FSampleToolsEditorModeCommands::Unregister()
```

<a id="sym-180139"></a>

## FSampleToolsEditorModeToolkit::FSampleToolsEditorModeToolkit

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleToolsEditorModeToolkit.cpp, строка 12 · function

```
FSampleToolsEditorModeToolkit::FSampleToolsEditorModeToolkit()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-180140"></a>

## FSampleToolsEditorModeToolkit::Init

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleToolsEditorModeToolkit.cpp, строка 16 · function

```
void FSampleToolsEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

Передаёт управление FModeToolkit::Init с аргументами InitToolkitHost, InOwningMode. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает FModeToolkit::Init(InitToolkitHost, InOwningMode)
```

<a id="sym-180141"></a>

## FSampleToolsEditorModeToolkit::GetToolPaletteNames

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleToolsEditorModeToolkit.cpp, строка 21 · function

```
void FSampleToolsEditorModeToolkit::GetToolPaletteNames(TArray<FName> & PaletteNames) const
```

Передаёт управление PaletteNames.Add с аргументами NAME_Default. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает PaletteNames.Add(NAME_Default)
```

<a id="sym-180142"></a>

## FSampleToolsEditorModeToolkit::GetToolkitFName

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleToolsEditorModeToolkit.cpp, строка 27 · function

```
FName FSampleToolsEditorModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "SampleToolsEditorMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает FName("SampleToolsEditorMode")
```

<a id="sym-180143"></a>

## FSampleToolsEditorModeToolkit::GetBaseToolkitName

Plugins/Editor/SampleToolsEditorMode/Source/Private/SampleToolsEditorModeToolkit.cpp, строка 32 · function

```
FText FSampleToolsEditorModeToolkit::GetBaseToolkitName() const
```

Возвращает результат NSLOCTEXT с аргументами "SampleToolsEditorModeToolkit", "DisplayName", "SampleToolsEditorMode Tool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает NSLOCTEXT("SampleToolsEditorModeToolkit", "DisplayName", "SampleToolsEditorMode Tool")
```

<a id="sym-180144"></a>

## USampleToolsEditorMode::USampleToolsEditorMode

Plugins/Editor/SampleToolsEditorMode/Source/Public/SampleToolsEditorMode.h, строка 28 · prototype

```
USampleToolsEditorMode::USampleToolsEditorMode()
```

[Разбор связанной реализации](symbols-0181.md#sym-180128)

<a id="sym-180145"></a>

## USampleToolsEditorMode::~USampleToolsEditorMode

Plugins/Editor/SampleToolsEditorMode/Source/Public/SampleToolsEditorMode.h, строка 29 · prototype

```
USampleToolsEditorMode::~USampleToolsEditorMode()
```

[Разбор связанной реализации](symbols-0181.md#sym-180129)

<a id="sym-180146"></a>

## USampleToolsEditorMode::Enter

Plugins/Editor/SampleToolsEditorMode/Source/Public/SampleToolsEditorMode.h, строка 33 · prototype

```
void USampleToolsEditorMode::Enter()
```

[Разбор связанной реализации](symbols-0181.md#sym-180131)

Комментарий исходника

```

UEdMode interface
```

<a id="sym-180147"></a>

## USampleToolsEditorMode::ActorSelectionChangeNotify

Plugins/Editor/SampleToolsEditorMode/Source/Public/SampleToolsEditorMode.h, строка 34 · prototype

```
void USampleToolsEditorMode::ActorSelectionChangeNotify()
```

[Разбор связанной реализации](symbols-0181.md#sym-180130)

<a id="sym-180148"></a>

## USampleToolsEditorMode::CreateToolkit

Plugins/Editor/SampleToolsEditorMode/Source/Public/SampleToolsEditorMode.h, строка 35 · prototype

```
void USampleToolsEditorMode::CreateToolkit()
```

[Разбор связанной реализации](symbols-0181.md#sym-180132)

<a id="sym-180149"></a>

## USampleToolsEditorMode::GetModeCommands

Plugins/Editor/SampleToolsEditorMode/Source/Public/SampleToolsEditorMode.h, строка 36 · prototype

```
TMap<FName,TArray<TSharedPtr<FUICommandInfo>>> USampleToolsEditorMode::GetModeCommands() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180133)

<a id="sym-180150"></a>

## FSampleToolsEditorModeCommands::FSampleToolsEditorModeCommands

Plugins/Editor/SampleToolsEditorMode/Source/Public/SampleToolsEditorModeCommands.h, строка 11 · prototype

```
FSampleToolsEditorModeCommands::FSampleToolsEditorModeCommands()
```

[Разбор связанной реализации](symbols-0181.md#sym-180134)

<a id="sym-180151"></a>

## FSampleToolsEditorModeCommands::RegisterCommands

Plugins/Editor/SampleToolsEditorMode/Source/Public/SampleToolsEditorModeCommands.h, строка 13 · prototype

```
void FSampleToolsEditorModeCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0181.md#sym-180135)

<a id="sym-180152"></a>

## FSampleToolsEditorModeCommands::GetCommands

Plugins/Editor/SampleToolsEditorMode/Source/Public/SampleToolsEditorModeCommands.h, строка 14 · prototype

```
TMap<FName,TArray<TSharedPtr<FUICommandInfo>>> FSampleToolsEditorModeCommands::GetCommands()
```

[Разбор связанной реализации](symbols-0181.md#sym-180136)

<a id="sym-180153"></a>

## FSampleToolsEditorModeModule::StartupModule

Plugins/Editor/SampleToolsEditorMode/Source/Public/SampleToolsEditorModeModule.h, строка 13 · prototype

```
void FSampleToolsEditorModeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0181.md#sym-180137)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-180154"></a>

## FSampleToolsEditorModeModule::ShutdownModule

Plugins/Editor/SampleToolsEditorMode/Source/Public/SampleToolsEditorModeModule.h, строка 14 · prototype

```
void FSampleToolsEditorModeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0181.md#sym-180138)

<a id="sym-180155"></a>

## FSampleToolsEditorModeToolkit::FSampleToolsEditorModeToolkit

Plugins/Editor/SampleToolsEditorMode/Source/Public/SampleToolsEditorModeToolkit.h, строка 19 · prototype

```
FSampleToolsEditorModeToolkit::FSampleToolsEditorModeToolkit()
```

[Разбор связанной реализации](symbols-0181.md#sym-180139)

<a id="sym-180156"></a>

## FSampleToolsEditorModeToolkit::Init

Plugins/Editor/SampleToolsEditorMode/Source/Public/SampleToolsEditorModeToolkit.h, строка 22 · prototype

```
void FSampleToolsEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

[Разбор связанной реализации](symbols-0181.md#sym-180140)

Комментарий исходника

```
FModeToolkit interface
```

<a id="sym-180157"></a>

## FSampleToolsEditorModeToolkit::GetToolPaletteNames

Plugins/Editor/SampleToolsEditorMode/Source/Public/SampleToolsEditorModeToolkit.h, строка 23 · prototype

```
void FSampleToolsEditorModeToolkit::GetToolPaletteNames(TArray<FName> & PaletteNames) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180141)

<a id="sym-180158"></a>

## FSampleToolsEditorModeToolkit::GetToolkitFName

Plugins/Editor/SampleToolsEditorMode/Source/Public/SampleToolsEditorModeToolkit.h, строка 26 · prototype

```
FName FSampleToolsEditorModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180142)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-180159"></a>

## FSampleToolsEditorModeToolkit::GetBaseToolkitName

Plugins/Editor/SampleToolsEditorMode/Source/Public/SampleToolsEditorModeToolkit.h, строка 27 · prototype

```
FText FSampleToolsEditorModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180143)

<a id="sym-180160"></a>

## UScriptableToolsEditorMode::UScriptableToolsEditorMode

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 54 · function

```
UScriptableToolsEditorMode::UScriptableToolsEditorMode()
```

AST · строки 54–62

```
56 Записывает в Info значение FEditorModeInfo( EM_ScriptableToolsEditorModeId, LOCTEXT("ScriptableToolsEditorModeName", "Scriptable Tools"), FSlateIcon("ScriptableToolsEditorModeStyle", "LevelEditor.ScriptableToolsEditorMode", "LevelEditor.ScriptableToolsEditorMode.Small"), true, 999999)
```

<a id="sym-180161"></a>

## UScriptableToolsEditorMode::UScriptableToolsEditorMode

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 64 · function

```
UScriptableToolsEditorMode::UScriptableToolsEditorMode(FVTableHelper & Helper)
```

AST · строки 64–67

```
65 Инициализирует — : UBaseLegacyWidgetEdMode(Helper)
66 Пустое тело функции.
```

<a id="sym-180162"></a>

## UScriptableToolsEditorMode::~UScriptableToolsEditorMode

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 69 · function

```
UScriptableToolsEditorMode::~UScriptableToolsEditorMode()
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-180163"></a>

## UScriptableToolsEditorMode::ProcessEditDelete

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 73 · function

```
bool UScriptableToolsEditorMode::ProcessEditDelete()
```

AST · строки 73–89

```
75 Если (UEdMode::ProcessEditDelete())
77   Возвращает true
81 Если ( GetToolManager()->HasAnyActiveTool() && GetToolManager()->GetActiveTool(EToolSide::Mouse)->HasAccept() )
83   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("CannotDeleteWarning", "Cannot delete objects while this Tool is active"), EToolMessageLevel::UserWarning)
85   Возвращает true
88 Возвращает false
```

<a id="sym-180164"></a>

## UScriptableToolsEditorMode::ProcessEditCut

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 92 · function

```
bool UScriptableToolsEditorMode::ProcessEditCut()
```

AST · строки 92–103

```
95 Если (GetToolManager()->HasAnyActiveTool() && GetToolManager()->GetActiveTool(EToolSide::Mouse)->HasAccept())
97   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("CannotCutWarning", "Cannot cut objects while this Tool is active"), EToolMessageLevel::UserWarning)
99   Возвращает true
102 Возвращает false
```

<a id="sym-180165"></a>

## UScriptableToolsEditorMode::ActorSelectionChangeNotify

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 106 · function

```
void UScriptableToolsEditorMode::ActorSelectionChangeNotify()
```

AST · строки 106–110

```
107 Пустое тело функции.
```

<a id="sym-180166"></a>

## UScriptableToolsEditorMode::CanAutoSave

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 113 · function

```
bool UScriptableToolsEditorMode::CanAutoSave() const
```

AST · строки 113–117

```
116 Возвращает GetToolManager()->HasAnyActiveTool() == false
```

<a id="sym-180167"></a>

## UScriptableToolsEditorMode::ShouldDrawWidget

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 119 · function

```
bool UScriptableToolsEditorMode::ShouldDrawWidget() const
```

AST · строки 119–128

```
122 Если (GetInteractiveToolsContext() != nullptr && GetToolManager()->HasAnyActiveTool())
124   Возвращает false
127 Возвращает UBaseLegacyWidgetEdMode::ShouldDrawWidget()
```

<a id="sym-180168"></a>

## UScriptableToolsEditorMode::Tick

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 130 · function

```
void UScriptableToolsEditorMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 130–145

```
132 Вызывает Super::Tick(ViewportClient, DeltaTime)
134 Если (Toolkit.IsValid() && FApp::HasFocus())
136   Объявляет — FScriptableToolsEditorModeToolkit* ModeToolkit = (FScriptableToolsEditorModeToolkit*)Toolkit.Get();
137   Вызывает ModeToolkit->EnableShowRealtimeWarning(ViewportClient->IsRealtime() == false)
140 Если (bRebuildScriptableToolSetOnTick)
142   Вызывает RebuildScriptableToolSet()
143   Записывает в bRebuildScriptableToolSetOnTick значение false
```

<a id="sym-180169"></a>

## UScriptableToolsEditorMode::Enter

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 148 · function

```
void UScriptableToolsEditorMode::Enter()
```

AST · строки 148–214

```
150 Вызывает UEdMode::Enter()
153 Вызывает GetToolManager()->OnToolPostBuild.AddUObject(this, &UScriptableToolsEditorMode::OnToolPostBuild)
158 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UStaticMeshComponentToolTargetFactory>(GetToolManager()))
159 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UVolumeComponentToolTargetFactory>(GetToolManager()))
160 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UDynamicMeshComponentToolTargetFactory>(GetToolManager()))
170 Вызывает UE::TransformGizmoUtil::RegisterTransformGizmoContextObject(GetInteractiveToolsContext())
173 Вызывает UE::Geometry::RegisterSceneSnappingManager(GetInteractiveToolsContext())
176 Объявляет — const FScriptableToolsEditorModeManagerCommands& ModeToolCommands = FScriptableToolsEditorModeManagerCommands::Get();
179 Вызывает ConfigureRealTimeViewportsOverride(true)
182 Объявляет — FEditorModeTools& ModeManager = GLevelEditorModeTools();
183 Если (ModeManager.GetFocusedViewportClient() == nullptr && GEditor)
185   Если (FViewport* ActiveViewport = GEditor->GetActiveViewport())
187     Вызывает ModeManager.ReceivedFocus(static_cast<FEditorViewportClient*>(ActiveViewport->GetClient()), ActiveViewport)
191 Записывает в ScriptableTools значение NewObject<UScriptableToolSet>(this)
193 Объявляет — UScriptableToolsModeCustomizationSettings* ModeSettings = GetMutableDefault<UScriptableToolsModeCustomizationSettings>();
194 Вызывает ModeSettings->OnSettingChanged().AddWeakLambda(this, [this](UObject*, FPropertyChangedEvent&) { RebuildScriptableToolSet(); })
200 Вызывает GetToolManager()->SelectActiveToolType(EToolSide::Left, TEXT("BeginMeshInspectorTool"))
202 Записывает в BlueprintPreCompileHandle значение GEditor->OnBlueprintPreCompile().AddUObject(this, &UScriptableToolsEditorMode::OnBlueprintPreCompile)
205 Если (Toolkit.IsValid())
207   Объявляет — FScriptableToolsEditorModeToolkit* ModeToolkit = (FScriptableToolsEditorModeToolkit*)Toolkit.Get();
208   Вызывает ModeToolkit->InitializeAfterModeSetup()
211 Вызывает RebuildScriptableToolSet()
213 Вызывает InitializeModeContexts()
```

<a id="sym-180170"></a>

## UScriptableToolsEditorMode::Enter::__anon756e6c570102

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 195 · function

```
UScriptableToolsEditorMode::Enter::__anon756e6c570102(UObject*, FPropertyChangedEvent&)
```

Лямбда AST · строки 195–197

```
194 Захват лямбды — [this]
196 Вызывает RebuildScriptableToolSet()
```

<a id="sym-180171"></a>

## UScriptableToolsEditorMode::RebuildScriptableToolSet

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 216 · function

```
void UScriptableToolsEditorMode::RebuildScriptableToolSet()
```

AST · строки 216–397

```
218 Объявляет — auto UnregisterTools = [this]() { // unregister old tools from ToolManager ScriptableTools->ForEachScriptableTool([this](UClass* ToolClass, UInteractiveToolBuilder* ToolBuilder) { FString ToolIdentifier; ToolClass->GetClassPathName().ToString(ToolIdentifier); GetToolManager(EToolsContextScope::EdMode)->UnregisterToolType(ToolIdentifier); if (Toolkit.IsValid() && FScriptableToolsEditorModeManagerCommands::IsRegistered()) { bool bFoundToolCommand = false; const FScriptableToolsEditorModeManagerCommands& ToolManagerCommands = FScriptableToolsEditorModeManagerCommands::Get(); TSharedPtr<FUICommandInfo> ToolCommand = ToolManagerCommands.FindToolByName(ToolIdentifier, bFoundToolCommand); if (ToolCommand) { const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands(); CommandList->UnmapAction(ToolCommand); } } }); FScriptableToolsEditorModeManagerCommands::Unregister(); if (Toolkit.IsValid()) { FScriptableToolsEditorModeToolkit* ModeToolkit = (FScriptableToolsEditorModeToolkit*)Toolkit.Get(); ModeToolkit->StartAsyncToolLoading(); }; };
250 Объявляет — auto RegisterTools = [this]() { FScriptableToolsEditorModeManagerCommands::Register(); // Rebind mode commands. BindCommands(); auto GetToolIconName = [](const FString& ToolIdentifier) { return FName(ToolIdentifier + ".Icon"); }; // Register tool icons FScriptableToolsEditorModeStyle::FIconTextureMap IconTextureMap; ScriptableTools->ForEachScriptableTool([this, GetToolIconName, &IconTextureMap](UClass* ToolClass, UInteractiveToolBuilder* ToolBuilder) { FString ToolIdentifier; ToolClass->GetClassPathName().ToString(ToolIdentifier); if (UScriptableInteractiveTool* ToolCDO = Cast<UScriptableInteractiveTool>(ToolClass->GetDefaultObject())) { if (ToolCDO->ToolIconTexture) { IconTextureMap.Emplace(GetToolIconName(ToolIdentifier), ToolCDO->ToolIconTexture); } } }); if (IconTextureMap.Num() > 0) { FScriptableToolsEditorModeStyle::RegisterIconTextures(IconTextureMap); } // Register tools with ToolManager FScriptableToolsEditorModeManagerCommands& ToolManagerCommands = const_cast<FScriptableToolsEditorModeManagerCommands&>(FScriptableToolsEditorModeManagerCommands::Get()); ScriptableTools->ForEachScriptableTool([this, &ToolManagerCommands, GetToolIconName](UClass* ToolClass, UInteractiveToolBuilder* ToolBuilder) { FString ToolIdentifier; ToolClass->GetClassPathName().ToString(ToolIdentifier); GetToolManager(EToolsContextScope::EdMode)->RegisterToolType(ToolIdentifier, ToolBuilder); // Register commands for each tool UScriptableInteractiveTool* ToolCDO = Cast<UScriptableInteractiveTool>(ToolClass->GetDefaultObject()); if (ToolCDO) { FString ToolNameString = ToolCDO->ToolName.IsEmpty() ? ToolIdentifier : ToolCDO->ToolName.ToString(); const FText ToolLabel = ToolCDO->ToolLongName.IsEmpty() ? FText::FromString(ToolNameString) : ToolCDO->ToolLongName; const FText ToolTooltip = ToolCDO->ToolTooltip.IsEmpty() ? ToolLabel : ToolCDO->ToolTooltip; FSlateIcon ToolIcon; if (ToolCDO->ToolIconTexture) { FName ToolIconName = GetToolIconName(ToolIdentifier); ToolIcon = FSlateIcon(FScriptableToolsEditorModeStyle::Get()->GetStyleSetName(), ToolIconName); } TSharedPtr<FUICommandInfo> ToolCommand = ToolManagerCommands.RegisterCommand( FName(ToolIdentifier), ToolLabel, ToolTooltip, ToolIcon, EUserInterfaceActionType::ToggleButton, FInputChord()); if (Toolkit.IsValid()) { const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands(); CommandList->MapAction(ToolCommand, FExecuteAction::CreateLambda([this, ToolClass, ToolIdentifier]() { if (GetToolManager()->CanActivateTool(EToolSide::Mouse, ToolIdentifier)) { if (GetToolManager()->SelectActiveToolType(EToolSide::Mouse, ToolIdentifier)) { GetToolManager()->ActivateTool(EToolSide::Mouse); } else { UE_LOGF(LogTemp, Warning, "FAILED TO SET ACTIVE TOOL TYPE!"); } } }), FCanExecuteAction::CreateLambda([this, ToolClass, ToolIdentifier]() { return GetToolManager()->CanActivateTool(EToolSide::Mouse, ToolIdentifier); }), FIsActionChecked::CreateLambda([this, ToolClass, ToolIdentifier]() { return GetToolManager()->GetActiveToolName(EToolSide::Mouse) == ToolIdentifier; })); } } }); if (Toolkit.IsValid()) { FScriptableToolsEditorModeToolkit* ModeToolkit = (FScriptableToolsEditorModeToolkit*)Toolkit.Get(); ModeToolkit->EndAsyncToolLoading(); // Register LoadPalette commands TArray<FName> PaletteNames; ModeToolkit->GetActiveToolPaletteNames(PaletteNames); for (const FName PaletteName : PaletteNames) { const FString PaletteNameString = PaletteName.ToString(); ensure(!PaletteNameString.IsEmpty()); const FString LoadPaletteString = "LoadPalette" + PaletteNameString; const FText PaletteNameText = FText::FromString(PaletteNameString); ToolManagerCommands.RegisterCommand( FName(LoadPaletteString), PaletteNameText, PaletteNameText, FSlateIcon(), EUserInterfaceActionType::ToggleButton, FInputChord()); } ToolManagerCommands.NotifyCommandsChanged(); ModeToolkit->ForceToolPaletteRebuild(); } };
370 Объявляет — auto ToolLoadingUpdate = [this](TSharedPtr<FStreamableHandle> Handle) { if (Toolkit.IsValid()) { FScriptableToolsEditorModeToolkit* ModeToolkit = (FScriptableToolsEditorModeToolkit*)Toolkit.Get(); ModeToolkit->SetAsyncProgress(Handle->GetProgress()); } };
380 Если (ScriptableTools)
382   Объявляет — UScriptableToolsModeCustomizationSettings* ModeSettings = GetMutableDefault<UScriptableToolsModeCustomizationSettings>();
383   Если (ModeSettings->RegisterAllTools())
385     Вызывает ScriptableTools->ReinitializeScriptableTools(FToolsLoadedDelegate::CreateLambda(UnregisterTools), FToolsLoadedDelegate::CreateLambda(RegisterTools), FToolsLoadingUpdateDelegate::CreateLambda(ToolLoadingUpdate))
389   Иначе
391     Вызывает ScriptableTools->ReinitializeScriptableTools(FToolsLoadedDelegate::CreateLambda(UnregisterTools), FToolsLoadedDelegate::CreateLambda(RegisterTools), FToolsLoadingUpdateDelegate::CreateLambda(ToolLoadingUpdate), &ModeSettings->ToolRegistrationFilters)
```

<a id="sym-180172"></a>

## UScriptableToolsEditorMode::RebuildScriptableToolSet::__anon756e6c570202

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 219 · function

```
UScriptableToolsEditorMode::RebuildScriptableToolSet::__anon756e6c570202()
```

Лямбда AST · строки 219–248

```
218 Захват лямбды — [this]
221 Вызывает ScriptableTools->ForEachScriptableTool([this](UClass* ToolClass, UInteractiveToolBuilder* ToolBuilder) { FString ToolIdentifier; ToolClass->GetClassPathName().ToString(ToolIdentifier); GetToolManager(EToolsContextScope::EdMode)->UnregisterToolType(ToolIdentifier); if (Toolkit.IsValid() && FScriptableToolsEditorModeManagerCommands::IsRegistered()) { bool bFoundToolCommand = false; const FScriptableToolsEditorModeManagerCommands& ToolManagerCommands = FScriptableToolsEditorModeManagerCommands::Get(); TSharedPtr<FUICommandInfo> ToolCommand = ToolManagerCommands.FindToolByName(ToolIdentifier, bFoundToolCommand); if (ToolCommand) { const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands(); CommandList->UnmapAction(ToolCommand); } } })
241 Вызывает FScriptableToolsEditorModeManagerCommands::Unregister()
243 Если (Toolkit.IsValid())
245   Объявляет — FScriptableToolsEditorModeToolkit* ModeToolkit = (FScriptableToolsEditorModeToolkit*)Toolkit.Get();
246   Вызывает ModeToolkit->StartAsyncToolLoading()
247 Операция — ;
```

<a id="sym-180173"></a>

## UScriptableToolsEditorMode::RebuildScriptableToolSet::__anon756e6c570202::__anon756e6c570302

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 222 · function

```
UScriptableToolsEditorMode::RebuildScriptableToolSet::__anon756e6c570202::__anon756e6c570302(UClass* ToolClass, UInteractiveToolBuilder* ToolBuilder)
```

Лямбда AST · строки 222–239

```
221 Захват лямбды — [this]
223 Объявляет — FString ToolIdentifier;
224 Вызывает ToolClass->GetClassPathName().ToString(ToolIdentifier)
225 Вызывает GetToolManager(EToolsContextScope::EdMode)->UnregisterToolType(ToolIdentifier)
227 Если (Toolkit.IsValid() && FScriptableToolsEditorModeManagerCommands::IsRegistered())
229   Объявляет — bool bFoundToolCommand = false;
230   Объявляет — const FScriptableToolsEditorModeManagerCommands& ToolManagerCommands = FScriptableToolsEditorModeManagerCommands::Get();
231   Объявляет — TSharedPtr<FUICommandInfo> ToolCommand = ToolManagerCommands.FindToolByName(ToolIdentifier, bFoundToolCommand);
233   Если (ToolCommand)
235     Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
236     Вызывает CommandList->UnmapAction(ToolCommand)
```

<a id="sym-180174"></a>

## UScriptableToolsEditorMode::RebuildScriptableToolSet::__anon756e6c570402

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 251 · function

```
UScriptableToolsEditorMode::RebuildScriptableToolSet::__anon756e6c570402()
```

Лямбда AST · строки 251–368

```
250 Захват лямбды — [this]
252 Вызывает FScriptableToolsEditorModeManagerCommands::Register()
255 Вызывает BindCommands()
257 Объявляет — auto GetToolIconName = [](const FString& ToolIdentifier) { return FName(ToolIdentifier + ".Icon"); };
263 Объявляет — FScriptableToolsEditorModeStyle::FIconTextureMap IconTextureMap;
264 Вызывает ScriptableTools->ForEachScriptableTool([this, GetToolIconName, &IconTextureMap](UClass* ToolClass, UInteractiveToolBuilder* ToolBuilder) { FString ToolIdentifier; ToolClass->GetClassPathName().ToString(ToolIdentifier); if (UScriptableInteractiveTool* ToolCDO = Cast<UScriptableInteractiveTool>(ToolClass->GetDefaultObject())) { if (ToolCDO->ToolIconTexture) { IconTextureMap.Emplace(GetToolIconName(ToolIdentifier), ToolCDO->ToolIconTexture); } } })
277 Если (IconTextureMap.Num() > 0)
279   Вызывает FScriptableToolsEditorModeStyle::RegisterIconTextures(IconTextureMap)
283 Объявляет — FScriptableToolsEditorModeManagerCommands& ToolManagerCommands = const_cast<FScriptableToolsEditorModeManagerCommands&>(FScriptableToolsEditorModeManagerCommands::Get());
284 Вызывает ScriptableTools->ForEachScriptableTool([this, &ToolManagerCommands, GetToolIconName](UClass* ToolClass, UInteractiveToolBuilder* ToolBuilder) { FString ToolIdentifier; ToolClass->GetClassPathName().ToString(ToolIdentifier); GetToolManager(EToolsContextScope::EdMode)->RegisterToolType(ToolIdentifier, ToolBuilder); // Register commands for each tool UScriptableInteractiveTool* ToolCDO = Cast<UScriptableInteractiveTool>(ToolClass->GetDefaultObject()); if (ToolCDO) { FString ToolNameString = ToolCDO->ToolName.IsEmpty() ? ToolIdentifier : ToolCDO->ToolName.ToString(); const FText ToolLabel = ToolCDO->ToolLongName.IsEmpty() ? FText::FromString(ToolNameString) : ToolCDO->ToolLongName; const FText ToolTooltip = ToolCDO->ToolTooltip.IsEmpty() ? ToolLabel : ToolCDO->ToolTooltip; FSlateIcon ToolIcon; if (ToolCDO->ToolIconTexture) { FName ToolIconName = GetToolIconName(ToolIdentifier); ToolIcon = FSlateIcon(FScriptableToolsEditorModeStyle::Get()->GetStyleSetName(), ToolIconName); } TSharedPtr<FUICommandInfo> ToolCommand = ToolManagerCommands.RegisterCommand( FName(ToolIdentifier), ToolLabel, ToolTooltip, ToolIcon, EUserInterfaceActionType::ToggleButton, FInputChord()); if (Toolkit.IsValid()) { const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands(); CommandList->MapAction(ToolCommand, FExecuteAction::CreateLambda([this, ToolClass, ToolIdentifier]() { if (GetToolManager()->CanActivateTool(EToolSide::Mouse, ToolIdentifier)) { if (GetToolManager()->SelectActiveToolType(EToolSide::Mouse, ToolIdentifier)) { GetToolManager()->ActivateTool(EToolSide::Mouse); } else { UE_LOGF(LogTemp, Warning, "FAILED TO SET ACTIVE TOOL TYPE!"); } } }), FCanExecuteAction::CreateLambda([this, ToolClass, ToolIdentifier]() { return GetToolManager()->CanActivateTool(EToolSide::Mouse, ToolIdentifier); }), FIsActionChecked::CreateLambda([this, ToolClass, ToolIdentifier]() { return GetToolManager()->GetActiveToolName(EToolSide::Mouse) == ToolIdentifier; })); } } })
341 Если (Toolkit.IsValid())
343   Объявляет — FScriptableToolsEditorModeToolkit* ModeToolkit = (FScriptableToolsEditorModeToolkit*)Toolkit.Get();
344   Вызывает ModeToolkit->EndAsyncToolLoading()
347   Объявляет — TArray<FName> PaletteNames;
348   Вызывает ModeToolkit->GetActiveToolPaletteNames(PaletteNames)
349   Перебор — for (const FName PaletteName : PaletteNames)
351     Объявляет — const FString PaletteNameString = PaletteName.ToString();
352     Вызывает ensure(!PaletteNameString.IsEmpty())
353     Объявляет — const FString LoadPaletteString = "LoadPalette" + PaletteNameString;
354     Объявляет — const FText PaletteNameText = FText::FromString(PaletteNameString);
355     Вызывает ToolManagerCommands.RegisterCommand( FName(LoadPaletteString), PaletteNameText, PaletteNameText, FSlateIcon(), EUserInterfaceActionType::ToggleButton, FInputChord())
364   Вызывает ToolManagerCommands.NotifyCommandsChanged()
366   Вызывает ModeToolkit->ForceToolPaletteRebuild()
```

<a id="sym-180175"></a>

## UScriptableToolsEditorMode::RebuildScriptableToolSet::__anon756e6c570402::__anon756e6c570502

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 258 · function

```
UScriptableToolsEditorMode::RebuildScriptableToolSet::__anon756e6c570402::__anon756e6c570502(const FString& ToolIdentifier)
```

Лямбда AST · строки 258–260

```
257 Захват лямбды — []
259 Возвращает FName(ToolIdentifier + ".Icon")
```

<a id="sym-180176"></a>

## UScriptableToolsEditorMode::RebuildScriptableToolSet::__anon756e6c570402::__anon756e6c570602

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 265 · function

```
UScriptableToolsEditorMode::RebuildScriptableToolSet::__anon756e6c570402::__anon756e6c570602(UClass* ToolClass, UInteractiveToolBuilder* ToolBuilder)
```

Лямбда AST · строки 265–276

```
264 Захват лямбды — [this, GetToolIconName, &IconTextureMap]
266 Объявляет — FString ToolIdentifier;
267 Вызывает ToolClass->GetClassPathName().ToString(ToolIdentifier)
269 Если (UScriptableInteractiveTool* ToolCDO = Cast<UScriptableInteractiveTool>(ToolClass->GetDefaultObject()))
271   Если (ToolCDO->ToolIconTexture)
273     Вызывает IconTextureMap.Emplace(GetToolIconName(ToolIdentifier), ToolCDO->ToolIconTexture)
```

<a id="sym-180177"></a>

## UScriptableToolsEditorMode::RebuildScriptableToolSet::__anon756e6c570402::__anon756e6c570702

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 285 · function

```
UScriptableToolsEditorMode::RebuildScriptableToolSet::__anon756e6c570402::__anon756e6c570702(UClass* ToolClass, UInteractiveToolBuilder* ToolBuilder)
```

Лямбда AST · строки 285–339

```
284 Захват лямбды — [this, &ToolManagerCommands, GetToolIconName]
286 Объявляет — FString ToolIdentifier;
287 Вызывает ToolClass->GetClassPathName().ToString(ToolIdentifier)
288 Вызывает GetToolManager(EToolsContextScope::EdMode)->RegisterToolType(ToolIdentifier, ToolBuilder)
291 Объявляет — UScriptableInteractiveTool* ToolCDO = Cast<UScriptableInteractiveTool>(ToolClass->GetDefaultObject());
292 Если (ToolCDO)
294   Объявляет — FString ToolNameString = ToolCDO->ToolName.IsEmpty() ? ToolIdentifier : ToolCDO->ToolName.ToString();
295   Объявляет — const FText ToolLabel = ToolCDO->ToolLongName.IsEmpty() ? FText::FromString(ToolNameString) : ToolCDO->ToolLongName;
296   Объявляет — const FText ToolTooltip = ToolCDO->ToolTooltip.IsEmpty() ? ToolLabel : ToolCDO->ToolTooltip;
297   Объявляет — FSlateIcon ToolIcon;
298   Если (ToolCDO->ToolIconTexture)
300     Объявляет — FName ToolIconName = GetToolIconName(ToolIdentifier);
301     Записывает в ToolIcon значение FSlateIcon(FScriptableToolsEditorModeStyle::Get()->GetStyleSetName(), ToolIconName)
303   Объявляет — TSharedPtr<FUICommandInfo> ToolCommand = ToolManagerCommands.RegisterCommand( FName(ToolIdentifier), ToolLabel, ToolTooltip, ToolIcon, EUserInterfaceActionType::ToggleButton, FInputChord());
311   Если (Toolkit.IsValid())
313     Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
314     Вызывает CommandList->MapAction(ToolCommand, FExecuteAction::CreateLambda([this, ToolClass, ToolIdentifier]() { if (GetToolManager()->CanActivateTool(EToolSide::Mouse, ToolIdentifier)) { if (GetToolManager()->SelectActiveToolType(EToolSide::Mouse, ToolIdentifier)) { GetToolManager()->ActivateTool(EToolSide::Mouse); } else { UE_LOGF(LogTemp, Warning, "FAILED TO SET ACTIVE TOOL TYPE!"); } } }), FCanExecuteAction::CreateLambda([this, ToolClass, ToolIdentifier]() { return GetToolManager()->CanActivateTool(EToolSide::Mouse, ToolIdentifier); }), FIsActionChecked::CreateLambda([this, ToolClass, ToolIdentifier]() { return GetToolManager()->GetActiveToolName(EToolSide::Mouse) == ToolIdentifier; }))
```

<a id="sym-180178"></a>

## UScriptableToolsEditorMode::RebuildScriptableToolSet::__anon756e6c570402::__anon756e6c570702::__anon756e6c570802

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 316 · function

```
UScriptableToolsEditorMode::RebuildScriptableToolSet::__anon756e6c570402::__anon756e6c570702::__anon756e6c570802()
```

Лямбда AST · строки 316–328

```
315 Захват лямбды — [this, ToolClass, ToolIdentifier]
317 Если (GetToolManager()->CanActivateTool(EToolSide::Mouse, ToolIdentifier))
319   Если (GetToolManager()->SelectActiveToolType(EToolSide::Mouse, ToolIdentifier))
321     Вызывает GetToolManager()->ActivateTool(EToolSide::Mouse)
323   Иначе
325     Вызывает UE_LOGF(LogTemp, Warning, "FAILED TO SET ACTIVE TOOL TYPE!")
```

<a id="sym-180179"></a>

## UScriptableToolsEditorMode::RebuildScriptableToolSet::__anon756e6c570402::__anon756e6c570702::__anon756e6c570902

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 330 · function

```
UScriptableToolsEditorMode::RebuildScriptableToolSet::__anon756e6c570402::__anon756e6c570702::__anon756e6c570902()
```

Лямбда AST · строки 330–332

```
329 Захват лямбды — [this, ToolClass, ToolIdentifier]
331 Возвращает GetToolManager()->CanActivateTool(EToolSide::Mouse, ToolIdentifier)
```

<a id="sym-180180"></a>

## UScriptableToolsEditorMode::RebuildScriptableToolSet::__anon756e6c570402::__anon756e6c570702::__anon756e6c570a02

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 334 · function

```
UScriptableToolsEditorMode::RebuildScriptableToolSet::__anon756e6c570402::__anon756e6c570702::__anon756e6c570a02()
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — [this, ToolClass, ToolIdentifier]
335 Возвращает GetToolManager()->GetActiveToolName(EToolSide::Mouse) == ToolIdentifier
```

<a id="sym-180181"></a>

## UScriptableToolsEditorMode::RebuildScriptableToolSet::__anon756e6c570b02

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 371 · function

```
UScriptableToolsEditorMode::RebuildScriptableToolSet::__anon756e6c570b02(TSharedPtr<FStreamableHandle> Handle)
```

Лямбда AST · строки 371–377

```
370 Захват лямбды — [this]
372 Если (Toolkit.IsValid())
374   Объявляет — FScriptableToolsEditorModeToolkit* ModeToolkit = (FScriptableToolsEditorModeToolkit*)Toolkit.Get();
375   Вызывает ModeToolkit->SetAsyncProgress(Handle->GetProgress())
```

<a id="sym-180182"></a>

## UScriptableToolsEditorMode::InitializeModeContexts

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 399 · function

```
void UScriptableToolsEditorMode::InitializeModeContexts()
```

AST · строки 399–445

```
401 Объявляет — UContextObjectStore* ContextStore = GetInteractiveToolsContext()->ToolManager->GetContextObjectStore();
403 Объявляет — auto AddContextObject = [this, ContextStore](UScriptableToolContextObject* Object) { if (ensure(ContextStore->AddContextObject(Object))) { ContextsToShutdown.Add(Object); } ContextsToUpdateOnToolEnd.Add(Object); };
412 Объявляет — UScriptableToolViewportWidgetAPI* ViewportWidgetAPI = NewObject<UScriptableToolViewportWidgetAPI>();
413 Вызывает ViewportWidgetAPI->Initialize( [this](TSharedRef<SWidget> InOverlaidWidget) { if (Toolkit.IsValid() && Toolkit->IsHosted()) { Toolkit->GetToolkitHost()->AddViewportOverlayWidget(InOverlaidWidget); } }, [this](TSharedRef<SWidget> InOverlaidWidget) { if (Toolkit.IsValid() && Toolkit->IsHosted()) { Toolkit->GetToolkitHost()->RemoveViewportOverlayWidget(InOverlaidWidget); } } )
427 Ветка препроцессора — #if WITH_UNREAL_DEVELOPER_TOOLS
428   Записывает в ViewportWidgetAPI->MakeDraggableWidgetFunc значение [](TSharedRef<SWidget> Content) { return SNew(UE::ToolWidgets::SDraggableBoxOverlay) [ Content ]; }
436 Вызывает AddContextObject(ViewportWidgetAPI)
438 Объявляет — UScriptableToolViewportFocusAPI* ViewportFocusAPI = NewObject<UScriptableToolViewportFocusAPI>();
439 Вызывает ViewportFocusAPI->Initialize( [this]() { SetFocusInViewport(); } )
444 Вызывает AddContextObject(ViewportFocusAPI)
```

<a id="sym-180183"></a>

## UScriptableToolsEditorMode::InitializeModeContexts::__anon756e6c570c02

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 404 · function

```
UScriptableToolsEditorMode::InitializeModeContexts::__anon756e6c570c02(UScriptableToolContextObject* Object)
```

Лямбда AST · строки 404–410

```
403 Захват лямбды — [this, ContextStore]
405 Если (ensure(ContextStore->AddContextObject(Object)))
407   Вызывает ContextsToShutdown.Add(Object)
409 Вызывает ContextsToUpdateOnToolEnd.Add(Object)
```

<a id="sym-180184"></a>

## UScriptableToolsEditorMode::InitializeModeContexts::__anon756e6c570d02

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 414 · function

```
UScriptableToolsEditorMode::InitializeModeContexts::__anon756e6c570d02(TSharedRef<SWidget> InOverlaidWidget)
```

Лямбда AST · строки 414–419

```
414 Захват лямбды — [this]
415 Если (Toolkit.IsValid() && Toolkit->IsHosted())
417   Вызывает Toolkit->GetToolkitHost()->AddViewportOverlayWidget(InOverlaidWidget)
```

<a id="sym-180185"></a>

## UScriptableToolsEditorMode::InitializeModeContexts::__anon756e6c570e02

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 420 · function

```
UScriptableToolsEditorMode::InitializeModeContexts::__anon756e6c570e02(TSharedRef<SWidget> InOverlaidWidget)
```

Лямбда AST · строки 420–425

```
420 Захват лямбды — [this]
421 Если (Toolkit.IsValid() && Toolkit->IsHosted())
423   Вызывает Toolkit->GetToolkitHost()->RemoveViewportOverlayWidget(InOverlaidWidget)
```

<a id="sym-180186"></a>

## UScriptableToolsEditorMode::InitializeModeContexts::__anon756e6c570f02

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 429 · function

```
UScriptableToolsEditorMode::InitializeModeContexts::__anon756e6c570f02(TSharedRef<SWidget> Content)
```

Лямбда AST · строки 429–434

```
428 Захват лямбды — []
430 Возвращает SNew(UE::ToolWidgets::SDraggableBoxOverlay) [ Content ]
```

<a id="sym-180187"></a>

## UScriptableToolsEditorMode::InitializeModeContexts::__anon756e6c571002

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 440 · function

```
UScriptableToolsEditorMode::InitializeModeContexts::__anon756e6c571002()
```

Лямбда AST · строки 440–442

```
440 Захват лямбды — [this]
441 Вызывает SetFocusInViewport()
```

<a id="sym-180188"></a>

## UScriptableToolsEditorMode::SetFocusInViewport

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 447 · function

```
void UScriptableToolsEditorMode::SetFocusInViewport()
```

AST · строки 447–484

```
449 Объявляет — FEditorModeTools& ModeManager = GLevelEditorModeTools();
451 Объявляет — const FEditorViewportClient* ViewportClient = ModeManager.GetHoveredViewportClient();
452 Если (!ViewportClient)
454   Записывает в ViewportClient значение ModeManager.GetFocusedViewportClient()
456 Если (!ViewportClient)
458   Завершает вызов без значения
461 Объявляет — TSharedPtr<SEditorViewport> EditorViewport = ViewportClient->GetEditorViewportWidget();
462 Если (!EditorViewport)
464   Завершает вызов без значения
467 Объявляет — TSharedPtr<FSceneViewport> SceneViewport = EditorViewport->GetSceneViewport();
468 Если (!SceneViewport)
470   Завершает вызов без значения
474 Если (const TSharedPtr<SViewport> ViewportWidget = SceneViewport->GetViewportWidget().Pin())
476   Если (TSharedPtr<SWidget> ViewportContents = ViewportWidget->GetContent())
478     Вызывает FSlateApplication::Get().ForEachUser([&ViewportContents](FSlateUser& User) { User.SetFocus(ViewportContents.ToSharedRef()); })
```

<a id="sym-180189"></a>

## UScriptableToolsEditorMode::SetFocusInViewport::__anon756e6c571102

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 479 · function

```
UScriptableToolsEditorMode::SetFocusInViewport::__anon756e6c571102(FSlateUser& User)
```

Лямбда AST · строки 479–481

```
478 Захват лямбды — [&ViewportContents]
480 Вызывает User.SetFocus(ViewportContents.ToSharedRef())
```

<a id="sym-180190"></a>

## UScriptableToolsEditorMode::OnBlueprintPreCompile

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 486 · function

```
void UScriptableToolsEditorMode::OnBlueprintPreCompile(UBlueprint * Blueprint)
```

AST · строки 486–513

```
488 Если (!Blueprint)
490   Завершает вызов без значения
493 Если (Blueprint->GeneratedClass)
495   Если (UInteractiveTool* ActiveTool = GetToolManager()->GetActiveTool(EToolSide::Left))
497     Если (ActiveTool->IsA(Blueprint->GeneratedClass))
499       Вызывает GetToolManager()->DeactivateTool(EToolSide::Left, EToolShutdownType::Cancel)
508 Объявляет — const UClass* NativeParentClass = FBlueprintEditorUtils::FindFirstNativeClass(Blueprint->ParentClass);
509 Если (NativeParentClass->IsChildOf(UScriptableInteractiveTool::StaticClass()))
511   Записывает в bRebuildScriptableToolSetOnTick значение true
```

<a id="sym-180191"></a>

## UScriptableToolsEditorMode::Exit

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 515 · function

```
void UScriptableToolsEditorMode::Exit()
```

AST · строки 515–557

```
517 Объявляет — UScriptableToolsModeCustomizationSettings* ModeSettings = GetMutableDefault<UScriptableToolsModeCustomizationSettings>();
518 Вызывает ModeSettings->OnSettingChanged().RemoveAll(this)
520 Вызывает GEditor->OnBlueprintPreCompile().Remove(BlueprintPreCompileHandle)
523 Если (UInteractiveTool* ActiveTool = GetToolManager()->GetActiveTool(EToolSide::Left))
525   Если (Cast<IInteractiveToolExclusiveToolAPI>(ActiveTool))
527     Вызывает GetToolManager()->DeactivateTool(EToolSide::Left, EToolShutdownType::Cancel)
531 Вызывает UE::Geometry::DeregisterSceneSnappingManager(GetInteractiveToolsContext())
532 Вызывает UE::TransformGizmoUtil::DeregisterTransformGizmoContextObject(GetInteractiveToolsContext())
536 Вызывает UE::TransformGizmoUtil::DeregisterTransformGizmoContextObject(GetInteractiveToolsContext())
539 Вызывает ConfigureRealTimeViewportsOverride(false)
541 Объявляет — UContextObjectStore* ContextStore = GetInteractiveToolsContext()->ToolManager->GetContextObjectStore();
542 Перебор — for (TWeakObjectPtr<UScriptableToolContextObject> Context : ContextsToShutdown)
544   Если (Context.IsValid())
546     Вызывает Context->Shutdown()
547     Вызывает ContextStore->RemoveContextObject(Context.Get())
552 Вызывает ScriptableTools->UnloadAllTools()
553 Записывает в ScriptableTools значение nullptr
556 Вызывает UEdMode::Exit()
```

<a id="sym-180192"></a>

## UScriptableToolsEditorMode::OnToolsContextRender

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 559 · function

```
void UScriptableToolsEditorMode::OnToolsContextRender(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 559–561

```
560 Пустое тело функции.
```

<a id="sym-180193"></a>

## UScriptableToolsEditorMode::ShouldToolStartBeAllowed

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 563 · function

```
bool UScriptableToolsEditorMode::ShouldToolStartBeAllowed(const FString & ToolIdentifier) const
```

AST · строки 563–577

```
565 Если (UInteractiveToolManager* Manager = GetToolManager())
567   Если (UInteractiveTool* Tool = Manager->GetActiveTool(EToolSide::Left))
569     Объявляет — IInteractiveToolExclusiveToolAPI* ExclusiveAPI = Cast<IInteractiveToolExclusiveToolAPI>(Tool);
570     Если (ExclusiveAPI)
572       Возвращает false
576 Возвращает Super::ShouldToolStartBeAllowed(ToolIdentifier)
```

<a id="sym-180194"></a>

## UScriptableToolsEditorMode::CreateToolkit

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 581 · function

```
void UScriptableToolsEditorMode::CreateToolkit()
```

AST · строки 581–584

```
583 Записывает в Toolkit значение MakeShareable(new FScriptableToolsEditorModeToolkit)
```

<a id="sym-180195"></a>

## UScriptableToolsEditorMode::OnToolPostBuild

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 586 · function

```
void UScriptableToolsEditorMode::OnToolPostBuild(UInteractiveToolManager * InToolManager,EToolSide InSide,UInteractiveTool * InBuiltTool,UInteractiveToolBuilder * InToolBuilder,const FToolBuilderState & ToolState)
```

AST · строки 586–594

```
590 Если (UScriptableInteractiveTool* ScriptTool = Cast<UScriptableInteractiveTool>(InBuiltTool))
592   Вызывает ScriptTool->SetTargetWorld(GetInteractiveToolsContext()->GetWorld())
```

<a id="sym-180196"></a>

## UScriptableToolsEditorMode::OnToolStarted

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 596 · function

```
void UScriptableToolsEditorMode::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 596–603

```
602 Вызывает FSlateThrottleManager::Get().DisableThrottle(true)
```

<a id="sym-180197"></a>

## UScriptableToolsEditorMode::OnToolEnded

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 605 · function

```
void UScriptableToolsEditorMode::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 605–617

```
608 Вызывает FSlateThrottleManager::Get().DisableThrottle(false)
610 Перебор — for (TWeakObjectPtr<UScriptableToolContextObject> Context : ContextsToUpdateOnToolEnd)
612   Если (Context.IsValid())
614     Вызывает Context->OnToolEnded(Tool)
```

<a id="sym-180198"></a>

## UScriptableToolsEditorMode::BindCommands

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 619 · function

```
void UScriptableToolsEditorMode::BindCommands()
```

AST · строки 619–689

```
621 Если (!Toolkit.IsValid())
623   Завершает вызов без значения
632 Если (!FScriptableToolsEditorModeManagerCommands::IsRegistered())
634   Вызывает FScriptableToolsEditorModeManagerCommands::Register()
637 Объявляет — const FScriptableToolsEditorModeManagerCommands& ToolManagerCommands = FScriptableToolsEditorModeManagerCommands::Get();
638 Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
640 Вызывает CommandList->MapAction( ToolManagerCommands.AcceptActiveTool, FExecuteAction::CreateLambda([this]() { GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept); }), FCanExecuteAction::CreateLambda([this]() { return GetInteractiveToolsContext()->CanAcceptActiveTool(); }), FGetActionCheckState(), FIsActionButtonVisible::CreateLambda([this]() {return GetInteractiveToolsContext()->ActiveToolHasAccept(); }), EUIActionRepeatMode::RepeatDisabled )
651 Вызывает CommandList->MapAction( ToolManagerCommands.CancelActiveTool, FExecuteAction::CreateLambda([this]() { GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel); }), FCanExecuteAction::CreateLambda([this]() { return GetInteractiveToolsContext()->CanCancelActiveTool(); }), FGetActionCheckState(), FIsActionButtonVisible::CreateLambda([this]() {return GetInteractiveToolsContext()->ActiveToolHasAccept(); }), EUIActionRepeatMode::RepeatDisabled )
660 Вызывает CommandList->MapAction( ToolManagerCommands.CompleteActiveTool, FExecuteAction::CreateLambda([this]() { GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed); }), FCanExecuteAction::CreateLambda([this]() { return GetInteractiveToolsContext()->CanCompleteActiveTool(); }), FGetActionCheckState(), FIsActionButtonVisible::CreateLambda([this]() {return GetInteractiveToolsContext()->CanCompleteActiveTool(); }), EUIActionRepeatMode::RepeatDisabled )
670 Вызывает CommandList->MapAction( ToolManagerCommands.AcceptOrCompleteActiveTool, FExecuteAction::CreateLambda([this]() { AcceptActiveToolActionOrTool(); }), FCanExecuteAction::CreateLambda([this]() { return GetInteractiveToolsContext()->CanAcceptActiveTool() || GetInteractiveToolsContext()->CanCompleteActiveTool(); }), FGetActionCheckState(), FIsActionButtonVisible(), EUIActionRepeatMode::RepeatDisabled)
680 Вызывает CommandList->MapAction( ToolManagerCommands.CancelOrCompleteActiveTool, FExecuteAction::CreateLambda([this]() { CancelActiveToolActionOrTool(); }), FCanExecuteAction::CreateLambda([this]() { return GetInteractiveToolsContext()->CanCompleteActiveTool() || GetInteractiveToolsContext()->CanCancelActiveTool(); }), FGetActionCheckState(), FIsActionButtonVisible(), EUIActionRepeatMode::RepeatDisabled)
```

<a id="sym-180199"></a>

## UScriptableToolsEditorMode::BindCommands::__anon756e6c571202

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 642 · function

```
UScriptableToolsEditorMode::BindCommands::__anon756e6c571202()
```

Лямбда AST · строки 642–644

```
642 Захват лямбды — [this]
643 Вызывает GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept)
```

<a id="sym-180200"></a>

## UScriptableToolsEditorMode::BindCommands::__anon756e6c571302

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 645 · function

```
UScriptableToolsEditorMode::BindCommands::__anon756e6c571302()
```

Лямбда AST · строки 645–645

```
645 Захват лямбды — [this]
645 Возвращает GetInteractiveToolsContext()->CanAcceptActiveTool()
```

<a id="sym-180201"></a>

## UScriptableToolsEditorMode::BindCommands::__anon756e6c571402

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 647 · function

```
UScriptableToolsEditorMode::BindCommands::__anon756e6c571402()
```

Лямбда AST · строки 647–647

```
647 Захват лямбды — [this]
647 Возвращает GetInteractiveToolsContext()->ActiveToolHasAccept()
```

<a id="sym-180202"></a>

## UScriptableToolsEditorMode::BindCommands::__anon756e6c571502

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 653 · function

```
UScriptableToolsEditorMode::BindCommands::__anon756e6c571502()
```

Лямбда AST · строки 653–653

```
653 Захват лямбды — [this]
653 Вызывает GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel)
```

<a id="sym-180203"></a>

## UScriptableToolsEditorMode::BindCommands::__anon756e6c571602

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 654 · function

```
UScriptableToolsEditorMode::BindCommands::__anon756e6c571602()
```

Лямбда AST · строки 654–654

```
654 Захват лямбды — [this]
654 Возвращает GetInteractiveToolsContext()->CanCancelActiveTool()
```

<a id="sym-180204"></a>

## UScriptableToolsEditorMode::BindCommands::__anon756e6c571702

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 656 · function

```
UScriptableToolsEditorMode::BindCommands::__anon756e6c571702()
```

Лямбда AST · строки 656–656

```
656 Захват лямбды — [this]
656 Возвращает GetInteractiveToolsContext()->ActiveToolHasAccept()
```

<a id="sym-180205"></a>

## UScriptableToolsEditorMode::BindCommands::__anon756e6c571802

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 662 · function

```
UScriptableToolsEditorMode::BindCommands::__anon756e6c571802()
```

Лямбда AST · строки 662–662

```
662 Захват лямбды — [this]
662 Вызывает GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed)
```

<a id="sym-180206"></a>

## UScriptableToolsEditorMode::BindCommands::__anon756e6c571902

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 663 · function

```
UScriptableToolsEditorMode::BindCommands::__anon756e6c571902()
```

Лямбда AST · строки 663–663

```
663 Захват лямбды — [this]
663 Возвращает GetInteractiveToolsContext()->CanCompleteActiveTool()
```

<a id="sym-180207"></a>

## UScriptableToolsEditorMode::BindCommands::__anon756e6c571a02

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 665 · function

```
UScriptableToolsEditorMode::BindCommands::__anon756e6c571a02()
```

Лямбда AST · строки 665–665

```
665 Захват лямбды — [this]
665 Возвращает GetInteractiveToolsContext()->CanCompleteActiveTool()
```

<a id="sym-180208"></a>

## UScriptableToolsEditorMode::BindCommands::__anon756e6c571b02

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 672 · function

```
UScriptableToolsEditorMode::BindCommands::__anon756e6c571b02()
```

Лямбда AST · строки 672–672

```
672 Захват лямбды — [this]
672 Вызывает AcceptActiveToolActionOrTool()
```

<a id="sym-180209"></a>

## UScriptableToolsEditorMode::BindCommands::__anon756e6c571c02

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 673 · function

```
UScriptableToolsEditorMode::BindCommands::__anon756e6c571c02()
```

Лямбда AST · строки 673–675

```
673 Захват лямбды — [this]
674 Возвращает GetInteractiveToolsContext()->CanAcceptActiveTool() || GetInteractiveToolsContext()->CanCompleteActiveTool()
```

<a id="sym-180210"></a>

## UScriptableToolsEditorMode::BindCommands::__anon756e6c571d02

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 682 · function

```
UScriptableToolsEditorMode::BindCommands::__anon756e6c571d02()
```

Лямбда AST · строки 682–682

```
682 Захват лямбды — [this]
682 Вызывает CancelActiveToolActionOrTool()
```

<a id="sym-180211"></a>

## UScriptableToolsEditorMode::BindCommands::__anon756e6c571e02

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 683 · function

```
UScriptableToolsEditorMode::BindCommands::__anon756e6c571e02()
```

Лямбда AST · строки 683–685

```
683 Захват лямбды — [this]
684 Возвращает GetInteractiveToolsContext()->CanCompleteActiveTool() || GetInteractiveToolsContext()->CanCancelActiveTool()
```

<a id="sym-180212"></a>

## UScriptableToolsEditorMode::AcceptActiveToolActionOrTool

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 692 · function

```
void UScriptableToolsEditorMode::AcceptActiveToolActionOrTool()
```

AST · строки 692–711

```
695 Если (GetToolManager()->HasAnyActiveTool())
697   Объявляет — UInteractiveTool* Tool = GetToolManager()->GetActiveTool(EToolSide::Mouse);
698   Объявляет — IInteractiveToolNestedAcceptCancelAPI* CancelAPI = Cast<IInteractiveToolNestedAcceptCancelAPI>(Tool);
699   Если (CancelAPI && CancelAPI->SupportsNestedAcceptCommand() && CancelAPI->CanCurrentlyNestedAccept())
701     Объявляет — bool bAccepted = CancelAPI->ExecuteNestedAcceptCommand();
702     Если (bAccepted)
704       Завершает вызов без значения
709 Объявляет — const EToolShutdownType ShutdownType = GetInteractiveToolsContext()->CanAcceptActiveTool() ? EToolShutdownType::Accept : EToolShutdownType::Completed;
710 Вызывает GetInteractiveToolsContext()->EndTool(ShutdownType)
```

<a id="sym-180213"></a>

## UScriptableToolsEditorMode::CancelActiveToolActionOrTool

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 714 · function

```
void UScriptableToolsEditorMode::CancelActiveToolActionOrTool()
```

AST · строки 714–733

```
717 Если (GetToolManager()->HasAnyActiveTool())
719   Объявляет — UInteractiveTool* Tool = GetToolManager()->GetActiveTool(EToolSide::Mouse);
720   Объявляет — IInteractiveToolNestedAcceptCancelAPI* CancelAPI = Cast<IInteractiveToolNestedAcceptCancelAPI>(Tool);
721   Если (CancelAPI && CancelAPI->SupportsNestedCancelCommand() && CancelAPI->CanCurrentlyNestedCancel())
723     Объявляет — bool bCancelled = CancelAPI->ExecuteNestedCancelCommand();
724     Если (bCancelled)
726       Завершает вызов без значения
731 Объявляет — const EToolShutdownType ShutdownType = GetInteractiveToolsContext()->CanCancelActiveTool() ? EToolShutdownType::Cancel : EToolShutdownType::Completed;
732 Вызывает GetInteractiveToolsContext()->EndTool(ShutdownType)
```

<a id="sym-180214"></a>

## UScriptableToolsEditorMode::ComputeBoundingBoxForViewportFocus

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 736 · function

```
bool UScriptableToolsEditorMode::ComputeBoundingBoxForViewportFocus(AActor * Actor,UPrimitiveComponent * PrimitiveComponent,FBox & InOutBox) const
```

AST · строки 736–763

```
738 Объявляет — auto ProcessFocusBoxFunc = [](FBox& FocusBoxInOut) { double MaxDimension = FocusBoxInOut.GetExtent().GetMax(); double ExpandAmount = (MaxDimension > SMALL_NUMBER) ? (MaxDimension * 0.2) : 25; // 25 is a bit arbitrary here... FocusBoxInOut = FocusBoxInOut.ExpandBy(MaxDimension * 0.2); };
746 Если (GetToolManager()->HasAnyActiveTool())
748   Объявляет — UInteractiveTool* Tool = GetToolManager()->GetActiveTool(EToolSide::Mouse);
749   Объявляет — IInteractiveToolCameraFocusAPI* FocusAPI = Cast<IInteractiveToolCameraFocusAPI>(Tool);
750   Если (FocusAPI && FocusAPI->SupportsWorldSpaceFocusBox() )
752     Записывает в InOutBox значение FocusAPI->GetWorldSpaceFocusBox()
753     Если (InOutBox.IsValid)
755       Вызывает ProcessFocusBoxFunc(InOutBox)
756       Возвращает true
762 Возвращает false
```

<a id="sym-180215"></a>

## UScriptableToolsEditorMode::ComputeBoundingBoxForViewportFocus::__anon756e6c571f02

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 739 · function

```
UScriptableToolsEditorMode::ComputeBoundingBoxForViewportFocus::__anon756e6c571f02(FBox& FocusBoxInOut)
```

Лямбда AST · строки 739–743

```
738 Захват лямбды — []
740 Объявляет — double MaxDimension = FocusBoxInOut.GetExtent().GetMax();
741 Объявляет — double ExpandAmount = (MaxDimension > SMALL_NUMBER) ? (MaxDimension * 0.2) : 25;
742 Записывает в FocusBoxInOut значение FocusBoxInOut.ExpandBy(MaxDimension * 0.2)
```

<a id="sym-180216"></a>

## UScriptableToolsEditorMode::GetPivotForOrbit

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 766 · function

```
bool UScriptableToolsEditorMode::GetPivotForOrbit(FVector & OutPivot) const
```

AST · строки 766–774

```
768 Если (GCurrentLevelEditingViewportClient)
770   Записывает в OutPivot значение GCurrentLevelEditingViewportClient->GetViewTransform().GetLookAt()
771   Возвращает true
773 Возвращает false
```

<a id="sym-180217"></a>

## UScriptableToolsEditorMode::ConfigureRealTimeViewportsOverride

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorMode.cpp, строка 778 · function

```
void UScriptableToolsEditorMode::ConfigureRealTimeViewportsOverride(bool bEnable)
```

AST · строки 778–802

```
780 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
781 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
782 Если (LevelEditor.IsValid())
784   Объявляет — TArray<TSharedPtr<SLevelViewport>> Viewports = LevelEditor->GetViewports();
785   Перебор — for (const TSharedPtr<SLevelViewport>& ViewportWindow : Viewports)
787     Если (ViewportWindow.IsValid())
789       Объявляет — FEditorViewportClient& Viewport = ViewportWindow->GetAssetViewportClient();
790       Объявляет — const FText SystemDisplayName = LOCTEXT("RealtimeOverrideMessage_ScriptableToolsMode", "ScriptableTools Mode");
791       Если (bEnable)
793         Вызывает Viewport.AddRealtimeOverride(bEnable, SystemDisplayName)
795       Иначе
797         Вызывает Viewport.RemoveRealtimeOverride(SystemDisplayName, false)
```

<a id="sym-180218"></a>

## FScriptableToolsEditorModeManagerCommands::FScriptableToolsEditorModeManagerCommands

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeManagerCommands.cpp, строка 11 · function

```
FScriptableToolsEditorModeManagerCommands::FScriptableToolsEditorModeManagerCommands()
```

AST · строки 11–19

```
11 Инициализирует — : TCommands<FScriptableToolsEditorModeManagerCommands>( "ScriptableToolsEditorModeToolCommands", // Context name for fast lookup NSLOCTEXT("Contexts", "ScriptableToolsEditorModeToolCommands", "ScriptableTools Mode - Tools"), // Localized context name for displaying NAME_None, // Parent FScriptableToolsEditorModeStyle::Get()->GetStyleSetName() // Icon Style Set )
18 Пустое тело функции.
```

<a id="sym-180219"></a>

## FScriptableToolsEditorModeManagerCommands::FindToolByName

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeManagerCommands.cpp, строка 23 · function

```
TSharedPtr<FUICommandInfo> FScriptableToolsEditorModeManagerCommands::FindToolByName(const FString & Name,bool & bFound) const
```

AST · строки 23–36

```
25 Записывает в bFound значение false
26 Перебор — for (const FStartToolCommand& Command : RegisteredTools)
28   Если (Command.ToolUIName.Equals(Name, ESearchCase::IgnoreCase) || (Command.ToolCommand.IsValid() && Command.ToolCommand->GetLabel().ToString().Equals(Name, ESearchCase::IgnoreCase)))
31     Записывает в bFound значение true
32     Возвращает Command.ToolCommand
35 Возвращает TSharedPtr<FUICommandInfo>()
```

<a id="sym-180220"></a>

## FScriptableToolsEditorModeManagerCommands::NotifyCommandsChanged

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeManagerCommands.cpp, строка 38 · function

```
void FScriptableToolsEditorModeManagerCommands::NotifyCommandsChanged() const
```

AST · строки 38–44

```
40 Если (IsRegistered())
42   Вызывает CommandsChanged.Broadcast(Get())
```

<a id="sym-180221"></a>

## FScriptableToolsEditorModeManagerCommands::RegisterCommand

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeManagerCommands.cpp, строка 46 · function

```
TSharedPtr<FUICommandInfo> FScriptableToolsEditorModeManagerCommands::RegisterCommand(FName InCommandName,const FText & InCommandLabel,const FText & InCommandTooltip,const FSlateIcon & InIcon,const EUserInterfaceActionType InUserInterfaceType,const FInputChord & InDefaultChord)
```

AST · строки 46–67

```
54 Объявляет — const TSharedRef<FBindingContext> SharedThis = AsShared();
55 Объявляет — TSharedPtr<FUICommandInfo> Result;
56 Вызывает FUICommandInfo::MakeCommandInfo( SharedThis, Result, InCommandName, InCommandLabel, InCommandTooltip, InIcon, InUserInterfaceType, InDefaultChord)
65 Вызывает RegisteredTools.Add(FStartToolCommand{ InCommandName.ToString(), Result})
66 Возвращает Result
```

<a id="sym-180222"></a>

## FScriptableToolsEditorModeManagerCommands::RegisterCommands

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeManagerCommands.cpp, строка 69 · function

```
void FScriptableToolsEditorModeManagerCommands::RegisterCommands()
```

AST · строки 69–85

```
72 Операция — #define REGISTER_TOOL_COMMAND(ToolCommandInfo, ToolName, ToolTip) \ UI_COMMAND(ToolCommandInfo, ToolName, ToolTip, EUserInterfaceActionType::ToggleButton, FInputChord()); \ RegisteredTools.Add(FStartToolCommand{ ToolName, ToolCommandInfo });
76 Вызывает UI_COMMAND(AcceptActiveTool, "Accept", "Accept the active tool", EUserInterfaceActionType::Button, FInputChord())
77 Вызывает UI_COMMAND(CancelActiveTool, "Cancel", "Cancel the active tool", EUserInterfaceActionType::Button, FInputChord())
78 Вызывает UI_COMMAND(CompleteActiveTool, "Done", "Complete the active tool", EUserInterfaceActionType::Button, FInputChord())
81 Вызывает UI_COMMAND(AcceptOrCompleteActiveTool, "Accept or Complete", "Accept or complete the active tool", EUserInterfaceActionType::Button, FInputChord(EKeys::Enter))
82 Вызывает UI_COMMAND(CancelOrCompleteActiveTool, "Cancel or Complete", "Cancel or complete the active tool", EUserInterfaceActionType::Button, FInputChord(EKeys::Escape))
84 Операция — #undef REGISTER_TOOL_COMMAND
```

<a id="sym-180223"></a>

## FScriptableToolsEditorModeModule::StartupModule

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeModule.cpp, строка 18 · function

```
void FScriptableToolsEditorModeModule::StartupModule()
```

AST · строки 18–27

```
22 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FScriptableToolsEditorModeModule::OnPostEngineInit)
25 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(PropertyEditorModuleName);
26 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(ScriptableToolGroupSetName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FScriptableToolGroupSetCustomization::MakeInstance))
```

<a id="sym-180224"></a>

## FScriptableToolsEditorModeModule::ShutdownModule

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeModule.cpp, строка 29 · function

```
void FScriptableToolsEditorModeModule::ShutdownModule()
```

AST · строки 29–38

```
31 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
36 Вызывает FScriptableToolsEditorModeManagerCommands::Unregister()
37 Вызывает FScriptableToolsEditorModeStyle::Shutdown()
```

<a id="sym-180225"></a>

## FScriptableToolsEditorModeModule::OnPostEngineInit

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeModule.cpp, строка 40 · function

```
void FScriptableToolsEditorModeModule::OnPostEngineInit()
```

AST · строки 40–44

```
42 Вызывает FScriptableToolsEditorModeStyle::Initialize()
43 Вызывает FScriptableToolsEditorModeManagerCommands::Register()
```

<a id="sym-180226"></a>

## UScriptableToolsModeCustomizationSettings::GetSectionText

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeSettings.cpp, строка 11 · function

```
FText UScriptableToolsModeCustomizationSettings::GetSectionText() const
```

Возвращает результат LOCTEXT с аргументами "ScriptableModeSettingsName", "Scriptable Tools Mode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("ScriptableModeSettingsName", "Scriptable Tools Mode")
```

<a id="sym-180227"></a>

## UScriptableToolsModeCustomizationSettings::GetSectionDescription

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeSettings.cpp, строка 16 · function

```
FText UScriptableToolsModeCustomizationSettings::GetSectionDescription() const
```

Возвращает результат LOCTEXT с аргументами "ScriptableModeSettingsDescription", "Configure the Scriptable Tools Editor Mode plugin". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("ScriptableModeSettingsDescription", "Configure the Scriptable Tools Editor Mode plugin")
```

<a id="sym-180228"></a>

## FScriptableToolsEditorModeStyle::InContent

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeStyle.cpp, строка 20 · function

```
FString FScriptableToolsEditorModeStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 20–24

```
22 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("ScriptableToolsEditorMode"))->GetContentDir();
23 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-180229"></a>

## FScriptableToolsEditorModeStyle::Get

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeStyle.cpp, строка 27 · function

```
TSharedPtr<class ISlateStyle> FScriptableToolsEditorModeStyle::Get()
```

AST · строки 27–27

```
27 Возвращает StyleSet
```

<a id="sym-180230"></a>

## FScriptableToolsEditorModeStyle::GetStyleSetName

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeStyle.cpp, строка 29 · function

```
FName FScriptableToolsEditorModeStyle::GetStyleSetName()
```

AST · строки 29–33

```
31 Объявляет — static FName ScriptableToolsEditorModeStyleName(TEXT("ScriptableToolsEditorModeStyle"));
32 Возвращает ScriptableToolsEditorModeStyleName
```

<a id="sym-180231"></a>

## FScriptableToolsEditorModeStyle::GetBrush

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeStyle.cpp, строка 35 · function

```
const FSlateBrush * FScriptableToolsEditorModeStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier)
```

AST · строки 35–38

```
37 Возвращает Get()->GetBrush(PropertyName, Specifier)
```

<a id="sym-180232"></a>

## FScriptableToolsEditorModeStyle::Initialize

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeStyle.cpp, строка 43 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FScriptableToolsEditorModeStyle::Initialize()
```

AST · строки 43–76

```
46 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
47 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
48 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
49 Объявляет — const FVector2D Icon28x28(28.0f, 28.0f);
50 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
51 Объявляет — const FVector2D Icon120(120.0f, 120.0f);
54 Если (StyleSet.IsValid())
56   Завершает вызов без значения
59 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet(GetStyleSetName()))
60 Вызывает StyleSet->SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Editor/ScriptableToolsEditorMode/Content"))
61 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
63 Объявляет — const FTextBlockStyle& NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
66 Вызывает StyleSet->Set("LevelEditor.ScriptableToolsEditorMode", new IMAGE_PLUGIN_BRUSH("Icons/ScriptableToolsEditorMode_Icon_40x", FVector2D(20.0f, 20.0f)))
68 Вызывает StyleSet->Set("ScriptableToolsEditorModeToolCommands.DefaultToolIcon", new IMAGE_PLUGIN_BRUSH("Icons/Tool_DefaultIcon_40px", Icon20x20))
69 Вызывает StyleSet->Set("ScriptableToolsEditorModeToolCommands.DefaultToolIcon.Small", new IMAGE_PLUGIN_BRUSH("Icons/Tool_DefaultIcon_40px", Icon20x20))
73 Вызывает StyleSet->Set("ToolPalette.MenuIndicator", new IMAGE_PLUGIN_BRUSH_SVG("Icons/chevron-right", Icon20x20, FStyleColors::Foreground))
75 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-180233"></a>

## FScriptableToolsEditorModeStyle::TryRegisterCustomIcon

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeStyle.cpp, строка 79 · function

```
bool FScriptableToolsEditorModeStyle::TryRegisterCustomIcon(FName StyleIdentifier,FString FileNameWithPath,FString ExternalRelativePath)
```

AST · строки 79–123

```
81 Если ( ! ensure(StyleSet.IsValid()) )
83   Возвращает false
86 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
88 Если (ExternalRelativePath.IsEmpty())
90   Записывает в ExternalRelativePath значение FileNameWithPath
93 Если (FPaths::FileExists(FileNameWithPath) == false)
95   Вызывает UE_LOGF(LogTemp, Warning, "Custom ScriptableTool Icon file not found at path %ls (on-disk path is %ls)", *ExternalRelativePath, *FileNameWithPath)
96   Возвращает false
99 Объявляет — FString Extension = FPaths::GetExtension(FileNameWithPath);
100 Если ( !(Extension.Equals("svg", ESearchCase::IgnoreCase) || Extension.Equals("png", ESearchCase::IgnoreCase)) )
102   Вызывает UE_LOGF(LogTemp, Warning, "Custom ScriptableTool Icon at path %ls has unsupported type, must be svg or png", *ExternalRelativePath)
103   Возвращает false
107 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
109 Если (Extension.Equals("svg", ESearchCase::IgnoreCase))
111   Вызывает StyleSet->Set(StyleIdentifier, new FSlateVectorImageBrush(FileNameWithPath, Icon20x20))
114 Иначе
114   Если (Extension.Equals("png", ESearchCase::IgnoreCase))
116     Вызывает StyleSet->Set(StyleIdentifier, new FSlateImageBrush(FileNameWithPath, Icon20x20) )
120 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
122 Возвращает true
```

<a id="sym-180234"></a>

## FScriptableToolsEditorModeStyle::RegisterIconTexture

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeStyle.cpp, строка 125 · function

```
bool FScriptableToolsEditorModeStyle::RegisterIconTexture(FName StyleIdentifier,TObjectPtr<UTexture2D> InTexture)
```

AST · строки 125–134

```
127 Если (!InTexture)
129   Возвращает false
132 Вызывает RegisterIconTextures({{StyleIdentifier, InTexture}})
133 Возвращает true
```

<a id="sym-180235"></a>

## FScriptableToolsEditorModeStyle::RegisterIconTextures

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeStyle.cpp, строка 136 · function

```
void FScriptableToolsEditorModeStyle::RegisterIconTextures(const FIconTextureMap & InIcons)
```

AST · строки 136–157

```
139 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
141 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
142 Перебор — for (const TPair<FName, TObjectPtr<UTexture2D>>& IconData : InIcons)
144   Если (IconData.Value)
146     Если (FSlateBrush** OldBrush = IconTextureBrushes.Find(IconData.Key))
148       Операция — delete *OldBrush
150     Объявляет — FSlateBrush* NewBrush = new FSlateImageBrush(static_cast<UObject*>(IconData.Value), Icon20x20);
151     Вызывает IconTextureBrushes.Add(IconData.Key, NewBrush)
152     Вызывает StyleSet->Set(IconData.Key, NewBrush)
156 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-180236"></a>

## FScriptableToolsEditorModeStyle::Shutdown

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeStyle.cpp, строка 167 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FScriptableToolsEditorModeStyle::Shutdown()
```

AST · строки 167–181

```
169 Если (StyleSet.IsValid())
171   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
172   Вызывает ensure(StyleSet.IsUnique())
173   Вызывает StyleSet.Reset()
176 Перебор — for (TPair<FName, FSlateBrush*> IconBrush : IconTextureBrushes)
178   Операция — delete IconBrush.Value
180 Вызывает IconTextureBrushes.Reset()
```

<a id="sym-180237"></a>

## SToolPaletteLoadBar::SLATE_BEGIN_ARGS

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 43 · function

```
SToolPaletteLoadBar::SLATE_BEGIN_ARGS(SToolPaletteLoadBar)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-180238"></a>

## SToolPaletteLoadBar::IsVisible

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 50 · function

```
EVisibility SToolPaletteLoadBar::IsVisible() const
```

AST · строки 50–57

```
52 Если (Toolkit)
54   Возвращает Toolkit->AreToolsLoading() ? EVisibility::Visible : EVisibility::Collapsed
56 Возвращает EVisibility::Collapsed
```

<a id="sym-180239"></a>

## SToolPaletteLoadBar::GetPercentLoaded

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 59 · function

```
TOptional<float> SToolPaletteLoadBar::GetPercentLoaded() const
```

AST · строки 59–66

```
61 Если (Toolkit)
63   Возвращает Toolkit->GetToolPercentLoaded()
65 Возвращает TOptional<float>()
```

<a id="sym-180240"></a>

## SToolPaletteLoadBar::Construct

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 70 · function

```
void SToolPaletteLoadBar::Construct(const FArguments & InArgs,FScriptableToolsEditorModeToolkit * ToolkitIn)
```

AST · строки 70–108

```
72 Записывает в Toolkit значение ToolkitIn
74 Операция — ChildSlot [ SNew(SBox) .Visibility(this, &SToolPaletteLoadBar::IsVisible) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.f, 6.f) //.AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("ScriptableToolsLoadingText", "Loading tools...")) ] ] +SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.f, 6.f) //.AutoWidth() [ SNew(SProgressBar) .BorderPadding(FVector2D::ZeroVector) .Percent(this, &SToolPaletteLoadBar::GetPercentLoaded) .FillColorAndOpacity(FSlateColor(FLinearColor(0.0f, 1.0f, 1.0f))) ] ] ] ]
```

<a id="sym-180241"></a>

## SToolPaletteTagPanel::SLATE_BEGIN_ARGS

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 115 · function

```
SToolPaletteTagPanel::SLATE_BEGIN_ARGS(SToolPaletteTagPanel)
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-180242"></a>

## SToolPaletteTagPanel::RefreshData

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 129 · function

```
void SToolPaletteTagPanel::RefreshData(UObject *,FPropertyChangedEvent &)
```

AST · строки 129–135

```
131 Если (TagCombo)
133   Вызывает TagCombo->ForceUpdate()
```

<a id="sym-180243"></a>

## SToolPaletteTagPanel::~SToolPaletteTagPanel

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 139 · function

```
SToolPaletteTagPanel::~SToolPaletteTagPanel()
```

AST · строки 139–143

```
141 Записывает в ModeSettings значение GetMutableDefault<UScriptableToolsModeCustomizationSettings>()
142 Вызывает ModeSettings->OnSettingChanged().Remove(SettingsUpdateHandle)
```

<a id="sym-180244"></a>

## SToolPaletteTagPanel::Construct

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 145 · function

```
void SToolPaletteTagPanel::Construct(const FArguments & InArgs,FScriptableToolsEditorModeToolkit * ToolkitIn)
```

AST · строки 145–338

```
147 Записывает в ModeSettings значение GetMutableDefault<UScriptableToolsModeCustomizationSettings>()
148 Записывает в Toolkit значение ToolkitIn
150 Записывает в SettingsUpdateHandle значение ModeSettings->OnSettingChanged().AddSP(this, &SToolPaletteTagPanel::RefreshData)
152 Операция — ChildSlot [ SAssignNew(ToolMenuButton, SComboButton) .HasDownArrow(false) .CollapseMenuOnParentFocus(false) .MenuPlacement(EMenuPlacement::MenuPlacement_MenuRight) .OnMenuOpenChanged_Lambda([this](bool bOpened) { FSlateThrottleManager::Get().DisableThrottle(bOpened); }) .ButtonContent() [ SNew(SAssetDropTarget) .bSupportsMultiDrop(true) .OnAreAssetsAcceptableForDropWithReason_Lambda([this](TArrayView<FAssetData> InAssets, FText& OutReason) { if (InAssets.Num() > 1) { OutReason = FText(LOCTEXT("ScriptableToolPaletteTagDropWarningPlural", "Assets must be Scriptable Tool Tags.")); } else { OutReason = FText(LOCTEXT("ScriptableToolPaletteTagDropWarning", "Asset must be a Scriptable Tool Tag.")); } for (FAssetData& Asset : InAssets) { UObject* AssetObject = Asset.GetAsset(); if (AssetObject == nullptr) { return false; } if (!AssetObject->IsA(UBlueprint::StaticClass())) { return false; } UBlueprint* BlueprintObject = Cast<UBlueprint>(AssetObject); if (!BlueprintObject->GeneratedClass->IsChildOf(UScriptableToolGroupTag::StaticClass())) { return false; } } return true; }) .OnAssetsDropped_Lambda([this](const FDragDropEvent&, TArrayView<FAssetData> InAssets) { ModeSettings->PreEditChange(UScriptableToolsModeCustomizationSettings::StaticClass()->FindPropertyByName("bRegisterAllTools")); ModeSettings->PreEditChange(UScriptableToolsModeCustomizationSettings::StaticClass()->FindPropertyByName("ToolRegistrationFilters")); for (FAssetData& Asset : InAssets) { UObject* AssetObject = Asset.GetAsset(); UBlueprint* BlueprintObject = Cast<UBlueprint>(AssetObject); UClass* BlueprintClass = BlueprintObject->GetBlueprintClass(); if (BlueprintObject->GeneratedClass->IsChildOf(UScriptableToolGroupTag::StaticClass())) { TSubclassOf<UScriptableToolGroupTag> TagSubclass{ BlueprintObject->GeneratedClass }; FScriptableToolGroupSet::FGroupSet Groups = ModeSettings->ToolRegistrationFilters.GetGroups(); Groups.Add(TagSubclass); ModeSettings->ToolRegistrationFilters.SetGroups(Groups); } } ModeSettings->PostEditChange(); }) [ SNew(SBorder) .Visibility(EVisibility::SelfHitTestInvisible) .Padding(FMargin(0.0f)) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.DropShadow")) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .HeightOverride(30) [ SNew(SBorder) .Padding(0) .BorderImage(FStyleDefaults::GetNoBrush()) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this]() { if(ModeSettings->RegisterAllTools()) { return LOCTEXT("ScriptableToolsAllToolsLabel", "Showing all tools"); } else { TArray<FText> GroupNames; for (UClass* GroupClass : ModeSettings->ToolRegistrationFilters.GetGroups()) { if (GroupClass) { UScriptableToolGroupTag* GroupTag = Cast<UScriptableToolGroupTag>(GroupClass->GetDefaultObject()); if (GroupTag) { GroupNames.Add(FText::FromString(GroupTag->Name)); } } } if (GroupNames.Num() == 0) { return LOCTEXT("ScriptableToolsZeroGroupLabel", "Showing tools from no groups"); } else if (GroupNames.Num() == 1) { return FText::Format(LOCTEXT("ScriptableToolsOneGroupLabel", "Showing tools from {0}"), GroupNames[0]); } else if (GroupNames.Num() == 2) { return FText::Format(LOCTEXT("ScriptableToolsTwoGroupLabel", "Showing tools from {0} and {1}"), GroupNames[0], GroupNames[1]); } else { return FText::Format(LOCTEXT("ScriptableToolsManyGroupLabel", "Showing tools from {0}, {1} and more..."), GroupNames[0], GroupNames[1]); } } }) .ToolTipText(LOCTEXT("ScriptableToolsGroupButtonTooltip", "Select tool groups or drag tool group asset here to filter displayed tools.")) ] ] ] + SHorizontalBox::Slot() .FillWidth(1.0) [ SNew(SBox) .HeightOverride(30) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) [ SNew(SImage) .Image(FScriptableToolsEditorModeStyle::Get()->GetBrush("ToolPalette.MenuIndicator")) ] ] ] ] ] .MenuContent() [ SNew(SBox) .WidthOverride(300) [ SNew(SBorder) .Padding(15) .BorderImage(FStyleDefaults::GetNoBrush()) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0) [ SAssignNew(TagCombo, SScriptableToolGroupSetCombo) .StructPtr(&ModeSettings->ToolRegistrationFilters) .OnChanged_Lambda([this]() { ModeSettings->PostEditChange(); }) ] ] ] ] ] ]
```

<a id="sym-180245"></a>

## SToolPaletteTagPanel::Construct::__anon5e6d4bbd0102

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 159 · function

```
SToolPaletteTagPanel::Construct::__anon5e6d4bbd0102(bool bOpened)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [this]
160 Вызывает FSlateThrottleManager::Get().DisableThrottle(bOpened)
```

<a id="sym-180246"></a>

## SToolPaletteTagPanel::Construct::__anon5e6d4bbd0202

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 167 · function

```
SToolPaletteTagPanel::Construct::__anon5e6d4bbd0202(TArrayView<FAssetData> InAssets, FText& OutReason)
```

Лямбда AST · строки 167–199

```
166 Захват лямбды — [this]
168 Если (InAssets.Num() > 1)
170   Записывает в OutReason значение FText(LOCTEXT("ScriptableToolPaletteTagDropWarningPlural", "Assets must be Scriptable Tool Tags."))
172 Иначе
174   Записывает в OutReason значение FText(LOCTEXT("ScriptableToolPaletteTagDropWarning", "Asset must be a Scriptable Tool Tag."))
177 Перебор — for (FAssetData& Asset : InAssets)
179   Объявляет — UObject* AssetObject = Asset.GetAsset();
181   Если (AssetObject == nullptr)
183     Возвращает false
186   Если (!AssetObject->IsA(UBlueprint::StaticClass()))
188     Возвращает false
191   Объявляет — UBlueprint* BlueprintObject = Cast<UBlueprint>(AssetObject);
193   Если (!BlueprintObject->GeneratedClass->IsChildOf(UScriptableToolGroupTag::StaticClass()))
195     Возвращает false
198 Возвращает true
```

<a id="sym-180247"></a>

## SToolPaletteTagPanel::Construct::__anon5e6d4bbd0302

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 201 · function

```
SToolPaletteTagPanel::Construct::__anon5e6d4bbd0302(const FDragDropEvent&, TArrayView<FAssetData> InAssets)
```

Лямбда AST · строки 201–221

```
200 Захват лямбды — [this]
202 Вызывает ModeSettings->PreEditChange(UScriptableToolsModeCustomizationSettings::StaticClass()->FindPropertyByName("bRegisterAllTools"))
203 Вызывает ModeSettings->PreEditChange(UScriptableToolsModeCustomizationSettings::StaticClass()->FindPropertyByName("ToolRegistrationFilters"))
204 Перебор — for (FAssetData& Asset : InAssets)
206   Объявляет — UObject* AssetObject = Asset.GetAsset();
208   Объявляет — UBlueprint* BlueprintObject = Cast<UBlueprint>(AssetObject);
210   Объявляет — UClass* BlueprintClass = BlueprintObject->GetBlueprintClass();
212   Если (BlueprintObject->GeneratedClass->IsChildOf(UScriptableToolGroupTag::StaticClass()))
214     Объявляет — TSubclassOf<UScriptableToolGroupTag> TagSubclass{ BlueprintObject->GeneratedClass };
215     Объявляет — FScriptableToolGroupSet::FGroupSet Groups = ModeSettings->ToolRegistrationFilters.GetGroups();
216     Вызывает Groups.Add(TagSubclass)
217     Вызывает ModeSettings->ToolRegistrationFilters.SetGroups(Groups)
220 Вызывает ModeSettings->PostEditChange()
```

<a id="sym-180248"></a>

## SToolPaletteTagPanel::Construct::__anon5e6d4bbd0402

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 247 · function

```
SToolPaletteTagPanel::Construct::__anon5e6d4bbd0402()
```

Лямбда AST · строки 247–287

```
247 Захват лямбды — [this]
248 Если (ModeSettings->RegisterAllTools())
250   Возвращает LOCTEXT("ScriptableToolsAllToolsLabel", "Showing all tools")
252 Иначе
255   Объявляет — TArray<FText> GroupNames;
257   Перебор — for (UClass* GroupClass : ModeSettings->ToolRegistrationFilters.GetGroups())
259     Если (GroupClass)
261       Объявляет — UScriptableToolGroupTag* GroupTag = Cast<UScriptableToolGroupTag>(GroupClass->GetDefaultObject());
263       Если (GroupTag)
265         Вызывает GroupNames.Add(FText::FromString(GroupTag->Name))
270   Если (GroupNames.Num() == 0)
272     Возвращает LOCTEXT("ScriptableToolsZeroGroupLabel", "Showing tools from no groups")
274   Иначе
274     Если (GroupNames.Num() == 1)
276       Возвращает FText::Format(LOCTEXT("ScriptableToolsOneGroupLabel", "Showing tools from {0}"), GroupNames[0])
278     Иначе
278       Если (GroupNames.Num() == 2)
280         Возвращает FText::Format(LOCTEXT("ScriptableToolsTwoGroupLabel", "Showing tools from {0} and {1}"), GroupNames[0], GroupNames[1])
282       Иначе
284         Возвращает FText::Format(LOCTEXT("ScriptableToolsManyGroupLabel", "Showing tools from {0}, {1} and more..."), GroupNames[0], GroupNames[1])
```

<a id="sym-180249"></a>

## SToolPaletteTagPanel::Construct::__anon5e6d4bbd0502

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 329 · function

```
SToolPaletteTagPanel::Construct::__anon5e6d4bbd0502()
```

Лямбда AST · строки 329–331

```
329 Захват лямбды — [this]
330 Вызывает ModeSettings->PostEditChange()
```

<a id="sym-180250"></a>

## FScriptableToolsEditorModeToolkit::FScriptableToolsEditorModeToolkit

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 346 · function

```
FScriptableToolsEditorModeToolkit::FScriptableToolsEditorModeToolkit()
```

AST · строки 346–348

```
347 Пустое тело функции.
```

<a id="sym-180251"></a>

## FScriptableToolsEditorModeToolkit::~FScriptableToolsEditorModeToolkit

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 351 · function

```
FScriptableToolsEditorModeToolkit::~FScriptableToolsEditorModeToolkit()
```

AST · строки 351–358

```
353 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->OnToolNotificationMessage.RemoveAll(this)
354 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->OnToolWarningMessage.RemoveAll(this)
356 Объявляет — UScriptableToolsModeCustomizationSettings* ModeSettings = GetMutableDefault<UScriptableToolsModeCustomizationSettings>();
357 Вызывает ModeSettings->OnSettingChanged().Remove(SettingsUpdateHandle)
```

<a id="sym-180252"></a>

## FScriptableToolsEditorModeToolkit::CustomizeModeDetailsViewArgs

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 361 · function

```
void FScriptableToolsEditorModeToolkit::CustomizeModeDetailsViewArgs(FDetailsViewArgs & ArgsInOut)
```

AST · строки 361–364

```
362 Пустое тело функции.
```

<a id="sym-180253"></a>

## FScriptableToolsEditorModeToolkit::RegisterPalettes

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 366 · function

```
void FScriptableToolsEditorModeToolkit::RegisterPalettes()
```

AST · строки 366–389

```
368 Объявляет — UEdMode* ScriptableMode = GetScriptableEditorMode().Get();
370 Записывает в ToolkitSections значение MakeShared<FToolkitSections>()
371 Объявляет — FToolkitBuilderArgs ToolkitBuilderArgs(ScriptableMode->GetModeInfo().ToolbarCustomizationName);
372 Записывает в ToolkitBuilderArgs.ToolkitCommandList значение GetToolkitCommands()
373 Записывает в ToolkitBuilderArgs.ToolkitSections значение ToolkitSections
374 Записывает в ToolkitBuilderArgs.SelectedCategoryTitleVisibility значение EVisibility::Collapsed
376 Записывает в ToolkitBuilderArgs.CategoryReclickBehavior значение FToolkitBuilder::ECategoryReclickBehavior::TreatAsChanged
377 Записывает в ToolkitBuilder значение MakeShared<FToolkitBuilder>(ToolkitBuilderArgs)
378 Вызывает ToolkitBuilder->SetCategoryButtonLabelVisibility(true)
385 Записывает в ActivePaletteChangedHandle значение ToolkitBuilder->OnActivePaletteChanged.AddLambda([this]() { ToolkitBuilder->SetActivePaletteCommandsVisibility(EVisibility::Visible); })
```

<a id="sym-180254"></a>

## FScriptableToolsEditorModeToolkit::RegisterPalettes::__anon5e6d4bbd0602

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 386 · function

```
FScriptableToolsEditorModeToolkit::RegisterPalettes::__anon5e6d4bbd0602()
```

Лямбда AST · строки 386–388

```
385 Захват лямбды — [this]
387 Вызывает ToolkitBuilder->SetActivePaletteCommandsVisibility(EVisibility::Visible)
```

<a id="sym-180255"></a>

## FScriptableToolsEditorModeToolkit::Init

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 391 · function

```
void FScriptableToolsEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

AST · строки 391–592

```
393 Объявляет — const UScriptableToolsModeCustomizationSettings* UISettings = GetDefault<UScriptableToolsModeCustomizationSettings>();
394 Записывает в bUsesToolkitBuilder значение !UISettings->bUseLegacyPalette
401 Объявляет — TSharedPtr<SVerticalBox> ToolkitWidgetVBox = SNew(SVerticalBox);
403 Если ( !bUsesToolkitBuilder )
405   Операция — SAssignNew(ToolkitWidget, SBorder) .HAlign(HAlign_Fill) .Padding(4) [ ToolkitWidgetVBox->AsShared() ]
413 Вызывает FModeToolkit::Init(InitToolkitHost, InOwningMode)
415 Вызывает GetToolkitHost()->OnActiveViewportChanged().AddSP(this, &FScriptableToolsEditorModeToolkit::OnActiveViewportChanged)
417 Записывает в ModeWarningArea значение SNew(STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.15f, 0.15f)))
421 Вызывает ModeWarningArea->SetText(FText::GetEmpty())
422 Вызывает ModeWarningArea->SetVisibility(EVisibility::Collapsed)
424 Записывает в ModeHeaderArea значение SNew(STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 12))
427 Вызывает ModeHeaderArea->SetText(LOCTEXT("SelectToolLabel", "Select a Tool from the Toolbar"))
428 Вызывает ModeHeaderArea->SetJustification(ETextJustify::Center)
431 Записывает в ToolWarningArea значение SNew(STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.15f, 0.15f)))
435 Вызывает ToolWarningArea->SetText(FText::GetEmpty())
437 Записывает в ToolPaletteTagPanel значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .FillWidth(1.f) .Padding(1.f) [ SNew(SToolPaletteTagPanel, this) ]
445 Вызывает ToolPaletteTagPanel->SetVisibility(bShowToolTagFilterBar ? EVisibility::Visible : EVisibility::Collapsed)
448 Записывает в ToolPaletteLoadBar значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .FillWidth(1.f) .Padding(1.f) [ SNew(SToolPaletteLoadBar, this) ]
457 Записывает в ToolPaletteHeader значение SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ ToolPaletteTagPanel->AsShared() ] + SVerticalBox::Slot() .AutoHeight() [ ToolPaletteLoadBar->AsShared() ]
469 Записывает в ToolDetailsHeader значение SNew(SVerticalBox)
471 Если (bUsesToolkitBuilder)
473   Вызывает RegisterPalettes()
475 Иначе
478   Операция — ToolkitWidgetVBox->AddSlot().AutoHeight().HAlign(HAlign_Fill).Padding(5) [ ModeWarningArea->AsShared() ]
482   Операция — ToolkitWidgetVBox->AddSlot().AutoHeight().HAlign(HAlign_Fill).Padding(5) [ ModeHeaderArea->AsShared() ]
486   Операция — ToolkitWidgetVBox->AddSlot().AutoHeight().HAlign(HAlign_Fill).Padding(5) [ ToolWarningArea->AsShared() ]
490   Операция — ToolkitWidgetVBox->AddSlot().HAlign(HAlign_Fill).FillHeight(1.f) [ ModeDetailsView->AsShared() ]
496 Вызывает ClearNotification()
497 Вызывает ClearWarning()
499 Если (HasToolkitBuilder())
501   Записывает в ToolkitSections->ModeWarningArea значение ModeWarningArea
502   Записывает в ToolkitSections->DetailsView значение ModeDetailsView
503   Записывает в ToolkitSections->ToolWarningArea значение ToolWarningArea
504   Записывает в ToolkitSections->Header значение ToolPaletteHeader
505   Записывает в ToolkitSections->ToolHeader значение ToolDetailsHeader
507   Операция — SAssignNew(ToolkitWidget, SBorder) .HAlign(HAlign_Fill) .Padding(0) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ ToolkitBuilder->GenerateWidget()->AsShared() ]
516 Записывает в ActiveToolName значение FText::GetEmpty()
517 Записывает в ActiveToolMessage значение FText::GetEmpty()
519 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->OnToolNotificationMessage.AddSP(this, &FScriptableToolsEditorModeToolkit::PostNotification)
520 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->OnToolWarningMessage.AddSP(this, &FScriptableToolsEditorModeToolkit::PostWarning)
522 Операция — SAssignNew(ViewportOverlayWidget, SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .Padding(FMargin(0.0f, 0.0f, 0.f, 15.f)) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("EditorViewport.OverlayBrush")) .Padding(8.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SImage) .Image_Lambda([this] () { return ActiveToolIcon; }) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(STextBlock) .Text(this, &FScriptableToolsEditorModeToolkit::GetActiveToolDisplayName) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0, 0.f, 2.f, 0.f)) [ SNew(SPrimaryButton) .Text(LOCTEXT("OverlayAccept", "Accept")) .ToolTipText(LOCTEXT("OverlayAcceptTooltip", "Accept/Commit the results of the active Tool [Enter]")) .OnClicked_Lambda([this]() { GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->EndTool(EToolShutdownType::Accept); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanAcceptActiveTool(); }) .Visibility_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed; }) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0, 0.f, 0.f, 0.f)) [ SNew(SButton) .Text(LOCTEXT("OverlayCancel", "Cancel")) .ToolTipText(LOCTEXT("OverlayCancelTooltip", "Cancel the active Tool [Esc]")) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->EndTool(EToolShutdownType::Cancel); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanCancelActiveTool(); }) .Visibility_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed; }) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0, 0.f, 0.f, 0.f)) [ SNew(SPrimaryButton) .Text(LOCTEXT("OverlayComplete", "Complete")) .ToolTipText(LOCTEXT("OverlayCompleteTooltip", "Exit the active Tool [Enter]")) .OnClicked_Lambda([this]() { GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->EndTool(EToolShutdownType::Completed); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanCompleteActiveTool(); }) .Visibility_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->ActiveToolHasAccept() ? EVisibility::Collapsed : EVisibility::Visible; }) ] ] ]
```

<a id="sym-180256"></a>

## FScriptableToolsEditorModeToolkit::Init::__anon5e6d4bbd0702

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 541 · function

```
FScriptableToolsEditorModeToolkit::Init::__anon5e6d4bbd0702()
```

Лямбда AST · строки 541–541

```
541 Захват лямбды — [this]
541 Возвращает ActiveToolIcon
```

<a id="sym-180257"></a>

## FScriptableToolsEditorModeToolkit::Init::__anon5e6d4bbd0802

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 560 · function

```
FScriptableToolsEditorModeToolkit::Init::__anon5e6d4bbd0802()
```

Лямбда AST · строки 560–560

```
560 Захват лямбды — [this]
560 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->EndTool(EToolShutdownType::Accept)
560 Возвращает FReply::Handled()
```

<a id="sym-180258"></a>

## FScriptableToolsEditorModeToolkit::Init::__anon5e6d4bbd0902

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 561 · function

```
FScriptableToolsEditorModeToolkit::Init::__anon5e6d4bbd0902()
```

Лямбда AST · строки 561–561

```
561 Захват лямбды — [this]
561 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanAcceptActiveTool()
```

<a id="sym-180259"></a>

## FScriptableToolsEditorModeToolkit::Init::__anon5e6d4bbd0a02

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 562 · function

```
FScriptableToolsEditorModeToolkit::Init::__anon5e6d4bbd0a02()
```

Лямбда AST · строки 562–562

```
562 Захват лямбды — [this]
562 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-180260"></a>

## FScriptableToolsEditorModeToolkit::Init::__anon5e6d4bbd0b02

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 573 · function

```
FScriptableToolsEditorModeToolkit::Init::__anon5e6d4bbd0b02()
```

Лямбда AST · строки 573–573

```
573 Захват лямбды — [this]
573 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->EndTool(EToolShutdownType::Cancel)
573 Возвращает FReply::Handled()
```

<a id="sym-180261"></a>

## FScriptableToolsEditorModeToolkit::Init::__anon5e6d4bbd0c02

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 574 · function

```
FScriptableToolsEditorModeToolkit::Init::__anon5e6d4bbd0c02()
```

Лямбда AST · строки 574–574

```
574 Захват лямбды — [this]
574 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanCancelActiveTool()
```

<a id="sym-180262"></a>

## FScriptableToolsEditorModeToolkit::Init::__anon5e6d4bbd0d02

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 575 · function

```
FScriptableToolsEditorModeToolkit::Init::__anon5e6d4bbd0d02()
```

Лямбда AST · строки 575–575

```
575 Захват лямбды — [this]
575 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-180263"></a>

## FScriptableToolsEditorModeToolkit::Init::__anon5e6d4bbd0e02

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 585 · function

```
FScriptableToolsEditorModeToolkit::Init::__anon5e6d4bbd0e02()
```

Лямбда AST · строки 585–585

```
585 Захват лямбды — [this]
585 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->EndTool(EToolShutdownType::Completed)
585 Возвращает FReply::Handled()
```

<a id="sym-180264"></a>

## FScriptableToolsEditorModeToolkit::Init::__anon5e6d4bbd0f02

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 586 · function

```
FScriptableToolsEditorModeToolkit::Init::__anon5e6d4bbd0f02()
```

Лямбда AST · строки 586–586

```
586 Захват лямбды — [this]
586 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanCompleteActiveTool()
```

<a id="sym-180265"></a>

## FScriptableToolsEditorModeToolkit::Init::__anon5e6d4bbd1002

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 587 · function

```
FScriptableToolsEditorModeToolkit::Init::__anon5e6d4bbd1002()
```

Лямбда AST · строки 587–587

```
587 Захват лямбды — [this]
587 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->ActiveToolHasAccept() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-180266"></a>

## FScriptableToolsEditorModeToolkit::InitializeAfterModeSetup

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 598 · function

```
void FScriptableToolsEditorModeToolkit::InitializeAfterModeSetup()
```

AST · строки 598–606

```
600 Если (bFirstInitializeAfterModeSetup)
602   Записывает в bFirstInitializeAfterModeSetup значение false
605 Вызывает UpdateActiveToolCategories()
```

<a id="sym-180267"></a>

## FScriptableToolsEditorModeToolkit::UpdateActiveToolCategories

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 610 · function

```
void FScriptableToolsEditorModeToolkit::UpdateActiveToolCategories()
```

AST · строки 610–638

```
613 Вызывает ActiveToolCategories.Reset()
614 Объявляет — UScriptableToolsEditorMode* EditorMode = Cast<UScriptableToolsEditorMode>(GetScriptableEditorMode());
615 Объявляет — UScriptableToolSet* ScriptableTools = EditorMode->GetActiveScriptableTools();
616 Вызывает ScriptableTools->ForEachScriptableTool( [&](UClass* ToolClass, UBaseScriptableToolBuilder* ToolBuilder) { UScriptableInteractiveTool* ToolCDO = Cast<UScriptableInteractiveTool>(ToolClass->GetDefaultObject()); const bool bIsCategoryEmpty = ToolCDO->ToolCategory.IsEmpty(); // For legacy UI, don't process empty categories here. if (!HasToolkitBuilder() && bIsCategoryEmpty) { return; } FName CategoryName = bIsCategoryEmpty ? CustomToolsTabName : FName(ToolCDO->ToolCategory.ToString()); if (ActiveToolCategories.Contains(CategoryName) == false) { ActiveToolCategories.Add(CategoryName, {}); } if (TArray<FScriptableToolData>* CategoryTools = ActiveToolCategories.Find(CategoryName)) { CategoryTools->Add(FScriptableToolData{ToolCDO->ToolCategory, ToolClass, ToolBuilder}); } })
```

<a id="sym-180268"></a>

## FScriptableToolsEditorModeToolkit::UpdateActiveToolCategories::__anon5e6d4bbd1102

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 617 · function

```
FScriptableToolsEditorModeToolkit::UpdateActiveToolCategories::__anon5e6d4bbd1102(UClass* ToolClass, UBaseScriptableToolBuilder* ToolBuilder)
```

Лямбда AST · строки 617–637

```
616 Захват лямбды — [&]
618 Объявляет — UScriptableInteractiveTool* ToolCDO = Cast<UScriptableInteractiveTool>(ToolClass->GetDefaultObject());
619 Объявляет — const bool bIsCategoryEmpty = ToolCDO->ToolCategory.IsEmpty();
622 Если (!HasToolkitBuilder() && bIsCategoryEmpty)
624   Завершает вызов без значения
627 Объявляет — FName CategoryName = bIsCategoryEmpty ? CustomToolsTabName : FName(ToolCDO->ToolCategory.ToString());
628 Если (ActiveToolCategories.Contains(CategoryName) == false)
630   Вызывает ActiveToolCategories.Add(CategoryName, {})
633 Если (TArray<FScriptableToolData>* CategoryTools = ActiveToolCategories.Find(CategoryName))
635   Вызывает CategoryTools->Add(FScriptableToolData{ToolCDO->ToolCategory, ToolClass, ToolBuilder})
```

<a id="sym-180269"></a>

## FScriptableToolsEditorModeToolkit::UpdateActiveToolProperties

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 642 · function

```
void FScriptableToolsEditorModeToolkit::UpdateActiveToolProperties()
```

AST · строки 642–649

```
644 Объявляет — UInteractiveTool* CurTool = GetScriptableEditorMode()->GetToolManager(EToolsContextScope::EdMode)->GetActiveTool(EToolSide::Left);
645 Если (CurTool != nullptr)
647   Вызывает ModeDetailsView->SetObjects(CurTool->GetToolProperties(true))
```

<a id="sym-180270"></a>

## FScriptableToolsEditorModeToolkit::InvalidateCachedDetailPanelState

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 651 · function

```
void FScriptableToolsEditorModeToolkit::InvalidateCachedDetailPanelState(UObject * ChangedObject)
```

Передаёт управление ModeDetailsView->InvalidateCachedState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 651–654

```
653 Вызывает ModeDetailsView->InvalidateCachedState()
```

<a id="sym-180271"></a>

## FScriptableToolsEditorModeToolkit::PostNotification

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 657 · function

```
void FScriptableToolsEditorModeToolkit::PostNotification(const FText & Message)
```

AST · строки 657–668

```
659 Вызывает ClearNotification()
661 Записывает в ActiveToolMessage значение Message
663 Если (ModeUILayer.IsValid())
665   Объявляет — TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
666   Записывает в ActiveToolMessageHandle значение GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->PushStatusBarMessage(ModeUILayerPtr->GetStatusBarName(), ActiveToolMessage)
```

<a id="sym-180272"></a>

## FScriptableToolsEditorModeToolkit::ClearNotification

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 670 · function

```
void FScriptableToolsEditorModeToolkit::ClearNotification()
```

AST · строки 670–680

```
672 Записывает в ActiveToolMessage значение FText::GetEmpty()
674 Если (ModeUILayer.IsValid())
676   Объявляет — TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
677   Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->PopStatusBarMessage(ModeUILayerPtr->GetStatusBarName(), ActiveToolMessageHandle)
679 Вызывает ActiveToolMessageHandle.Reset()
```

<a id="sym-180273"></a>

## FScriptableToolsEditorModeToolkit::PostWarning

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 683 · function

```
void FScriptableToolsEditorModeToolkit::PostWarning(const FText & Message)
```

AST · строки 683–687

```
685 Вызывает ToolWarningArea->SetText(Message)
686 Вызывает ToolWarningArea->SetVisibility(EVisibility::Visible)
```

<a id="sym-180274"></a>

## FScriptableToolsEditorModeToolkit::ClearWarning

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 689 · function

```
void FScriptableToolsEditorModeToolkit::ClearWarning()
```

AST · строки 689–693

```
691 Вызывает ToolWarningArea->SetText(FText())
692 Вызывает ToolWarningArea->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-180275"></a>

## FScriptableToolsEditorModeToolkit::GetToolkitFName

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 697 · function

```
FName FScriptableToolsEditorModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "ScriptableToolsEditorMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 697–700

```
699 Возвращает FName("ScriptableToolsEditorMode")
```

<a id="sym-180276"></a>

## FScriptableToolsEditorModeToolkit::GetBaseToolkitName

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 702 · function

```
FText FScriptableToolsEditorModeToolkit::GetBaseToolkitName() const
```

Возвращает результат NSLOCTEXT с аргументами "ScriptableToolsEditorModeToolkit", "DisplayName", "ScriptableToolsEditorMode Tool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 702–705

```
704 Возвращает NSLOCTEXT("ScriptableToolsEditorModeToolkit", "DisplayName", "ScriptableToolsEditorMode Tool")
```

<a id="sym-180277"></a>

## FScriptableToolsEditorModeToolkit::GetToolPaletteNames

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 707 · function

```
void FScriptableToolsEditorModeToolkit::GetToolPaletteNames(TArray<FName> & PaletteNames) const
```

AST · строки 707–744

```
709 Вызывает PaletteNames.Reset()
710 Объявляет — bool bFoundUncategorized = false;
712 Объявляет — UScriptableToolsEditorMode* EditorMode = Cast<UScriptableToolsEditorMode>(GetScriptableEditorMode());
713 Объявляет — UScriptableToolSet* ScriptableTools = EditorMode->GetActiveScriptableTools();
714 Вызывает ScriptableTools->ForEachScriptableTool( [&](UClass* ToolClass, UBaseScriptableToolBuilder* ToolBuilder) { UScriptableInteractiveTool* ToolCDO = Cast<UScriptableInteractiveTool>(ToolClass->GetDefaultObject()); if (ToolCDO->bShowToolInEditor == false) { return; } if (ToolCDO->ToolCategory.IsEmpty() == false) { FName CategoryName(ToolCDO->ToolCategory.ToString()); if (ActiveToolCategories.Contains(CategoryName)) { PaletteNames.AddUnique(CategoryName); } else { bFoundUncategorized = true; } } else { bFoundUncategorized = true; } })
740 Если ( bFoundUncategorized )
742   Вызывает PaletteNames.Add(CustomToolsTabName)
```

<a id="sym-180278"></a>

## FScriptableToolsEditorModeToolkit::GetToolPaletteNames::__anon5e6d4bbd1202

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 715 · function

```
FScriptableToolsEditorModeToolkit::GetToolPaletteNames::__anon5e6d4bbd1202(UClass* ToolClass, UBaseScriptableToolBuilder* ToolBuilder)
```

Лямбда AST · строки 715–738

```
714 Захват лямбды — [&]
716 Объявляет — UScriptableInteractiveTool* ToolCDO = Cast<UScriptableInteractiveTool>(ToolClass->GetDefaultObject());
717 Если (ToolCDO->bShowToolInEditor == false)
719   Завершает вызов без значения
722 Если (ToolCDO->ToolCategory.IsEmpty() == false)
724   Объявляет — FName CategoryName(ToolCDO->ToolCategory.ToString());
725   Если (ActiveToolCategories.Contains(CategoryName))
727     Вызывает PaletteNames.AddUnique(CategoryName)
729   Иначе
731     Записывает в bFoundUncategorized значение true
734 Иначе
736   Записывает в bFoundUncategorized значение true
```

<a id="sym-180279"></a>

## FScriptableToolsEditorModeToolkit::GetToolPaletteDisplayName

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 747 · function

```
FText FScriptableToolsEditorModeToolkit::GetToolPaletteDisplayName(FName Palette) const
```

Возвращает результат FText::FromName с аргументами Palette. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–750

```
749 Возвращает FText::FromName(Palette)
```

<a id="sym-180280"></a>

## FScriptableToolsEditorModeToolkit::BuildToolPalette

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 752 · function

```
void FScriptableToolsEditorModeToolkit::BuildToolPalette(FName PaletteIndex,class FToolBarBuilder & ToolbarBuilder)
```

AST с фрагментами · строки 752–883

```
754 Если (HasToolkitBuilder())
756   Завершает вызов без значения
759 Объявляет — const FScriptableToolsEditorModeManagerCommands& Commands = FScriptableToolsEditorModeManagerCommands::Get();
761 Объявляет — static TArray<TSharedPtr<FUIAction>> ActionsHack;
763 Объявляет — bool bIsUncategorizedPalette = (PaletteIndex == CustomToolsTabName);
765 Вызывает ActionsHack.Reset()
768 Объявляет — UScriptableToolsEditorMode* EditorMode = Cast<UScriptableToolsEditorMode>(GetScriptableEditorMode());
769 Объявляет — UInteractiveToolManager* ToolManager = EditorMode->GetToolManager();
770 Объявляет — UScriptableToolSet* ScriptableTools = EditorMode->GetActiveScriptableTools();
771 Вызывает ScriptableTools->ForEachScriptableTool([&](UClass* ToolClass, UBaseScriptableToolBuilder* ToolBuilder) { UScriptableInteractiveTool* ToolCDO = Cast<UScriptableInteractiveTool>(ToolClass->GetDefaultObject()); if (ToolCDO->bShowToolInEditor == false) { return; } FName UseCategoryName = ToolCDO->ToolCategory.IsEmpty() ? CustomToolsTabName : FName(ToolCDO->ToolCategory.ToString()); if (ActiveToolCategories.Contains(UseCategoryName) == false) { UseCategoryName = CustomToolsTabName; } if (UseCategoryName != PaletteIndex) { return; } FString ToolIdentifier; ToolClass->GetClassPathName().ToString(ToolIdentifier); TSharedPtr<FUIAction> NewAction = MakeShared<FUIAction>( FExecuteAction::CreateLambda([this, ToolClass, ToolIdentifier, ToolManager]() { UScriptableInteractiveTool* ToolCDO = Cast<UScriptableInteractiveTool>(ToolClass->GetDefaultObject()); if (ToolManager->SelectActiveToolType(EToolSide::Mouse, ToolIdentifier)) { if (ToolManager->CanActivateTool(EToolSide::Mouse, ToolIdentifier)) { bool bLaunched = ToolManager->ActivateTool(EToolSide::Mouse); //ensure(bLaunched); } } else { UE_LOGF(LogTemp, Warning, "FAILED TO SET ACTIVE TOOL TYPE!"); } }), FCanExecuteAction::CreateLambda([this, ToolClass, ToolIdentifier, ToolManager]() { UScriptableInteractiveTool* ToolCDO = Cast<UScriptableInteractiveTool>(ToolClass->GetDefaultObject()); if (ToolManager->SelectActiveToolType(EToolSide::Mouse, ToolIdentifier)) { return ToolManager->CanActivateTool(EToolSide::Mouse, ToolIdentifier); } else { UE_LOGF(LogTemp, Warning, "FAILED TO SET ACTIVE TOOL TYPE!"); return false; } })); ActionsHack.Add(NewAction); FName InExtensionHook = NAME_None; TAttribute<FText> Label = ToolCDO->ToolName.IsEmpty() ? LOCTEXT("EmptyToolName", "Tool") : ToolCDO->ToolName; TAttribute<FText> Tooltip = ToolCDO->ToolTooltip.IsEmpty() ? FText() : ToolCDO->ToolTooltip; // default icon comes with the mode TAttribute<FSlateIcon> Icon = FSlateIcon(FScriptableToolsEditorModeStyle::Get()->GetStyleSetName(), "ScriptableToolsEditorModeToolCommands.DefaultToolIcon"); // if a custom icon is defined, try to find it, this can fail in many ways, in that case // the default icon is kept PRAGMA_DISABLE_DEPRECATION_WARNINGS const FString CustomIconPath = ToolCDO->CustomIconPath; PRAGMA_ENABLE_DEPRECATION_WARNINGS if (CustomIconPath.IsEmpty() == false) { FName ToolIconToken( FString("ScriptableToolsEditorModeToolCommands.") + ToolIdentifier ); // Custom Tool Icons are assumed to reside in the same Content folder as the Plugin/Project that // the Tool Class is defined in, and that the CustomIconPath is a relative path inside that Content folder. // use the class Package path to determine if this it is in a Plugin or directly in the Project, so that // we can get the right ContentDir below. // (Note that a relative ../../../ style path can always be used to redirect to any other file...) FString FullPathName = ToolCDO->GetClass()->GetPathName(); FString PathPart, FilenamePart, ExtensionPart; FPaths::Split(FullPathName, PathPart, FilenamePart, ExtensionPart); FString FullIconPath = CustomIconPath; if (PathPart.StartsWith("/Game")) { FullIconPath = FPaths::ProjectContentDir() / CustomIconPath; } else { TArray<FString> PathParts; PathPart.ParseIntoArray(PathParts, TEXT("/")); if (PathParts.Num() > 0) { FString PluginContentDir = IPluginManager::Get().FindPlugin(PathParts[0])->GetContentDir(); FullIconPath = PluginContentDir / CustomIconPath; } else // something is wrong, fall back to project content dir { FullIconPath = FPaths::ProjectContentDir() / CustomIconPath; } } PRAGMA_DISABLE_DEPRECATION_WARNINGS if (FScriptableToolsEditorModeStyle::TryRegisterCustomIcon(ToolIconToken, FullIconPath, CustomIconPath)) PRAGMA_ENABLE_DEPRECATION_WARNINGS { Icon = FSlateIcon(FScriptableToolsEditorModeStyle::Get()->GetStyleSetName(), ToolIconToken); } } ToolbarBuilder.AddToolBarButton(*NewAction, InExtensionHook, Label, Tooltip, Icon); })
```

<a id="sym-180281"></a>

## FScriptableToolsEditorModeToolkit::BuildToolPalette::__anon5e6d4bbd1302

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 772 · function

```
FScriptableToolsEditorModeToolkit::BuildToolPalette::__anon5e6d4bbd1302(UClass* ToolClass, UBaseScriptableToolBuilder* ToolBuilder)
```

Лямбда AST с фрагментами · строки 772–882

```
771 Захват лямбды — [&]
773 Объявляет — UScriptableInteractiveTool* ToolCDO = Cast<UScriptableInteractiveTool>(ToolClass->GetDefaultObject());
774 Если (ToolCDO->bShowToolInEditor == false)
776   Завершает вызов без значения
779 Объявляет — FName UseCategoryName = ToolCDO->ToolCategory.IsEmpty() ? CustomToolsTabName : FName(ToolCDO->ToolCategory.ToString());
780 Если (ActiveToolCategories.Contains(UseCategoryName) == false)
782   Записывает в UseCategoryName значение CustomToolsTabName
784 Если (UseCategoryName != PaletteIndex)
786   Завершает вызов без значения
790 Объявляет — FString ToolIdentifier;
791 Вызывает ToolClass->GetClassPathName().ToString(ToolIdentifier)
793 Объявляет — TSharedPtr<FUIAction> NewAction = MakeShared<FUIAction>( FExecuteAction::CreateLambda([this, ToolClass, ToolIdentifier, ToolManager]() { UScriptableInteractiveTool* ToolCDO = Cast<UScriptableInteractiveTool>(ToolClass->GetDefaultObject()); if (ToolManager->SelectActiveToolType(EToolSide::Mouse, ToolIdentifier)) { if (ToolManager->CanActivateTool(EToolSide::Mouse, ToolIdentifier)) { bool bLaunched = ToolManager->ActivateTool(EToolSide::Mouse); //ensure(bLaunched); } } else { UE_LOGF(LogTemp, Warning, "FAILED TO SET ACTIVE TOOL TYPE!"); } }), FCanExecuteAction::CreateLambda([this, ToolClass, ToolIdentifier, ToolManager]() { UScriptableInteractiveTool* ToolCDO = Cast<UScriptableInteractiveTool>(ToolClass->GetDefaultObject()); if (ToolManager->SelectActiveToolType(EToolSide::Mouse, ToolIdentifier)) { return ToolManager->CanActivateTool(EToolSide::Mouse, ToolIdentifier); } else { UE_LOGF(LogTemp, Warning, "FAILED TO SET ACTIVE TOOL TYPE!"); return false; } }));
825 Вызывает ActionsHack.Add(NewAction)
827 Объявляет — FName InExtensionHook = NAME_None;
828 Объявляет — TAttribute<FText> Label = ToolCDO->ToolName.IsEmpty() ? LOCTEXT("EmptyToolName", "Tool") : ToolCDO->ToolName;
829 Объявляет — TAttribute<FText> Tooltip = ToolCDO->ToolTooltip.IsEmpty() ? FText() : ToolCDO->ToolTooltip;
832 Объявляет — TAttribute<FSlateIcon> Icon = FSlateIcon(FScriptableToolsEditorModeStyle::Get()->GetStyleSetName(), "ScriptableToolsEditorModeToolCommands.DefaultToolIcon");
836 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FString CustomIconPath = ToolCDO->CustomIconPath;
838 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (CustomIconPath.IsEmpty() == false)
841 Объявляет — FName ToolIconToken( FString("ScriptableToolsEditorModeToolCommands.") + ToolIdentifier );
848 Объявляет — FString FullPathName = ToolCDO->GetClass()->GetPathName();
849 Объявляет — FString PathPart, FilenamePart, ExtensionPart;
850 Вызывает FPaths::Split(FullPathName, PathPart, FilenamePart, ExtensionPart)
852 Объявляет — FString FullIconPath = CustomIconPath;
853 Если (PathPart.StartsWith("/Game"))
855   Записывает в FullIconPath значение FPaths::ProjectContentDir() / CustomIconPath
857 Иначе
859   Объявляет — TArray<FString> PathParts;
860   Вызывает PathPart.ParseIntoArray(PathParts, TEXT("/"))
861   Если (PathParts.Num() > 0)
863     Объявляет — FString PluginContentDir = IPluginManager::Get().FindPlugin(PathParts[0])->GetContentDir();
864     Записывает в FullIconPath значение PluginContentDir / CustomIconPath
866   Иначе
868     Записывает в FullIconPath значение FPaths::ProjectContentDir() / CustomIconPath
872 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
880 Вызывает ToolbarBuilder.AddToolBarButton(*NewAction, InExtensionHook, Label, Tooltip, Icon)
```

<a id="sym-180282"></a>

## FScriptableToolsEditorModeToolkit::BuildToolPalette::__anon5e6d4bbd1302::__anon5e6d4bbd1402

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 795 · function

```
FScriptableToolsEditorModeToolkit::BuildToolPalette::__anon5e6d4bbd1302::__anon5e6d4bbd1402()
```

Лямбда AST · строки 795–810

```
794 Захват лямбды — [this, ToolClass, ToolIdentifier, ToolManager]
796 Объявляет — UScriptableInteractiveTool* ToolCDO = Cast<UScriptableInteractiveTool>(ToolClass->GetDefaultObject());
797 Если (ToolManager->SelectActiveToolType(EToolSide::Mouse, ToolIdentifier))
799   Если (ToolManager->CanActivateTool(EToolSide::Mouse, ToolIdentifier))
801     Объявляет — bool bLaunched = ToolManager->ActivateTool(EToolSide::Mouse);
805 Иначе
807   Вызывает UE_LOGF(LogTemp, Warning, "FAILED TO SET ACTIVE TOOL TYPE!")
```

<a id="sym-180283"></a>

## FScriptableToolsEditorModeToolkit::BuildToolPalette::__anon5e6d4bbd1302::__anon5e6d4bbd1502

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 812 · function

```
FScriptableToolsEditorModeToolkit::BuildToolPalette::__anon5e6d4bbd1302::__anon5e6d4bbd1502()
```

Лямбда AST · строки 812–823

```
811 Захват лямбды — [this, ToolClass, ToolIdentifier, ToolManager]
813 Объявляет — UScriptableInteractiveTool* ToolCDO = Cast<UScriptableInteractiveTool>(ToolClass->GetDefaultObject());
814 Если (ToolManager->SelectActiveToolType(EToolSide::Mouse, ToolIdentifier))
816   Возвращает ToolManager->CanActivateTool(EToolSide::Mouse, ToolIdentifier)
818 Иначе
820   Вызывает UE_LOGF(LogTemp, Warning, "FAILED TO SET ACTIVE TOOL TYPE!")
821   Возвращает false
```

<a id="sym-180284"></a>

## FScriptableToolsEditorModeToolkit::InvokeUI

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 885 · function

```
void FScriptableToolsEditorModeToolkit::InvokeUI()
```

AST · строки 885–894

```
887 Вызывает FModeToolkit::InvokeUI()
893 Вызывает InlineContentHolder->SetContent(GetInlineContent().ToSharedRef())
```

<a id="sym-180285"></a>

## FScriptableToolsEditorModeToolkit::ForceToolPaletteRebuild

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 898 · function

```
void FScriptableToolsEditorModeToolkit::ForceToolPaletteRebuild()
```

AST · строки 898–929

```
900 Вызывает this->UpdateActiveToolCategories()
902 Если (HasToolkitBuilder())
904   Вызывает RebuildModeToolkitBuilderPalettes()
906 Если (ModeUILayer.IsValid() && HasIntegratedToolPalettes() == false)
908   Если (TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin())
910     Объявляет — TSharedPtr<FUICommandList> CommandList;
911     Если (GetScriptableEditorMode().IsValid())
913       Объявляет — UEdMode* ScriptableMode = GetScriptableEditorMode().Get();
914       Записывает в CommandList значение GetToolkitCommands()
915       Вызывает ActiveToolBarRows.Reset()
917       Объявляет — TArray<FName> PaletteNames;
918       Вызывает GetToolPaletteNames(PaletteNames)
919       Перебор — for (const FName& Palette : PaletteNames)
921         Объявляет — TSharedRef<SWidget> PaletteWidget = CreatePaletteWidget(CommandList, ScriptableMode->GetModeInfo().ToolbarCustomizationName, Palette);
922         Вызывает ActiveToolBarRows.Emplace(ScriptableMode->GetID(), Palette, GetToolPaletteDisplayName(Palette), PaletteWidget)
925       Вызывает RebuildModeToolPaletteWidgets()
```

<a id="sym-180286"></a>

## FScriptableToolsEditorModeToolkit::GetActiveToolPaletteNames

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 931 · function

```
void FScriptableToolsEditorModeToolkit::GetActiveToolPaletteNames(TArray<FName> & OutPaletteNames)
```

AST · строки 931–935

```
933 Вызывает UpdateActiveToolCategories()
934 Вызывает GetToolPaletteNames(OutPaletteNames)
```

<a id="sym-180287"></a>

## FScriptableToolsEditorModeToolkit::OnToolPaletteChanged

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 937 · function

```
void FScriptableToolsEditorModeToolkit::OnToolPaletteChanged(FName PaletteName)
```

AST · строки 937–939

```
938 Пустое тело функции.
```

<a id="sym-180288"></a>

## FScriptableToolsEditorModeToolkit::EnableShowRealtimeWarning

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 941 · function

```
void FScriptableToolsEditorModeToolkit::EnableShowRealtimeWarning(bool bEnable)
```

AST · строки 941–948

```
943 Если (bShowRealtimeWarning != bEnable)
945   Записывает в bShowRealtimeWarning значение bEnable
946   Вызывает UpdateShowWarnings()
```

<a id="sym-180289"></a>

## FScriptableToolsEditorModeToolkit::OnToolStarted

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 950 · function

```
void FScriptableToolsEditorModeToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 950–1003

```
952 Вызывает UpdateActiveToolProperties()
954 Объявляет — UInteractiveTool* CurTool = GetScriptableEditorMode()->GetToolManager(EToolsContextScope::EdMode)->GetActiveTool(EToolSide::Left);
955 Вызывает CurTool->OnPropertySetsModified.AddSP(this, &FScriptableToolsEditorModeToolkit::UpdateActiveToolProperties)
956 Вызывает CurTool->OnPropertyModifiedDirectlyByTool.AddSP(this, &FScriptableToolsEditorModeToolkit::InvalidateCachedDetailPanelState)
958 Вызывает ModeHeaderArea->SetVisibility(EVisibility::Collapsed)
960 Записывает в ActiveToolName значение CurTool->GetToolInfo().ToolDisplayName
961 Если (UScriptableInteractiveTool* ScriptableTool = Cast<UScriptableInteractiveTool>(CurTool))
963   Если ( ScriptableTool->ToolLongName.IsEmpty() == false )
965     Записывает в ActiveToolName значение ScriptableTool->ToolLongName
967   Иначе
967     Если ( ScriptableTool->ToolName.IsEmpty() == false )
969       Записывает в ActiveToolName значение ScriptableTool->ToolName
972   Если (HasToolkitBuilder())
974     Объявляет — TSharedRef<SWidget> ActiveToolPanelHeaderWidget = ScriptableTool->GetToolPanelToolHeaderWidget();
975     Вызывает ToolDetailsHeader->ClearChildren()
976     Операция — ToolDetailsHeader->AddSlot() .AutoHeight() [ ActiveToolPanelHeaderWidget ]
984 Если (HasToolkitBuilder())
986   Вызывает ToolkitBuilder->SetActiveToolDisplayName(ActiveToolName)
987   Если (const UScriptableToolsModeCustomizationSettings* Settings = GetDefault<UScriptableToolsModeCustomizationSettings>())
989     Если (Settings->bAlwaysShowToolButtons == false)
991       Вызывает ToolkitBuilder->SetActivePaletteCommandsVisibility(EVisibility::Collapsed)
997 Объявляет — FString ActiveToolIdentifier = GetScriptableEditorMode()->GetToolManager(EToolsContextScope::EdMode)->GetActiveToolName(EToolSide::Left);
998 Вызывает ActiveToolIdentifier.InsertAt(0, ".")
999 Объявляет — FName ActiveToolIconName = ISlateStyle::Join(FScriptableToolsEditorModeManagerCommands::Get().GetContextName(), TCHAR_TO_ANSI(*ActiveToolIdentifier));
1000 Записывает в ActiveToolIcon значение FScriptableToolsEditorModeStyle::Get()->GetOptionalBrush(ActiveToolIconName)
1002 Вызывает GetToolkitHost()->AddViewportOverlayWidget(ViewportOverlayWidget.ToSharedRef())
```

<a id="sym-180290"></a>

## FScriptableToolsEditorModeToolkit::OnToolEnded

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 1005 · function

```
void FScriptableToolsEditorModeToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 1005–1032

```
1007 Если (IsHosted())
1009   Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(ViewportOverlayWidget.ToSharedRef())
1012 Вызывает ModeDetailsView->SetObject(nullptr)
1013 Записывает в ActiveToolName значение FText::GetEmpty()
1014 Если (HasToolkitBuilder())
1016   Вызывает ToolkitBuilder->SetActiveToolDisplayName(FText::GetEmpty())
1017   Вызывает ToolkitBuilder->SetActivePaletteCommandsVisibility(EVisibility::Visible)
1019   Вызывает ToolDetailsHeader->ClearChildren()
1022 Вызывает ModeHeaderArea->SetVisibility(EVisibility::Visible)
1023 Вызывает ModeHeaderArea->SetText(LOCTEXT("SelectToolLabel", "Select a Tool from the Toolbar"))
1024 Вызывает ClearNotification()
1025 Вызывает ClearWarning()
1026 Объявляет — UInteractiveTool* CurTool = GetScriptableEditorMode()->GetToolManager(EToolsContextScope::EdMode)->GetActiveTool(EToolSide::Left);
1027 Если ( CurTool )
1029   Вызывает CurTool->OnPropertySetsModified.RemoveAll(this)
1030   Вызывает CurTool->OnPropertyModifiedDirectlyByTool.RemoveAll(this)
```

<a id="sym-180291"></a>

## FScriptableToolsEditorModeToolkit::OnActiveViewportChanged

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 1034 · function

```
void FScriptableToolsEditorModeToolkit::OnActiveViewportChanged(TSharedPtr<IAssetViewport> OldViewport,TSharedPtr<IAssetViewport> NewViewport)
```

AST · строки 1034–1048

```
1037 Если (!ActiveToolName.IsEmpty())
1040   Если (OldViewport)
1042     Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(ViewportOverlayWidget.ToSharedRef(), OldViewport)
1046   Вызывает GetToolkitHost()->AddViewportOverlayWidget(ViewportOverlayWidget.ToSharedRef(), NewViewport)
```

<a id="sym-180292"></a>

## FScriptableToolsEditorModeToolkit::UpdateShowWarnings

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 1050 · function

```
void FScriptableToolsEditorModeToolkit::UpdateShowWarnings()
```

AST · строки 1050–1066

```
1052 Если (bShowRealtimeWarning )
1054   Если (ModeWarningArea->GetVisibility() == EVisibility::Collapsed)
1056     Вызывает ModeWarningArea->SetText(LOCTEXT("ScriptableToolsModeToolkitRealtimeWarning", "Realtime Mode is required for Scriptable Tools to work correctly. Please enable Realtime Mode in the Viewport Options or with the Ctrl+r hotkey."))
1057     Вызывает ModeWarningArea->SetVisibility(EVisibility::Visible)
1060 Иначе
1062   Вызывает ModeWarningArea->SetText(FText())
1063   Вызывает ModeWarningArea->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-180293"></a>

## FScriptableToolsEditorModeToolkit::RebuildModeToolBar

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 1068 · function

```
void FScriptableToolsEditorModeToolkit::RebuildModeToolBar()
```

AST · строки 1068–1124

```
1070 Объявляет — TSharedPtr<SDockTab> ToolbarTabPtr = ModeToolbarTab.Pin();
1071 Если (ToolbarTabPtr && HasToolkitBuilder())
1073   Вызывает ToolbarTabPtr->SetParentDockTabStackTabWellHidden(true)
1077 Объявляет — TSharedPtr<SVerticalBox> ModeToolbarBoxPinned = ModeToolbarBox.Pin();
1078 Если (ModeToolbarTab.IsValid() && ModeToolbarBoxPinned)
1080   Вызывает ModeToolbarBoxPinned->ClearChildren()
1081   Объявляет — bool bExclusivePalettes = true;
1082   Записывает в ToolBoxVBox значение SNew(SVerticalBox)
1084   Вызывает RebuildModeToolPaletteWidgets()
1086   Операция — ModeToolbarBoxPinned->AddSlot() .AutoHeight() .Padding(1.f) [ SAssignNew(ToolPaletteTagPanel, SBox) [ SNew(SToolPaletteTagPanel, this) ] ]
1095   Вызывает ToolPaletteTagPanel->SetVisibility(bShowToolTagFilterBar ? EVisibility::Visible : EVisibility::Collapsed)
1098   Операция — ModeToolbarBoxPinned->AddSlot() .AutoHeight() .Padding(1.f) [ SNew(SBox) [ SNew(SToolPaletteLoadBar, this) ] ]
1108   Операция — ModeToolbarBoxPinned->AddSlot() [ SNew(SScrollBox) .Visibility_Lambda([this]() { return AreToolsLoading() ? EVisibility::Collapsed : EVisibility::Visible; }) + SScrollBox::Slot() [ ToolBoxVBox.ToSharedRef() ] ]
```

<a id="sym-180294"></a>

## FScriptableToolsEditorModeToolkit::RebuildModeToolBar::__anon5e6d4bbd1602

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 1112 · function

```
FScriptableToolsEditorModeToolkit::RebuildModeToolBar::__anon5e6d4bbd1602()
```

Лямбда AST · строки 1112–1114

```
1111 Захват лямбды — [this]
1113 Возвращает AreToolsLoading() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-180295"></a>

## FScriptableToolsEditorModeToolkit::StartAsyncToolLoading

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 1126 · function

```
void FScriptableToolsEditorModeToolkit::StartAsyncToolLoading()
```

AST · строки 1126–1130

```
1128 Записывает в bAsyncLoadInProgress значение true
1129 Записывает в AsyncLoadProgress значение 0.0
```

<a id="sym-180296"></a>

## FScriptableToolsEditorModeToolkit::SetAsyncProgress

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 1132 · function

```
void FScriptableToolsEditorModeToolkit::SetAsyncProgress(float PercentLoaded)
```

AST · строки 1132–1136

```
1134 Вызывает ensure(bAsyncLoadInProgress == true)
1135 Записывает в AsyncLoadProgress значение PercentLoaded
```

<a id="sym-180297"></a>

## FScriptableToolsEditorModeToolkit::EndAsyncToolLoading

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 1138 · function

```
void FScriptableToolsEditorModeToolkit::EndAsyncToolLoading()
```

AST · строки 1138–1143

```
1140 Вызывает ensure(bAsyncLoadInProgress == true)
1141 Записывает в bAsyncLoadInProgress значение false
1142 Записывает в AsyncLoadProgress значение 1.0
```

<a id="sym-180298"></a>

## FScriptableToolsEditorModeToolkit::AreToolsLoading

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 1145 · function

```
bool FScriptableToolsEditorModeToolkit::AreToolsLoading() const
```

AST · строки 1145–1148

```
1147 Возвращает bAsyncLoadInProgress
```

<a id="sym-180299"></a>

## FScriptableToolsEditorModeToolkit::GetToolPercentLoaded

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 1150 · function

```
TOptional<float> FScriptableToolsEditorModeToolkit::GetToolPercentLoaded() const
```

AST · строки 1150–1157

```
1152 Если (bAsyncLoadInProgress)
1154   Возвращает TOptional<float>(AsyncLoadProgress)
1156 Возвращает TOptional<float>()
```

<a id="sym-180300"></a>

## FScriptableToolsEditorModeToolkit::ShouldShowModeToolbar

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 1159 · function

```
bool FScriptableToolsEditorModeToolkit::ShouldShowModeToolbar() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1159–1163

```
1162 Возвращает true
```

<a id="sym-180301"></a>

## FScriptableToolsEditorModeToolkit::SetShowToolTagFilterBar

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 1165 · function

```
void FScriptableToolsEditorModeToolkit::SetShowToolTagFilterBar(bool bShowToolTagFilterBarIn)
```

AST · строки 1165–1172

```
1167 Записывает в bShowToolTagFilterBar значение bShowToolTagFilterBarIn
1168 Если (ToolPaletteTagPanel)
1170   Вызывает ToolPaletteTagPanel->SetVisibility(bShowToolTagFilterBar ? EVisibility::Visible : EVisibility::Collapsed)
```

<a id="sym-180302"></a>

## FScriptableToolsEditorModeToolkit::RebuildModeToolPaletteWidgets

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 1174 · function

```
void FScriptableToolsEditorModeToolkit::RebuildModeToolPaletteWidgets()
```

AST · строки 1174–1212

```
1176 Если (ToolBoxVBox)
1178   Вызывает ToolBoxVBox->ClearChildren()
1180   Объявляет — int32 PaletteCount = ActiveToolBarRows.Num();
1181   Если (PaletteCount > 0)
1183     Цикл — for (int32 RowIdx = 0; RowIdx < PaletteCount; ++RowIdx)
1185       Объявляет — const FEdModeToolbarRow& Row = ActiveToolBarRows[RowIdx];
1186       Если (ensure(Row.ToolbarWidget.IsValid()))
1188         Объявляет — TSharedRef<SWidget> PaletteWidget = Row.ToolbarWidget.ToSharedRef();
1190         Операция — ToolBoxVBox->AddSlot() .AutoHeight() .Padding(FMargin(2.0, 2.0)) [ SNew(SExpandableArea) .AreaTitle(Row.DisplayName) .AreaTitleFont(FAppStyle::Get().GetFontStyle("NormalFont")) .BorderImage(FAppStyle::Get().GetBrush("PaletteToolbar.ExpandableAreaHeader")) .BodyBorderImage(FAppStyle::Get().GetBrush("PaletteToolbar.ExpandableAreaBody")) .HeaderPadding(FMargin(4.f)) .Padding(FMargin(4.0, 0.0)) .BodyContent() [ PaletteWidget ] ]
```

<a id="sym-180303"></a>

## FScriptableToolsEditorModeToolkit::RebuildModeToolkitBuilderPalettes

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 1214 · function

```
void FScriptableToolsEditorModeToolkit::RebuildModeToolkitBuilderPalettes()
```

AST · строки 1214–1273

```
1216 Вызывает ToolkitBuilder->InitializeCategoryToolbar(true)
1218 Объявляет — const FScriptableToolsEditorModeManagerCommands& Commands = FScriptableToolsEditorModeManagerCommands::Get();
1219 Объявляет — const TSharedPtr<FUICommandList> CommandList = GetToolkitCommands();
1220 Объявляет — TMap<FName, TArray<TSharedPtr<FUICommandInfo>>> CommandLists = OwningEditorMode->GetModeCommands();
1222 Объявляет — TSharedPtr<FUICommandInfo> ActivePaletteOnLoad;
1223 Объявляет — TArray<FName> PaletteNames;
1224 Вызывает GetToolPaletteNames(PaletteNames)
1225 Объявляет — const int PaletteCount = PaletteNames.Num();
1226 Цикл — for (int32 PaletteId = 0; PaletteId < PaletteCount; ++PaletteId)
1228   Объявляет — const FName PaletteName = PaletteNames[PaletteId];
1229   Если (const TArray<FScriptableToolData>* PaletteTools = ActiveToolCategories.Find(PaletteName))
1231     Объявляет — TArray<TSharedPtr<FUICommandInfo>> PaletteCommandList;
1232     Перебор — for (const FScriptableToolData& Tool : *PaletteTools)
1234       Объявляет — UScriptableInteractiveTool* ToolCDO = Cast<UScriptableInteractiveTool>(Tool.ToolClass->GetDefaultObject());
1235       Если (!ToolCDO)
1237         Переходит к следующей итерации — continue;
1240       Объявляет — bool bFoundToolCommand = false;
1241       Объявляет — FString ToolIdentifier;
1242       Вызывает Tool.ToolClass->GetClassPathName().ToString(ToolIdentifier)
1243       Объявляет — TSharedPtr<FUICommandInfo> ToolCommand = Commands.FindToolByName(ToolIdentifier, bFoundToolCommand);
1244       Если (bFoundToolCommand)
1246         Вызывает PaletteCommandList.Add(ToolCommand)
1250     Вызывает Algo::SortBy(PaletteCommandList, [](const TSharedPtr<FUICommandInfo>& Data) { return Data->GetCommandName().ToString(); })
1255     Объявляет — bool bFoundLoadPaletteCommand = false;
1256     Объявляет — const FString LoadPaletteName = "LoadPalette" + PaletteName.ToString();
1257     Объявляет — TSharedPtr<FUICommandInfo> LoadPaletteCommand = Commands.FindToolByName(LoadPaletteName, bFoundLoadPaletteCommand);
1258     Записывает в ActivePaletteOnLoad значение LoadPaletteCommand
1259     Вызывает ensure(bFoundLoadPaletteCommand)
1260     Вызывает ToolkitBuilder->AddPalette( MakeShareable( new FToolPalette(LoadPaletteCommand.ToSharedRef(), PaletteCommandList)) )
1265 Если (ActivePaletteOnLoad)
1267   Вызывает ToolkitBuilder->SetActivePaletteOnLoad(ActivePaletteOnLoad.Get())
1271 Вызывает ToolkitBuilder->SetCategoryToolbarVisibility(PaletteCount > 1 ? EVisibility::Visible : EVisibility::Collapsed)
1272 Вызывает ToolkitBuilder->RefreshCategoryToolbarWidget(true)
```

<a id="sym-180304"></a>

## FScriptableToolsEditorModeToolkit::RebuildModeToolkitBuilderPalettes::__anon5e6d4bbd1702

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/ScriptableToolsEditorModeToolkit.cpp, строка 1251 · function

```
FScriptableToolsEditorModeToolkit::RebuildModeToolkitBuilderPalettes::__anon5e6d4bbd1702(const TSharedPtr<FUICommandInfo>& Data)
```

Лямбда AST · строки 1251–1253

```
1250 Захват лямбды — []
1252 Возвращает Data->GetCommandName().ToString()
```

<a id="sym-180305"></a>

## UEditableScriptableToolGroupSet::UEditableScriptableToolGroupSet

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/Tags/EditableScriptableToolGroupSet.cpp, строка 7 · function

```
UEditableScriptableToolGroupSet::UEditableScriptableToolGroupSet()
```

AST · строки 7–14

```
8 Инициализирует — : GroupsProperty(nullptr)
10 Если (!IsTemplate())
12   Записывает в GroupsProperty значение FindFProperty<FProperty>(GetClass(), TEXT("GroupSet"))
```

<a id="sym-180306"></a>

## UEditableScriptableToolGroupSet::SetGroups

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/Tags/EditableScriptableToolGroupSet.cpp, строка 16 · function

```
void UEditableScriptableToolGroupSet::SetGroups(const FScriptableToolGroupSet::FGroupSet & InGroups)
```

Передаёт управление GroupSet.SetGroups с аргументами InGroups. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает GroupSet.SetGroups(InGroups)
```

<a id="sym-180307"></a>

## UEditableScriptableToolGroupSet::GetGroups

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/Tags/EditableScriptableToolGroupSet.cpp, строка 21 · function

```
FScriptableToolGroupSet::FGroupSet & UEditableScriptableToolGroupSet::GetGroups()
```

Возвращает результат GroupSet.GetGroups без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 21–24

```
23 Возвращает GroupSet.GetGroups()
```

<a id="sym-180308"></a>

## UEditableScriptableToolGroupSet::GetGroupSetExportText

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/Tags/EditableScriptableToolGroupSet.cpp, строка 26 · function

```
FString UEditableScriptableToolGroupSet::GetGroupSetExportText()
```

AST · строки 26–36

```
28 Вызывает GroupsPropertyAsString.Reset()
30 Если (GroupsProperty)
32   Вызывает GroupsProperty->ExportTextItem_Direct(GroupsPropertyAsString, &GroupSet, &GroupSet, this, 0)
35 Возвращает GroupsPropertyAsString
```

<a id="sym-180309"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetCombo.cpp, строка 24 · function

```
SLATE_IMPLEMENT_WIDGET(SScriptableToolGroupSetCombo)
```

Границы Ctags · строки 24–28

```
26 Пустое тело функции.
```

<a id="sym-180310"></a>

## SScriptableToolGroupSetCombo::Construct

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetCombo.cpp, строка 30 · function

```
void SScriptableToolGroupSetCombo::Construct(const FArguments & InArgs)
```

AST · строки 30–124

```
32 Записывает в StructPropertyHandle значение InArgs._StructPropertyHandle
33 Записывает в StructPtr значение InArgs._StructPtr
34 Записывает в OnChanged значение InArgs._OnChanged
36 Вызывает HelperGroupSet.Reset(NewObject<UEditableScriptableToolGroupSet>(GetTransientPackage(), NAME_None, RF_Transient))
38 Если (StructPropertyHandle.IsValid() && StructPropertyHandle->IsValidHandle() && !StructPtr)
40   Вызывает StructPropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &SScriptableToolGroupSetCombo::RefreshListView))
43 Вызывает RefreshListView()
45 Объявляет — TWeakPtr<SScriptableToolGroupSetCombo> WeakSelf = StaticCastWeakPtr<SScriptableToolGroupSetCombo>(AsWeak());
47 Записывает в ActiveGroupTagsListView значение SNew(SListView<UClass*>) .ListItemsSource(&ActiveGroupTags) .SelectionMode(ESelectionMode::None) .ListViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("SimpleListView")) .OnGenerateRow(this, &SScriptableToolGroupSetCombo::OnGenerateRow) .Visibility_Lambda([WeakSelf]() { if (const TSharedPtr<SScriptableToolGroupSetCombo> Self = WeakSelf.Pin()) { return Self->ActiveGroupTags.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; })
61 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Top) [ SAssignNew(ComboButton, SComboButton) .HasDownArrow(true) .VAlign(VAlign_Top) .ContentPadding(0) .OnGetMenuContent(this, &SScriptableToolGroupSetCombo::OnGetMenuContent) .CollapseMenuOnParentFocus(true) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Top) [ SNew(SHorizontalBox) // Group Tag List + SHorizontalBox::Slot() .VAlign(VAlign_Top) .FillWidth(1) [ ActiveGroupTagsListView.ToSharedRef() ] // Empty indicator + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1) .Padding(FMargin(4, 2)) [ SNew(SBox) .HeightOverride(SScriptableToolGroupTagChip::ChipHeight) .VAlign(VAlign_Center) .Padding(0, 0, 8, 0) .Visibility_Lambda([WeakSelf]() { if (const TSharedPtr<SScriptableToolGroupSetCombo> Self = WeakSelf.Pin()) { return Self->ActiveGroupTags.Num() > 0 ? EVisibility::Collapsed : EVisibility::Visible; } return EVisibility::Collapsed; }) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("ScriptableToolGroupSetCombo_Empty", "Select Tool Groups...")) .ToolTipText(LOCTEXT("ScriptableToolGroupSetCombo_EmptyTooltip", "No Tool Groups selected. Use dropdown to load tools into mode palette.")) ] ] ] ] ] ]
```

<a id="sym-180311"></a>

## SScriptableToolGroupSetCombo::Construct::__anon41efd6610102

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetCombo.cpp, строка 53 · function

```
SScriptableToolGroupSetCombo::Construct::__anon41efd6610102()
```

Лямбда AST · строки 53–59

```
52 Захват лямбды — [WeakSelf]
54 Если (const TSharedPtr<SScriptableToolGroupSetCombo> Self = WeakSelf.Pin())
56   Возвращает Self->ActiveGroupTags.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed
58 Возвращает EVisibility::Collapsed
```

<a id="sym-180312"></a>

## SScriptableToolGroupSetCombo::Construct::__anon41efd6610202

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetCombo.cpp, строка 104 · function

```
SScriptableToolGroupSetCombo::Construct::__anon41efd6610202()
```

Лямбда AST · строки 104–110

```
103 Захват лямбды — [WeakSelf]
105 Если (const TSharedPtr<SScriptableToolGroupSetCombo> Self = WeakSelf.Pin())
107   Возвращает Self->ActiveGroupTags.Num() > 0 ? EVisibility::Collapsed : EVisibility::Visible
109 Возвращает EVisibility::Collapsed
```

<a id="sym-180313"></a>

## SScriptableToolGroupSetCombo::OnGenerateRow

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetCombo.cpp, строка 126 · function

```
TSharedRef<ITableRow> SScriptableToolGroupSetCombo::OnGenerateRow(UClass * InGroup,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 126–143

```
128 Возвращает SNew(STableRow<UClass*>, OwnerTable) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SimpleTableView.Row")) .Padding(FMargin(0, 2)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0) [ SNew(SScriptableToolGroupTagChip) .TagClass(InGroup) .Text(FText::FromString(Cast<UScriptableToolGroupTag>(InGroup->GetDefaultObject())->Name)) .ToolTipText(FText::FromString(InGroup->GetClassPathName().ToString())) .OnClearPressed(this, &SScriptableToolGroupSetCombo::OnClearTagClicked, InGroup) ] ]
```

<a id="sym-180314"></a>

## SScriptableToolGroupSetCombo::OnGetMenuContent

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetCombo.cpp, строка 145 · function

```
TSharedRef<SWidget> SScriptableToolGroupSetCombo::OnGetMenuContent()
```

AST · строки 145–157

```
147 Записывает в TagPicker значение SNew(SScriptableToolGroupSetPicker) .StructPropertyHandle(StructPropertyHandle) .StructPtr(StructPtr) .OnChanged_Lambda([this]() { OnChanged.ExecuteIfBound(); })
154 Вызывает ComboButton->SetMenuContentWidgetToFocus(TagPicker)
156 Возвращает TagPicker.ToSharedRef()
```

<a id="sym-180315"></a>

## SScriptableToolGroupSetCombo::OnGetMenuContent::__anon41efd6610302

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetCombo.cpp, строка 150 · function

```
SScriptableToolGroupSetCombo::OnGetMenuContent::__anon41efd6610302()
```

Лямбда AST · строки 150–152

```
150 Захват лямбды — [this]
151 Вызывает OnChanged.ExecuteIfBound()
```

<a id="sym-180316"></a>

## SScriptableToolGroupSetCombo::OnClearTagClicked

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetCombo.cpp, строка 159 · function

```
FReply SScriptableToolGroupSetCombo::OnClearTagClicked(UClass * InGroup)
```

AST · строки 159–178

```
161 Вызывает HelperGroupSet->GetGroups().Remove(TSubclassOf<UScriptableToolGroupTag>(InGroup))
163 Если (StructPropertyHandle.IsValid() && StructPropertyHandle->IsValidHandle() && !StructPtr)
166   Объявляет — const FString OutString = HelperGroupSet->GetGroupSetExportText();
167   Вызывает StructPropertyHandle->SetValueFromFormattedString(OutString)
169 Иначе
169   Если (StructPtr)
171     Вызывает StructPtr->SetGroups(HelperGroupSet->GetGroups())
174 Вызывает OnChanged.ExecuteIfBound()
175 Вызывает RefreshListView()
177 Возвращает FReply::Handled()
```

<a id="sym-180317"></a>

## SScriptableToolGroupSetCombo::Tick

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetCombo.cpp, строка 180 · function

```
void SScriptableToolGroupSetCombo::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 180–186

```
182 Если (!IsEnabled() && ComboButton->IsOpen())
184   Вызывает ComboButton->SetIsOpen(false)
```

<a id="sym-180318"></a>

## SScriptableToolGroupSetCombo::ForceUpdate

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetCombo.cpp, строка 188 · function

```
void SScriptableToolGroupSetCombo::ForceUpdate()
```

AST · строки 188–195

```
190 Вызывает RefreshListView()
191 Если (TagPicker.IsValid())
193   Вызывает TagPicker->ForceUpdate()
```

<a id="sym-180319"></a>

## SScriptableToolGroupSetCombo::RefreshListView

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetCombo.cpp, строка 197 · function

```
void SScriptableToolGroupSetCombo::RefreshListView()
```

AST · строки 197–250

```
199 Вызывает ActiveGroupTags.Reset()
202 Объявляет — void* StructPointer = nullptr;
203 Объявляет — bool bValidData = false;
204 Если (StructPropertyHandle.IsValid() && StructPropertyHandle->IsValidHandle() && !StructPtr)
206   Если (StructPropertyHandle->GetValueData(StructPointer) == FPropertyAccess::Success && StructPointer)
208     Записывает в bValidData значение true
211 Иначе
211   Если (StructPtr)
213     Записывает в StructPointer значение StructPtr
214     Записывает в bValidData значение true
217 Если (bValidData)
219   Объявляет — FScriptableToolGroupSet& GroupSet = *static_cast<FScriptableToolGroupSet*>(StructPointer);
220   Объявляет — FScriptableToolGroupSet::FGroupSet Groups = GroupSet.GetGroups();
222   Вызывает HelperGroupSet->SetGroups(Groups)
224   Перебор — for (TSubclassOf<UScriptableToolGroupTag>& Element : Groups)
226     Если (*Element)
228       Вызывает ActiveGroupTags.AddUnique(*Element)
234 Вызывает Algo::Sort(ActiveGroupTags, [](const UClass* LHS, const UClass* RHS) { const TObjectPtr<UScriptableToolGroupTag> LHSCDO = Cast<UScriptableToolGroupTag>(LHS->GetDefaultObject()); const TObjectPtr<UScriptableToolGroupTag> RHSCDO = Cast<UScriptableToolGroupTag>(RHS->GetDefaultObject()); check(IsValid(LHSCDO) && IsValid(RHSCDO)); return LHSCDO->Name < RHSCDO->Name; })
245 Если (ActiveGroupTagsListView.IsValid())
247   Вызывает ActiveGroupTagsListView->SetItemsSource(&ActiveGroupTags)
248   Вызывает ActiveGroupTagsListView->RequestListRefresh()
```

<a id="sym-180320"></a>

## SScriptableToolGroupSetCombo::RefreshListView::__anon41efd6610402

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetCombo.cpp, строка 235 · function

```
SScriptableToolGroupSetCombo::RefreshListView::__anon41efd6610402(const UClass* LHS, const UClass* RHS)
```

Лямбда AST · строки 235–242

```
234 Захват лямбды — []
236 Объявляет — const TObjectPtr<UScriptableToolGroupTag> LHSCDO = Cast<UScriptableToolGroupTag>(LHS->GetDefaultObject());
237 Объявляет — const TObjectPtr<UScriptableToolGroupTag> RHSCDO = Cast<UScriptableToolGroupTag>(RHS->GetDefaultObject());
239 Вызывает check(IsValid(LHSCDO) && IsValid(RHSCDO))
241 Возвращает LHSCDO->Name < RHSCDO->Name
```

<a id="sym-180321"></a>

## SScriptableToolGroupSetPicker::Construct

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetPicker.cpp, строка 37 · function

```
void SScriptableToolGroupSetPicker::Construct(const FArguments & InArgs)
```

AST · строки 37–60

```
39 Записывает в StructPropertyHandle значение InArgs._StructPropertyHandle
40 Записывает в StructPtr значение InArgs._StructPtr
41 Записывает в OnChanged значение InArgs._OnChanged
43 Если (StructPropertyHandle.IsValid() && StructPropertyHandle->IsValidHandle() && !StructPtr)
45   Вызывает StructPropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &SScriptableToolGroupSetPicker::PopulateCheckedTags))
48 Вызывает PopulateVisibleClasses()
50 Вызывает HelperGroupSet.Reset(NewObject<UEditableScriptableToolGroupSet>(GetTransientPackage(), NAME_None, RF_Transient))
52 Вызывает PopulateCheckedTags()
54 Вызывает OnSearchStringChanged(FText())
56 Операция — ChildSlot [ GetChildWidget() ]
```

<a id="sym-180322"></a>

## SScriptableToolGroupSetPicker::GetChildWidget

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetPicker.cpp, строка 62 · function

```
TSharedRef<SWidget> SScriptableToolGroupSetPicker::GetChildWidget()
```

AST · строки 62–116

```
64 Объявляет — const TSharedRef<SWidget> MenuContent = SNew(SBox) [ SNew(SVerticalBox) // Search box + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SAssignNew(GroupSearchBox, SSearchBox) .HintText(LOCTEXT("ScriptableToolGroupSetPicker_SearchBoxHint", "Search Tool Group Tags")) .OnTextChanged(this, &SScriptableToolGroupSetPicker::OnSearchStringChanged) ] // List of tags + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(VisibleGroupTagsListView, SListView<UClass*>) .ListItemsSource(&VisibleGroupTags) .OnGenerateRow(this, &SScriptableToolGroupSetPicker::OnGenerateRow) .SelectionMode(ESelectionMode::None) .ListViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("SimpleListView")) ] ];
92 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection*/false, nullptr);
94 Вызывает MenuBuilder.BeginSection(FName(), LOCTEXT("SectionGroupSet", "Tool Group Tags"))
96 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ScriptableToolGroupSetPicker_CreateNewTag", "Create New Tag"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus"), FUIAction(FExecuteAction::CreateRaw(this, &SScriptableToolGroupSetPicker::OnCreateNewTag)) )
102 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ScriptableToolGroupSetPicker_ClearAllTags", "Clear All Tags"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.X"), FUIAction(FExecuteAction::CreateRaw(this, &SScriptableToolGroupSetPicker::OnUncheckAllTags)) )
107 Вызывает MenuBuilder.AddSeparator()
109 Вызывает MenuBuilder.AddWidget(MenuContent, FText::GetEmpty(), true)
111 Вызывает MenuBuilder.EndSection()
115 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-180323"></a>

## SScriptableToolGroupSetPicker::OnGenerateRow

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetPicker.cpp, строка 118 · function

```
TSharedRef<ITableRow> SScriptableToolGroupSetPicker::OnGenerateRow(UClass * InTag,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 118–150

```
120 Если (const TObjectPtr<UScriptableToolGroupTag> SubclassCDO = Cast<UScriptableToolGroupTag>(InTag->GetDefaultObject()))
122   Возвращает SNew(STableRow<UClass*>, OwnerTable) [ SNew(SCheckBox) .OnCheckStateChanged_Lambda([this, InTag](ECheckBoxState NewState) { if (NewState == ECheckBoxState::Checked) { OnTagChecked(InTag); } else if (NewState == ECheckBoxState::Unchecked) { OnTagUnchecked(InTag); } }) .IsChecked_Lambda([this, InTag]() { return IsTagChecked(InTag); }) .ToolTipText(FText::FromString(InTag->GetClassPathName().ToString())) .Content() [ SNew(STextBlock) .Text(FText::FromString(SubclassCDO->Name)) ] ]
149 Возвращает SNew(STableRow<UClass*>, OwnerTable)
```

<a id="sym-180324"></a>

## SScriptableToolGroupSetPicker::OnGenerateRow::__anon6120d22f0102

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetPicker.cpp, строка 126 · function

```
SScriptableToolGroupSetPicker::OnGenerateRow::__anon6120d22f0102(ECheckBoxState NewState)
```

Лямбда AST · строки 126–135

```
125 Захват лямбды — [this, InTag]
127 Если (NewState == ECheckBoxState::Checked)
129   Вызывает OnTagChecked(InTag)
131 Иначе
131   Если (NewState == ECheckBoxState::Unchecked)
133     Вызывает OnTagUnchecked(InTag)
```

<a id="sym-180325"></a>

## SScriptableToolGroupSetPicker::OnGenerateRow::__anon6120d22f0202

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetPicker.cpp, строка 137 · function

```
SScriptableToolGroupSetPicker::OnGenerateRow::__anon6120d22f0202()
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — [this, InTag]
138 Возвращает IsTagChecked(InTag)
```

<a id="sym-180326"></a>

## SScriptableToolGroupSetPicker::OnSearchStringChanged

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetPicker.cpp, строка 152 · function

```
void SScriptableToolGroupSetPicker::OnSearchStringChanged(const FText & NewString)
```

AST · строки 152–156

```
154 Записывает в SearchString значение NewString.ToString()
155 Вызывает RefreshListView()
```

<a id="sym-180327"></a>

## SScriptableToolGroupSetPicker::RefreshListView

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetPicker.cpp, строка 158 · function

```
void SScriptableToolGroupSetPicker::RefreshListView()
```

AST · строки 158–191

```
160 Вызывает VisibleGroupTags.Empty()
163 Перебор — for (UClass* Subclass : AllGroupTags)
165   Если (const TObjectPtr<UScriptableToolGroupTag> SubclassCDO = Cast<UScriptableToolGroupTag>(Subclass->GetDefaultObject()))
167     Если (SearchString.IsEmpty() || SubclassCDO->Name.Contains(SearchString))
169       Вызывает VisibleGroupTags.AddUnique(Subclass)
175 Вызывает Algo::Sort(VisibleGroupTags, [](const UClass* LHS, const UClass* RHS) { const TObjectPtr<UScriptableToolGroupTag> LHSCDO = Cast<UScriptableToolGroupTag>(LHS->GetDefaultObject()); const TObjectPtr<UScriptableToolGroupTag> RHSCDO = Cast<UScriptableToolGroupTag>(RHS->GetDefaultObject()); check(IsValid(LHSCDO) && IsValid(RHSCDO)); return LHSCDO->Name < RHSCDO->Name; })
186 Если (VisibleGroupTagsListView.IsValid())
188   Вызывает VisibleGroupTagsListView->SetItemsSource(&VisibleGroupTags)
189   Вызывает VisibleGroupTagsListView->RequestListRefresh()
```

<a id="sym-180328"></a>

## SScriptableToolGroupSetPicker::RefreshListView::__anon6120d22f0302

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetPicker.cpp, строка 176 · function

```
SScriptableToolGroupSetPicker::RefreshListView::__anon6120d22f0302(const UClass* LHS, const UClass* RHS)
```

Лямбда AST · строки 176–183

```
175 Захват лямбды — []
177 Объявляет — const TObjectPtr<UScriptableToolGroupTag> LHSCDO = Cast<UScriptableToolGroupTag>(LHS->GetDefaultObject());
178 Объявляет — const TObjectPtr<UScriptableToolGroupTag> RHSCDO = Cast<UScriptableToolGroupTag>(RHS->GetDefaultObject());
180 Вызывает check(IsValid(LHSCDO) && IsValid(RHSCDO))
182 Возвращает LHSCDO->Name < RHSCDO->Name
```

<a id="sym-180329"></a>

## SScriptableToolGroupSetPicker::PopulateVisibleClasses

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetPicker.cpp, строка 193 · function

```
void SScriptableToolGroupSetPicker::PopulateVisibleClasses()
```

AST · строки 193–219

```
195 Объявляет — const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
196 Объявляет — const FTopLevelAssetPath BaseAssetPath = UScriptableToolGroupTag::StaticClass()->GetClassPathName();
198 Вызывает AllGroupTags.Reset()
200 Объявляет — FARFilter Filter;
201 Вызывает Filter.ClassPaths.Add(UBlueprint::StaticClass()->GetClassPathName())
202 Записывает в Filter.bRecursiveClasses значение true
203 Вызывает Filter.TagsAndValues.Add(FBlueprintTags::NativeParentClassPath)
205 Вызывает AssetRegistry.EnumerateAssets(Filter, [this, BaseAssetPath](const FAssetData& Data) { if (Data.TagsAndValues.FindTag(FBlueprintTags::NativeParentClassPath).AsExportPath().ToTopLevelAssetPath() == BaseAssetPath) { if (const UBlueprint* AssetAsBlueprint = Cast<UBlueprint>(Data.GetAsset())) { if (const TSubclassOf<UScriptableToolGroupTag> GeneratedClassAsGroupClass = *AssetAsBlueprint->GeneratedClass) { AllGroupTags.Add(GeneratedClassAsGroupClass); } } } return true; // Returning false will halt the enumeration })
```

<a id="sym-180330"></a>

## SScriptableToolGroupSetPicker::PopulateVisibleClasses::__anon6120d22f0402

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetPicker.cpp, строка 206 · function

```
SScriptableToolGroupSetPicker::PopulateVisibleClasses::__anon6120d22f0402(const FAssetData& Data)
```

Лямбда AST · строки 206–218

```
205 Захват лямбды — [this, BaseAssetPath]
207 Если (Data.TagsAndValues.FindTag(FBlueprintTags::NativeParentClassPath).AsExportPath().ToTopLevelAssetPath() == BaseAssetPath)
209   Если (const UBlueprint* AssetAsBlueprint = Cast<UBlueprint>(Data.GetAsset()))
211     Если (const TSubclassOf<UScriptableToolGroupTag> GeneratedClassAsGroupClass = *AssetAsBlueprint->GeneratedClass)
213       Вызывает AllGroupTags.Add(GeneratedClassAsGroupClass)
217 Возвращает true
```

<a id="sym-180331"></a>

## SScriptableToolGroupSetPicker::ForceUpdate

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetPicker.cpp, строка 221 · function

```
void SScriptableToolGroupSetPicker::ForceUpdate()
```

Передаёт управление PopulateCheckedTags без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 221–224

```
223 Вызывает PopulateCheckedTags()
```

<a id="sym-180332"></a>

## SScriptableToolGroupSetPicker::PopulateCheckedTags

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetPicker.cpp, строка 226 · function

```
void SScriptableToolGroupSetPicker::PopulateCheckedTags()
```

AST · строки 226–266

```
229 Перебор — for (UClass* Group : AllGroupTags)
231   Записывает в CheckedTags.FindOrAdd(Group) значение false
235 Объявляет — void* StructPointer = nullptr;
236 Объявляет — bool bValidData = false;
237 Если (StructPropertyHandle.IsValid() && StructPropertyHandle->IsValidHandle() && !StructPtr)
239   Если (StructPropertyHandle->GetValueData(StructPointer) == FPropertyAccess::Success && StructPointer)
241     Записывает в bValidData значение true
244 Иначе
244   Если (StructPtr)
246     Записывает в StructPointer значение StructPtr
247     Записывает в bValidData значение true
250 Если (bValidData)
252   Объявляет — FScriptableToolGroupSet& GroupSet = *static_cast<FScriptableToolGroupSet*>(StructPointer);
253   Объявляет — FScriptableToolGroupSet::FGroupSet Groups = GroupSet.GetGroups();
255   Вызывает HelperGroupSet->SetGroups(Groups)
258   Перебор — for (TSubclassOf<UScriptableToolGroupTag>& Element : Groups)
260     Если (CheckedTags.Contains(Element))
262       Записывает в CheckedTags[Element] значение true
```

<a id="sym-180333"></a>

## SScriptableToolGroupSetPicker::IsTagChecked

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetPicker.cpp, строка 268 · function

```
ECheckBoxState SScriptableToolGroupSetPicker::IsTagChecked(UClass * InTag)
```

AST · строки 268–272

```
271 Возвращает CheckedTags.FindOrAdd(InTag) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-180334"></a>

## SScriptableToolGroupSetPicker::OnTagChecked

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetPicker.cpp, строка 274 · function

```
void SScriptableToolGroupSetPicker::OnTagChecked(UClass * InTag)
```

AST · строки 274–279

```
276 Записывает в CheckedTags.FindOrAdd(InTag) значение true
277 Вызывает HelperGroupSet->GetGroups().FindOrAdd(InTag)
278 Вызывает FlushHelperGroupSet()
```

<a id="sym-180335"></a>

## SScriptableToolGroupSetPicker::OnTagUnchecked

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetPicker.cpp, строка 281 · function

```
void SScriptableToolGroupSetPicker::OnTagUnchecked(UClass * InTag)
```

AST · строки 281–286

```
283 Записывает в CheckedTags.FindOrAdd(InTag) значение false
284 Вызывает HelperGroupSet->GetGroups().Remove(InTag)
285 Вызывает FlushHelperGroupSet()
```

<a id="sym-180336"></a>

## SScriptableToolGroupSetPicker::OnUncheckAllTags

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetPicker.cpp, строка 288 · function

```
void SScriptableToolGroupSetPicker::OnUncheckAllTags()
```

AST · строки 288–293

```
290 Вызывает Algo::ForEach(AllGroupTags, [this](UClass* Group) { CheckedTags.FindOrAdd(Group) = false; })
291 Вызывает HelperGroupSet->GetGroups().Empty()
292 Вызывает FlushHelperGroupSet()
```

<a id="sym-180337"></a>

## SScriptableToolGroupSetPicker::OnUncheckAllTags::__anon6120d22f0502

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetPicker.cpp, строка 290 · function

```
SScriptableToolGroupSetPicker::OnUncheckAllTags::__anon6120d22f0502(UClass* Group)
```

Лямбда AST · строки 290–290

```
290 Захват лямбды — [this]
290 Записывает в CheckedTags.FindOrAdd(Group) значение false
```

<a id="sym-180338"></a>

## SScriptableToolGroupSetPicker::OnCreateNewTag

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetPicker.cpp, строка 295 · function

```
void SScriptableToolGroupSetPicker::OnCreateNewTag()
```

AST · строки 295–316

```
298 Объявляет — UBlueprint* NewBlueprint = FKismetEditorUtilities::CreateBlueprintFromClass( LOCTEXT("ScriptableToolGroupSetPicker_CreateTagAssetDialog","Create a new ScriptableTool group tag"), UScriptableToolGroupTag::StaticClass(), TEXT("NewTag"));
303 Если (NewBlueprint)
306   Объявляет — UScriptableToolGroupTag* NewBlueprintDefaultValues = NewBlueprint->GeneratedClass->GetDefaultObject<UScriptableToolGroupTag>();
307   Записывает в NewBlueprintDefaultValues->Name значение FString(NewBlueprintDefaultValues->GetName()).LeftChop(2).RightChop(9)
310   Объявляет — FCompilerResultsLog LogResults;
311   Вызывает FKismetEditorUtilities::CompileBlueprint(NewBlueprint, EBlueprintCompileOptions::None, &LogResults)
314   Вызывает FAssetRegistryModule::AssetCreated(NewBlueprint)
```

<a id="sym-180339"></a>

## SScriptableToolGroupSetPicker::FlushHelperGroupSet

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupSetPicker.cpp, строка 318 · function

```
void SScriptableToolGroupSetPicker::FlushHelperGroupSet() const
```

AST · строки 318–332

```
320 Если (StructPropertyHandle.IsValid() && StructPropertyHandle->IsValidHandle() && !StructPtr)
323   Объявляет — const FString OutString = HelperGroupSet->GetGroupSetExportText();
324   Вызывает StructPropertyHandle->SetValueFromFormattedString(OutString)
326 Иначе
326   Если (StructPtr)
328     Вызывает StructPtr->SetGroups(HelperGroupSet->GetGroups())
331 Вызывает OnChanged.ExecuteIfBound()
```

<a id="sym-180340"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupTagChip.cpp, строка 20 · function

```
SLATE_IMPLEMENT_WIDGET(SScriptableToolGroupTagChip)
```

Границы Ctags · строки 20–25

```
23 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "Text", TextAttribute, EInvalidateWidgetReason::Layout)
24 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "ToolTipText", ToolTipTextAttribute, EInvalidateWidgetReason::Layout)
```

<a id="sym-180341"></a>

## SScriptableToolGroupTagChip::SScriptableToolGroupTagChip

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupTagChip.cpp, строка 27 · function

```
SScriptableToolGroupTagChip::SScriptableToolGroupTagChip()
```

AST · строки 27–30

```
28 Инициализирует — : ToolTipTextAttribute(*this) , TextAttribute(*this)
30 Пустое тело функции.
```

<a id="sym-180342"></a>

## SScriptableToolGroupTagChip::Construct

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupTagChip.cpp, строка 32 · function

```
void SScriptableToolGroupTagChip::Construct(const FArguments & InArgs)
```

AST · строки 32–121

```
34 Вызывает ToolTipTextAttribute.Assign(*this, InArgs._ToolTipText)
35 Вызывает TextAttribute.Assign(*this, InArgs._Text)
36 Записывает в OnClearPressed значение InArgs._OnClearPressed
37 Записывает в TagClass значение InArgs._TagClass
39 Объявляет — TWeakPtr<SScriptableToolGroupTagChip> WeakSelf = StaticCastWeakPtr<SScriptableToolGroupTagChip>(AsWeak());
41 Операция — ChildSlot [ SNew(SBox) .HeightOverride(ChipHeight) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .OnClicked_Lambda([WeakSelf]() { return FReply::Unhandled(); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(10.f, 0.f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text_Lambda([WeakSelf]() { const TSharedPtr<SScriptableToolGroupTagChip> Self = WeakSelf.Pin(); return Self.IsValid() ? Self->TextAttribute.Get() : FText::GetEmpty(); }) .ToolTipText_Lambda([WeakSelf]() { const TSharedPtr<SScriptableToolGroupTagChip> Self = WeakSelf.Pin(); return Self.IsValid() ? Self->ToolTipTextAttribute.Get() : FText::GetEmpty(); }) ] // Clear Button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(0.f) [ SAssignNew(ClearButton, SButton) .Visibility_Lambda([WeakSelf]() { const TSharedPtr<SScriptableToolGroupTagChip> Self = WeakSelf.Pin(); return Self.IsValid() ? EVisibility::Visible : EVisibility::Collapsed; }) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ToolTipText(LOCTEXT("ClearTag", "Clear Tag")) .ContentPadding(0) .OnClicked_Lambda([WeakSelf]() { //UE_LOGF(LogScriptableToolEditor, Log, "Clear button clicked!") const TSharedPtr<SScriptableToolGroupTagChip> Self = WeakSelf.Pin(); if (Self.IsValid() && Self->OnClearPressed.IsBound()) { return Self->OnClearPressed.Execute(); } return FReply::Unhandled(); }) [ SNew(SImage) .ColorAndOpacity_Lambda([WeakSelf]() { const TSharedPtr<SScriptableToolGroupTagChip> Self = WeakSelf.Pin(); if (Self.IsValid() && Self->ClearButton.IsValid()) { return Self->ClearButton->IsHovered() ? FStyleColors::White : FStyleColors::Foreground; } return FStyleColors::Foreground; }) .Image(FAppStyle::GetBrush("Icons.X")) .DesiredSizeOverride(FVector2D(12.f, 12.f)) ] ] ] ] ]
```

<a id="sym-180343"></a>

## SScriptableToolGroupTagChip::Construct::__anonfcf359450102

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupTagChip.cpp, строка 50 · function

```
SScriptableToolGroupTagChip::Construct::__anonfcf359450102()
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [WeakSelf]
51 Возвращает FReply::Unhandled()
```

<a id="sym-180344"></a>

## SScriptableToolGroupTagChip::Construct::__anonfcf359450202

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupTagChip.cpp, строка 65 · function

```
SScriptableToolGroupTagChip::Construct::__anonfcf359450202()
```

Лямбда AST · строки 65–68

```
64 Захват лямбды — [WeakSelf]
66 Объявляет — const TSharedPtr<SScriptableToolGroupTagChip> Self = WeakSelf.Pin();
67 Возвращает Self.IsValid() ? Self->TextAttribute.Get() : FText::GetEmpty()
```

<a id="sym-180345"></a>

## SScriptableToolGroupTagChip::Construct::__anonfcf359450302

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupTagChip.cpp, строка 70 · function

```
SScriptableToolGroupTagChip::Construct::__anonfcf359450302()
```

Лямбда AST · строки 70–73

```
69 Захват лямбды — [WeakSelf]
71 Объявляет — const TSharedPtr<SScriptableToolGroupTagChip> Self = WeakSelf.Pin();
72 Возвращает Self.IsValid() ? Self->ToolTipTextAttribute.Get() : FText::GetEmpty()
```

<a id="sym-180346"></a>

## SScriptableToolGroupTagChip::Construct::__anonfcf359450402

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupTagChip.cpp, строка 85 · function

```
SScriptableToolGroupTagChip::Construct::__anonfcf359450402()
```

Лямбда AST · строки 85–88

```
84 Захват лямбды — [WeakSelf]
86 Объявляет — const TSharedPtr<SScriptableToolGroupTagChip> Self = WeakSelf.Pin();
87 Возвращает Self.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-180347"></a>

## SScriptableToolGroupTagChip::Construct::__anonfcf359450502

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupTagChip.cpp, строка 94 · function

```
SScriptableToolGroupTagChip::Construct::__anonfcf359450502()
```

Лямбда AST · строки 94–102

```
93 Захват лямбды — [WeakSelf]
96 Объявляет — const TSharedPtr<SScriptableToolGroupTagChip> Self = WeakSelf.Pin();
97 Если (Self.IsValid() && Self->OnClearPressed.IsBound())
99   Возвращает Self->OnClearPressed.Execute()
101 Возвращает FReply::Unhandled()
```

<a id="sym-180348"></a>

## SScriptableToolGroupTagChip::Construct::__anonfcf359450602

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/SScriptableToolGroupTagChip.cpp, строка 106 · function

```
SScriptableToolGroupTagChip::Construct::__anonfcf359450602()
```

Лямбда AST · строки 106–113

```
105 Захват лямбды — [WeakSelf]
107 Объявляет — const TSharedPtr<SScriptableToolGroupTagChip> Self = WeakSelf.Pin();
108 Если (Self.IsValid() && Self->ClearButton.IsValid())
110   Возвращает Self->ClearButton->IsHovered() ? FStyleColors::White : FStyleColors::Foreground
112 Возвращает FStyleColors::Foreground
```

<a id="sym-180349"></a>

## FScriptableToolGroupSetCustomization::MakeInstance

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/ScriptableToolGroupSetCustomization.cpp, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> FScriptableToolGroupSetCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FScriptableToolGroupSetCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает MakeShareable(new FScriptableToolGroupSetCustomization)
```

<a id="sym-180350"></a>

## FScriptableToolGroupSetCustomization::CustomizeHeader

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/ScriptableToolGroupSetCustomization.cpp, строка 18 · function

```
void FScriptableToolGroupSetCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 18–34

```
20 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SBox) [ SNew(SScriptableToolGroupSetCombo) .StructPropertyHandle(StructPropertyHandle) ] ]
```

<a id="sym-180351"></a>

## FScriptableToolGroupSetCustomization::CustomizeChildren

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Private/UI/ScriptableToolGroupSetCustomization.cpp, строка 36 · function

```
void FScriptableToolGroupSetCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 36–37

```
37 Пустое тело функции.
```

<a id="sym-180352"></a>

## UScriptableToolsEditorMode::UScriptableToolsEditorMode

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 32 · prototype

```
UE_API UScriptableToolsEditorMode::UScriptableToolsEditorMode()
```

[Разбор связанной реализации](symbols-0181.md#sym-180160)

<a id="sym-180353"></a>

## UScriptableToolsEditorMode::UScriptableToolsEditorMode

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 33 · prototype

```
UE_API UScriptableToolsEditorMode::UScriptableToolsEditorMode(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0181.md#sym-180161)

<a id="sym-180354"></a>

## UScriptableToolsEditorMode::~UScriptableToolsEditorMode

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 34 · prototype

```
UE_API UScriptableToolsEditorMode::~UScriptableToolsEditorMode()
```

[Разбор связанной реализации](symbols-0181.md#sym-180162)

<a id="sym-180355"></a>

## UScriptableToolsEditorMode::Tick

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 39 · prototype

```
UE_API void UScriptableToolsEditorMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0181.md#sym-180168)

<a id="sym-180356"></a>

## UScriptableToolsEditorMode::ActorSelectionChangeNotify

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 41 · prototype

```
UE_API void UScriptableToolsEditorMode::ActorSelectionChangeNotify()
```

[Разбор связанной реализации](symbols-0181.md#sym-180165)

<a id="sym-180357"></a>

## UScriptableToolsEditorMode::ShouldDrawWidget

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 43 · prototype

```
UE_API bool UScriptableToolsEditorMode::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180167)

<a id="sym-180358"></a>

## UScriptableToolsEditorMode::ProcessEditDelete

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 44 · prototype

```
UE_API bool UScriptableToolsEditorMode::ProcessEditDelete()
```

[Разбор связанной реализации](symbols-0181.md#sym-180163)

<a id="sym-180359"></a>

## UScriptableToolsEditorMode::ProcessEditCut

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 45 · prototype

```
UE_API bool UScriptableToolsEditorMode::ProcessEditCut()
```

[Разбор связанной реализации](symbols-0181.md#sym-180164)

<a id="sym-180360"></a>

## UScriptableToolsEditorMode::CanAutoSave

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 47 · prototype

```
UE_API bool UScriptableToolsEditorMode::CanAutoSave() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180166)

<a id="sym-180361"></a>

## UScriptableToolsEditorMode::ComputeBoundingBoxForViewportFocus

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 49 · prototype

```
UE_API bool UScriptableToolsEditorMode::ComputeBoundingBoxForViewportFocus(AActor * Actor,UPrimitiveComponent * PrimitiveComponent,FBox & InOutBox) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180214)

<a id="sym-180362"></a>

## UScriptableToolsEditorMode::GetPivotForOrbit

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 51 · prototype

```
UE_API bool UScriptableToolsEditorMode::GetPivotForOrbit(FVector & OutPivot) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180216)

<a id="sym-180363"></a>

## UScriptableToolsEditorMode::RequiresLegacyViewportInteractions

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 53 · function

```
bool UScriptableToolsEditorMode::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-180364"></a>

## UScriptableToolsEditorMode::Enter

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 60 · prototype

```
UE_API void UScriptableToolsEditorMode::Enter()
```

[Разбор связанной реализации](symbols-0181.md#sym-180169)

Комментарий исходника

```
called when we "start" this editor mode (ie switch to this tab)
```

<a id="sym-180365"></a>

## UScriptableToolsEditorMode::Exit

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 63 · prototype

```
UE_API void UScriptableToolsEditorMode::Exit()
```

[Разбор связанной реализации](symbols-0181.md#sym-180191)

Комментарий исходника

```
called when we "end" this editor mode (ie switch to another tab)
```

<a id="sym-180366"></a>

## UScriptableToolsEditorMode::ShouldToolStartBeAllowed

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 65 · prototype

```
UE_API bool UScriptableToolsEditorMode::ShouldToolStartBeAllowed(const FString & ToolIdentifier) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180193)

<a id="sym-180367"></a>

## UScriptableToolsEditorMode::BindCommands

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 74 · prototype

```
UE_API void UScriptableToolsEditorMode::BindCommands()
```

[Разбор связанной реализации](symbols-0181.md#sym-180198)

<a id="sym-180368"></a>

## UScriptableToolsEditorMode::CreateToolkit

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 75 · prototype

```
UE_API void UScriptableToolsEditorMode::CreateToolkit()
```

[Разбор связанной реализации](symbols-0181.md#sym-180194)

<a id="sym-180369"></a>

## UScriptableToolsEditorMode::OnToolStarted

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 76 · prototype

```
UE_API void UScriptableToolsEditorMode::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0181.md#sym-180196)

<a id="sym-180370"></a>

## UScriptableToolsEditorMode::OnToolEnded

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 77 · prototype

```
UE_API void UScriptableToolsEditorMode::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0181.md#sym-180197)

<a id="sym-180371"></a>

## UScriptableToolsEditorMode::OnToolPostBuild

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 79 · prototype

```
UE_API void UScriptableToolsEditorMode::OnToolPostBuild(UInteractiveToolManager * InToolManager,EToolSide InSide,UInteractiveTool * InBuiltTool,UInteractiveToolBuilder * InToolBuilder,const FToolBuilderState & ToolState)
```

[Разбор связанной реализации](symbols-0181.md#sym-180195)

<a id="sym-180372"></a>

## UScriptableToolsEditorMode::OnToolsContextRender

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 81 · prototype

```
UE_API void UScriptableToolsEditorMode::OnToolsContextRender(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0181.md#sym-180192)

<a id="sym-180373"></a>

## UScriptableToolsEditorMode::AcceptActiveToolActionOrTool

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 83 · prototype

```
UE_API void UScriptableToolsEditorMode::AcceptActiveToolActionOrTool()
```

[Разбор связанной реализации](symbols-0181.md#sym-180212)

<a id="sym-180374"></a>

## UScriptableToolsEditorMode::CancelActiveToolActionOrTool

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 84 · prototype

```
UE_API void UScriptableToolsEditorMode::CancelActiveToolActionOrTool()
```

[Разбор связанной реализации](symbols-0181.md#sym-180213)

<a id="sym-180375"></a>

## UScriptableToolsEditorMode::ConfigureRealTimeViewportsOverride

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 86 · prototype

```
UE_API void UScriptableToolsEditorMode::ConfigureRealTimeViewportsOverride(bool bEnable)
```

[Разбор связанной реализации](symbols-0181.md#sym-180217)

<a id="sym-180376"></a>

## UScriptableToolsEditorMode::OnBlueprintPreCompile

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 88 · prototype

```
UE_API void UScriptableToolsEditorMode::OnBlueprintPreCompile(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0181.md#sym-180190)

<a id="sym-180377"></a>

## UScriptableToolsEditorMode::OnBlueprintCompiled

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 92 · function

```
void UScriptableToolsEditorMode::OnBlueprintCompiled()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-180378"></a>

## UScriptableToolsEditorMode::InitializeModeContexts

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 97 · prototype

```
UE_API void UScriptableToolsEditorMode::InitializeModeContexts()
```

[Разбор связанной реализации](symbols-0181.md#sym-180182)

<a id="sym-180379"></a>

## UScriptableToolsEditorMode::RebuildScriptableToolSet

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 99 · prototype

```
UE_API void UScriptableToolsEditorMode::RebuildScriptableToolSet()
```

[Разбор связанной реализации](symbols-0181.md#sym-180171)

<a id="sym-180380"></a>

## UScriptableToolsEditorMode::SetFocusInViewport

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 101 · prototype

```
void UScriptableToolsEditorMode::SetFocusInViewport()
```

[Разбор связанной реализации](symbols-0181.md#sym-180188)

<a id="sym-180381"></a>

## UScriptableToolsEditorMode::GetActiveScriptableTools

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorMode.h, строка 114 · function

```
UScriptableToolSet * UScriptableToolsEditorMode::GetActiveScriptableTools()
```

AST · строки 114–114

```
114 Возвращает ScriptableTools
```

<a id="sym-180382"></a>

## FScriptableToolsEditorModeManagerCommands::FScriptableToolsEditorModeManagerCommands

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeManagerCommands.h, строка 14 · prototype

```
FScriptableToolsEditorModeManagerCommands::FScriptableToolsEditorModeManagerCommands()
```

[Разбор связанной реализации](symbols-0181.md#sym-180218)

<a id="sym-180383"></a>

## FScriptableToolsEditorModeManagerCommands::FindToolByName

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeManagerCommands.h, строка 28 · prototype

```
TSharedPtr<FUICommandInfo> FScriptableToolsEditorModeManagerCommands::FindToolByName(const FString & Name,bool & bFound) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180219)

Комментарий исходника

```
Find Tool start-command below by registered name (tool icon name in Mode palette)
```

<a id="sym-180384"></a>

## FScriptableToolsEditorModeManagerCommands::RegisterCommand

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeManagerCommands.h, строка 30 · prototype

```
TSharedPtr<FUICommandInfo> FScriptableToolsEditorModeManagerCommands::RegisterCommand(FName InCommandName,const FText & InCommandLabel,const FText & InCommandTooltip,const FSlateIcon & InIcon,const EUserInterfaceActionType InUserInterfaceType,const FInputChord & InDefaultChord)
```

[Разбор связанной реализации](symbols-0181.md#sym-180221)

<a id="sym-180385"></a>

## FScriptableToolsEditorModeManagerCommands::NotifyCommandsChanged

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeManagerCommands.h, строка 38 · prototype

```
void FScriptableToolsEditorModeManagerCommands::NotifyCommandsChanged() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180220)

<a id="sym-180386"></a>

## FScriptableToolsEditorModeManagerCommands::RegisterCommands

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeManagerCommands.h, строка 54 · prototype

```
void FScriptableToolsEditorModeManagerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0181.md#sym-180222)

Комментарий исходника

```
Initialize above commands
```

<a id="sym-180387"></a>

## FScriptableToolsEditorModeModule::StartupModule

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeModule.h, строка 13 · prototype

```
void FScriptableToolsEditorModeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0181.md#sym-180223)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-180388"></a>

## FScriptableToolsEditorModeModule::ShutdownModule

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeModule.h, строка 14 · prototype

```
void FScriptableToolsEditorModeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0181.md#sym-180224)

<a id="sym-180389"></a>

## FScriptableToolsEditorModeModule::OnPostEngineInit

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeModule.h, строка 17 · prototype

```
void FScriptableToolsEditorModeModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0181.md#sym-180225)

<a id="sym-180390"></a>

## UScriptableToolsModeCustomizationSettings::GetContainerName

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeSettings.h, строка 22 · function

```
FName UScriptableToolsModeCustomizationSettings::GetContainerName() const
```

Возвращает результат FName с аргументами "Project". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает FName("Project")
```

<a id="sym-180391"></a>

## UScriptableToolsModeCustomizationSettings::GetCategoryName

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeSettings.h, строка 23 · function

```
FName UScriptableToolsModeCustomizationSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает FName("Plugins")
```

<a id="sym-180392"></a>

## UScriptableToolsModeCustomizationSettings::GetSectionName

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeSettings.h, строка 24 · function

```
FName UScriptableToolsModeCustomizationSettings::GetSectionName() const
```

Возвращает результат FName с аргументами "ScriptableTools". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает FName("ScriptableTools")
```

<a id="sym-180393"></a>

## UScriptableToolsModeCustomizationSettings::GetSectionText

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeSettings.h, строка 26 · prototype

```
UE_API FText UScriptableToolsModeCustomizationSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180226)

<a id="sym-180394"></a>

## UScriptableToolsModeCustomizationSettings::GetSectionDescription

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeSettings.h, строка 27 · prototype

```
UE_API FText UScriptableToolsModeCustomizationSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180227)

<a id="sym-180395"></a>

## UScriptableToolsModeCustomizationSettings::RegisterAllTools

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeSettings.h, строка 42 · function

```
bool UScriptableToolsModeCustomizationSettings::RegisterAllTools() const
```

AST · строки 42–42

```
42 Возвращает ToolRegistrationFilters.GetGroups().IsEmpty()
```

<a id="sym-180396"></a>

## FScriptableToolsEditorModeStyle::Initialize

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeStyle.h, строка 14 · prototype

```
UE_API void FScriptableToolsEditorModeStyle::Initialize()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 42](symbols-0181.md#sym-180225)

<a id="sym-180397"></a>

## FScriptableToolsEditorModeStyle::Shutdown

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeStyle.h, строка 16 · prototype

```
UE_API void FScriptableToolsEditorModeStyle::Shutdown()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-0181.md#sym-180224)

<a id="sym-180398"></a>

## FScriptableToolsEditorModeStyle::Get

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeStyle.h, строка 18 · prototype

```
UE_API TSharedPtr<class ISlateStyle> FScriptableToolsEditorModeStyle::Get()
```

[Разбор связанной реализации](symbols-0181.md#sym-180229)

<a id="sym-180399"></a>

## FScriptableToolsEditorModeStyle::GetStyleSetName

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeStyle.h, строка 20 · prototype

```
UE_API FName FScriptableToolsEditorModeStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0181.md#sym-180230)

<a id="sym-180400"></a>

## FScriptableToolsEditorModeStyle::GetBrush

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeStyle.h, строка 23 · prototype

```
UE_API const FSlateBrush * FScriptableToolsEditorModeStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

[Разбор связанной реализации](symbols-0181.md#sym-180231)

Комментарий исходника

```
use to access icons defined by the style set by name, eg GetBrush("BrushFalloffIcons.Smooth")
```

<a id="sym-180401"></a>

## FScriptableToolsEditorModeStyle::TryRegisterCustomIcon

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeStyle.h, строка 37 · prototype

```
UE_API bool FScriptableToolsEditorModeStyle::TryRegisterCustomIcon(FName StyleIconIdentifier,FString FileNameWithPath,FString ExternalRelativePath)
```

[Разбор связанной реализации](symbols-0181.md#sym-180233)

Комментарий исходника

```
Try to find a png or svg icon at FileNameWithPath and register it in the style set with the given StyleIconIdentifier,
ie so that later it can be found FSlateIcon(FScriptableToolsEditorModeStyle::Get()->GetStyleSetName(), StyleIconIdentifier).
This is intended to be used for (eg) custom icons defined in Scriptable Tool Blueprints, that are not known at compile time.

Will print error and return false if image is not found, or not png/svg format.

FileNameWithPath must be the full on-disk path to the icon, which is constructed in code from a relative path
the user enters as (eg) a property/etc. To help with debugging, this path can be provided as ExternalRelativePath,
and it will be printed out instead of the absolute path as part of the log error message.
```

<a id="sym-180402"></a>

## FScriptableToolsEditorModeStyle::RegisterIconTexture

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeStyle.h, строка 41 · prototype

```
UE_API bool FScriptableToolsEditorModeStyle::RegisterIconTexture(FName StyleIdentifier,TObjectPtr<UTexture2D> InTexture)
```

[Разбор связанной реализации](symbols-0181.md#sym-180234)

<a id="sym-180403"></a>

## FScriptableToolsEditorModeStyle::RegisterIconTextures

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeStyle.h, строка 42 · prototype

```
UE_API void FScriptableToolsEditorModeStyle::RegisterIconTextures(const FIconTextureMap & InIcons)
```

[Разбор связанной реализации](symbols-0181.md#sym-180235)

<a id="sym-180404"></a>

## FScriptableToolsEditorModeStyle::InContent

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeStyle.h, строка 46 · prototype

```
UE_API FString FScriptableToolsEditorModeStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0181.md#sym-180228)

<a id="sym-180405"></a>

## FScriptableToolsEditorModeToolkit::FScriptableToolsEditorModeToolkit

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 25 · prototype

```
UE_API FScriptableToolsEditorModeToolkit::FScriptableToolsEditorModeToolkit()
```

[Разбор связанной реализации](symbols-0181.md#sym-180250)

<a id="sym-180406"></a>

## FScriptableToolsEditorModeToolkit::~FScriptableToolsEditorModeToolkit

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 26 · prototype

```
UE_API FScriptableToolsEditorModeToolkit::~FScriptableToolsEditorModeToolkit()
```

[Разбор связанной реализации](symbols-0181.md#sym-180251)

<a id="sym-180407"></a>

## FScriptableToolsEditorModeToolkit::Init

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 29 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

[Разбор связанной реализации](symbols-0181.md#sym-180255)

Комментарий исходника

```
FModeToolkit interface
```

<a id="sym-180408"></a>

## FScriptableToolsEditorModeToolkit::GetToolkitFName

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 32 · prototype

```
UE_API FName FScriptableToolsEditorModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180275)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-180409"></a>

## FScriptableToolsEditorModeToolkit::GetBaseToolkitName

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 33 · prototype

```
UE_API FText FScriptableToolsEditorModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180276)

<a id="sym-180410"></a>

## FScriptableToolsEditorModeToolkit::GetInlineContent

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 34 · function

```
TSharedPtr<class SWidget> FScriptableToolsEditorModeToolkit::GetInlineContent() const
```

AST · строки 34–34

```
34 Возвращает ToolkitWidget
```

<a id="sym-180411"></a>

## FScriptableToolsEditorModeToolkit::InitializeAfterModeSetup

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 37 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::InitializeAfterModeSetup()
```

[Разбор связанной реализации](symbols-0181.md#sym-180266)

Комментарий исходника

```
initialize toolkit widgets that need to wait until mode is initialized/entered
```

<a id="sym-180412"></a>

## FScriptableToolsEditorModeToolkit::PostNotification

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 40 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::PostNotification(const FText & Message)
```

[Разбор связанной реализации](symbols-0181.md#sym-180271)

Комментарий исходника

```
set/clear notification message area
```

<a id="sym-180413"></a>

## FScriptableToolsEditorModeToolkit::ClearNotification

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 41 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::ClearNotification()
```

[Разбор связанной реализации](symbols-0181.md#sym-180272)

<a id="sym-180414"></a>

## FScriptableToolsEditorModeToolkit::PostWarning

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 44 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::PostWarning(const FText & Message)
```

[Разбор связанной реализации](symbols-0181.md#sym-180273)

Комментарий исходника

```
set/clear warning message area
```

<a id="sym-180415"></a>

## FScriptableToolsEditorModeToolkit::ClearWarning

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 45 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::ClearWarning()
```

[Разбор связанной реализации](symbols-0181.md#sym-180274)

<a id="sym-180416"></a>

## FScriptableToolsEditorModeToolkit::StartAsyncToolLoading

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 48 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::StartAsyncToolLoading()
```

[Разбор связанной реализации](symbols-0181.md#sym-180295)

Комментарий исходника

```
Async Tool Loading
```

<a id="sym-180417"></a>

## FScriptableToolsEditorModeToolkit::SetAsyncProgress

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 49 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::SetAsyncProgress(float PercentLoaded)
```

[Разбор связанной реализации](symbols-0181.md#sym-180296)

<a id="sym-180418"></a>

## FScriptableToolsEditorModeToolkit::EndAsyncToolLoading

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 50 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::EndAsyncToolLoading()
```

[Разбор связанной реализации](symbols-0181.md#sym-180297)

<a id="sym-180419"></a>

## FScriptableToolsEditorModeToolkit::AreToolsLoading

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 51 · prototype

```
UE_API bool FScriptableToolsEditorModeToolkit::AreToolsLoading() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180298)

<a id="sym-180420"></a>

## FScriptableToolsEditorModeToolkit::GetToolPercentLoaded

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 52 · prototype

```
UE_API TOptional<float> FScriptableToolsEditorModeToolkit::GetToolPercentLoaded() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180299)

<a id="sym-180421"></a>

## FScriptableToolsEditorModeToolkit::GetToolPaletteNames

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 55 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::GetToolPaletteNames(TArray<FName> & InPaletteName) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180277)

Комментарий исходника

```
Returns the Mode specific tabs in the mode toolbar *
```

<a id="sym-180422"></a>

## FScriptableToolsEditorModeToolkit::GetToolPaletteDisplayName

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 56 · prototype

```
UE_API FText FScriptableToolsEditorModeToolkit::GetToolPaletteDisplayName(FName PaletteName) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180279)

<a id="sym-180423"></a>

## FScriptableToolsEditorModeToolkit::BuildToolPalette

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 57 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::BuildToolPalette(FName PaletteName,class FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0181.md#sym-180280)

<a id="sym-180424"></a>

## FScriptableToolsEditorModeToolkit::OnToolPaletteChanged

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 58 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::OnToolPaletteChanged(FName PaletteName)
```

[Разбор связанной реализации](symbols-0181.md#sym-180287)

<a id="sym-180425"></a>

## FScriptableToolsEditorModeToolkit::HasIntegratedToolPalettes

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 59 · function

```
bool FScriptableToolsEditorModeToolkit::HasIntegratedToolPalettes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–59

```
59 Возвращает false
```

<a id="sym-180426"></a>

## FScriptableToolsEditorModeToolkit::HasExclusiveToolPalettes

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 60 · function

```
bool FScriptableToolsEditorModeToolkit::HasExclusiveToolPalettes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–60

```
60 Возвращает false
```

<a id="sym-180427"></a>

## FScriptableToolsEditorModeToolkit::GetActiveToolDisplayName

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 62 · function

```
FText FScriptableToolsEditorModeToolkit::GetActiveToolDisplayName() const
```

AST · строки 62–62

```
62 Возвращает ActiveToolName
```

<a id="sym-180428"></a>

## FScriptableToolsEditorModeToolkit::GetActiveToolMessage

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 63 · function

```
FText FScriptableToolsEditorModeToolkit::GetActiveToolMessage() const
```

AST · строки 63–63

```
63 Возвращает ActiveToolMessage
```

<a id="sym-180429"></a>

## FScriptableToolsEditorModeToolkit::EnableShowRealtimeWarning

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 65 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::EnableShowRealtimeWarning(bool bEnable)
```

[Разбор связанной реализации](symbols-0181.md#sym-180288)

<a id="sym-180430"></a>

## FScriptableToolsEditorModeToolkit::OnToolStarted

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 67 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0181.md#sym-180289)

<a id="sym-180431"></a>

## FScriptableToolsEditorModeToolkit::OnToolEnded

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 68 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0181.md#sym-180290)

<a id="sym-180432"></a>

## FScriptableToolsEditorModeToolkit::CustomizeModeDetailsViewArgs

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 70 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::CustomizeModeDetailsViewArgs(FDetailsViewArgs & ArgsInOut)
```

[Разбор связанной реализации](symbols-0181.md#sym-180252)

<a id="sym-180433"></a>

## FScriptableToolsEditorModeToolkit::OnActiveViewportChanged

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 72 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::OnActiveViewportChanged(TSharedPtr<IAssetViewport>,TSharedPtr<IAssetViewport>)
```

[Разбор связанной реализации](symbols-0181.md#sym-180291)

<a id="sym-180434"></a>

## FScriptableToolsEditorModeToolkit::InvokeUI

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 74 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::InvokeUI()
```

[Разбор связанной реализации](symbols-0181.md#sym-180284)

<a id="sym-180435"></a>

## FScriptableToolsEditorModeToolkit::ForceToolPaletteRebuild

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 76 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::ForceToolPaletteRebuild()
```

[Разбор связанной реализации](symbols-0181.md#sym-180285)

<a id="sym-180436"></a>

## FScriptableToolsEditorModeToolkit::GetActiveToolPaletteNames

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 78 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::GetActiveToolPaletteNames(TArray<FName> & OutPaletteNames)
```

[Разбор связанной реализации](symbols-0181.md#sym-180286)

<a id="sym-180437"></a>

## FScriptableToolsEditorModeToolkit::SetShowToolTagFilterBar

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 80 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::SetShowToolTagFilterBar(bool bShowToolTagFilterBarIn)
```

[Разбор связанной реализации](symbols-0181.md#sym-180301)

<a id="sym-180438"></a>

## FScriptableToolsEditorModeToolkit::RebuildModeToolBar

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 86 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::RebuildModeToolBar()
```

[Разбор связанной реализации](symbols-0181.md#sym-180293)

Комментарий исходника

```
FModeToolkit interface
```

<a id="sym-180439"></a>

## FScriptableToolsEditorModeToolkit::ShouldShowModeToolbar

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 87 · prototype

```
UE_API bool FScriptableToolsEditorModeToolkit::ShouldShowModeToolbar() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180300)

<a id="sym-180440"></a>

## FScriptableToolsEditorModeToolkit::RebuildModeToolPaletteWidgets

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 89 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::RebuildModeToolPaletteWidgets()
```

[Разбор связанной реализации](symbols-0181.md#sym-180302)

<a id="sym-180441"></a>

## FScriptableToolsEditorModeToolkit::RebuildModeToolkitBuilderPalettes

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 90 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::RebuildModeToolkitBuilderPalettes()
```

[Разбор связанной реализации](symbols-0181.md#sym-180303)

<a id="sym-180442"></a>

## FScriptableToolsEditorModeToolkit::UpdateActiveToolProperties

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 102 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::UpdateActiveToolProperties()
```

[Разбор связанной реализации](symbols-0181.md#sym-180269)

<a id="sym-180443"></a>

## FScriptableToolsEditorModeToolkit::InvalidateCachedDetailPanelState

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 103 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::InvalidateCachedDetailPanelState(UObject * ChangedObject)
```

[Разбор связанной реализации](symbols-0181.md#sym-180270)

<a id="sym-180444"></a>

## FScriptableToolsEditorModeToolkit::RegisterPalettes

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 105 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::RegisterPalettes()
```

[Разбор связанной реализации](symbols-0181.md#sym-180253)

<a id="sym-180445"></a>

## FScriptableToolsEditorModeToolkit::UpdateShowWarnings

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 130 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::UpdateShowWarnings()
```

[Разбор связанной реализации](symbols-0181.md#sym-180292)

<a id="sym-180446"></a>

## FScriptableToolsEditorModeToolkit::UpdateActiveToolCategories

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/ScriptableToolsEditorModeToolkit.h, строка 139 · prototype

```
UE_API void FScriptableToolsEditorModeToolkit::UpdateActiveToolCategories()
```

[Разбор связанной реализации](symbols-0181.md#sym-180267)

<a id="sym-180447"></a>

## UEditableScriptableToolGroupSet::UEditableScriptableToolGroupSet

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/Tags/EditableScriptableToolGroupSet.h, строка 15 · prototype

```
UEditableScriptableToolGroupSet::UEditableScriptableToolGroupSet()
```

[Разбор связанной реализации](symbols-0181.md#sym-180305)

<a id="sym-180448"></a>

## UEditableScriptableToolGroupSet::SetGroups

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/Tags/EditableScriptableToolGroupSet.h, строка 17 · prototype

```
void UEditableScriptableToolGroupSet::SetGroups(const FScriptableToolGroupSet::FGroupSet & InGroups)
```

[Разбор связанной реализации](symbols-0181.md#sym-180306)

<a id="sym-180449"></a>

## UEditableScriptableToolGroupSet::GetGroups

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/Tags/EditableScriptableToolGroupSet.h, строка 18 · prototype

```
FScriptableToolGroupSet::FGroupSet & UEditableScriptableToolGroupSet::GetGroups()
```

[Разбор связанной реализации](symbols-0181.md#sym-180307)

<a id="sym-180450"></a>

## UEditableScriptableToolGroupSet::GetGroupSetExportText

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/Tags/EditableScriptableToolGroupSet.h, строка 20 · prototype

```
FString UEditableScriptableToolGroupSet::GetGroupSetExportText()
```

[Разбор связанной реализации](symbols-0181.md#sym-180308)

<a id="sym-180451"></a>

## SScriptableToolGroupSetCombo::DECLARE_DELEGATE

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetCombo.h, строка 29 · prototype

```
SScriptableToolGroupSetCombo::DECLARE_DELEGATE(FOnChanged)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-180452"></a>

## SScriptableToolGroupSetCombo::SLATE_BEGIN_ARGS

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetCombo.h, строка 31 · function

```
SScriptableToolGroupSetCombo::SLATE_BEGIN_ARGS(SScriptableToolGroupSetCombo)
```

AST · строки 31–33

```
32 Инициализирует — : _StructPropertyHandle(nullptr), _StructPtr(nullptr)
33 Пустое тело функции.
```

<a id="sym-180453"></a>

## SScriptableToolGroupSetCombo::SLATE_EVENT

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetCombo.h, строка 34 · prototype

```
SScriptableToolGroupSetCombo::SLATE_EVENT(FOnChanged,OnChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-180454"></a>

## SScriptableToolGroupSetCombo::Construct

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetCombo.h, строка 42 · prototype

```
void SScriptableToolGroupSetCombo::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0181.md#sym-180310)

<a id="sym-180455"></a>

## SScriptableToolGroupSetCombo::ForceUpdate

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetCombo.h, строка 45 · prototype

```
void SScriptableToolGroupSetCombo::ForceUpdate()
```

[Разбор связанной реализации](symbols-0181.md#sym-180318)

Комментарий исходника

```
Used to update internal state based on underlying data by external clients
```

<a id="sym-180456"></a>

## SScriptableToolGroupSetCombo::Tick

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetCombo.h, строка 49 · prototype

```
void SScriptableToolGroupSetCombo::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0181.md#sym-180317)

<a id="sym-180457"></a>

## SScriptableToolGroupSetCombo::OnGenerateRow

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetCombo.h, строка 53 · prototype

```
TSharedRef<ITableRow> SScriptableToolGroupSetCombo::OnGenerateRow(UClass * InGroup,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0181.md#sym-180313)

Комментарий исходника

```
Returns a table row with an SScriptableToolGroupTagChip.
```

<a id="sym-180458"></a>

## SScriptableToolGroupSetCombo::OnGetMenuContent

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetCombo.h, строка 56 · prototype

```
TSharedRef<SWidget> SScriptableToolGroupSetCombo::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-0181.md#sym-180314)

Комментарий исходника

```
Instantiates the tag picker and sets it as the widget to focus for the ComboButton.
```

<a id="sym-180459"></a>

## SScriptableToolGroupSetCombo::OnClearTagClicked

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetCombo.h, строка 59 · prototype

```
FReply SScriptableToolGroupSetCombo::OnClearTagClicked(UClass * InGroup)
```

[Разбор связанной реализации](symbols-0181.md#sym-180316)

Комментарий исходника

```
Bound to/called via SScriptableToolGroupTagChip::OnClearPressed. Removes TagToClear from group set.
```

<a id="sym-180460"></a>

## SScriptableToolGroupSetCombo::RefreshListView

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetCombo.h, строка 62 · prototype

```
void SScriptableToolGroupSetCombo::RefreshListView()
```

[Разбор связанной реализации](symbols-0181.md#sym-180319)

Комментарий исходника

```
Populates ActiveGroupTags with the groups currently active on the group set.
```

<a id="sym-180461"></a>

## SScriptableToolGroupSetPicker::DECLARE_DELEGATE

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetPicker.h, строка 29 · prototype

```
SScriptableToolGroupSetPicker::DECLARE_DELEGATE(FOnChanged)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-180462"></a>

## SScriptableToolGroupSetPicker::SLATE_BEGIN_ARGS

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetPicker.h, строка 31 · function

```
SScriptableToolGroupSetPicker::SLATE_BEGIN_ARGS(SScriptableToolGroupSetPicker)
```

AST · строки 31–33

```
32 Инициализирует — : _StructPropertyHandle(nullptr)
33 Пустое тело функции.
```

<a id="sym-180463"></a>

## SScriptableToolGroupSetPicker::SLATE_EVENT

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetPicker.h, строка 34 · prototype

```
SScriptableToolGroupSetPicker::SLATE_EVENT(FOnChanged,OnChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-180464"></a>

## SScriptableToolGroupSetPicker::ForceUpdate

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetPicker.h, строка 45 · prototype

```
void SScriptableToolGroupSetPicker::ForceUpdate()
```

[Разбор связанной реализации](symbols-0181.md#sym-180331)

Комментарий исходника

```
Used to update internal state based on underlying data by external clients
```

<a id="sym-180465"></a>

## SScriptableToolGroupSetPicker::GetChildWidget

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetPicker.h, строка 48 · prototype

```
TSharedRef<SWidget> SScriptableToolGroupSetPicker::GetChildWidget()
```

[Разбор связанной реализации](symbols-0181.md#sym-180322)

<a id="sym-180466"></a>

## SScriptableToolGroupSetPicker::OnGenerateRow

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetPicker.h, строка 49 · prototype

```
TSharedRef<ITableRow> SScriptableToolGroupSetPicker::OnGenerateRow(UClass * InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0181.md#sym-180323)

<a id="sym-180467"></a>

## SScriptableToolGroupSetPicker::OnSearchStringChanged

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetPicker.h, строка 52 · prototype

```
void SScriptableToolGroupSetPicker::OnSearchStringChanged(const FText & NewString)
```

[Разбор связанной реализации](symbols-0181.md#sym-180326)

Комментарий исходника

```
Members for tracking and using search text.
```

<a id="sym-180468"></a>

## SScriptableToolGroupSetPicker::RefreshListView

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetPicker.h, строка 57 · prototype

```
void SScriptableToolGroupSetPicker::RefreshListView()
```

[Разбор связанной реализации](symbols-0181.md#sym-180327)

Комментарий исходника

```
Populate VisibleGroupTags with the correct subset of AllGroupTags given our current search text.
```

<a id="sym-180469"></a>

## SScriptableToolGroupSetPicker::PopulateVisibleClasses

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetPicker.h, строка 64 · prototype

```
void SScriptableToolGroupSetPicker::PopulateVisibleClasses()
```

[Разбор связанной реализации](symbols-0181.md#sym-180329)

Комментарий исходника

```
Queries the asset registry to get all known group tags.
```

<a id="sym-180470"></a>

## SScriptableToolGroupSetPicker::IsTagChecked

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetPicker.h, строка 70 · prototype

```
ECheckBoxState SScriptableToolGroupSetPicker::IsTagChecked(UClass * InTag)
```

[Разбор связанной реализации](symbols-0181.md#sym-180333)

Комментарий исходника

```
Functions for querying the group set for information about a particular tag.
```

<a id="sym-180471"></a>

## SScriptableToolGroupSetPicker::PopulateCheckedTags

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetPicker.h, строка 71 · prototype

```
void SScriptableToolGroupSetPicker::PopulateCheckedTags()
```

[Разбор связанной реализации](symbols-0181.md#sym-180332)

<a id="sym-180472"></a>

## SScriptableToolGroupSetPicker::OnTagChecked

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetPicker.h, строка 75 · prototype

```
void SScriptableToolGroupSetPicker::OnTagChecked(UClass * NodeChecked)
```

[Разбор связанной реализации](symbols-0181.md#sym-180334)

Комментарий исходника

```
Functions for adding/removing tags to/from the group set.
```

<a id="sym-180473"></a>

## SScriptableToolGroupSetPicker::OnTagUnchecked

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetPicker.h, строка 76 · prototype

```
void SScriptableToolGroupSetPicker::OnTagUnchecked(UClass * NodeUnchecked)
```

[Разбор связанной реализации](symbols-0181.md#sym-180335)

<a id="sym-180474"></a>

## SScriptableToolGroupSetPicker::OnUncheckAllTags

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetPicker.h, строка 77 · prototype

```
void SScriptableToolGroupSetPicker::OnUncheckAllTags()
```

[Разбор связанной реализации](symbols-0181.md#sym-180336)

<a id="sym-180475"></a>

## SScriptableToolGroupSetPicker::OnCreateNewTag

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetPicker.h, строка 78 · prototype

```
void SScriptableToolGroupSetPicker::OnCreateNewTag()
```

[Разбор связанной реализации](symbols-0181.md#sym-180338)

<a id="sym-180476"></a>

## SScriptableToolGroupSetPicker::FlushHelperGroupSet

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupSetPicker.h, строка 81 · prototype

```
void SScriptableToolGroupSetPicker::FlushHelperGroupSet() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180339)

Комментарий исходника

```
Brings the source group set to parity with HelperGroupSet. Generally called immediately after modifying HelperGroupSet.
```

<a id="sym-180477"></a>

## SScriptableToolGroupTagChip::DECLARE_DELEGATE_RetVal

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupTagChip.h, строка 19 · prototype

```
SScriptableToolGroupTagChip::DECLARE_DELEGATE_RetVal(FReply,FOnClearPressed)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnClearPressed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-180478"></a>

## SScriptableToolGroupTagChip::SLATE_BEGIN_ARGS

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupTagChip.h, строка 21 · function

```
SScriptableToolGroupTagChip::SLATE_BEGIN_ARGS(SScriptableToolGroupTagChip)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-180479"></a>

## SScriptableToolGroupTagChip::SLATE_ARGUMENT

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupTagChip.h, строка 24 · prototype

```
SScriptableToolGroupTagChip::SLATE_ARGUMENT(UClass *,TagClass)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The group subclass associated with this chip.
```

<a id="sym-180480"></a>

## SScriptableToolGroupTagChip::SScriptableToolGroupTagChip

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupTagChip.h, строка 36 · prototype

```
SScriptableToolGroupTagChip::SScriptableToolGroupTagChip()
```

[Разбор связанной реализации](symbols-0181.md#sym-180341)

<a id="sym-180481"></a>

## SScriptableToolGroupTagChip::Construct

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/SScriptableToolGroupTagChip.h, строка 37 · prototype

```
void SScriptableToolGroupTagChip::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0181.md#sym-180342)

<a id="sym-180482"></a>

## FScriptableToolGroupSetCustomization::MakeInstance

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/ScriptableToolGroupSetCustomization.h, строка 13 · prototype

```
TSharedRef<IPropertyTypeCustomization> FScriptableToolGroupSetCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0181.md#sym-180349)

<a id="sym-180483"></a>

## FScriptableToolGroupSetCustomization::CustomizeHeader

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/ScriptableToolGroupSetCustomization.h, строка 16 · prototype

```
void FScriptableToolGroupSetCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0181.md#sym-180350)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-180484"></a>

## FScriptableToolGroupSetCustomization::CustomizeChildren

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/Public/UI/ScriptableToolGroupSetCustomization.h, строка 17 · prototype

```
void FScriptableToolGroupSetCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0181.md#sym-180351)

<a id="sym-180485"></a>

## UBaseSequencerAnimTool::UBaseSequencerAnimTool

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/BaseSequencerAnimTool.cpp, строка 14 · function

```
UBaseSequencerAnimTool::UBaseSequencerAnimTool(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–16

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-180486"></a>

## FSequencerAnimToolHelpers::CreateGizmo

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/BaseSequencerAnimTool.cpp, строка 19 · function

```
void FSequencerAnimToolHelpers::CreateGizmo(const FSequencerAnimToolHelpers::FGizmoData & InData,TObjectPtr<UCombinedTransformGizmo> & OutCombinedGizmo,TObjectPtr<UTransformGizmo> & OutTRSGizmo)
```

AST · строки 19–38

```
21 Объявляет — const bool bUseNewTRS = UEditorInteractiveGizmoManager::UsesNewTRSGizmos();
22 Записывает в OutTRSGizmo значение bUseNewTRS ? UE::EditorTransformGizmoUtil::CreateTransformGizmo(InData.ToolManager, FString(), InData.Owner) : nullptr
23 Если (OutTRSGizmo)
25   Записывает в OutTRSGizmo->TransformGizmoSource значение nullptr
26   Вызывает OutTRSGizmo->SetActiveTarget(InData.TransformProxy, InData.ToolManager)
27   Если (UGizmoElementHitMultiTarget* HitMultiTarget = Cast< UGizmoElementHitMultiTarget>(OutTRSGizmo->HitTarget))
29     Записывает в HitMultiTarget->GizmoTransformProxy значение InData.TransformProxy
32 Иначе
34   Объявляет — ETransformGizmoSubElements Elements = ETransformGizmoSubElements::StandardTranslateRotate;
35   Записывает в OutCombinedGizmo значение InData.GizmoManager->CreateCustomTransformGizmo(Elements, InData.Owner, InData.InstanceIdentifier)
36   Вызывает OutCombinedGizmo->SetActiveTarget(InData.TransformProxy, InData.ToolManager)
```

<a id="sym-180487"></a>

## UMotionTrailToolBuilder::BuildTool

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 29 · function

```
UInteractiveTool * UMotionTrailToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 29–41

```
31 Объявляет — UMotionTrailTool* NewTool = NewObject<UMotionTrailTool>(SceneState.ToolManager);
32 Объявляет — UEdMode* EdMode = GetTypedOuter<UEdMode>();
33 Объявляет — FEditorModeTools* ModeManager = nullptr;
34 Если (EdMode)
36   Записывает в ModeManager значение EdMode->GetModeManager()
38 Вызывает NewTool->SetWorldGizmoModeManager(SceneState.World, SceneState.GizmoManager, ModeManager)
40 Возвращает NewTool
```

<a id="sym-180488"></a>

## UMotionTrailTool::ProcessCommandBindings

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 43 · function

```
bool UMotionTrailTool::ProcessCommandBindings(const FKey Key,const bool bRepeat) const
```

AST · строки 43–51

```
45 Если (CommandBindings.IsValid())
47   Объявляет — FModifierKeysState KeyState = FSlateApplication::Get().GetModifierKeys();
48   Возвращает CommandBindings->ProcessCommandBindings(Key, KeyState, bRepeat)
50 Возвращает false
```

<a id="sym-180489"></a>

## FMotionTrailCommands::RegisterCommands

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 53 · function

```
void FMotionTrailCommands::RegisterCommands()
```

AST · строки 53–60

```
55 Вызывает UI_COMMAND(TranslateSelectedKeysLeft, "Translate Selected Keys Left", "Translate selected keys one frame to the left", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Left))
56 Вызывает UI_COMMAND(TranslateSelectedKeysRight, "Translate Selected Keys Right", "Translate selected keys one frame to the right", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Right))
57 Вызывает UI_COMMAND(FrameSelection, "Frame Selection", "Frame camera around current key selection", EUserInterfaceActionType::Button, FInputChord(EKeys::F))
58 Вызывает UI_COMMAND(DeselectAll, "Deslect All", "Deselect All Keys", EUserInterfaceActionType::Button, FInputChord(EKeys::Escape))
```

<a id="sym-180490"></a>

## UMotionTrailTool::IsHierarchyActive

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 65 · function

```
bool UMotionTrailTool::IsHierarchyActive(const UE::SequencerAnimTools::FTrailHierarchy * Hierarchy) const
```

AST · строки 65–68

```
67 Возвращает Hierarchy && EnumHasAnyFlags(Hierarchy->GetTrailCategory(), FTrailCategoryRegistry::GetVisibleCategories())
```

<a id="sym-180491"></a>

## UMotionTrailTool::AddTrailHierarchy

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 70 · function

```
void UMotionTrailTool::AddTrailHierarchy(TSharedPtr<UE::SequencerAnimTools::FTrailHierarchy> InHierarchy)
```

AST · строки 70–73

```
72 Вызывает TrailHierarchies.Add(MoveTemp(InHierarchy))
```

<a id="sym-180492"></a>

## UMotionTrailTool::Setup

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 75 · function

```
void UMotionTrailTool::Setup()
```

AST · строки 75–121

```
77 Вызывает UInteractiveTool::Setup()
79 Записывает в LeftTarget.Target значение this
80 Записывает в LeftTarget.bIsLeft значение true
81 Записывает в RightTarget.Target значение this
82 Записывает в RightTarget.bIsLeft значение false
84 Записывает в LeftClickBehavior значение NewObject<USingleClickInputBehavior>(this)
85 Вызывает LeftClickBehavior->SetUseLeftMouseButton()
86 Вызывает LeftClickBehavior->Initialize(&LeftTarget)
87 Вызывает LeftClickBehavior->Modifiers.RegisterModifier(ShiftModifierId, FInputDeviceState::IsShiftKeyDown)
88 Вызывает LeftClickBehavior->Modifiers.RegisterModifier(CtrlModifierId, FInputDeviceState::IsCtrlKeyDown)
89 Вызывает AddInputBehavior(LeftClickBehavior)
91 Записывает в RightClickBehavior значение NewObject<USingleClickInputBehavior>(this)
92 Вызывает RightClickBehavior->SetUseRightMouseButton()
93 Вызывает RightClickBehavior->Initialize(&RightTarget)
94 Вызывает RightClickBehavior->Modifiers.RegisterModifier(ShiftModifierId, FInputDeviceState::IsShiftKeyDown)
95 Вызывает RightClickBehavior->Modifiers.RegisterModifier(CtrlModifierId, FInputDeviceState::IsCtrlKeyDown)
96 Вызывает AddInputBehavior(RightClickBehavior)
98 Записывает в TransformProxy значение NewObject<UTransformProxy>(this)
100 Вызывает TransformProxy->OnTransformChanged.AddUObject(this, &UMotionTrailTool::GizmoTransformChanged)
101 Вызывает TransformProxy->OnBeginTransformEdit.AddUObject(this, &UMotionTrailTool::GizmoTransformStarted)
102 Вызывает TransformProxy->OnEndTransformEdit.AddUObject(this, &UMotionTrailTool::GizmoTransformEnded)
104 Объявляет — FSequencerAnimToolHelpers::FGizmoData GizmoData;
105 Записывает в GizmoData.Owner значение this
106 Записывает в GizmoData.TransformProxy значение TransformProxy
107 Записывает в GizmoData.ToolManager значение GetToolManager()
108 Записывает в GizmoData.GizmoManager значение GizmoManager
109 Записывает в GizmoData.InstanceIdentifier значение UMotionTrailTool::TrailKeyTransformGizmoInstanceIdentifier
110 Вызывает FSequencerAnimToolHelpers::CreateGizmo(GizmoData, TransformGizmo, TRSGizmo)
112 Если (TRSGizmo)
114   Вызывает TRSGizmo->SetVisibility(false)
116 Иначе
116   Если (TransformGizmo)
118     Вызывает TransformGizmo->SetVisibility(false)
120 Вызывает SetupIntegration()
```

<a id="sym-180493"></a>

## UMotionTrailTool::SetupIntegration

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 123 · function

```
void UMotionTrailTool::SetupIntegration()
```

AST · строки 123–180

```
126 Записывает в OnSequencersChangedHandle значение FLevelEditorSequencerIntegration::Get().GetOnSequencersChanged().AddLambda([this] { for (const TSharedPtr<UE::SequencerAnimTools::FTrailHierarchy>& TrailHierarchy : TrailHierarchies) { TrailHierarchy->Destroy(); } TrailHierarchies.Reset(); SequencerHierarchies.Reset(); // TODO: kind of cheap for now, later should check with member TMap<ISequencer*, FTrailHierarchy*> TrackedSequencers for (TWeakPtr<ISequencer> WeakSequencer : FLevelEditorSequencerIntegration::Get().GetSequencers()) { TrailHierarchies.Add_GetRef(MakeShared<UE::SequencerAnimTools::FSequencerTrailHierarchy>(WeakSequencer))->Initialize(); SequencerHierarchies.Add(WeakSequencer.Pin().Get(), TrailHierarchies.Last().Get()); OnCreateAdditionalTrailHierarchies.Broadcast(TrailHierarchies, WeakSequencer); } })
144 Перебор — for (TWeakPtr<ISequencer> WeakSequencer : FLevelEditorSequencerIntegration::Get().GetSequencers())
146   Вызывает TrailHierarchies.Add_GetRef(MakeShared<UE::SequencerAnimTools::FSequencerTrailHierarchy>(WeakSequencer))->Initialize()
147   Вызывает SequencerHierarchies.Add(WeakSequencer.Pin().Get(), TrailHierarchies.Last().Get())
149   Вызывает OnCreateAdditionalTrailHierarchies.Broadcast(TrailHierarchies, WeakSequencer)
152 Записывает в CommandBindings значение MakeShareable(new FUICommandList)
154 Объявляет — const FMotionTrailCommands& Commands = FMotionTrailCommands::Get();
156 Вызывает CommandBindings->MapAction( Commands.TranslateSelectedKeysLeft, FExecuteAction::CreateUObject(this, &UMotionTrailTool::TranslateSelectedKeysLeft), FCanExecuteAction::CreateUObject(this, &UMotionTrailTool::SomeKeysAreSelected))
161 Вызывает CommandBindings->MapAction( Commands.TranslateSelectedKeysRight, FExecuteAction::CreateUObject(this, &UMotionTrailTool::TranslateSelectedKeysRight), FCanExecuteAction::CreateUObject(this, &UMotionTrailTool::SomeKeysAreSelected))
166 Вызывает CommandBindings->MapAction( Commands.FrameSelection, FExecuteAction::CreateUObject(this, &UMotionTrailTool::FrameSelection), FCanExecuteAction::CreateUObject(this, &UMotionTrailTool::SomeKeysAreSelected))
171 Вызывает CommandBindings->MapAction( Commands.DeselectAll, FExecuteAction::CreateUObject(this, &UMotionTrailTool::SelectNone), FCanExecuteAction::CreateUObject(this, &UMotionTrailTool::SomeKeysAreSelected))
176 Вызывает CommandBindings->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateUObject(this, &UMotionTrailTool::DeleteSelectedKeys), FCanExecuteAction::CreateUObject(this, &UMotionTrailTool::SomeKeysAreSelected))
```

<a id="sym-180494"></a>

## UMotionTrailTool::SetupIntegration::__anonf6a291370102

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 126 · function

```
UMotionTrailTool::SetupIntegration::__anonf6a291370102
```

Лямбда AST · строки 126–142

```
126 Захват лямбды — [this]
127 Перебор — for (const TSharedPtr<UE::SequencerAnimTools::FTrailHierarchy>& TrailHierarchy : TrailHierarchies)
129   Вызывает TrailHierarchy->Destroy()
132 Вызывает TrailHierarchies.Reset()
133 Вызывает SequencerHierarchies.Reset()
135 Перебор — for (TWeakPtr<ISequencer> WeakSequencer : FLevelEditorSequencerIntegration::Get().GetSequencers())
137   Вызывает TrailHierarchies.Add_GetRef(MakeShared<UE::SequencerAnimTools::FSequencerTrailHierarchy>(WeakSequencer))->Initialize()
138   Вызывает SequencerHierarchies.Add(WeakSequencer.Pin().Get(), TrailHierarchies.Last().Get())
140   Вызывает OnCreateAdditionalTrailHierarchies.Broadcast(TrailHierarchies, WeakSequencer)
```

<a id="sym-180495"></a>

## UMotionTrailTool::Shutdown

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 183 · function

```
void UMotionTrailTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 183–188

```
185 Вызывает Super::Shutdown(ShutdownType)
186 Вызывает GizmoManager->DestroyAllGizmosByOwner(this)
187 Вызывает ShutdownIntegration()
```

<a id="sym-180496"></a>

## UMotionTrailTool::ShutdownIntegration

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 190 · function

```
void UMotionTrailTool::ShutdownIntegration()
```

AST · строки 190–200

```
192 Перебор — for (TSharedPtr<UE::SequencerAnimTools::FTrailHierarchy>& TrailHierarchy : TrailHierarchies)
195   Вызывает TrailHierarchy->Destroy()
198 Вызывает TrailHierarchies.Reset()
199 Вызывает FLevelEditorSequencerIntegration::Get().GetOnSequencersChanged().Remove(OnSequencersChangedHandle)
```

<a id="sym-180497"></a>

## UMotionTrailTool::OnUpdateModifierState

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 205 · function

```
void UMotionTrailTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 205–224

```
207 Если (ModifierID == ShiftModifierId)
209   Записывает в bShiftModifierOn значение bIsOn
211 Иначе
211   Если (ModifierID == CtrlModifierId)
213     Записывает в bCtrlModifierOn значение bIsOn
215 Если (bShiftModifierOn && bCtrlModifierOn)
217   Записывает в bAltModifierOn значение true
218   Записывает в bShiftModifierOn значение false
219   Записывает в bCtrlModifierOn значение false
```

<a id="sym-180498"></a>

## UMotionTrailTool::IsHitByClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 226 · function

```
FInputRayHit UMotionTrailTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 226–242

```
228 Объявляет — FInputRayHit ReturnHit = FInputRayHit();
229 Если (GetToolManager() && GetToolManager()->GetContextQueriesAPI())
231   Если (FViewport* FocusedViewport = GetToolManager()->GetContextQueriesAPI()->GetFocusedViewport())
233     Объявляет — HHitProxy* HitResult = FocusedViewport->GetHitProxy(ClickPos.ScreenPosition.X, ClickPos.ScreenPosition.Y);
234     Записывает в ReturnHit.bHit значение ForEachActiveHierarchyUntil([&](UE::SequencerAnimTools::FTrailHierarchy& Hierarchy) { return Hierarchy.IsHitByClick(HitResult); })
241 Возвращает ReturnHit
```

<a id="sym-180499"></a>

## UMotionTrailTool::IsHitByClick::__anonf6a291370202

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 235 · function

```
UMotionTrailTool::IsHitByClick::__anonf6a291370202(UE::SequencerAnimTools::FTrailHierarchy& Hierarchy)
```

Лямбда AST · строки 235–237

```
234 Захват лямбды — [&]
236 Возвращает Hierarchy.IsHitByClick(HitResult)
```

<a id="sym-180500"></a>

## UMotionTrailTool::OnClicked

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 244 · function

```
void UMotionTrailTool::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 244–261

```
246 Объявляет — FEditorViewportClient* ViewportClient = ModeManager->GetFocusedViewportClient();
247 Объявляет — FViewport* FocusedViewport = GetToolManager()->GetContextQueriesAPI()->GetFocusedViewport();
248 Объявляет — HHitProxy* HitResult = FocusedViewport->GetHitProxy(ClickPos.ScreenPosition.X, ClickPos.ScreenPosition.Y);
250 Объявляет — UE::SequencerAnimTools::FInputClick InputClick(bAltModifierOn, bCtrlModifierOn, bShiftModifierOn);
251 Если (RightTarget.bClicked)
253   Записывает в InputClick.bIsRightMouse значение true
256 Вызывает ForEachActiveHierarchy([&](UE::SequencerAnimTools::FTrailHierarchy& Hierarchy) { Hierarchy.HandleClick(ViewportClient, HitResult, InputClick); })
260 Вызывает UpdateGizmoLocation()
```

<a id="sym-180501"></a>

## UMotionTrailTool::OnClicked::__anonf6a291370302

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 257 · function

```
UMotionTrailTool::OnClicked::__anonf6a291370302(UE::SequencerAnimTools::FTrailHierarchy& Hierarchy)
```

Лямбда AST · строки 257–259

```
256 Захват лямбды — [&]
258 Вызывает Hierarchy.HandleClick(ViewportClient, HitResult, InputClick)
```

<a id="sym-180502"></a>

## UMotionTrailTool::Render

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 264 · function

```
void UMotionTrailTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 264–270

```
266 Вызывает ForEachActiveHierarchy([&](UE::SequencerAnimTools::FTrailHierarchy& Hierarchy) { Hierarchy.GetRenderer()->Render(RenderAPI->GetSceneView(), RenderAPI->GetPrimitiveDrawInterface()); })
```

<a id="sym-180503"></a>

## UMotionTrailTool::Render::__anonf6a291370402

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 267 · function

```
UMotionTrailTool::Render::__anonf6a291370402(UE::SequencerAnimTools::FTrailHierarchy& Hierarchy)
```

Лямбда AST · строки 267–269

```
266 Захват лямбды — [&]
268 Вызывает Hierarchy.GetRenderer()->Render(RenderAPI->GetSceneView(), RenderAPI->GetPrimitiveDrawInterface())
```

<a id="sym-180504"></a>

## UMotionTrailTool::DrawHUD

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 272 · function

```
void UMotionTrailTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 272–278

```
274 Вызывает ForEachActiveHierarchy([&](UE::SequencerAnimTools::FTrailHierarchy& Hierarchy) { Hierarchy.GetRenderer()->DrawHUD(RenderAPI->GetSceneView(), Canvas); })
```

<a id="sym-180505"></a>

## UMotionTrailTool::DrawHUD::__anonf6a291370502

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 275 · function

```
UMotionTrailTool::DrawHUD::__anonf6a291370502(UE::SequencerAnimTools::FTrailHierarchy& Hierarchy)
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — [&]
276 Вызывает Hierarchy.GetRenderer()->DrawHUD(RenderAPI->GetSceneView(), Canvas)
```

<a id="sym-180506"></a>

## UMotionTrailTool::OnTick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 280 · function

```
void UMotionTrailTool::OnTick(float DeltaTime)
```

AST · строки 280–287

```
282 Вызывает ForEachActiveHierarchy([](UE::SequencerAnimTools::FTrailHierarchy& Hierarchy) { Hierarchy.Update(); })
286 Вызывает UpdateGizmoLocation()
```

<a id="sym-180507"></a>

## UMotionTrailTool::OnTick::__anonf6a291370602

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 283 · function

```
UMotionTrailTool::OnTick::__anonf6a291370602(UE::SequencerAnimTools::FTrailHierarchy& Hierarchy)
```

Лямбда AST · строки 283–285

```
282 Захват лямбды — []
284 Вызывает Hierarchy.Update()
```

<a id="sym-180508"></a>

## UMotionTrailTool::GetToolProperties

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 289 · function

```
TArray<UObject * > UMotionTrailTool::GetToolProperties(bool bEnabledOnly) const
```

AST · строки 289–292

```
291 Возвращает TArray<UObject*>()
```

<a id="sym-180509"></a>

## UMotionTrailTool::GizmoTransformStarted

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 295 · function

```
void UMotionTrailTool::GizmoTransformStarted(UTransformProxy * Proxy)
```

AST · строки 295–308

```
299 Записывает в StartDragTransform значение Proxy->GetTransform()
301 Записывает в bGizmoBeingDragged значение true
302 Записывает в bManipulatorMadeChange значение false
303 Записывает в GizmoTransform значение StartDragTransform
304 Вызывает ForEachActiveHierarchy([](UE::SequencerAnimTools::FTrailHierarchy& Hierarchy) { Hierarchy.StartTracking(); })
```

<a id="sym-180510"></a>

## UMotionTrailTool::GizmoTransformStarted::__anonf6a291370702

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 305 · function

```
UMotionTrailTool::GizmoTransformStarted::__anonf6a291370702(UE::SequencerAnimTools::FTrailHierarchy& Hierarchy)
```

Лямбда AST · строки 305–307

```
304 Захват лямбды — []
306 Вызывает Hierarchy.StartTracking()
```

<a id="sym-180511"></a>

## UMotionTrailTool::GizmoTransformChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 310 · function

```
void UMotionTrailTool::GizmoTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

AST · строки 310–334

```
312 Если (!bGizmoBeingDragged)
314   Завершает вызов без значения
316 Записывает в GizmoTransform значение Transform
317 Объявляет — FTransform Diff = Transform.GetRelativeTransform(StartDragTransform);
318 Если (Diff.Equals(FTransform::Identity, UE_KINDA_SMALL_NUMBER) == false)
320   Объявляет — FVector LocationDiff = GizmoTransform.GetLocation() - StartDragTransform.GetLocation();
321   Вызывает ForEachActiveHierarchy([&](UE::SequencerAnimTools::FTrailHierarchy& Hierarchy) { FVector WidgetLocation = Transform.GetLocation(); const bool bShiftIsDown = FSlateApplication::Get().GetModifierKeys().IsShiftDown(); if (Hierarchy.ApplyDelta(LocationDiff, GizmoTransform.GetRotation().Rotator(), WidgetLocation, bShiftIsDown)) { bManipulatorMadeChange = true; } })
330   Записывает в StartDragTransform значение Transform
331   Вызывает UpdateGizmoLocation()
```

<a id="sym-180512"></a>

## UMotionTrailTool::GizmoTransformChanged::__anonf6a291370802

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 322 · function

```
UMotionTrailTool::GizmoTransformChanged::__anonf6a291370802(UE::SequencerAnimTools::FTrailHierarchy& Hierarchy)
```

Лямбда AST · строки 322–329

```
321 Захват лямбды — [&]
323 Объявляет — FVector WidgetLocation = Transform.GetLocation();
324 Объявляет — const bool bShiftIsDown = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
325 Если (Hierarchy.ApplyDelta(LocationDiff, GizmoTransform.GetRotation().Rotator(), WidgetLocation, bShiftIsDown))
327   Записывает в bManipulatorMadeChange значение true
```

<a id="sym-180513"></a>

## UMotionTrailTool::GizmoTransformEnded

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 336 · function

```
void UMotionTrailTool::GizmoTransformEnded(UTransformProxy * Proxy)
```

AST · строки 336–353

```
338 Вызывает ForEachActiveHierarchy([](UE::SequencerAnimTools::FTrailHierarchy& Hierarchy) { Hierarchy.EndTracking(); })
342 Если (bManipulatorMadeChange && TransactionIndex != INDEX_NONE)
346 Иначе
346   Если (TransactionIndex != INDEX_NONE)
350 Записывает в bGizmoBeingDragged значение false
351 Записывает в bManipulatorMadeChange значение false
352 Вызывает UpdateGizmoLocation()
```

<a id="sym-180514"></a>

## UMotionTrailTool::GizmoTransformEnded::__anonf6a291370902

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 339 · function

```
UMotionTrailTool::GizmoTransformEnded::__anonf6a291370902(UE::SequencerAnimTools::FTrailHierarchy& Hierarchy)
```

Лямбда AST · строки 339–341

```
338 Захват лямбды — []
340 Вызывает Hierarchy.EndTracking()
```

<a id="sym-180515"></a>

## UMotionTrailTool::UpdateGizmoVisibility

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 355 · function

```
void UMotionTrailTool::UpdateGizmoVisibility()
```

AST · строки 355–374

```
357 Объявляет — auto IsAnythingSelected = [this]() { return ForEachActiveHierarchyUntil([](UE::SequencerAnimTools::FTrailHierarchy& Hierarchy) { return Hierarchy.IsAnythingSelected(); }); };
365 Если (TransformGizmo)
367   Вызывает TransformGizmo->SetVisibility(IsAnythingSelected())
370 Если (TRSGizmo)
372   Вызывает TRSGizmo->SetVisibility(IsAnythingSelected())
```

<a id="sym-180516"></a>

## UMotionTrailTool::UpdateGizmoVisibility::__anonf6a291370a02

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 358 · function

```
UMotionTrailTool::UpdateGizmoVisibility::__anonf6a291370a02()
```

Лямбда AST · строки 358–363

```
357 Захват лямбды — [this]
359 Возвращает ForEachActiveHierarchyUntil([](UE::SequencerAnimTools::FTrailHierarchy& Hierarchy) { return Hierarchy.IsAnythingSelected(); })
```

<a id="sym-180517"></a>

## UMotionTrailTool::UpdateGizmoVisibility::__anonf6a291370a02::__anonf6a291370b02

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 360 · function

```
UMotionTrailTool::UpdateGizmoVisibility::__anonf6a291370a02::__anonf6a291370b02(UE::SequencerAnimTools::FTrailHierarchy& Hierarchy)
```

Лямбда AST · строки 360–362

```
359 Захват лямбды — []
361 Возвращает Hierarchy.IsAnythingSelected()
```

<a id="sym-180518"></a>

## UMotionTrailTool::UpdateGizmoLocation

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 376 · function

```
void UMotionTrailTool::UpdateGizmoLocation()
```

AST · строки 376–433

```
378 Вызывает UpdateGizmoVisibility()
380 Объявляет — auto GetNewLocation = [this]() { FVector NewGizmoLocation(0., 0., 0.); int NumSelected = 0; TOptional<FQuat> NewRotation; FQuat LocalRotation; ForEachActiveHierarchy([&NumSelected, &LocalRotation, &NewRotation, &NewGizmoLocation](UE::SequencerAnimTools::FTrailHierarchy& Hierarchy) { FVector Location; if (Hierarchy.IsAnythingSelected(Location, LocalRotation)) { NewGizmoLocation += Location; if (NewRotation.IsSet() == false) { NewRotation = LocalRotation; } ++NumSelected; } }); if (NumSelected > 0)//-V547 { NewGizmoLocation /= (double)NumSelected; LocalRotation = NewRotation.GetValue(); } return TPair<FVector, FQuat>(NewGizmoLocation, LocalRotation); };
406 Объявляет — TPair<FVector, FQuat> LocRot = GetNewLocation();
407 Вызывает GizmoTransform.SetLocation(LocRot.Key)
408 Вызывает GizmoTransform.SetRotation(LocRot.Value)
408 Операция — ;
410 Если (TransformGizmo)
412   Вызывает TransformGizmo->ReinitializeGizmoTransform(GizmoTransform)
415 Если (TRSGizmo)
417   Объявляет — UInteractiveToolManager* ToolManager = GetToolManager();
418   Объявляет — const IToolsContextQueriesAPI* ToolsContextQueries = ToolManager ? ToolManager->GetContextQueriesAPI() : nullptr;
419   Объявляет — const bool bWorld = ToolsContextQueries ? ToolsContextQueries->GetCurrentCoordinateSystem() == EToolContextCoordinateSystem::World : false;
422   Объявляет — TGuardValue<bool> PivotModeGuard(TransformProxy->bSetPivotMode, true);
423   Если (bWorld)
425     Объявляет — const FTransform TransformNoRot(FQuat::Identity, GizmoTransform.GetTranslation(), GizmoTransform.GetScale3D());
426     Вызывает TransformProxy->SetTransform(TransformNoRot)
428   Иначе
430     Вызывает TransformProxy->SetTransform(GizmoTransform)
```

<a id="sym-180519"></a>

## UMotionTrailTool::UpdateGizmoLocation::__anonf6a291370c02

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 381 · function

```
UMotionTrailTool::UpdateGizmoLocation::__anonf6a291370c02()
```

Лямбда AST · строки 381–405

```
380 Захват лямбды — [this]
382 Объявляет — FVector NewGizmoLocation(0., 0., 0.);
383 Объявляет — int NumSelected = 0;
384 Объявляет — TOptional<FQuat> NewRotation;
385 Объявляет — FQuat LocalRotation;
386 Вызывает ForEachActiveHierarchy([&NumSelected, &LocalRotation, &NewRotation, &NewGizmoLocation](UE::SequencerAnimTools::FTrailHierarchy& Hierarchy) { FVector Location; if (Hierarchy.IsAnythingSelected(Location, LocalRotation)) { NewGizmoLocation += Location; if (NewRotation.IsSet() == false) { NewRotation = LocalRotation; } ++NumSelected; } })
399 Если (NumSelected > 0)
401   Обновляет NewGizmoLocation операцией /= с (double)NumSelected
402   Записывает в LocalRotation значение NewRotation.GetValue()
404 Возвращает TPair<FVector, FQuat>(NewGizmoLocation, LocalRotation)
```

<a id="sym-180520"></a>

## UMotionTrailTool::UpdateGizmoLocation::__anonf6a291370c02::__anonf6a291370d02

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 387 · function

```
UMotionTrailTool::UpdateGizmoLocation::__anonf6a291370c02::__anonf6a291370d02(UE::SequencerAnimTools::FTrailHierarchy& Hierarchy)
```

Лямбда AST · строки 387–398

```
386 Захват лямбды — [&NumSelected, &LocalRotation, &NewRotation, &NewGizmoLocation]
388 Объявляет — FVector Location;
389 Если (Hierarchy.IsAnythingSelected(Location, LocalRotation))
391   Обновляет NewGizmoLocation операцией += с Location
392   Если (NewRotation.IsSet() == false)
394     Записывает в NewRotation значение LocalRotation
396   Операция — ++NumSelected
```

<a id="sym-180521"></a>

## UMotionTrailTool::TranslateSelectedKeysLeft

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 436 · function

```
void UMotionTrailTool::TranslateSelectedKeysLeft()
```

AST · строки 436–446

```
438 Если (SomeKeysAreSelected())
440   Объявляет — const FScopedTransaction Transaction(LOCTEXT("TranslateSelectedKeysLeft", "Translate Selected Keys Left"));
441   Вызывает ForEachActiveHierarchy([](UE::SequencerAnimTools::FTrailHierarchy& Hierarchy) { Hierarchy.TranslateSelectedKeys(false); })
```

<a id="sym-180522"></a>

## UMotionTrailTool::TranslateSelectedKeysLeft::__anonf6a291370e02

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 442 · function

```
UMotionTrailTool::TranslateSelectedKeysLeft::__anonf6a291370e02(UE::SequencerAnimTools::FTrailHierarchy& Hierarchy)
```

Лямбда AST · строки 442–444

```
441 Захват лямбды — []
443 Вызывает Hierarchy.TranslateSelectedKeys(false)
```

<a id="sym-180523"></a>

## UMotionTrailTool::TranslateSelectedKeysRight

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 448 · function

```
void UMotionTrailTool::TranslateSelectedKeysRight()
```

AST · строки 448–458

```
450 Если (SomeKeysAreSelected())
452   Объявляет — const FScopedTransaction Transaction(LOCTEXT("TranslateSelectedKeysRight", "Translate Selected Keys Right"));
453   Вызывает ForEachActiveHierarchy([](UE::SequencerAnimTools::FTrailHierarchy& Hierarchy) { Hierarchy.TranslateSelectedKeys(true); })
```

<a id="sym-180524"></a>

## UMotionTrailTool::TranslateSelectedKeysRight::__anonf6a291370f02

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 454 · function

```
UMotionTrailTool::TranslateSelectedKeysRight::__anonf6a291370f02(UE::SequencerAnimTools::FTrailHierarchy& Hierarchy)
```

Лямбда AST · строки 454–456

```
453 Захват лямбды — []
455 Вызывает Hierarchy.TranslateSelectedKeys(true)
```

<a id="sym-180525"></a>

## UMotionTrailTool::FrameSelection

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 460 · function

```
void UMotionTrailTool::FrameSelection()
```

AST · строки 460–483

```
462 Если (SomeKeysAreSelected())
464   Объявляет — FBox Bounds(EForceInit::ForceInit);
465   Объявляет — TArray<FVector> Positions;
466   Вызывает ForEachActiveHierarchy([&](UE::SequencerAnimTools::FTrailHierarchy& Hierarchy) { if (Hierarchy.IsAnythingSelected(Positions, true)) { for (const FVector Pos : Positions) { Bounds += Pos; Bounds += Pos + FVector::OneVector * 5.f; Bounds += Pos - FVector::OneVector * 5.f; } } })
478   Если (Bounds.IsValid)
480     Вызывает GEditor->MoveViewportCamerasToBox(Bounds, true)
```

<a id="sym-180526"></a>

## UMotionTrailTool::FrameSelection::__anonf6a291371002

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 467 · function

```
UMotionTrailTool::FrameSelection::__anonf6a291371002(UE::SequencerAnimTools::FTrailHierarchy& Hierarchy)
```

Лямбда AST · строки 467–477

```
466 Захват лямбды — [&]
468 Если (Hierarchy.IsAnythingSelected(Positions, true))
470   Перебор — for (const FVector Pos : Positions)
472     Обновляет Bounds операцией += с Pos
473     Обновляет Bounds операцией += с Pos + FVector::OneVector * 5.f
474     Обновляет Bounds операцией += с Pos - FVector::OneVector * 5.f
```

<a id="sym-180527"></a>

## UMotionTrailTool::SelectNone

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 485 · function

```
void UMotionTrailTool::SelectNone()
```

AST · строки 485–494

```
487 Если (SomeKeysAreSelected())
489   Вызывает ForEachActiveHierarchy([](UE::SequencerAnimTools::FTrailHierarchy& Hierarchy) { Hierarchy.SelectNone(); })
```

<a id="sym-180528"></a>

## UMotionTrailTool::SelectNone::__anonf6a291371102

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 490 · function

```
UMotionTrailTool::SelectNone::__anonf6a291371102(UE::SequencerAnimTools::FTrailHierarchy& Hierarchy)
```

Лямбда AST · строки 490–492

```
489 Захват лямбды — []
491 Вызывает Hierarchy.SelectNone()
```

<a id="sym-180529"></a>

## UMotionTrailTool::DeleteSelectedKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 496 · function

```
void UMotionTrailTool::DeleteSelectedKeys()
```

AST · строки 496–507

```
498 Если (SomeKeysAreSelected())
500   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteSelectedKeys", "Delete Selected Keys"));
502   Вызывает ForEachActiveHierarchy([](UE::SequencerAnimTools::FTrailHierarchy& Hierarchy) { Hierarchy.DeleteSelectedKeys(); })
```

<a id="sym-180530"></a>

## UMotionTrailTool::DeleteSelectedKeys::__anonf6a291371202

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 503 · function

```
UMotionTrailTool::DeleteSelectedKeys::__anonf6a291371202(UE::SequencerAnimTools::FTrailHierarchy& Hierarchy)
```

Лямбда AST · строки 503–505

```
502 Захват лямбды — []
504 Вызывает Hierarchy.DeleteSelectedKeys()
```

<a id="sym-180531"></a>

## UMotionTrailTool::SomeKeysAreSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 509 · function

```
bool UMotionTrailTool::SomeKeysAreSelected() const
```

AST · строки 509–515

```
511 Возвращает ForEachActiveHierarchyUntil([](UE::SequencerAnimTools::FTrailHierarchy& Hierarchy) { return Hierarchy.IsAnythingSelected(); })
```

<a id="sym-180532"></a>

## UMotionTrailTool::SomeKeysAreSelected::__anonf6a291371302

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/MotionTrailTool.cpp, строка 512 · function

```
UMotionTrailTool::SomeKeysAreSelected::__anonf6a291371302(UE::SequencerAnimTools::FTrailHierarchy& Hierarchy)
```

Лямбда AST · строки 512–514

```
511 Захват лямбды — []
513 Возвращает Hierarchy.IsAnythingSelected()
```

<a id="sym-180533"></a>

## UE::SequencerAnimTools::HMotionTrailMovieSceneKeyProxy::DECLARE_HIT_PROXY

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 26 · prototype

```
UE::SequencerAnimTools::HMotionTrailMovieSceneKeyProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-180534"></a>

## UE::SequencerAnimTools::HMotionTrailMovieSceneKeyProxy::HMotionTrailMovieSceneKeyProxy

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 31 · function

```
UE::SequencerAnimTools::HMotionTrailMovieSceneKeyProxy::HMotionTrailMovieSceneKeyProxy(const FGuid & InGuid,const FTransform & InTransform,FTrailKeyInfo * InKeyInfo)
```

AST · строки 31–36

```
31 Инициализирует — : HBaseTrailProxy(InGuid, HPP_UI), Transform(InTransform), KeyInfo(InKeyInfo)
35 Пустое тело функции.
```

<a id="sym-180535"></a>

## UE::SequencerAnimTools::IMPLEMENT_HIT_PROXY

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 39 · prototype

```
UE::SequencerAnimTools::IMPLEMENT_HIT_PROXY(HMotionTrailMovieSceneKeyProxy,HBaseTrailProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-180536"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::Render

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 41 · function

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::Render(const FGuid & Guid,const FSceneView * View,FPrimitiveDrawInterface * PDI,bool bTrailsIsEvaluating)
```

AST · строки 41–99

```
43 Объявляет — const bool bIsVisible = (UMotionTrailToolOptions::GetTrailOptions()->bShowKeys);
45 Если (!bIsVisible|| PDI == nullptr)
47   Вызывает ClearSelection()
48   Завершает вызов без значения
50 Объявляет — const FTransform OffsetTransform = FTransform::Identity;
51 Объявляет — const FTransform ParentSpaceTransform = OwningTrail->GetParentSpaceTransform();
52 Объявляет — const bool bHitTesting = PDI && PDI->IsHitTesting();
53 Объявляет — float KeySize = UMotionTrailToolOptions::GetTrailOptions()->KeySize;
54 Объявляет — TOptional<FVector> LastPoint;
55 Объявляет — const float TrailThickness = UMotionTrailToolOptions::GetTrailOptions()->TrailThickness;
56 Объявляет — const FLinearColor TrailColor = UMotionTrailToolOptions::GetTrailOptions()->DefaultColor;
58 Объявляет — const bool bIsPerspective = (View->ViewMatrices.GetViewToClip().M[3][3] < 1.0f) ? true : false;
59 Если (bIsPerspective)
61   Объявляет — const float ZoomFactor = FMath::Min<float>(View->ViewMatrices.GetViewToClip().M[0][0], View->ViewMatrices.GetViewToClip().M[1][1]);
62   Записывает в KeySize значение KeySize / ZoomFactor
64 Перебор — for (const TPair<FFrameNumber, TUniquePtr<FTrailKeyInfo>>& FrameKeyPair : Keys.Keys)
66   Если (CachedViewFrameRange.Contains(FrameKeyPair.Value->FrameNumber))
69     Объявляет — FLinearColor KeyColor = CachedSelection.Contains(FrameKeyPair.Value.Get()) ? UMotionTrailToolOptions::GetTrailOptions()->SelectedKeyColor : UMotionTrailToolOptions::GetTrailOptions()->KeyColor;
70     Объявляет — const FTransform Transform = FrameKeyPair.Value->Transform * OffsetTransform * ParentSpaceTransform;
71     Если (bTrailsIsEvaluating)
73       Если (LastPoint.IsSet())
75         Объявляет — const FVector CurPoint = Transform.GetLocation();
76         Вызывает PDI->DrawLine(LastPoint.GetValue(), CurPoint, TrailColor, SDPG_Foreground, TrailThickness)
77         Записывает в LastPoint значение CurPoint
79       Иначе
81         Записывает в LastPoint значение Transform.GetLocation()
86     Если (bHitTesting)
88       Вызывает PDI->SetHitProxy(new HMotionTrailMovieSceneKeyProxy(Guid, Transform, FrameKeyPair.Value.Get()))
91     Вызывает PDI->DrawPoint(Transform.GetLocation(), KeyColor, KeySize, SDPG_MAX)
93     Если (bHitTesting)
95       Вызывает PDI->SetHitProxy(nullptr)
```

<a id="sym-180537"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::DrawHUD

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 101 · function

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::DrawHUD(const FSceneView * View,FCanvas * Canvas)
```

AST · строки 101–104

```
103 Завершает вызов без значения
```

<a id="sym-180538"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::IsSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 106 · function

```
bool UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::IsSelected(FVector & OutVectorPosition,FQuat & OutRotation) const
```

AST · строки 106–116

```
108 Если (CachedSelection.Num() > 0)
110   Вызывает UpdateSelectedKeysTransform()
111   Записывает в OutVectorPosition значение SelectedKeysTransform.GetLocation()
112   Записывает в OutRotation значение SelectedKeysTransform.GetRotation()
113   Возвращает true
115 Возвращает false
```

<a id="sym-180539"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::GetSelectedKeyPositions

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 118 · function

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::GetSelectedKeyPositions(TArray<FVector> & OutPositions) const
```

AST · строки 118–131

```
120 Если (CachedSelection.Num() > 0)
123   Объявляет — const FTransform OffsetTransform = FTransform::Identity;
124   Объявляет — const FTransform ParentSpaceTransform = OwningTrail->GetParentSpaceTransform();
125   Перебор — for (FTrailKeyInfo* KeyInfo : CachedSelection)
127     Объявляет — const FTransform Transform = KeyInfo->Transform * OffsetTransform * ParentSpaceTransform;
128     Вызывает OutPositions.Add(Transform.GetLocation())
```

<a id="sym-180540"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::IsSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 133 · function

```
bool UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::IsSelected() const
```

AST · строки 133–136

```
135 Возвращает (CachedSelection.Num() > 0)
```

<a id="sym-180541"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::HandleClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 138 · function

```
bool UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::HandleClick(const FGuid & Guid,FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy,FInputClick Click)
```

AST · строки 138–182

```
141 Если (HMotionTrailMovieSceneKeyProxy* HitProxy = HitProxyCast<HMotionTrailMovieSceneKeyProxy>(InHitProxy))
143   Если (HitProxy->KeyInfo && HitProxy->Guid == Guid)
147     Если (Click.bShiftIsDown)
149       Вызывает CachedSelection.Add(HitProxy->KeyInfo)
151     Иначе
151       Если (Click.bCtrlIsDown)
153         Если (CachedSelection.Contains(HitProxy->KeyInfo))
155           Вызывает CachedSelection.Remove(HitProxy->KeyInfo)
157         Иначе
159           Вызывает CachedSelection.Add(HitProxy->KeyInfo)
162       Иначе
164         Вызывает CachedSelection.Reset()
165         Вызывает CachedSelection.Add(HitProxy->KeyInfo)
169   Иначе
171     Если (Click.bShiftIsDown == false && Click.bCtrlIsDown == false)
173       Вызывает CachedSelection.Reset()
175     Возвращает false
177   Вызывает UpdateSelectedKeysTransform()
178   Возвращает true
180 Вызывает CachedSelection.Reset()
181 Возвращает false
```

<a id="sym-180542"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::UpdateSelectedKeysTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 184 · function

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::UpdateSelectedKeysTransform() const
```

AST · строки 184–206

```
186 Если (CachedSelection.Num() > 0)
189   Объявляет — TOptional<FQuat> NewRotation;
190   Объявляет — const FTransform OffsetTransform = FTransform::Identity;
191   Объявляет — const FTransform ParentSpaceTransform = OwningTrail->GetParentSpaceTransform();
192   Объявляет — FVector NewGizmoLocation = FVector::ZeroVector;
193   Перебор — for (FTrailKeyInfo* KeyInfo : CachedSelection)
195     Объявляет — const FTransform Transform = KeyInfo->Transform * OffsetTransform * ParentSpaceTransform;
196     Обновляет NewGizmoLocation операцией += с Transform.GetLocation()
197     Если (NewRotation.IsSet() == false)
199       Записывает в NewRotation значение Transform.GetRotation()
202   Обновляет NewGizmoLocation операцией /= с (double)CachedSelection.Num()
203   Вызывает SelectedKeysTransform.SetLocation(NewGizmoLocation)
204   Вызывает SelectedKeysTransform.SetRotation(NewRotation.GetValue())
```

<a id="sym-180543"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::OnSectionChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 208 · function

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::OnSectionChanged()
```

AST · строки 208–217

```
210 Если (ShouldRebuildKeys())
212   Вызывает ClearSelection()
213   Вызывает BuildKeys()
216 Вызывает DirtyKeyTransforms()
```

<a id="sym-180544"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::BuildKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 219 · function

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::BuildKeys()
```

AST · строки 219–275

```
221 Объявляет — TArray<FFrameNumber> KeyTimes = SelectedKeyTimes();
222 Вызывает Keys.Reset()
223 Вызывает CachedSelection.Reset()
224 Если (OwningTrail->GetChannelOffset() == INDEX_NONE)
226   Завершает вызов без значения
228 Объявляет — UMovieSceneSection* AbsoluteTransformSection = OwningTrail->GetSection();
229 Объявляет — int32 MaxChannel = (int32)ETransformChannel::TranslateZ;
230 Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = AbsoluteTransformSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
231 Если (DoubleChannels.Num() > MaxChannel)
233   Записывает в DoubleChannels значение DoubleChannels.Slice(OwningTrail->GetChannelOffset(), MaxChannel + 1)
234   Цикл — for (int32 ChannelIdx = 0; ChannelIdx <= MaxChannel; ChannelIdx++)
236     Объявляет — FMovieSceneDoubleChannel* DoubleChannel = DoubleChannels[ChannelIdx];
237     Цикл — for (int32 Idx = 0; Idx < DoubleChannel->GetNumKeys(); Idx++)
239       Объявляет — FFrameNumber CurTime = DoubleChannel->GetTimes()[Idx];
241       Если (!Keys.Contains(CurTime))
243         Объявляет — TUniquePtr<FTrailKeyInfo> TempKeyInfo = MakeUnique<FTrailKeyInfo>(CurTime, AbsoluteTransformSection, OwningTrail);
244         Вызывает Keys.Add(MoveTemp(CurTime), MoveTemp(TempKeyInfo))
249 Иначе
251   Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = AbsoluteTransformSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
252   Если (FloatChannels.Num() > MaxChannel)
254     Записывает в FloatChannels значение FloatChannels.Slice(OwningTrail->GetChannelOffset(), MaxChannel + 1)
255     Цикл — for (int32 ChannelIdx = 0; ChannelIdx <= MaxChannel; ChannelIdx++)
257       Объявляет — FMovieSceneFloatChannel* FloatChannel = FloatChannels[ChannelIdx];
258       Цикл — for (int32 Idx = 0; Idx < FloatChannel->GetNumKeys(); Idx++)
260         Объявляет — FFrameNumber CurTime = FloatChannel->GetTimes()[Idx];
262         Если (!Keys.Contains(CurTime))
264           Объявляет — TUniquePtr<FTrailKeyInfo> TempKeyInfo = MakeUnique<FTrailKeyInfo>(CurTime, AbsoluteTransformSection, OwningTrail);
265           Вызывает Keys.Add(MoveTemp(CurTime), MoveTemp(TempKeyInfo))
271 Если (KeyTimes.Num() > 0)
273   Вызывает SelectKeyTimes(KeyTimes,false)
```

<a id="sym-180545"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::GetSelectedKeyHandles

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 277 · function

```
TArray<FKeyHandle> UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::GetSelectedKeyHandles(FMovieSceneChannel * Channel)
```

AST · строки 277–292

```
279 Объявляет — TArray<FKeyHandle> TotalKeyHandles;
280 Перебор — for (const FTrailKeyInfo* KeyInfo : CachedSelection)
282   Объявляет — TRange<FFrameNumber> FrameRange(KeyInfo->FrameNumber, KeyInfo->FrameNumber);
283   Объявляет — TArray<FKeyHandle> KeyHandles;
284   Объявляет — TArray<FFrameNumber> KeyTimes;
285   Вызывает Channel->GetKeys(FrameRange, &KeyTimes, &KeyHandles)
286   Перебор — for (FKeyHandle& Handle : KeyHandles)
288     Вызывает TotalKeyHandles.Add(Handle)
291 Возвращает TotalKeyHandles
```

<a id="sym-180546"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::TranslateSelectedKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 294 · function

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::TranslateSelectedKeys(bool bRight)
```

AST · строки 294–375

```
296 Если (OwningTrail->GetChannelOffset() == INDEX_NONE)
298   Завершает вызов без значения
300 Объявляет — UMovieSceneSection* Section = OwningTrail->GetSection();
301 Если (CachedSelection.Num() > 0 && Section && Section->TryModify())
303   Вызывает Section->Modify()
304   Объявляет — int32 Shift = bRight ? 1 : -1;
305   Объявляет — FFrameNumber Delta = FQualifiedFrameTime(Shift, OwningTrail->GetSequencer()->GetFocusedDisplayRate()).ConvertTo(OwningTrail->GetSequencer()->GetFocusedTickResolution()).RoundToFrame();
306   Объявляет — TRange<FFrameNumber> SectionNewBounds = Section->GetRange();
307   Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = Section->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
308   Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = Section->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
309   Объявляет — bool bIsFloat = false;
310   Объявляет — int32 MaxChannel = (int32)ETransformChannel::TranslateZ;
311   Если (DoubleChannels.Num() > MaxChannel)
313     Записывает в bIsFloat значение false
314     Записывает в DoubleChannels значение DoubleChannels.Slice(OwningTrail->GetChannelOffset(), MaxChannel + 1)
316   Иначе
316     Если (FloatChannels.Num() > MaxChannel)
318       Записывает в bIsFloat значение true
319       Записывает в FloatChannels значение FloatChannels.Slice(OwningTrail->GetChannelOffset(), MaxChannel + 1)
321     Иначе
323       Завершает вызов без значения
325   Цикл — for (int32 ChannelIdx = 0; ChannelIdx <= MaxChannel; ChannelIdx++)
327     Объявляет — TArray<FFrameNumber> KeyTimes;
328     Объявляет — FMovieSceneChannel* Channel = nullptr;
329     Если (bIsFloat)
331       Записывает в Channel значение FloatChannels[ChannelIdx]
333     Иначе
335       Записывает в Channel значение DoubleChannels[ChannelIdx]
337     Объявляет — TArray<FKeyHandle> KeyHandles = GetSelectedKeyHandles(Channel);
338     Если (KeyHandles.Num() > 0)
340       Вызывает KeyTimes.SetNum(KeyHandles.Num())
341       Вызывает Channel->GetKeyTimes(KeyHandles, KeyTimes)
342       Объявляет — FFrameNumber LowestFrameTime = KeyTimes[0];
343       Объявляет — FFrameNumber HighestFrameTime = KeyTimes[0];
346       Перебор — for (FFrameNumber& Time : KeyTimes)
348         Объявляет — FFrameTime KeyTime = Time;
349         Обновляет Time операцией += с Delta
350         Если (Time < LowestFrameTime)
352           Записывает в LowestFrameTime значение Time
354         Если (Time > HighestFrameTime)
356           Записывает в HighestFrameTime значение Time
359       Записывает в SectionNewBounds значение TRange<FFrameNumber>::Hull(SectionNewBounds, TRange<FFrameNumber>(LowestFrameTime, HighestFrameTime + 1))
360       Вызывает Section->SetRange(SectionNewBounds)
361       Вызывает Channel->SetKeyTimes(KeyHandles, KeyTimes)
366   Перебор — for (FTrailKeyInfo* KeyInfo : CachedSelection)
368     Обновляет KeyInfo->FrameNumber операцией += с Delta
370   Вызывает BuildKeys()
372   Вызывает OwningTrail->GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
373   Вызывает UpdateSelectedKeysTransform()
```

<a id="sym-180547"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::DeleteSelectedKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 377 · function

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::DeleteSelectedKeys()
```

AST · строки 377–424

```
379 Если (OwningTrail->GetChannelOffset() == INDEX_NONE)
381   Завершает вызов без значения
383 Объявляет — UMovieSceneSection* Section = OwningTrail->GetSection();
384 Если (CachedSelection.Num() > 0 && Section && Section->TryModify())
386   Вызывает Section->Modify()
387   Объявляет — bool bIsFloat = true;
388   Объявляет — int32 MaxChannel = (int32)ETransformChannel::TranslateZ;
389   Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = Section->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
390   Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = Section->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
392   Если (DoubleChannels.Num() > 0)
394     Записывает в DoubleChannels значение DoubleChannels.Slice(OwningTrail->GetChannelOffset(), MaxChannel + 1)
395     Записывает в bIsFloat значение false
397   Иначе
397     Если (FloatChannels.Num() > 0)
399       Записывает в FloatChannels значение FloatChannels.Slice(OwningTrail->GetChannelOffset(), MaxChannel + 1)
400       Записывает в bIsFloat значение true
402     Иначе
404       Завершает вызов без значения
406   Цикл — for (int32 ChannelIdx = 0; ChannelIdx <= MaxChannel; ChannelIdx++)
408     Объявляет — FMovieSceneChannel* Channel = nullptr;
409     Если (bIsFloat)
411       Записывает в Channel значение FloatChannels[ChannelIdx]
413     Иначе
415       Записывает в Channel значение DoubleChannels[ChannelIdx]
417     Объявляет — TArray<FKeyHandle> KeyHandles = GetSelectedKeyHandles(Channel);
418     Вызывает Channel->DeleteKeys(KeyHandles)
420   Вызывает OwningTrail->GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
421   Вызывает CachedSelection.Reset()
422   Вызывает UpdateSelectedKeysTransform()
```

<a id="sym-180548"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::FindKey

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 426 · function

```
FTrailKeyInfo * UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::FindKey(const FFrameNumber & FrameNumber) const
```

AST · строки 426–446

```
428 Объявляет — const TUniquePtr<FTrailKeyInfo>* KeyInfo = Keys.Find(FrameNumber);
429 Если (KeyInfo != nullptr)
431   Возвращает (KeyInfo->Get())
434 Записывает в KeyInfo значение Keys.Find(FrameNumber + 1)
435 Если (KeyInfo != nullptr)
437   Возвращает (KeyInfo->Get())
439 Записывает в KeyInfo значение Keys.Find(FrameNumber -1)
440 Если (KeyInfo != nullptr)
442   Возвращает (KeyInfo->Get())
445 Возвращает nullptr
```

<a id="sym-180549"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::SelectedKeyTimes

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 448 · function

```
TArray<FFrameNumber> UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::SelectedKeyTimes() const
```

AST · строки 448–456

```
450 Объявляет — TArray<FFrameNumber> Frames;
451 Перебор — for (const FTrailKeyInfo* KeyInfo : CachedSelection)
453   Вызывает Frames.Add(KeyInfo->FrameNumber)
455 Возвращает Frames
```

<a id="sym-180550"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::SelectKeyTimes

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 458 · function

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::SelectKeyTimes(const TArray<FFrameNumber> & Frames,bool KeepSelection)
```

AST · строки 458–472

```
460 Если (KeepSelection == false)
462   Вызывает CachedSelection.Reset()
464 Перебор — for (const FFrameNumber& FrameNumber : Frames)
466   Объявляет — FTrailKeyInfo* KeyInfo = FindKey(FrameNumber);
467   Если (KeyInfo)
469     Вызывает CachedSelection.Add(KeyInfo)
```

<a id="sym-180551"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::GetTimesFromModifiedTimes

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 474 · function

```
TArray<FFrameNumber> UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::GetTimesFromModifiedTimes(const TArray<FFrameNumber> & ModifiedFrames,const FFrameNumber & LastFrame,const FFrameNumber & Step)
```

AST · строки 474–545

```
476 Объявляет — TArray<FFrameNumber> TotalModifiedFrames;
477 Объявляет — TSet<int32> Indices;
478 Объявляет — bool bAddLastKey = false;
480 Перебор — for (const FFrameNumber& FrameNumber : ModifiedFrames)
482   Объявляет — int32 Index = Keys.FindIndex(FrameNumber);
483   Если (Index == INDEX_NONE)
485     Возвращает TotalModifiedFrames
487   Иначе
489     Если (Index - 2 >= 0)
491       Если (Indices.Contains(Index - 2) == false)
493         Вызывает Indices.Add(Index - 2)
496     Если (Index - 1 >= 0)
498       Если (Indices.Contains(Index - 1) == false)
500         Вызывает Indices.Add(Index - 1)
503     Если (Indices.Contains(Index) == false)
505       Вызывает Indices.Add(Index)
507     Если (Index + 1 < Keys.Num())
509       Если (Indices.Contains(Index + 1) == false)
511         Вызывает Indices.Add(Index + 1)
513       Если (Index + 2 == Keys.Num())
515         Записывает в bAddLastKey значение true
518     Иначе
520       Записывает в bAddLastKey значение true
524 Перебор — for (int32 Index : Indices)
526   Объявляет — TUniquePtr<FTrailKeyInfo>* FirstKeyInfo = Keys.FindFromIndex(Index);
527   Объявляет — TUniquePtr<FTrailKeyInfo>* SecondKeyInfo = Keys.FindFromIndex(Index + 1);
528   Если (FirstKeyInfo && FirstKeyInfo->IsValid() && SecondKeyInfo && SecondKeyInfo->IsValid())
530     Цикл — for (FFrameNumber Frame = FirstKeyInfo->Get()->FrameNumber; Frame < SecondKeyInfo->Get()->FrameNumber; Frame += Step)
532       Вызывает TotalModifiedFrames.Add(Frame)
537 Если (bAddLastKey)
539   Цикл — for (FFrameNumber Frame = TotalModifiedFrames[TotalModifiedFrames.Num() - 1]; Frame <= LastFrame; Frame += Step)
541     Вызывает TotalModifiedFrames.Add(Frame)
544 Возвращает TotalModifiedFrames
```

<a id="sym-180552"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::ShouldRebuildKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 547 · function

```
bool UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::ShouldRebuildKeys()
```

AST · строки 547–597

```
549 Если (OwningTrail->GetChannelOffset() == INDEX_NONE)
551   Возвращает false
553 Объявляет — TMap<FFrameNumber, TSet<ETransformChannel>> KeyTimes;
554 Объявляет — int32 MaxChannel = (int32)ETransformChannel::TranslateZ;
555 Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = OwningTrail->GetSection()->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
556 Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = OwningTrail->GetSection()->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
557 Если (DoubleChannels.Num() > MaxChannel)
559   Записывает в DoubleChannels значение DoubleChannels.Slice(OwningTrail->GetChannelOffset(), MaxChannel + 1)
560   Цикл — for (int32 ChannelIdx = 0; ChannelIdx <= MaxChannel; ChannelIdx++)
562     Объявляет — FMovieSceneDoubleChannel* DoubleChannel = DoubleChannels[ChannelIdx];
563     Цикл — for (int32 Idx = 0; Idx < DoubleChannel->GetNumKeys(); Idx++)
565       Объявляет — const FFrameNumber CurTime = DoubleChannel->GetTimes()[Idx];
566       Вызывает KeyTimes.FindOrAdd(CurTime).Add(ETransformChannel(ChannelIdx))
570 Иначе
570   Если (FloatChannels.Num() > MaxChannel)
572     Записывает в FloatChannels значение FloatChannels.Slice(OwningTrail->GetChannelOffset(), MaxChannel + 1)
573     Цикл — for (int32 ChannelIdx = 0; ChannelIdx <= MaxChannel; ChannelIdx++)
575       Объявляет — FMovieSceneFloatChannel* FloatChannel = FloatChannels[ChannelIdx];
576       Цикл — for (int32 Idx = 0; Idx < FloatChannel->GetNumKeys(); Idx++)
578         Объявляет — const FFrameNumber CurTime = FloatChannel->GetTimes()[Idx];
579         Вызывает KeyTimes.FindOrAdd(CurTime).Add(ETransformChannel(ChannelIdx))
584 Если (KeyTimes.Num() != Keys.Num())
586   Возвращает true
589 Перебор — for (const TPair<FFrameNumber, TSet<ETransformChannel>>& TimeKeyPair : KeyTimes)
591   Если (!Keys.Contains(TimeKeyPair.Key))
593     Возвращает true
596 Возвращает false
```

<a id="sym-180553"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::ClearSelection

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 599 · function

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::ClearSelection()
```

Передаёт управление CachedSelection.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 599–602

```
601 Вызывает CachedSelection.Reset()
```

<a id="sym-180554"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::DirtyKeyTransforms

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 604 · function

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::DirtyKeyTransforms()
```

AST · строки 604–610

```
606 Перебор — for (const TPair<FFrameNumber, TUniquePtr<FTrailKeyInfo>>& FrameKeyPair : Keys.Keys)
608   Записывает в FrameKeyPair.Value->bDirty значение true
```

<a id="sym-180555"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::UpdateViewRange

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 611 · function

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::UpdateViewRange(const TRange<FFrameNumber> & InViewRange)
```

Выполняет присваивание CachedViewFrameRange из InViewRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 611–614

```
613 Записывает в CachedViewFrameRange значение InViewRange
```

<a id="sym-180556"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::UpdateKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 616 · function

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::UpdateKeys()
```

AST · строки 616–626

```
618 Перебор — for (const TPair<FFrameNumber, TUniquePtr<FTrailKeyInfo>>& FrameKeyPair : Keys.Keys)
620   Если (FrameKeyPair.Value->bDirty)
622     Вызывает FrameKeyPair.Value->UpdateKeyTransform(EGetKeyFrom::FromTrailCache)
625 Вызывает UpdateSelectedKeysTransform()
```

<a id="sym-180557"></a>

## UE::SequencerAnimTools::FTrailKeyInfo::FTrailKeyInfo

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 628 · function

```
UE::SequencerAnimTools::FTrailKeyInfo::FTrailKeyInfo(const FFrameNumber InFrameNumber,UMovieSceneSection * InSection,FMovieSceneTransformTrail * InOwningTrail)
```

AST · строки 628–667

```
628 Инициализирует — : IdxMap() , FrameNumber(InFrameNumber) , bDirty(true) , OwningTrail(InOwningTrail)
634 Если (OwningTrail->GetChannelOffset() == INDEX_NONE)
636   Завершает вызов без значения
638 Объявляет — int32 MaxChannel = (int32)ETransformChannel::TranslateZ;
639 Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = InSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
640 Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = InSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
642 Если (DoubleChannels.Num() > MaxChannel)
644   Записывает в DoubleChannels значение DoubleChannels.Slice(OwningTrail->GetChannelOffset(), MaxChannel + 1)
645   Цикл — for (int32 Idx = 0; Idx <= MaxChannel; Idx++)
647     Объявляет — const int32 FoundIdx = DoubleChannels[Idx]->GetData().FindKey(InFrameNumber);
648     Если (FoundIdx != INDEX_NONE)
650       Вызывает IdxMap.Add(ETransformChannel(Idx), DoubleChannels[Idx]->GetData().GetHandle(FoundIdx))
654 Иначе
654   Если (FloatChannels.Num() > MaxChannel)
656     Записывает в FloatChannels значение FloatChannels.Slice(OwningTrail->GetChannelOffset(), MaxChannel + 1)
657     Цикл — for (int32 Idx = 0; Idx <= MaxChannel; Idx++)
659       Объявляет — const int32 FoundIdx = FloatChannels[Idx]->GetData().FindKey(InFrameNumber);
660       Если (FoundIdx != INDEX_NONE)
662         Вызывает IdxMap.Add(ETransformChannel(Idx), FloatChannels[Idx]->GetData().GetHandle(FoundIdx))
```

<a id="sym-180558"></a>

## UE::SequencerAnimTools::FTrailKeyInfo::UpdateKeyTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.cpp, строка 669 · function

```
void UE::SequencerAnimTools::FTrailKeyInfo::UpdateKeyTransform(EGetKeyFrom UpdateType)
```

AST · строки 669–676

```
671 Записывает в bDirty значение false
672 Если (UpdateType == EGetKeyFrom::FromTrailCache)
674   Вызывает OwningTrail->Interp(FrameNumber, Transform, ParentTransform)
```

<a id="sym-180559"></a>

## UE::SequencerAnimTools::FTrailKeyInfo::FTrailKeyInfo

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 50 · prototype

```
UE::SequencerAnimTools::FTrailKeyInfo::FTrailKeyInfo(const FFrameNumber InFrameNumber,UMovieSceneSection * InSection,FMovieSceneTransformTrail * InOwningTrail)
```

[Разбор связанной реализации](symbols-0181.md#sym-180557)

<a id="sym-180560"></a>

## UE::SequencerAnimTools::FTrailKeyInfo::UpdateKeyTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 54 · prototype

```
void UE::SequencerAnimTools::FTrailKeyInfo::UpdateKeyTransform(EGetKeyFrom UpdateType)
```

[Разбор связанной реализации](symbols-0181.md#sym-180558)

Комментарий исходника

```
Re-eval transform or use given one
```

<a id="sym-180561"></a>

## UE::SequencerAnimTools::FSortedKeys::FKeyForward::operator ()

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 72 · function

```
const FFrameNumber & UE::SequencerAnimTools::FSortedKeys::FKeyForward::operator ()(const TPair<FFrameNumber,TUniquePtr<FTrailKeyInfo>> & Pair) const
```

Границы Ctags · строки 72–75

```
74 Возвращает Pair.Key
```

<a id="sym-180562"></a>

## UE::SequencerAnimTools::FSortedKeys::FindIndex

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 78 · function

```
int32 UE::SequencerAnimTools::FSortedKeys::FindIndex(FFrameNumber Key) const
```

AST · строки 78–81

```
80 Возвращает Algo::BinarySearchBy(Keys, Key, FKeyForward())
```

<a id="sym-180563"></a>

## UE::SequencerAnimTools::FSortedKeys::Find

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 83 · function

```
const TUniquePtr<FTrailKeyInfo> * UE::SequencerAnimTools::FSortedKeys::Find(FFrameNumber Key) const
```

AST · строки 83–91

```
85 Объявляет — int32 Index = FindIndex(Key);
86 Если (Index == INDEX_NONE)
88   Возвращает nullptr
90 Иначе
90   Возвращает &(Keys[Index].Value)
```

<a id="sym-180564"></a>

## UE::SequencerAnimTools::FSortedKeys::FindIndex

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 93 · function

```
int32 UE::SequencerAnimTools::FSortedKeys::FindIndex(FFrameNumber Key)
```

AST · строки 93–96

```
95 Возвращает Algo::BinarySearchBy(Keys, Key, FKeyForward())
```

<a id="sym-180565"></a>

## UE::SequencerAnimTools::FSortedKeys::FindFromIndex

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 97 · function

```
TUniquePtr<FTrailKeyInfo> * UE::SequencerAnimTools::FSortedKeys::FindFromIndex(int32 Index)
```

AST · строки 97–104

```
99 Если (Index >= 0 && Index < Keys.Num())
101   Возвращает &(Keys[Index].Value)
103 Возвращает nullptr
```

<a id="sym-180566"></a>

## UE::SequencerAnimTools::FSortedKeys::Find

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 105 · function

```
TUniquePtr<FTrailKeyInfo> * UE::SequencerAnimTools::FSortedKeys::Find(FFrameNumber Key)
```

AST · строки 105–113

```
107 Объявляет — int32 Index = FindIndex(Key);
108 Если (Index == INDEX_NONE)
110   Возвращает nullptr
112 Иначе
112   Возвращает &(Keys[Index].Value)
```

<a id="sym-180567"></a>

## UE::SequencerAnimTools::FSortedKeys::Contains

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 114 · function

```
bool UE::SequencerAnimTools::FSortedKeys::Contains(FFrameNumber Key) const
```

AST · строки 114–121

```
116 Если (Find(Key))
118   Возвращает true
120 Возвращает false
```

<a id="sym-180568"></a>

## UE::SequencerAnimTools::FSortedKeys::Empty

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 123 · function

```
void UE::SequencerAnimTools::FSortedKeys::Empty(int32 ExpectedNumElements=0)
```

Передаёт управление Keys.Empty с аргументами ExpectedNumElements. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает Keys.Empty(ExpectedNumElements)
```

<a id="sym-180569"></a>

## UE::SequencerAnimTools::FSortedKeys::Reset

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 128 · function

```
void UE::SequencerAnimTools::FSortedKeys::Reset()
```

Передаёт управление Keys.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает Keys.Reset()
```

<a id="sym-180570"></a>

## UE::SequencerAnimTools::FSortedKeys::Shrink

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 133 · function

```
void UE::SequencerAnimTools::FSortedKeys::Shrink()
```

Передаёт управление Keys.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает Keys.Shrink()
```

<a id="sym-180571"></a>

## UE::SequencerAnimTools::FSortedKeys::Reserve

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 138 · function

```
void UE::SequencerAnimTools::FSortedKeys::Reserve(int32 Number)
```

Передаёт управление Keys.Reserve с аргументами Number. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает Keys.Reserve(Number)
```

<a id="sym-180572"></a>

## UE::SequencerAnimTools::FSortedKeys::IsEmpty

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 143 · function

```
bool UE::SequencerAnimTools::FSortedKeys::IsEmpty() const
```

Возвращает результат Keys.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает Keys.IsEmpty()
```

<a id="sym-180573"></a>

## UE::SequencerAnimTools::FSortedKeys::Num

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 148 · function

```
int32 UE::SequencerAnimTools::FSortedKeys::Num() const
```

Возвращает результат Keys.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает Keys.Num()
```

<a id="sym-180574"></a>

## UE::SequencerAnimTools::FSortedKeys::FindChecked

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 153 · function

```
TUniquePtr<FTrailKeyInfo> & UE::SequencerAnimTools::FSortedKeys::FindChecked(FFrameNumber Key)
```

Границы Ctags · строки 153–158

```
155 Объявляет — TUniquePtr<FTrailKeyInfo>* Value = Find(Key);
156 Вызывает check(Value != nullptr)
157 Возвращает *Value
```

<a id="sym-180575"></a>

## UE::SequencerAnimTools::FSortedKeys::FindChecked

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 160 · function

```
const TUniquePtr<FTrailKeyInfo> & UE::SequencerAnimTools::FSortedKeys::FindChecked(FFrameNumber Key) const
```

Границы Ctags · строки 160–165

```
162 Объявляет — const TUniquePtr<FTrailKeyInfo>* Value = Find(Key);
163 Вызывает check(Value != nullptr)
164 Возвращает *Value
```

<a id="sym-180576"></a>

## UE::SequencerAnimTools::FSortedKeys::operator []

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 167 · function

```
TUniquePtr<FTrailKeyInfo> & UE::SequencerAnimTools::FSortedKeys::operator [](FFrameNumber Key)
```

Возвращает результат FindChecked с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 167–170

```
169 Возвращает FindChecked(Key)
```

<a id="sym-180577"></a>

## UE::SequencerAnimTools::FSortedKeys::operator []

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 171 · function

```
const TUniquePtr<FTrailKeyInfo> & UE::SequencerAnimTools::FSortedKeys::operator [](FFrameNumber Key) const
```

Возвращает результат FindChecked с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 171–174

```
173 Возвращает FindChecked(Key)
```

<a id="sym-180578"></a>

## UE::SequencerAnimTools::FSortedKeys::AllocateMemoryForEmplace

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 176 · function

```
TPair<FFrameNumber,TUniquePtr<FTrailKeyInfo>> * UE::SequencerAnimTools::FSortedKeys::AllocateMemoryForEmplace(FFrameNumber && InKey)
```

Границы Ctags · строки 176–186

```
178 Объявляет — int32 InsertIndex = Algo::LowerBoundBy(Keys, InKey, FKeyForward());
179 Вызывает check(InsertIndex >= 0 && InsertIndex <= Keys.Num())
181 Объявляет — TPair<FFrameNumber, TUniquePtr<FTrailKeyInfo>>* DataPtr = nullptr;
183 Вызывает Keys.InsertUninitialized(InsertIndex, 1)
184 Записывает в DataPtr значение Keys.GetData() + InsertIndex
185 Возвращает DataPtr
```

<a id="sym-180579"></a>

## UE::SequencerAnimTools::FSortedKeys::Add

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 188 · function

```
TUniquePtr<FTrailKeyInfo> & UE::SequencerAnimTools::FSortedKeys::Add(FFrameNumber && InKey,TUniquePtr<FTrailKeyInfo> && InValue)
```

Границы Ctags · строки 188–195

```
190 Объявляет — TPair<FFrameNumber, TUniquePtr<FTrailKeyInfo>>* DataPtr = AllocateMemoryForEmplace(MoveTemp(InKey));
192 Операция — new(DataPtr) TPair<FFrameNumber, TUniquePtr<FTrailKeyInfo>>(TPairInitializer<FFrameNumber&&, TUniquePtr<FTrailKeyInfo>&&>(Forward<FFrameNumber>(InKey), Forward< TUniquePtr<FTrailKeyInfo>>(InValue)))
194 Возвращает DataPtr->Value
```

<a id="sym-180580"></a>

## UE::SequencerAnimTools::FSortedKeys::GetAllKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 197 · function

```
void UE::SequencerAnimTools::FSortedKeys::GetAllKeys(TArray<FTrailKeyInfo * > & OutKeys)
```

AST · строки 197–205

```
199 Вызывает OutKeys.SetNum(Keys.Num())
200 Объявляет — int32 Index = 0;
201 Перебор — for (TPair < FFrameNumber, TUniquePtr<FTrailKeyInfo>>& Pair : Keys)
203   Записывает в OutKeys[Index++] значение Pair.Value.Get()
```

<a id="sym-180581"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::FMotionTraiMovieScenelKeyTool

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 213 · function

```
UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::FMotionTraiMovieScenelKeyTool(FMovieSceneTransformTrail * InOwningTrail)
```

AST · строки 213–215

```
214 Инициализирует — : OwningTrail(InOwningTrail), SelectedKeysTransform(FTransform::Identity)
215 Пустое тело функции.
```

<a id="sym-180582"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::~FMotionTraiMovieScenelKeyTool

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 216 · prototype

```
UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::~FMotionTraiMovieScenelKeyTool()
```

Явное объявление · строки 216–216

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-180583"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::Render

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 218 · prototype

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::Render(const FGuid & Guid,const FSceneView * View,FPrimitiveDrawInterface * PDI,bool bTrailIsEvaluating)
```

[Разбор связанной реализации](symbols-0181.md#sym-180536)

<a id="sym-180584"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::DrawHUD

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 219 · prototype

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::DrawHUD(const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0181.md#sym-180537)

<a id="sym-180585"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::HandleClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 221 · prototype

```
bool UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::HandleClick(const FGuid & Guid,FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,FInputClick Click)
```

[Разбор связанной реализации](symbols-0181.md#sym-180541)

<a id="sym-180586"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::StartDragging

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 222 · function

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::StartDragging()
```

Границы Ctags · строки 222–222

```
222 Пустое тело функции.
```

<a id="sym-180587"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::IsSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 223 · prototype

```
bool UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::IsSelected(FVector & OutVectorPosition,FQuat & OutRotation) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180538)

<a id="sym-180588"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::GetSelectedKeyPositions

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 224 · prototype

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::GetSelectedKeyPositions(TArray<FVector> & OutPositions) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180539)

<a id="sym-180589"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::IsSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 225 · prototype

```
bool UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::IsSelected() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180540)

<a id="sym-180590"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::OnSectionChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 226 · prototype

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::OnSectionChanged()
```

[Разбор связанной реализации](symbols-0181.md#sym-180543)

<a id="sym-180591"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::UpdateKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 227 · prototype

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::UpdateKeys()
```

[Разбор связанной реализации](symbols-0181.md#sym-180556)

<a id="sym-180592"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::UpdateViewRange

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 228 · prototype

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::UpdateViewRange(const TRange<FFrameNumber> & InViewRange)
```

[Разбор связанной реализации](symbols-0181.md#sym-180555)

<a id="sym-180593"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::ClearSelection

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 229 · prototype

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::ClearSelection()
```

[Разбор связанной реализации](symbols-0181.md#sym-180553)

<a id="sym-180594"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::FindKey

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 230 · prototype

```
FTrailKeyInfo * UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::FindKey(const FFrameNumber & FrameNumber) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180548)

<a id="sym-180595"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::SelectedKeyTimes

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 231 · prototype

```
TArray<FFrameNumber> UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::SelectedKeyTimes() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180549)

<a id="sym-180596"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::SelectKeyTimes

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 232 · prototype

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::SelectKeyTimes(const TArray<FFrameNumber> & Frames,bool KeepSelection)
```

[Разбор связанной реализации](symbols-0181.md#sym-180550)

<a id="sym-180597"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::SelectKeyInfo

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 233 · function

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::SelectKeyInfo(FTrailKeyInfo * KeyInfo)
```

Передаёт управление CachedSelection.Add с аргументами KeyInfo. Сам вызов записан как отдельная инструкция.

AST · строки 233–233

```
233 Вызывает CachedSelection.Add(KeyInfo)
```

<a id="sym-180598"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::GetSelectedKeysTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 234 · function

```
FTransform UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::GetSelectedKeysTransform() const
```

AST · строки 234–234

```
234 Возвращает SelectedKeysTransform
```

<a id="sym-180599"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::TranslateSelectedKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 235 · prototype

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::TranslateSelectedKeys(bool bRight)
```

[Разбор связанной реализации](symbols-0181.md#sym-180546)

<a id="sym-180600"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::DeleteSelectedKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 236 · prototype

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::DeleteSelectedKeys()
```

[Разбор связанной реализации](symbols-0181.md#sym-180547)

<a id="sym-180601"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::IsAllSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 237 · function

```
bool UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::IsAllSelected() const
```

AST · строки 237–237

```
237 Возвращает Keys.Num() == CachedSelection.Num()
```

<a id="sym-180602"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::GetAllKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 238 · function

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::GetAllKeys(TArray<FTrailKeyInfo * > & OutKeys)
```

Передаёт управление Keys.GetAllKeys с аргументами OutKeys. Сам вызов записан как отдельная инструкция.

AST · строки 238–238

```
238 Вызывает Keys.GetAllKeys(OutKeys)
```

<a id="sym-180603"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::GetSortedKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 239 · function

```
const FSortedKeys & UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::GetSortedKeys() const
```

Границы Ctags · строки 239–239

```
239 Возвращает Keys
```

<a id="sym-180604"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::GetTimesFromModifiedTimes

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 240 · prototype

```
TArray<FFrameNumber> UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::GetTimesFromModifiedTimes(const TArray<FFrameNumber> & Frames,const FFrameNumber & LastFrame,const FFrameNumber & Step)
```

[Разбор связанной реализации](symbols-0181.md#sym-180551)

<a id="sym-180605"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::UpdateSelectedKeysTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 243 · prototype

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::UpdateSelectedKeysTransform() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180542)

<a id="sym-180606"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::ShouldRebuildKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 244 · prototype

```
bool UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::ShouldRebuildKeys()
```

[Разбор связанной реализации](symbols-0181.md#sym-180552)

<a id="sym-180607"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::BuildKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 245 · prototype

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::BuildKeys()
```

[Разбор связанной реализации](symbols-0181.md#sym-180544)

<a id="sym-180608"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::DirtyKeyTransforms

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 246 · prototype

```
void UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::DirtyKeyTransforms()
```

[Разбор связанной реализации](symbols-0181.md#sym-180554)

<a id="sym-180609"></a>

## UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::GetSelectedKeyHandles

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MotionTrailMovieSceneKey.h, строка 247 · prototype

```
TArray<FKeyHandle> UE::SequencerAnimTools::FMotionTraiMovieScenelKeyTool::GetSelectedKeyHandles(FMovieSceneChannel * Channel)
```

[Разбор связанной реализации](symbols-0181.md#sym-180545)

<a id="sym-180610"></a>

## UE::SequencerAnimTools::GetComponentFromSocketOrBoneName

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 49 · function

```
USceneComponent * UE::SequencerAnimTools::GetComponentFromSocketOrBoneName(const AActor * InActor,const FName & InSocketName)
```

AST · строки 49–68

```
51 Если (USceneComponent* SkeletalMeshComponent = Cast<USceneComponent>(InActor->GetComponentByClass(USkeletalMeshComponent::StaticClass())))
53   Если (SkeletalMeshComponent->DoesSocketExist(InSocketName))
55     Возвращает SkeletalMeshComponent
59 Объявляет — TInlineComponentArray<USceneComponent*> Components(InActor);
60 Перебор — for (USceneComponent* Component : Components)
62   Если (Component->DoesSocketExist(InSocketName))
64     Возвращает Component
67 Возвращает nullptr
```

<a id="sym-180611"></a>

## UE::SequencerAnimTools::FOptionalParentSpace::SetSpace

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 70 · function

```
void UE::SequencerAnimTools::FOptionalParentSpace::SetSpace(TSharedPtr<ISequencer> & InSequencer,AActor * InActor,const FName & InComponentName)
```

AST · строки 70–133

```
72 Если (InActor)
74   Записывает в bIsValid значение true
75   Записывает в ComponentName значение NAME_None
76   Записывает в SpaceBindingID значение FGuid()
77   Записывает в ParentSpace.Actor.Actor значение InActor
80   Записывает в ParentSpace.Actor.Component значение nullptr
81   Записывает в ParentSpace.Actor.SocketName значение NAME_None
82   Если (InComponentName != NAME_None)
84     Если (USceneComponent* Component = GetComponentFromName(InActor, InComponentName))
86       Записывает в ParentSpace.Actor.Component значение Component
87       Записывает в ComponentName значение InComponentName
89     Иначе
89       Если (USceneComponent* SocketComponent = GetComponentFromSocketOrBoneName(InActor, InComponentName))
92         Записывает в ParentSpace.Actor.Component значение SocketComponent
93         Записывает в ParentSpace.Actor.SocketName значение InComponentName
94         Записывает в ComponentName значение SocketComponent->GetFName()
98   Если (ParentSpace.WorldTransforms.IsValid() == false)
100     Записывает в ParentSpace.WorldTransforms значение MakeShared<FArrayOfTransforms>()
102   Если (ParentSpace.ParentTransforms.IsValid() == false)
104     Записывает в ParentSpace.ParentTransforms значение MakeShared<FArrayOfTransforms>()
107   Объявляет — FMovieSceneEvaluationState* State = InSequencer.IsValid() ? InSequencer->GetEvaluationState() : nullptr;
108   Если (State == nullptr)
110     Завершает вызов без значения
113   Объявляет — TArray<FMovieSceneObjectBindingID> Bindings;
114   Объявляет — USceneComponent* SpaceComponent = ParentSpace.Actor.Component.Get();
115   Если (SpaceComponent)
117     Вызывает State->FilterObjectBindings(SpaceComponent, *InSequencer, &Bindings)
119   Если (Bindings.Num() <= 0)
122     Объявляет — AActor* ParentActor = SpaceComponent ? SpaceComponent->GetOwner() : InActor;
123     Если (ParentActor)
125       Вызывает State->FilterObjectBindings(ParentActor, *InSequencer, &Bindings)
128   Если (Bindings.Num() > 0)
130     Записывает в SpaceBindingID значение Bindings[0].GetGuid()
```

<a id="sym-180612"></a>

## UE::SequencerAnimTools::FOptionalParentSpace::GetComponentFromName

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 135 · function

```
USceneComponent * UE::SequencerAnimTools::FOptionalParentSpace::GetComponentFromName(const AActor * InActor,const FName & InComponentName)
```

AST · строки 135–146

```
137 Объявляет — TInlineComponentArray<USceneComponent*> Components(InActor);
138 Перебор — for (USceneComponent* Component : Components)
140   Если (Component->GetFName() == InComponentName)
142     Возвращает Component
145 Возвращает nullptr
```

<a id="sym-180613"></a>

## UE::SequencerAnimTools::FOptionalParentSpace::ClearSpace

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 148 · function

```
void UE::SequencerAnimTools::FOptionalParentSpace::ClearSpace()
```

AST · строки 148–157

```
150 Записывает в bIsValid значение false
151 Записывает в ParentSpace.Actor.Actor значение nullptr
152 Записывает в ParentSpace.Actor.Component значение nullptr
153 Записывает в ParentSpace.Actor.SocketName значение NAME_None
154 Записывает в SpaceBindingID значение FGuid()
155 Записывает в ComponentName значение NAME_None
156 Записывает в SpaceTransformDependencies значение FSequencerTransformDependencies()
```

<a id="sym-180614"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::FMovieSceneTransformTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 166 · function

```
UE::SequencerAnimTools::FMovieSceneTransformTrail::FMovieSceneTransformTrail(const FGuid & InBindingID,USceneComponent * InOwner,const bool bInIsVisible,TWeakObjectPtr<UMovieSceneTrack> InWeakTrack,TSharedPtr<ISequencer> InSequencer)
```

AST · строки 166–183

```
167 Инициализирует — : FTrail(InOwner) , WeakSequencer(InSequencer) , bIsSelected(false) , bIsOffsetMode(false) , bIsTracking(false) , BindingID(InBindingID) , MainTrack(InWeakTrack)
175 Записывает в KeyTool значение MakeUnique< FMotionTraiMovieScenelKeyTool>(this)
178 Записывает в CalculatedArrayOfTransforms значение MakeShared<FArrayOfTransforms>()
179 Записывает в ArrayOfTransforms значение MakeShared<FArrayOfTransforms>()
180 Записывает в ParentArrayOfTransforms значение MakeShared<FArrayOfTransforms>()
182 Записывает в DrawInfo значение MakeUnique<FTrajectoryDrawInfo>(UMotionTrailToolOptions::GetTrailOptions()->TrailStyle, UMotionTrailToolOptions::GetTrailOptions()->DefaultColor, ArrayOfTransforms, ParentSpace.ParentSpace.WorldTransforms)
```

<a id="sym-180615"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::~FMovieSceneTransformTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 185 · function

```
UE::SequencerAnimTools::FMovieSceneTransformTrail::~FMovieSceneTransformTrail()
```

Передаёт управление ExitOffsetMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает ExitOffsetMode()
```

<a id="sym-180616"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::HasStartedEvaluating

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 190 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::HasStartedEvaluating()
```

Выполняет присваивание PreviousCachedDrawData из CachedDrawData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 190–193

```
192 Записывает в PreviousCachedDrawData значение CachedDrawData
```

<a id="sym-180617"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::UpdateFinished

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 195 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::UpdateFinished(const TRange<FFrameNumber> & Range,const TArray<int32> & IndicesToCalcluate,bool bDoneCalculating)
```

AST · строки 195–244

```
197 Вызывает FTrail::UpdateFinished(Range, IndicesToCalcluate, bDoneCalculating)
198 Если (HasOffsetTransform() == false)
200   Цикл — for (int32 Count = 0; Count < IndicesToCalcluate.Num(); ++Count)
202     Объявляет — int32 Index = IndicesToCalcluate[Count];
203     Записывает в ArrayOfTransforms->Transforms[Index] значение CalculatedArrayOfTransforms->Transforms[Index]
206 Иначе
208   Объявляет — TSet<int32> CalculatedIndices;
209   Цикл — for (int32 Count = 0; Count < IndicesToCalcluate.Num(); ++Count)
211     Объявляет — int32 Index = IndicesToCalcluate[Count];
212     Если (CalculatedIndices.Contains(Index) == false)
214       Вызывает CalculatedIndices.Add(Index)
215       Записывает в ArrayOfTransforms->Transforms[Index] значение OffsetTransform * CalculatedArrayOfTransforms->Transforms[Index]
220 Если (ParentSpace.bIsValid && IndicesToCalcluate.Num() > 0)
222   Объявляет — TSet<int32> CalculatedIndices;
223   Цикл — for (int32 Count = 0; Count < IndicesToCalcluate.Num(); ++Count)
225     Объявляет — int32 Index = IndicesToCalcluate[Count];
226     Если (CalculatedIndices.Contains(Index) == false)
228       Вызывает CalculatedIndices.Add(Index)
229       Записывает в ArrayOfTransforms->Transforms[Index] значение ArrayOfTransforms->Transforms[Index].GetRelativeTransform(ParentSpace.ParentSpace.WorldTransforms->Transforms[Index])
230       Записывает в ParentArrayOfTransforms->Transforms[Index] значение ParentArrayOfTransforms->Transforms[Index].GetRelativeTransform(ParentSpace.ParentSpace.WorldTransforms->Transforms[Index])
235 Если (bDoneCalculating)
237   Записывает в bIsTracking значение false
239 Если (bIsTracking == false)
241   Вызывает KeyTool->DirtyKeyTransforms()
242   Вызывает KeyTool->UpdateKeys()
```

<a id="sym-180618"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetBoundObjects

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 245 · function

```
TArray<UObject * > UE::SequencerAnimTools::FMovieSceneTransformTrail::GetBoundObjects(TSharedPtr<ISequencer> & InSequencerPtr,const FGuid & InGuid)
```

AST · строки 245–262

```
247 Объявляет — TArray<UObject*> BoundObjects;
248 Если (InSequencerPtr.IsValid())
250   Объявляет — FMovieSceneSequenceID SequenceId = InSequencerPtr->GetEvaluationState()->FindSequenceId(InSequencerPtr->GetFocusedMovieSceneSequence());
251   Объявляет — FMovieSceneObjectBindingID ObjectBinding = UE::MovieScene::FFixedObjectBindingID(InGuid, SequenceId);
253   Перебор — for (TWeakObjectPtr<> WeakObject : ObjectBinding.ResolveBoundObjects(InSequencerPtr->GetFocusedTemplateID(), *InSequencerPtr))
255     Если (WeakObject.IsValid())
257       Вызывает BoundObjects.Add(WeakObject.Get())
261 Возвращает BoundObjects
```

<a id="sym-180619"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::CheckAndUpdateObjects

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 264 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::CheckAndUpdateObjects()
```

AST · строки 264–308

```
266 Если (TSharedPtr<ISequencer> SequencerPtr = GetSequencer())
268   Объявляет — TArray<UObject*> BoundObjects;
269   Если (Owner.IsValid() == false)
271     Записывает в BoundObjects значение GetBoundObjects(SequencerPtr, BindingID)
272     Если (BoundObjects.Num() > 0)
274       Если (AActor* Actor = Cast<AActor>(BoundObjects[0]))
276         Записывает в Owner значение Actor->GetRootComponent()
278       Иначе
278         Если (USceneComponent* Comp = Cast<USceneComponent>(BoundObjects[0]))
280           Записывает в Owner значение Comp
283     Вызывает BoundObjects.SetNum(0)
285   Если (ParentSpace.bIsValid && ( (ParentSpace.ParentSpace.Actor.Actor.IsValid() == false) || (ParentSpace.ComponentName.IsNone() == false && ParentSpace.ParentSpace.Actor.Component.IsValid() == false) ))
288     Записывает в BoundObjects значение GetBoundObjects(SequencerPtr, ParentSpace.SpaceBindingID)
289     Если (BoundObjects.Num() > 0)
291       Если (AActor* Actor = Cast<AActor>(BoundObjects[0]))
293         Записывает в ParentSpace.ParentSpace.Actor.Actor значение Actor
294         Если (ParentSpace.ComponentName.IsNone() == false)
296           Объявляет — USceneComponent* Component = FOptionalParentSpace::GetComponentFromName(Actor, ParentSpace.ComponentName);
297           Записывает в ParentSpace.ParentSpace.Actor.Component значение Component
300       Иначе
300         Если (USceneComponent* Comp = Cast<USceneComponent>(BoundObjects[0]))
302           Записывает в ParentSpace.ParentSpace.Actor.Component значение Comp
303           Записывает в ParentSpace.ParentSpace.Actor.Actor значение Comp->GetOwner()
```

<a id="sym-180620"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::HandleObjectsChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 310 · function

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::HandleObjectsChanged(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 310–327

```
312 Объявляет — bool bSomethingChanged = FTrail::HandleObjectsChanged(ReplacementMap);
313 Если (ParentSpace.bIsValid)
315   Если (UObject* const* NewObject = ReplacementMap.Find(ParentSpace.ParentSpace.Actor.Component.Get()))
317     Записывает в ParentSpace.ParentSpace.Actor.Component значение Cast<USceneComponent>(*NewObject)
318     Записывает в bSomethingChanged значение bSomethingChanged || true
320   Если (UObject* const* NewObject = ReplacementMap.Find(ParentSpace.ParentSpace.Actor.Actor.Get()))
322     Записывает в ParentSpace.ParentSpace.Actor.Actor значение Cast<AActor>(*NewObject)
323     Записывает в bSomethingChanged значение bSomethingChanged || true
326 Возвращает bSomethingChanged
```

<a id="sym-180621"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetParentSpaceTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 329 · function

```
FTransform UE::SequencerAnimTools::FMovieSceneTransformTrail::GetParentSpaceTransform() const
```

AST · строки 329–369

```
331 Если (ParentSpace.bIsValid == true)
333   Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
335     Объявляет — FFrameTime Time = Sequencer->GetLocalTime().Time;
336     Объявляет — auto GetParentComponent = [this]() -> USceneComponent* { if (ParentSpace.ParentSpace.Actor.Component.IsValid()) { return ParentSpace.ParentSpace.Actor.Component.Get(); } else if (ParentSpace.ParentSpace.Actor.Actor.IsValid()) { return ParentSpace.ParentSpace.Actor.Actor->GetRootComponent(); } return nullptr; };
349     Объявляет — USceneComponent* ParentComponent = GetParentComponent();
351     Объявляет — FTransform ParentSpaceTM = FTransform::Identity;
352     Если (ParentComponent)
355       Объявляет — const FName& SpaceSocketName = ParentSpace.ParentSpace.Actor.SocketName;
356       Записывает в ParentSpaceTM значение (SpaceSocketName.IsNone() == false && ParentComponent->DoesSocketExist(SpaceSocketName)) ? ParentComponent->GetSocketTransform(SpaceSocketName) : ParentComponent->GetComponentToWorld()
360     Если (PreviousParentSpaceTM.Equals(ParentSpaceTM) == false)
362       Вызывает CachedDrawData.PointsToDraw.SetNum(0)
363       Записывает в PreviousParentSpaceTM значение ParentSpaceTM
365     Возвращает ParentSpaceTM
368 Возвращает FTransform::Identity
```

<a id="sym-180622"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetParentSpaceTransform::__anon59b740e70102

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 337 · function

```
USceneComponent * UE::SequencerAnimTools::FMovieSceneTransformTrail::GetParentSpaceTransform::__anon59b740e70102()
```

Лямбда AST · строки 337–347

```
336 Захват лямбды — [this]
338 Если (ParentSpace.ParentSpace.Actor.Component.IsValid())
340   Возвращает ParentSpace.ParentSpace.Actor.Component.Get()
342 Иначе
342   Если (ParentSpace.ParentSpace.Actor.Actor.IsValid())
344     Возвращает ParentSpace.ParentSpace.Actor.Actor->GetRootComponent()
346 Возвращает nullptr
```

<a id="sym-180623"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::AddImportantTimes

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 371 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::AddImportantTimes(TSet<FFrameNumber> & InOutImportantTimes)
```

AST · строки 371–380

```
373 Объявляет — TArray<FFrameNumber> SelectedKeyTimes = KeyTool->SelectedKeyTimes();
375 Перебор — for (const FFrameNumber& FrameNumber : SelectedKeyTimes)
377   Вызывает InOutImportantTimes.Add(FrameNumber)
```

<a id="sym-180624"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetSection

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 382 · function

```
UMovieSceneSection * UE::SequencerAnimTools::FMovieSceneTransformTrail::GetSection() const
```

AST · строки 382–394

```
384 Объявляет — UMovieSceneSection* Section = nullptr;
385 Если (MainTrack.IsValid())
387   Записывает в Section значение MainTrack->GetSectionToKey()
388   Если (!Section && MainTrack->GetAllSections().Num() > 0)
390     Записывает в Section значение MainTrack->GetAllSections()[0]
393 Возвращает Section
```

<a id="sym-180625"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::ForceEvaluateNextTick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 396 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::ForceEvaluateNextTick()
```

AST · строки 396–401

```
398 Вызывает FTrail::ForceEvaluateNextTick()
399 Вызывает KeyTool->DirtyKeyTransforms()
400 Вызывает ClearCachedData()
```

<a id="sym-180626"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::ActorChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 404 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::ActorChanged(AActor * InActor)
```

AST · строки 404–410

```
406 Если (TransformDependencies.NonSequencerActors.Contains(InActor))
408   Вызывает ForceEvaluateNextTick()
```

<a id="sym-180627"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::BindingHasChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 412 · function

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::BindingHasChanged(const FGuid & InBindingID,const USceneComponent * InComponent,UE::AIE::FSequencerTransformDependencies & InOutDependencies)
```

AST · строки 412–436

```
414 Если (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin())
416   Если (InComponent)
418     Объявляет — UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene();
419     Если (FMovieSceneBinding* Binding = MovieScene->FindBinding(InBindingID))
421       Объявляет — AActor* Actor = InComponent->GetOwner();
422       Объявляет — UE::AIE::FSequencerTransformDependencies NewTransformDependencies;
423       Объявляет — TArray<UMovieSceneTrack*> Tracks = FSequencerTransformDependencies::GetTransformAffectingTracks(MovieScene, *Binding);
426       Вызывает NewTransformDependencies.CalculateDependencies(WeakSequencer.Pin().Get(), Actor, Tracks)
427       Если (InOutDependencies.Compare(NewTransformDependencies) == false)
429         Вызывает InOutDependencies.CopyFrom(NewTransformDependencies)
430         Возвращает true
435 Возвращает false
```

<a id="sym-180628"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::SetSpace

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 437 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::SetSpace(AActor * InActor,const FName & InComponentName)
```

AST · строки 437–441

```
439 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
440 Вызывает ParentSpace.SetSpace(SequencerPtr, InActor, InComponentName)
```

<a id="sym-180629"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::TrailOrSpaceHasChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 443 · function

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::TrailOrSpaceHasChanged()
```

AST · строки 443–468

```
445 Если (USceneComponent* Component = Cast<USceneComponent>(GetOwner()))
447   Если (BindingHasChanged(BindingID, Component, TransformDependencies))
449     Возвращает true
453 Если (ParentSpace.bIsValid == true)
456   Объявляет — USceneComponent* SpaceComponent = ParentSpace.ParentSpace.Actor.Component.Get();
457   Если (SpaceComponent == nullptr && ParentSpace.ParentSpace.Actor.Actor.IsValid())
459     Записывает в SpaceComponent значение ParentSpace.ParentSpace.Actor.Actor->GetRootComponent()
462   Если (BindingHasChanged(ParentSpace.SpaceBindingID, SpaceComponent, ParentSpace.SpaceTransformDependencies))
464     Возвращает true
467 Возвращает false
```

<a id="sym-180630"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::UpdateTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 470 · function

```
FTrailCurrentStatus UE::SequencerAnimTools::FMovieSceneTransformTrail::UpdateTrail(const FNewSceneContext & InSceneContext)
```

AST · строки 470–519

```
473 Вызывает CheckAndUpdateObjects()
475 Объявляет — FTrailCurrentStatus Status;
477 Записывает в CachedHierarchyGuid значение InSceneContext.YourNode
479 Объявляет — bool bTrackUnchanged = true;
480 Если (InSceneContext.bCheckForChange || TransformDependencies.IsEmpty())
482   Записывает в bTrackUnchanged значение !TrailOrSpaceHasChanged()
485 Объявляет — UMovieSceneSection* Section = GetSection();
486 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
488 Объявляет — FGuid SequencerBinding = FGuid();
489 Если (Sequencer && Section)
491   Вызывает Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->FindTrackBinding(*Cast<UMovieSceneTrack>(Section->GetOuter()), SequencerBinding)
494 Если (!Sequencer || !Section || !SequencerBinding.IsValid())
496   Записывает в Status.CacheState значение ETrailCacheState::Dead
497   Возвращает Status
500 Объявляет — FSequencerTrailHierarchy* SequencerTrailHierarchy = static_cast<FSequencerTrailHierarchy*>(InSceneContext.TrailHierarchy);
501 Записывает в CurrentFramesInfo значение SequencerTrailHierarchy->GetCurrentFramesInfo()
502 Если (!bTrackUnchanged || bForceEvaluateNextTick)
504   Вызывает KeyTool->OnSectionChanged()
505   Записывает в Status.CacheState значение ETrailCacheState::Stale
506   Записывает в bForceEvaluateNextTick значение false
508   Вызывает UpdateNeedsEvaluation(InSceneContext.YourNode, SequencerTrailHierarchy)
511 Иначе
513   Записывает в Status.CacheState значение ETrailCacheState::UpToDate
516 Вызывает KeyTool->UpdateViewRange(CurrentFramesInfo->ViewRange)
518 Возвращает Status
```

<a id="sym-180631"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::Interp

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 521 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::Interp(const FFrameNumber & CurrentFrame,FTransform & OutTransform,FTransform & OutParentTransform)
```

AST · строки 521–525

```
523 Записывает в OutTransform значение ArrayOfTransforms->Interp(CurrentFrame, CurrentFramesInfo->TransformIndices, CurrentFramesInfo->CurrentFrames)
524 Записывает в OutParentTransform значение ParentArrayOfTransforms->Interp(CurrentFrame, CurrentFramesInfo->TransformIndices, CurrentFramesInfo->CurrentFrames)
```

<a id="sym-180632"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::ClearCachedData

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 528 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::ClearCachedData()
```

AST · строки 528–532

```
530 Вызывает CachedDrawData.PointsToDraw.SetNum(0)
531 Вызывает CachedDrawData.Color.SetNum(0)
```

<a id="sym-180633"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetColor

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 534 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::GetColor(const FFrameNumber & CurrentTime,FColorState & State)
```

AST · строки 534–614

```
536 Если (State.GetStyle() == EMotionTrailTrailStyle::HeatMap)
538   Если (State.bFirstFrame == true)
540     Записывает в State.bFirstFrame значение false
541     Записывает в State.StartFrame значение CurrentTime
542     Объявляет — float MinVelocity = FLT_MAX;
543     Объявляет — float MaxVelocity = FLT_MIN;
544     Объявляет — TArray<float> Velocities;
545     Вызывает Velocities.SetNum(CurrentFramesInfo->TransformIndices.Num())
546     Объявляет — int32 TransformIndex = CurrentFramesInfo->TransformIndices[0];
547     Объявляет — FVector LastPosition = ArrayOfTransforms->Transforms[TransformIndex].GetLocation();
548     Объявляет — float AverageValue = 0.0f;
549     Цикл — for (int32 Index = 1; Index < CurrentFramesInfo->TransformIndices.Num(); ++Index)
551       Записывает в TransformIndex значение CurrentFramesInfo->TransformIndices[Index]
552       Объявляет — const FVector Position = ArrayOfTransforms->Transforms[TransformIndex].GetLocation();
553       Объявляет — const float Velocity = (Position - LastPosition).Length();
554       Записывает в LastPosition значение Position
555       Если (Velocity > MaxVelocity)
557         Записывает в MaxVelocity значение Velocity
559       Если (Velocity < MinVelocity)
561         Записывает в MinVelocity значение Velocity
563       Записывает в Velocities[Index - 1] значение Velocity
564       Обновляет AverageValue операцией += с Velocity
567     Обновляет AverageValue операцией /= с (float)Velocities.Num()
568     Если (FMath::IsNearlyZero(AverageValue) == false)
570       Вызывает CachedHeatMap.SetNum(CurrentFramesInfo->TransformIndices.Num())
571       Объявляет — const float LowValue = MinVelocity;
572       Объявляет — const float HighValue = MaxVelocity;
573       Объявляет — const float HighAverage = HighValue - AverageValue;
574       Объявляет — const float AverageLow = AverageValue - LowValue;
575       Объявляет — FColor Color;
576       Цикл — for (int32 Index = 0; Index < Velocities.Num() - 1; ++Index)
578         Объявляет — float UpperWeight = FMath::Clamp(Velocities[Index] - AverageValue, 0.0f, HighAverage)/ HighAverage;
579         Объявляет — float LowerWeight = FMath::Clamp(AverageValue - Velocities[Index], 0.0f, AverageLow) / AverageLow;
580         Записывает в Color.R значение (uint8)(UpperWeight * 255)
581         Записывает в Color.G значение (uint8)((1.0 - (UpperWeight + LowerWeight)) * 255)
582         Записывает в Color.B значение (uint8)(LowerWeight * 255)
583         Записывает в Color.A значение Velocities[Index] >= LowValue ? 255 : 0
584         Записывает в CachedHeatMap[Index] значение Color
587     Иначе
589       Вызывает CachedHeatMap.SetNum(0)
593   Если (CachedHeatMap.Num() > 0)
595     Объявляет — const int32 Index = (CurrentTime.Value - State.StartFrame.Value) / State.TicksPerFrame.Value;
596     Если (Index >= 0 && Index <= CachedHeatMap.Num() - 1)
598       Записывает в State.CalculatedColor значение CachedHeatMap[Index]
600     Иначе
602       Записывает в State.CalculatedColor значение FLinearColor::White
605   Иначе
607     Записывает в State.CalculatedColor значение FLinearColor::White
610 Иначе
612   Вызывает FTrail::GetColor(CurrentTime, State)
```

<a id="sym-180634"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::ReadyToDrawTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 616 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::ReadyToDrawTrail(FColorState & ColorState,const FCurrentFramesInfo * InCurrentFramesInfo,bool bIsEvaluating,bool bIsPinned)
```

AST · строки 616–641

```
618 Вызывает ColorState.ReadyForTrail(bIsPinned, GetDrawInfo()->GetStyle())
619 Объявляет — bool bCalculateColor = (ColorState.GetStyle() == EMotionTrailTrailStyle::Time || ColorState.GetStyle() == EMotionTrailTrailStyle::Dashed);
620 Вызывает GetParentSpaceTransform()
622 Если (InCurrentFramesInfo->CurrentFrames.Num() > 0)
624   Если (InCurrentFramesInfo->bViewRangeIsEvalRange == false || (CachedDrawData.PointsToDraw.Num() != CachedDrawData.Color.Num()) || (CachedDrawData.PointsToDraw.Num() != InCurrentFramesInfo->CurrentFrames.Num()) || (CachedDrawData.Color.Num() != InCurrentFramesInfo->CurrentFrames.Num()))
627     Вызывает GetTrajectoryPointsForDisplay(*InCurrentFramesInfo, bIsEvaluating, CachedDrawData.PointsToDraw, CachedDrawData.Frames)
628     Записывает в bCalculateColor значение true
630   Если (CachedDrawData.PointsToDraw.Num() > 1 && bCalculateColor)
632     Вызывает CachedDrawData.Color.SetNum(CachedDrawData.PointsToDraw.Num())
633     Цикл — for (int32 Idx = 1; Idx < CachedDrawData.PointsToDraw.Num(); Idx++)
635       Объявляет — const FFrameNumber CurFrame = CachedDrawData.Frames[Idx - 1];
636       Вызывает GetColor(CurFrame, ColorState)
637       Записывает в CachedDrawData.Color[Idx - 1] значение ColorState.CalculatedColor
```

<a id="sym-180635"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::DrawHUD

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 642 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::DrawHUD(const FSceneView * View,FCanvas * Canvas)
```

Передаёт управление KeyTool->DrawHUD с аргументами View, Canvas. Сам вызов записан как отдельная инструкция.

AST · строки 642–645

```
644 Вызывает KeyTool->DrawHUD(View, Canvas)
```

<a id="sym-180636"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetOverrideColor

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 647 · function

```
TOptional<FLinearColor> UE::SequencerAnimTools::FMovieSceneTransformTrail::GetOverrideColor() const
```

AST · строки 647–662

```
649 Объявляет — TOptional<FLinearColor> Color;
650 Если (IsTrailSelected())
652   Если (bIsOffsetMode)
654     Записывает в Color значение FLinearColor::Red
656   Иначе
658     Записывает в Color значение FLinearColor::Yellow
661 Возвращает Color
```

<a id="sym-180637"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::InternalDrawTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 664 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::InternalDrawTrail(const FGuid & Guid,const FSceneView * View,FPrimitiveDrawInterface * PDI,const FDrawCacheData & InDrawData,bool bHitTesting,bool bTrailIsEvaluating) const
```

AST · строки 664–689

```
666 Если (bTrailIsEvaluating == false || bIsOffsetMode == true)
668   Объявляет — const TOptional<FLinearColor> OverrideColor = GetOverrideColor();
669   Объявляет — const float TrailThickness = UMotionTrailToolOptions::GetTrailOptions()->TrailThickness;
670   Объявляет — FVector LastPoint = InDrawData.PointsToDraw[0];
672   Цикл — for (int32 Idx = 1; Idx < InDrawData.PointsToDraw.Num(); Idx++)
674     Объявляет — const FFrameNumber CurFrame = InDrawData.Frames[Idx - 1];
675     Если (bHitTesting)
677       Вызывает PDI->SetHitProxy(new HNewMotionTrailProxy(Guid, LastPoint, CurFrame))
679     Объявляет — const FVector CurPoint = InDrawData.PointsToDraw[Idx];
680     Объявляет — const FLinearColor CurColor = OverrideColor.IsSet() == false ? InDrawData.Color[Idx - 1] : OverrideColor.GetValue();
681     Вызывает PDI->DrawLine(LastPoint, CurPoint, CurColor, SDPG_Foreground, TrailThickness)
682     Записывает в LastPoint значение CurPoint
683     Если (bHitTesting)
685       Вызывает PDI->SetHitProxy(nullptr)
```

<a id="sym-180638"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::Render

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 691 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::Render(const FGuid & Guid,const FSceneView * View,FPrimitiveDrawInterface * PDI,bool bTrailIsEvaluating)
```

AST · строки 691–704

```
693 Если (CachedDrawData.PointsToDraw.Num() > 1)
695   Объявляет — const bool bHitTesting = PDI && PDI->IsHitTesting();
696   Вызывает InternalDrawTrail(Guid, View, PDI, CachedDrawData, bHitTesting, bTrailIsEvaluating)
698 Иначе
698   Если (bIsOffsetMode && bTrailIsEvaluating)
700     Вызывает RenderEvaluating(Guid, View, PDI)
703 Вызывает KeyTool->Render(Guid, View, PDI, bTrailIsEvaluating)
```

<a id="sym-180639"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::RenderEvaluating

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 706 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::RenderEvaluating(const FGuid & Guid,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 706–713

```
708 Если (PreviousCachedDrawData.PointsToDraw.Num() > 0)
710   Объявляет — const bool bHitTesting = false;
711   Вызывает InternalDrawTrail(Guid, View, PDI, PreviousCachedDrawData, bHitTesting, false)
```

<a id="sym-180640"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::HandleAltClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 715 · function

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::HandleAltClick(FEditorViewportClient * InViewportClient,HNewMotionTrailProxy * Proxy,FInputClick Click)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 715–718

```
717 Возвращает false
```

<a id="sym-180641"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::HandleClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 720 · function

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::HandleClick(const FGuid & Guid,FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy,FInputClick Click)
```

AST · строки 720–777

```
722 Вызывает ExitOffsetMode()
724 Объявляет — bool bKeySelected = KeyTool->HandleClick(Guid,InViewportClient, InHitProxy, Click);
725 Если (bKeySelected)
727   Если (Click.bShiftIsDown == false || Click.bCtrlIsDown == false)
729     Записывает в bIsSelected значение false
730     Вызывает ExitOffsetMode()
732   Возвращает true
735 Если (HNewMotionTrailProxy* HitProxy = HitProxyCast<HNewMotionTrailProxy>(InHitProxy))
737   Если (HitProxy->Guid == Guid)
741     Если (Click.bAltIsDown)
743       Возвращает HandleAltClick(InViewportClient, HitProxy, Click)
745     Если (Click.bShiftIsDown)
747       Записывает в bIsSelected значение true
748       Записывает в SelectedPos значение HitProxy->Point
750     Иначе
750       Если (Click.bCtrlIsDown)
752         Если (bIsSelected)
754           Записывает в bIsSelected значение false
755           Вызывает ExitOffsetMode()
757         Иначе
759           Записывает в bIsSelected значение true
760           Записывает в SelectedPos значение HitProxy->Point
763       Иначе
765         Вызывает KeyTool->ClearSelection()
766         Записывает в bIsSelected значение true
767         Записывает в SelectedPos значение HitProxy->Point
769     Записывает в SelectedRotation значение FQuat::Identity
770     Возвращает true
774 Записывает в bIsSelected значение false
775 Вызывает ExitOffsetMode()
776 Возвращает false
```

<a id="sym-180642"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::IsAnythingSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 779 · function

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::IsAnythingSelected(TArray<FVector> & OutVectorPositions) const
```

AST · строки 779–806

```
781 Если (bIsSelected)
783   Объявляет — const FTransform ParentSpaceTransform = GetParentSpaceTransform();
784   Объявляет — TArray<FTrailKeyInfo*> AllKeys;
785   Вызывает KeyTool->GetAllKeys(AllKeys)
786   Перебор — for (const FTrailKeyInfo* KeyInfo : AllKeys)
788     Если (KeyInfo)
790       Объявляет — const FTransform Transform = KeyInfo->Transform * OffsetTransform * ParentSpaceTransform;
791       Вызывает OutVectorPositions.Add(KeyInfo->Transform.GetLocation())
794   Возвращает true
796 Иначе
798   Объявляет — const int32 CurrentSelected = OutVectorPositions.Num();
799   Вызывает KeyTool->GetSelectedKeyPositions(OutVectorPositions)
800   Если (CurrentSelected != OutVectorPositions.Num())
802     Возвращает true
805 Возвращает false
```

<a id="sym-180643"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::IsAnythingSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 808 · function

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::IsAnythingSelected(FVector & OutVectorPosition,FQuat & OutRotation) const
```

AST · строки 808–817

```
810 Если (bIsSelected)
812   Записывает в OutVectorPosition значение SelectedPos
813   Записывает в OutRotation значение SelectedRotation
814   Возвращает true
816 Возвращает KeyTool->IsSelected(OutVectorPosition, OutRotation)
```

<a id="sym-180644"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::TranslateSelectedKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 819 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::TranslateSelectedKeys(bool bRight)
```

Передаёт управление KeyTool->TranslateSelectedKeys с аргументами bRight. Сам вызов записан как отдельная инструкция.

AST · строки 819–822

```
821 Вызывает KeyTool->TranslateSelectedKeys(bRight)
```

<a id="sym-180645"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::DeleteSelectedKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 824 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::DeleteSelectedKeys()
```

Передаёт управление KeyTool->DeleteSelectedKeys без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 824–827

```
826 Вызывает KeyTool->DeleteSelectedKeys()
```

<a id="sym-180646"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::SelectNone

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 829 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::SelectNone()
```

AST · строки 829–835

```
831 Вызывает KeyTool->ClearSelection()
832 Записывает в bIsSelected значение false
833 Вызывает ExitOffsetMode()
```

<a id="sym-180647"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::IsAnythingSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 837 · function

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::IsAnythingSelected() const
```

AST · строки 837–840

```
839 Возвращает (bIsSelected || KeyTool->IsSelected())
```

<a id="sym-180648"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::IsTrailSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 842 · function

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::IsTrailSelected() const
```

AST · строки 842–845

```
844 Возвращает bIsSelected
```

<a id="sym-180649"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::ExitOffsetMode

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 846 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::ExitOffsetMode()
```

AST · строки 846–854

```
848 Записывает в bIsOffsetMode значение false
849 Если (bSetShowWidget.IsSet() && bSetShowWidget.GetValue() == true)
851   Вызывает GLevelEditorModeTools().SetShowWidget(true)
852   Вызывает bSetShowWidget.Reset()
```

<a id="sym-180650"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::ClearOffsetTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 855 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::ClearOffsetTransform()
```

AST · строки 855–866

```
857 Вызывает FTrail::ClearOffsetTransform()
858 Записывает в OffsetTransform значение FTransform::Identity
859 Если (bIsOffsetMode)
861   Вызывает ExitOffsetMode()
862   Записывает в bIsSelected значение false
863   Вызывает CalculateUpdatedOffset()
864   Вызывает ClearCachedData()
```

<a id="sym-180651"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetOffsetMode

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 867 · function

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::GetOffsetMode() const
```

AST · строки 867–870

```
869 Возвращает bIsOffsetMode
```

<a id="sym-180652"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::SetOffsetMode

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 872 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::SetOffsetMode()
```

AST · строки 872–892

```
874 Если (bIsOffsetMode == false)
876   Вызывает SelectNone()
877   Если (GLevelEditorModeTools().GetShowWidget())
879     Записывает в bSetShowWidget значение true
880     Вызывает GLevelEditorModeTools().SetShowWidget(false)
882   Записывает в bIsOffsetMode значение true
883   Записывает в bIsSelected значение true
885   Объявляет — FFrameTime StartTime = GetSequencer()->GetLocalTime().Time;
886   Объявляет — const FTransform Transform = ArrayOfTransforms->Interp(StartTime.GetFrame(), CurrentFramesInfo->TransformIndices, CurrentFramesInfo->CurrentFrames);
887   Записывает в SelectedPos значение Transform.GetLocation()
888   Записывает в SelectedRotation значение Transform.GetRotation()
889   Вызывает CalculateUpdatedOffset()
```

<a id="sym-180653"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::IsTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 894 · function

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::IsTracking() const
```

AST · строки 894–897

```
896 Возвращает bIsTracking
```

<a id="sym-180654"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::StartTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 899 · function

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::StartTracking()
```

AST · строки 899–911

```
901 Записывает в bIsTracking значение true
910 Возвращает false
```

<a id="sym-180655"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::CalculateUpdatedOffset

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 913 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::CalculateUpdatedOffset()
```

AST · строки 913–939

```
915 Если (ArrayOfTransforms->Num() == CalculatedArrayOfTransforms->Num())
917   Вызывает ClearCachedData()
918   Записывает в CacheState значение ETrailCacheState::UpToDate
919   Цикл — for (int32 Index = 0; Index < ArrayOfTransforms->Num(); ++Index)
921     Объявляет — FVector InOffsetSpace = CalculatedArrayOfTransforms->Transforms[Index].GetRotation().RotateVector(OffsetTransform.GetLocation());
922     Обновляет InOffsetSpace операцией += с CalculatedArrayOfTransforms->Transforms[Index].GetLocation()
923     Объявляет — FTransform NewOffset(CalculatedArrayOfTransforms->Transforms[Index].GetRotation().Rotator(), InOffsetSpace, CalculatedArrayOfTransforms->Transforms[Index].GetScale3D());
925     Записывает в ArrayOfTransforms->Transforms[Index] значение OffsetTransform * CalculatedArrayOfTransforms->Transforms[Index]
927   Если (ParentSpace.bIsValid && ParentArrayOfTransforms->Num() == ArrayOfTransforms->Num())
929     Объявляет — TSet<int32> CalculatedIndices;
930     Цикл — for (int32 Index = 0; Index < ArrayOfTransforms->Num(); ++Index)
932       Записывает в ArrayOfTransforms->Transforms[Index] значение ArrayOfTransforms->Transforms[Index].GetRelativeTransform(ParentSpace.ParentSpace.WorldTransforms->Transforms[Index])
933       Записывает в ParentArrayOfTransforms->Transforms[Index] значение ParentArrayOfTransforms->Transforms[Index].GetRelativeTransform(ParentSpace.ParentSpace.WorldTransforms->Transforms[Index])
936   Вызывает KeyTool->DirtyKeyTransforms()
937   Вызывает KeyTool->UpdateKeys()
```

<a id="sym-180656"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::ApplyDelta

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 940 · function

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::ApplyDelta(const FVector & Pos,const FRotator & Rot,const FVector & WidgetLocation,bool bApplyToOffset)
```

AST · строки 940–963

```
942 Если (bApplyToOffset || bIsOffsetMode)
944   Если (IsTrailSelected())
946     Объявляет — FQuat Rotation(Rot);
947     Объявляет — FVector UnRotatedVector = Rotation.UnrotateVector(Pos);
948     Вызывает OffsetTransform.SetLocation(OffsetTransform.GetLocation() + UnRotatedVector)
949     Если (bIsOffsetMode == false)
951       Объявляет — int32 Index = UMotionTrailToolOptions::GetTrailOptions()->GetIndexFromGuid(CachedHierarchyGuid);
952       Если (Index != INDEX_NONE)
954         Вызывает UMotionTrailToolOptions::GetTrailOptions()->SetHasOffset(Index, true)
957     Обновляет SelectedPos операцией += с Pos
958     Вызывает CalculateUpdatedOffset()
959     Возвращает true
962 Возвращает false
```

<a id="sym-180657"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::EndTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 965 · function

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::EndTracking()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 965–969

```
968 Возвращает false
```

<a id="sym-180658"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetKeyTimes

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 971 · function

```
TArray<FFrameNumber> UE::SequencerAnimTools::FMovieSceneTransformTrail::GetKeyTimes() const
```

AST · строки 971–985

```
973 Объявляет — TArray<FTrailKeyInfo*> AllKeys;
974 Вызывает KeyTool->GetAllKeys(AllKeys)
976 Объявляет — TArray<FFrameNumber> Frames;
977 Перебор — for (FTrailKeyInfo* Info : AllKeys)
979   Если (Info)
981     Вызывает Frames.Add(Info->FrameNumber)
984 Возвращает Frames
```

<a id="sym-180659"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetSelectedKeyTimes

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 987 · function

```
TArray<FFrameNumber> UE::SequencerAnimTools::FMovieSceneTransformTrail::GetSelectedKeyTimes() const
```

Возвращает результат KeyTool->SelectedKeyTimes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 987–990

```
989 Возвращает KeyTool->SelectedKeyTimes()
```

<a id="sym-180660"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::UpdateNeedsEvaluation

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 992 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::UpdateNeedsEvaluation(const FGuid & InTrailGuid,FSequencerTrailHierarchy * SequencerHierarchy)
```

AST · строки 992–1006

```
994 Если (ParentSpace.bIsValid)
997   Объявляет — FActorForWorldTransforms Actors = ParentSpace.ParentSpace.Actor;
998   Если (Actors.Component.IsValid())
1002     Записывает в Actors.Actor значение nullptr
1004   Вызывает SequencerHierarchy->EvaluateActor(InTrailGuid, Actors, ParentSpace.ParentSpace.WorldTransforms, ParentSpace.ParentSpace.ParentTransforms)
```

<a id="sym-180661"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::FMovieSceneTransformTrailState::SaveFromTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1008 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::FMovieSceneTransformTrailState::SaveFromTrail(const FMovieSceneTransformTrail * InTrail)
```

Границы Ctags · строки 1008–1023

```
1010 Если (InTrail)
1012   Записывает в BindingID значение InTrail->BindingID
1013   Записывает в WeakSequencer значение InTrail->WeakSequencer
1014   Записывает в MainTrack значение InTrail->MainTrack
1015   Записывает в OffsetTransform значение InTrail->OffsetTransform
1016   Записывает в ParentSpace значение InTrail->ParentSpace
1017   Если (InTrail->GetDrawInfo())
1019     Записывает в Color значение InTrail->GetDrawInfo()->GetColor()
1020     Записывает в PinnedStyle значение InTrail->GetDrawInfo()->GetStyle()
```

<a id="sym-180662"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::FMovieSceneTransformTrailState::SetToTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1025 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::FMovieSceneTransformTrailState::SetToTrail(FMovieSceneTransformTrail * InTrail) const
```

Границы Ctags · строки 1025–1037

```
1027 Если (InTrail)
1029   Если (InTrail->GetDrawInfo())
1031     Вызывает InTrail->GetDrawInfo()->SetColor(Color)
1032     Вызывает InTrail->GetDrawInfo()->SetStyle(PinnedStyle)
1034   Записывает в InTrail->OffsetTransform значение OffsetTransform
1035   Записывает в InTrail->ParentSpace значение ParentSpace
```

<a id="sym-180663"></a>

## UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::UpdateNeedsEvaluation

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1045 · function

```
void UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::UpdateNeedsEvaluation(const FGuid & InTrailGuid,FSequencerTrailHierarchy * SequencerHierarchy)
```

AST · строки 1045–1057

```
1047 Если (Component.IsValid())
1049   Вызывает FMovieSceneTransformTrail::UpdateNeedsEvaluation(InTrailGuid, SequencerHierarchy)
1050   Объявляет — FActorForWorldTransforms Actors;
1051   Записывает в Actors.Actor значение Component->GetOwner()
1052   Записывает в Actors.Component значение Component
1053   Вызывает SequencerHierarchy->EvaluateActor(InTrailGuid, Actors, CalculatedArrayOfTransforms, ParentArrayOfTransforms)
1054   Вызывает ArrayOfTransforms->Transforms.SetNum(CalculatedArrayOfTransforms->Transforms.Num())
```

<a id="sym-180664"></a>

## UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::HandleObjectsChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1059 · function

```
bool UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::HandleObjectsChanged(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 1059–1070

```
1061 Объявляет — bool bSomethingChanged = FMovieSceneTransformTrail::HandleObjectsChanged(ReplacementMap);
1063 Если (UObject* const* NewObject = ReplacementMap.Find(Component.Get()))
1065   Записывает в Component значение Cast<USceneComponent>(*NewObject)
1066   Записывает в bSomethingChanged значение bSomethingChanged || true
1069 Возвращает bSomethingChanged
```

<a id="sym-180665"></a>

## UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::GetName

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1072 · function

```
FText UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::GetName() const
```

AST · строки 1072–1080

```
1074 Если (Component.IsValid())
1076   Объявляет — FString ActorLabel = Component->GetOwner()->GetActorLabel(false);
1077   Возвращает FText::FromString(ActorLabel)
1079 Возвращает FText()
```

<a id="sym-180666"></a>

## UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::StartTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1082 · function

```
bool UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::StartTracking()
```

AST · строки 1082–1099

```
1084 Вызывает FMovieSceneTransformTrail::StartTracking()
1086 Объявляет — UMovieSceneSection* Section = GetSection();
1087 Если (!Section)
1089   Возвращает false
1092 Если (IsAnythingSelected())
1094   Записывает в bStartTracking значение true
1095   Вызывает KeyTool->StartDragging()
1096   Возвращает true
1098 Возвращает false
```

<a id="sym-180667"></a>

## UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::ApplyDelta

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1101 · function

```
bool UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::ApplyDelta(const FVector & Pos,const FRotator & Rot,const FVector & WidgetLocation,bool bApplyToOffset)
```

AST · строки 1101–1177

```
1103 Если (bApplyToOffset || bIsOffsetMode)
1105   Возвращает FMovieSceneTransformTrail::ApplyDelta(Pos, Rot, WidgetLocation, bApplyToOffset)
1107 Если (bStartTracking)
1109   Записывает в bStartTracking значение false
1110   Объявляет — UMovieSceneSection* Section = GetSection();
1111   Если (!Section)
1113     Возвращает false
1116 Если (Component.IsValid() == false)
1118   Возвращает false
1120 Объявляет — UMovieSceneSection* Section = GetSection();
1121 Если (!Section)
1123   Возвращает false
1125 Объявляет — UMovieScene3DTransformSection* TransformSection = Cast<UMovieScene3DTransformSection>(Section);
1126 Если (!Section)
1128   Возвращает false
1131 Если (Pos.IsNearlyZero() && Rot.IsNearlyZero())
1133   Возвращает false
1136 Если (IsAnythingSelected())
1138   Объявляет — TArray<FTransform> Transforms;
1139   Объявляет — TArray<FTransform> ParentTransforms;
1140   Объявляет — TArray<FFrameNumber> Times;
1141   Объявляет — FTransform InverseOffsetTransform = OffsetTransform.Inverse();
1142   Если (IsTrailSelected())
1144     Объявляет — TArray<FTrailKeyInfo*> Keys;
1145     Вызывает KeyTool->GetAllKeys(Keys)
1146     Перебор — for (FTrailKeyInfo* KeyInfo : Keys)
1148       Объявляет — FTransform NewTransform(KeyInfo->Transform);
1149       Вызывает NewTransform.SetLocation(NewTransform.GetLocation() + Pos)
1150       Записывает в KeyInfo->Transform значение NewTransform
1151       Записывает в NewTransform значение OffsetTransform.GetRelativeTransformReverse(NewTransform)
1152       Вызывает Transforms.Add(NewTransform)
1153       Вызывает ParentTransforms.Add(KeyInfo->ParentTransform)
1154       Вызывает Times.Add(KeyInfo->FrameNumber)
1156     Обновляет SelectedPos операцией += с Pos
1158   Иначе
1160     Перебор — for (FTrailKeyInfo* KeyInfo : KeyTool->CachedSelection)
1162       Объявляет — FTransform NewTransform(KeyInfo->Transform);
1163       Вызывает NewTransform.SetLocation(NewTransform.GetLocation() + Pos)
1164       Записывает в KeyInfo->Transform значение NewTransform
1165       Записывает в NewTransform значение OffsetTransform.GetRelativeTransformReverse(NewTransform)
1167       Вызывает Transforms.Add(NewTransform)
1168       Вызывает ParentTransforms.Add(KeyInfo->ParentTransform)
1169       Вызывает Times.Add(KeyInfo->FrameNumber)
1172   Вызывает UE::AIE::FSetTransformHelpers::SetActorTransform(GetSequencer().Get(), Component.Get(), TransformSection, Times, Transforms, ParentTransforms)
1173   Вызывает KeyTool->UpdateSelectedKeysTransform()
1174   Возвращает true
1176 Возвращает false
```

<a id="sym-180668"></a>

## UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::EndTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1179 · function

```
bool UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::EndTracking()
```

AST · строки 1179–1197

```
1181 Записывает в bStartTracking значение false
1182 Вызывает FMovieSceneTransformTrail::EndTracking()
1183 Объявляет — UMovieSceneSection* Section = GetSection();
1184 Если (!Section)
1186   Возвращает false
1189 Если (IsAnythingSelected())
1192   Объявляет — AActor* Actor = Component.Get()->GetTypedOuter<AActor>();
1193   Вызывает GEngine->BroadcastOnActorMoved(Actor)
1194   Возвращает true
1196 Возвращает false
```

<a id="sym-180669"></a>

## UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::HandleAltClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1199 · function

```
bool UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::HandleAltClick(FEditorViewportClient * InViewportClient,HNewMotionTrailProxy * Proxy,FInputClick Click)
```

AST · строки 1199–1236

```
1201 Если (Component.IsValid() == false)
1203   Возвращает false
1205 Объявляет — UMovieSceneSection* Section = GetSection();
1206 Если (!Section)
1208   Возвращает false
1210 Объявляет — UMovieScene3DTransformSection* TransformSection = Cast<UMovieScene3DTransformSection>(Section);
1211 Если (!Section)
1213   Возвращает false
1216 Объявляет — const FScopedTransaction Transaction(LOCTEXT("InsertKey", "Insert Key"));
1218 Объявляет — TArray<FFrameNumber> Times;
1219 Объявляет — TArray<FTransform> Transforms;
1220 Объявляет — TArray<FTransform> ParentTransforms;
1221 Объявляет — FFrameRate TickResolution = GetSequencer()->GetFocusedTickResolution();
1222 Объявляет — FFrameRate DisplayResolution = GetSequencer()->GetFocusedDisplayRate();
1224 Объявляет — FFrameTime GlobalTime = FFrameTime(Proxy->CurrentFrame,0.0);
1225 Объявляет — FFrameTime DisplayTime = FFrameRate::TransformTime(GlobalTime, DisplayResolution, TickResolution);
1226 Записывает в DisplayTime значение DisplayTime.RoundToFrame()
1227 Объявляет — FFrameTime EvalTime = FFrameRate::TransformTime(DisplayTime, TickResolution, DisplayResolution);
1228 Вызывает Times.Add(EvalTime.RoundToFrame())
1229 Объявляет — const FTransform Transform = ArrayOfTransforms->Interp(Proxy->CurrentFrame,CurrentFramesInfo->TransformIndices, CurrentFramesInfo->CurrentFrames);
1230 Объявляет — const FTransform ParentTransform = ParentArrayOfTransforms->Interp(Proxy->CurrentFrame, CurrentFramesInfo->TransformIndices, CurrentFramesInfo->CurrentFrames);
1231 Вызывает Transforms.Add(Transform)
1232 Вызывает ParentTransforms.Add(ParentTransform)
1233 Вызывает UE::AIE::FSetTransformHelpers::SetActorTransform(GetSequencer().Get(), Component.Get(), TransformSection, Times, Transforms, ParentTransforms)
1234 Вызывает KeyTool->UpdateSelectedKeysTransform()
1235 Возвращает true
```

<a id="sym-180670"></a>

## UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::GetMotionTrailState

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1238 · function

```
TUniquePtr<FMovieSceneTransformTrail::FMotionTrailState> UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::GetMotionTrailState() const
```

AST · строки 1238–1244

```
1240 Объявляет — TUniquePtr<FMovieSceneComponentTransformTrail::FMovieSceneComponentTransformTrailState> State = MakeUnique<FMovieSceneComponentTransformTrail::FMovieSceneComponentTransformTrailState>();
1241 Вызывает State->SaveFromTrail(this)
1242 Записывает в State->Component значение Component
1243 Возвращает MoveTemp(State)
```

<a id="sym-180671"></a>

## UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::FMovieSceneComponentTransformTrailState::RestoreTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1246 · function

```
void UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::FMovieSceneComponentTransformTrailState::RestoreTrail(FTrailHierarchy * InTrailHierarchy)
```

Границы Ctags · строки 1246–1269

```
1248 Объявляет — FSequencerTrailHierarchy* TrailHierarchy = static_cast<FSequencerTrailHierarchy*>(InTrailHierarchy);
1249 Объявляет — USceneComponent* SceneComp = Component.Pin().Get();
1250 Если (!SceneComp)
1252   Завершает вызов без значения
1254 Объявляет — UMovieScene3DTransformTrack* Track = Cast< UMovieScene3DTransformTrack>(MainTrack.Get());
1255 Если (!Track)
1257   Завершает вызов без значения
1259 Объявляет — FGuid NewGuid = TrailHierarchy->AddComponentToHierarchy(BindingID, SceneComp, Track);
1260 Вызывает TrailHierarchy->PinTrail(NewGuid)
1261 Если (const TUniquePtr<FTrail>* Trail = TrailHierarchy->GetAllTrails().Find(NewGuid))
1263   Если (FMovieSceneTransformTrail* TransformTrail = static_cast<FMovieSceneTransformTrail*>(Trail->Get()))
1265     Вызывает SetToTrail(TransformTrail)
```

<a id="sym-180672"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::UpdateNeedsEvaluation

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1277 · function

```
void UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::UpdateNeedsEvaluation(const FGuid & InTrailGuid,FSequencerTrailHierarchy * SequencerHierarchy)
```

AST · строки 1277–1289

```
1279 Если (Component.IsValid())
1281   Вызывает FMovieSceneTransformTrail::UpdateNeedsEvaluation(InTrailGuid, SequencerHierarchy)
1282   Объявляет — FActorForWorldTransforms Actors;
1283   Записывает в Actors.Actor значение Component->GetOwner()
1284   Записывает в Actors.Component значение Component
1285   Записывает в Actors.SocketName значение SocketName
1286   Вызывает SequencerHierarchy->EvaluateActor(InTrailGuid, Actors, CalculatedArrayOfTransforms, ParentArrayOfTransforms)
1287   Вызывает ArrayOfTransforms->Transforms.SetNum(CalculatedArrayOfTransforms->Transforms.Num())
```

<a id="sym-180673"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::HandleObjectsChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1291 · function

```
bool UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::HandleObjectsChanged(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 1291–1302

```
1293 Объявляет — bool bSomethingChanged = FMovieSceneTransformTrail::HandleObjectsChanged(ReplacementMap);
1295 Если (UObject* const* NewObject = ReplacementMap.Find(Component.Get()))
1297   Записывает в Component значение Cast<USceneComponent>(*NewObject)
1298   Записывает в bSomethingChanged значение bSomethingChanged || true
1301 Возвращает bSomethingChanged
```

<a id="sym-180674"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::GetName

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1305 · function

```
FText UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::GetName() const
```

AST · строки 1305–1316

```
1307 Если (Component.IsValid())
1309   Объявляет — FString ActorLabel = Component->GetOwner()->GetActorLabel(false);
1310   Объявляет — FString SocketNameString = SocketName.ToString();
1312   Записывает в SocketNameString значение FString::Printf(TEXT("%s:%s"), *ActorLabel,*SocketNameString)
1313   Возвращает FText::FromString(SocketNameString)
1315 Возвращает FText()
```

<a id="sym-180675"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::StartTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1318 · function

```
bool UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::StartTracking()
```

AST · строки 1318–1327

```
1321 Вызывает FMovieSceneTransformTrail::StartTracking()
1322 Если (IsAnythingSelected())
1324   Возвращает true
1326 Возвращает false
```

<a id="sym-180676"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::ApplyDelta

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1330 · function

```
bool UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::ApplyDelta(const FVector & Pos,const FRotator & Rot,const FVector & WidgetLocation,bool bApplyToOffset)
```

AST · строки 1330–1337

```
1332 Если (bApplyToOffset || bIsOffsetMode)
1334   Возвращает FMovieSceneTransformTrail::ApplyDelta(Pos, Rot, WidgetLocation, bApplyToOffset)
1336 Возвращает false
```

<a id="sym-180677"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::EndTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1339 · function

```
bool UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::EndTracking()
```

AST · строки 1339–1351

```
1341 Вызывает FMovieSceneTransformTrail::EndTracking()
1343 Если (IsAnythingSelected())
1346   Объявляет — AActor* Actor = Component.Get()->GetTypedOuter<AActor>();
1347   Вызывает GEngine->BroadcastOnActorMoved(Actor)
1348   Возвращает true
1350 Возвращает false
```

<a id="sym-180678"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::DrawHUD

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1354 · function

```
void UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::DrawHUD(const FSceneView * View,FCanvas * Canvas)
```

AST · строки 1354–1357

```
1355 Пустое тело функции.
```

<a id="sym-180679"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::HandleClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1359 · function

```
bool UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::HandleClick(const FGuid & Guid,FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy,FInputClick Click)
```

AST · строки 1359–1397

```
1361 Вызывает FMovieSceneTransformTrail::HandleClick(Guid, InViewportClient, InHitProxy, Click)
1362 Если (HNewMotionTrailProxy* HitProxy = HitProxyCast<HNewMotionTrailProxy>(InHitProxy))
1364   Если (HitProxy->Guid == Guid)
1367     Если (Click.bShiftIsDown)
1369       Записывает в bIsSelected значение true
1370       Записывает в SelectedPos значение HitProxy->Point
1372     Иначе
1372       Если (Click.bCtrlIsDown)
1374         Если (bIsSelected)
1376           Записывает в bIsSelected значение false
1377           Вызывает ExitOffsetMode()
1379         Иначе
1381           Записывает в bIsSelected значение true
1382           Записывает в SelectedPos значение HitProxy->Point
1385       Иначе
1387         Вызывает KeyTool->ClearSelection()
1388         Записывает в bIsSelected значение true
1389         Записывает в SelectedPos значение HitProxy->Point
1391     Возвращает true
1394 Записывает в bIsSelected значение false
1395 Вызывает ExitOffsetMode()
1396 Возвращает false
```

<a id="sym-180680"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::IsAnythingSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1400 · function

```
bool UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::IsAnythingSelected(FVector & OutVectorPosition,FQuat & OutRotation) const
```

AST · строки 1400–1409

```
1402 Если (bIsSelected)
1404   Записывает в OutVectorPosition значение SelectedPos
1405   Записывает в OutRotation значение FQuat::Identity
1406   Возвращает true
1408 Возвращает false
```

<a id="sym-180681"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::IsAnythingSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1411 · function

```
bool UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::IsAnythingSelected() const
```

AST · строки 1411–1414

```
1413 Возвращает (bIsSelected )
```

<a id="sym-180682"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::GetMotionTrailState

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1416 · function

```
TUniquePtr<FMovieSceneTransformTrail::FMotionTrailState> UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::GetMotionTrailState() const
```

AST · строки 1416–1427

```
1418 Объявляет — TUniquePtr<FMovieSceneSocketTransformTrail::FMovieSceneSocketTransformTrailState> State = MakeUnique<FMovieSceneSocketTransformTrail::FMovieSceneSocketTransformTrailState>();
1419 Вызывает State->SaveFromTrail(this)
1420 Записывает в State->Component значение Component
1421 Записывает в State->SocketName значение SocketName
1422 Записывает в State->Color значение GetDrawInfo()->GetColor()
1423 Записывает в State->PinnedStyle значение GetDrawInfo()->GetStyle()
1424 Записывает в State->Color значение GetDrawInfo()->GetColor()
1425 Записывает в State->PinnedStyle значение GetDrawInfo()->GetStyle()
1426 Возвращает MoveTemp(State)
```

<a id="sym-180683"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::FMovieSceneSocketTransformTrailState::RestoreTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1429 · function

```
void UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::FMovieSceneSocketTransformTrailState::RestoreTrail(FTrailHierarchy * InTrailHierarchy)
```

Границы Ctags · строки 1429–1446

```
1431 Объявляет — FSequencerTrailHierarchy* TrailHierarchy = static_cast<FSequencerTrailHierarchy*>(InTrailHierarchy);
1432 Объявляет — USceneComponent* SceneComp = Component.Pin().Get();
1433 Если (!SceneComp)
1435   Завершает вызов без значения
1437 Объявляет — FGuid NewGuid = TrailHierarchy->PinComponent(SceneComp, SocketName);
1438 Вызывает TrailHierarchy->PinTrail(NewGuid)
1439 Если (const TUniquePtr<FTrail>* Trail = TrailHierarchy->GetAllTrails().Find(NewGuid))
1441   Если (FMovieSceneTransformTrail* TransformTrail = static_cast<FMovieSceneTransformTrail*>(Trail->Get()))
1443     Вызывает SetToTrail(TransformTrail)
```

<a id="sym-180684"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::FMovieSceneControlRigTransformTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1454 · function

```
UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::FMovieSceneControlRigTransformTrail(const FGuid & InBindingGuid,USceneComponent * SceneComponent,const bool bInIsVisible,TWeakObjectPtr<UMovieSceneTrack> InWeakTrack,TSharedPtr<ISequencer> InSequencer,const FName & InControlName,TSharedPtr<UE::AIE::FArrayOfTransforms> & InParentArrayOfTransforms)
```

AST · строки 1454–1460

```
1456 Инициализирует — : FMovieSceneTransformTrail(InBindingGuid, SceneComponent, bInIsVisible, InWeakTrack, InSequencer) , ControlName(InControlName)
1459 Записывает в ParentArrayOfTransforms значение InParentArrayOfTransforms
```

<a id="sym-180685"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::UpdateNeedsEvaluation

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1462 · function

```
void UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::UpdateNeedsEvaluation(const FGuid & InTrailGuid,FSequencerTrailHierarchy * SequencerHierarchy)
```

AST · строки 1462–1478

```
1464 Объявляет — UMovieSceneControlRigParameterSection* Section = Cast<UMovieSceneControlRigParameterSection>(GetSection());
1465 Если (!Section)
1467   Завершает вызов без значения
1469 Объявляет — UControlRig* ControlRig = Section->GetControlRig();
1470 Если (!ControlRig)
1472   Завершает вызов без значения
1474 Вызывает FMovieSceneTransformTrail::UpdateNeedsEvaluation(InTrailGuid, SequencerHierarchy)
1476 Вызывает SequencerHierarchy->EvaluateControlRig(InTrailGuid, ControlRig, ControlName, CalculatedArrayOfTransforms)
1477 Вызывает ArrayOfTransforms->Transforms.SetNum(CalculatedArrayOfTransforms->Transforms.Num())
```

<a id="sym-180686"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::GetName

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1480 · function

```
FText UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::GetName() const
```

AST · строки 1480–1483

```
1482 Возвращает FText::FromString(ControlName.ToString())
```

<a id="sym-180687"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::StartTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1487 · function

```
bool UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::StartTracking()
```

AST · строки 1487–1511

```
1489 Вызывает FMovieSceneTransformTrail::StartTracking()
1491 Объявляет — UMovieSceneControlRigParameterSection* Section = Cast<UMovieSceneControlRigParameterSection>(GetSection());
1492 Если (!Section)
1494   Возвращает false
1496 Объявляет — UControlRig* ControlRig = Section->GetControlRig();
1497 Если (!ControlRig)
1499   Возвращает false
1501 Если (IsAnythingSelected())
1503   Если ( bIsOffsetMode == false)
1505     Записывает в bStartTracking значение true
1507   Вызывает KeyTool->StartDragging()
1508   Возвращает true
1510 Возвращает false
```

<a id="sym-180688"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::GetChannelOffset

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1513 · function

```
int32 UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::GetChannelOffset() const
```

AST · строки 1513–1522

```
1515 Объявляет — UMovieSceneControlRigParameterSection* CRParamSection = Cast<UMovieSceneControlRigParameterSection>(GetSection());
1516 Если (CRParamSection)
1518   Объявляет — FChannelMapInfo* pChannelIndex = CRParamSection->ControlChannelMap.Find(ControlName);
1519   Возвращает pChannelIndex ? pChannelIndex->ChannelIndex : INDEX_NONE
1521 Возвращает INDEX_NONE
```

<a id="sym-180689"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::ApplyDelta

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1524 · function

```
bool UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::ApplyDelta(const FVector & Pos,const FRotator & Rot,const FVector & WidgetLocation,bool bApplyToOffset)
```

AST · строки 1524–1636

```
1526 Если (bApplyToOffset || bIsOffsetMode)
1528   Возвращает FMovieSceneTransformTrail::ApplyDelta(Pos, Rot, WidgetLocation, bApplyToOffset)
1531 Если (bStartTracking)
1533   Записывает в bStartTracking значение false
1534   Объявляет — UMovieSceneControlRigParameterSection* Section = Cast<UMovieSceneControlRigParameterSection>(GetSection());
1535   Если (!Section)
1537     Возвращает false
1539   Объявляет — UControlRig* ControlRig = Section->GetControlRig();
1540   Если (!ControlRig)
1542     Возвращает false
1544   Вызывает Section->Modify()
1545   Вызывает ControlRig->Modify()
1547 Объявляет — UMovieSceneControlRigParameterSection* Section = Cast<UMovieSceneControlRigParameterSection>(GetSection());
1548 Если (!Section)
1550   Возвращает false
1552 Объявляет — UControlRig* ControlRig = Section->GetControlRig();
1553 Если (!ControlRig)
1555   Возвращает false
1558 Если (Pos.IsNearlyZero() && Rot.IsNearlyZero())
1560   Возвращает false
1563 Если (IsAnythingSelected())
1565   Объявляет — FRigControlElement* ControlElement = ControlRig->GetHierarchy()->Find<FRigControlElement>((FRigElementKey(ControlName, ERigElementType::Control)));
1566   Если (ControlElement == nullptr)
1568     Возвращает false
1571   Объявляет — FFrameRate TickResolution = GetSequencer()->GetFocusedTickResolution();
1572   Объявляет — FRigControlModifiedContext Context;
1573   Записывает в Context.SetKey значение EControlRigSetKey::Always
1574   Объявляет — IMovieScenePlayer* Player = GetSequencer().Get();
1576   Объявляет — FMovieSceneSequenceTransform RootToLocalTransform = GetSequencer()->GetFocusedMovieSceneSequenceTransform();
1578   Объявляет — auto EvalControlRig = [&Context,&RootToLocalTransform, Pos, TickResolution, ControlRig,Player, ControlElement, this](FTrailKeyInfo* KeyInfo) { if (KeyInfo) { //the keys are in warped time which is what we want to set the control rig values with, but we want to evaluate in unwarped time FFrameTime GlobalTime(KeyInfo->FrameNumber); GlobalTime = RootToLocalTransform.TransformTime(GlobalTime); Context.LocalTime = TickResolution.AsSeconds(GlobalTime); Context.KeyMask = (uint32)EControlRigContextChannelToKey::Translation; GlobalTime = RootToLocalTransform.Inverse().TryTransformTime(GlobalTime).Get(GlobalTime);//back to unwarped FMovieSceneContext MovieSceneContext = FMovieSceneContext(FMovieSceneEvaluationRange(GlobalTime, TickResolution), Player->GetPlaybackStatus()).SetHasJumped(true); FTransform NewTransform(KeyInfo->Transform); NewTransform.SetLocation(NewTransform.GetLocation() + Pos); KeyInfo->Transform = NewTransform; NewTransform = OffsetTransform.GetRelativeTransformReverse(NewTransform); NewTransform = NewTransform.GetRelativeTransform(KeyInfo->ParentTransform); GetSequencer()->GetEvaluationTemplate().EvaluateSynchronousBlocking(MovieSceneContext); ControlRig->Evaluate_AnyThread(); constexpr ERigTransformType::Type TransformType = ERigTransformType::CurrentGlobal; FRigControlValue Value = ControlRig->GetControlValueFromGlobalTransform(ControlElement->GetKey().Name, NewTransform,TransformType); NewTransform = Value.GetAsTransform(ControlElement->Settings.ControlType,ControlElement->Settings.PrimaryAxis); FEulerTransform EulerTransform(NewTransform); UE::AIE::FSetTransformHelpers::SetControlTransform(EulerTransform,ControlRig, ControlElement, Context); } };
1607   Объявляет — FControlRigEditMode::FTurnOffPosePoseUpdate TurnOff;
1609   Если (IsTrailSelected())
1611     Объявляет — TArray<FTrailKeyInfo*> Keys;
1612     Вызывает KeyTool->GetAllKeys(Keys)
1613     Перебор — for (FTrailKeyInfo* KeyInfo : Keys)
1615       Вызывает EvalControlRig(KeyInfo)
1617     Обновляет SelectedPos операцией += с Pos
1619   Иначе
1621     Перебор — for (FTrailKeyInfo* KeyInfo : KeyTool->CachedSelection)
1623       Вызывает EvalControlRig(KeyInfo)
1626   Вызывает KeyTool->UpdateSelectedKeysTransform()
1627   Вызывает GetSequencer()->ForceEvaluate()
1628   Вызывает ControlRig->Evaluate_AnyThread()
1629   Если (ControlRig->GetObjectBinding())
1631     Вызывает ControlRig->EvaluateSkeletalMeshComponent(0.0)
1633   Возвращает true
1635 Возвращает false
```

<a id="sym-180690"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::ApplyDelta::__anon59b740e70202

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1579 · function

```
UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::ApplyDelta::__anon59b740e70202(FTrailKeyInfo* KeyInfo)
```

Лямбда AST · строки 1579–1606

```
1578 Захват лямбды — [&Context,&RootToLocalTransform, Pos, TickResolution, ControlRig,Player, ControlElement, this]
1580 Если (KeyInfo)
1583   Объявляет — FFrameTime GlobalTime(KeyInfo->FrameNumber);
1584   Записывает в GlobalTime значение RootToLocalTransform.TransformTime(GlobalTime)
1585   Записывает в Context.LocalTime значение TickResolution.AsSeconds(GlobalTime)
1586   Записывает в Context.KeyMask значение (uint32)EControlRigContextChannelToKey::Translation
1587   Записывает в GlobalTime значение RootToLocalTransform.Inverse().TryTransformTime(GlobalTime).Get(GlobalTime)
1588   Объявляет — FMovieSceneContext MovieSceneContext = FMovieSceneContext(FMovieSceneEvaluationRange(GlobalTime, TickResolution), Player->GetPlaybackStatus()).SetHasJumped(true);
1590   Объявляет — FTransform NewTransform(KeyInfo->Transform);
1591   Вызывает NewTransform.SetLocation(NewTransform.GetLocation() + Pos)
1592   Записывает в KeyInfo->Transform значение NewTransform
1594   Записывает в NewTransform значение OffsetTransform.GetRelativeTransformReverse(NewTransform)
1596   Записывает в NewTransform значение NewTransform.GetRelativeTransform(KeyInfo->ParentTransform)
1597   Вызывает GetSequencer()->GetEvaluationTemplate().EvaluateSynchronousBlocking(MovieSceneContext)
1598   Вызывает ControlRig->Evaluate_AnyThread()
1599   Объявляет — constexpr ERigTransformType::Type TransformType = ERigTransformType::CurrentGlobal;
1601   Объявляет — FRigControlValue Value = ControlRig->GetControlValueFromGlobalTransform(ControlElement->GetKey().Name, NewTransform,TransformType);
1602   Записывает в NewTransform значение Value.GetAsTransform(ControlElement->Settings.ControlType,ControlElement->Settings.PrimaryAxis)
1603   Объявляет — FEulerTransform EulerTransform(NewTransform);
1604   Вызывает UE::AIE::FSetTransformHelpers::SetControlTransform(EulerTransform,ControlRig, ControlElement, Context)
```

<a id="sym-180691"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::EndTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1638 · function

```
bool UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::EndTracking()
```

AST · строки 1638–1669

```
1640 Вызывает FMovieSceneTransformTrail::EndTracking()
1641 Записывает в bStartTracking значение false
1643 Объявляет — UMovieSceneControlRigParameterSection* Section = Cast<UMovieSceneControlRigParameterSection>(GetSection());
1644 Если (!Section)
1646   Возвращает false
1648 Объявляет — UControlRig* ControlRig = Section->GetControlRig();
1649 Если (!ControlRig)
1651   Возвращает false
1654 Если (IsAnythingSelected())
1656   Объявляет — IMovieScenePlayer* Player = GetSequencer().Get();
1657   Объявляет — FFrameTime StartTime = GetSequencer()->GetLocalTime().Time;
1658   Объявляет — FFrameRate TickResolution = GetSequencer()->GetFocusedTickResolution();
1659   Объявляет — FMovieSceneInverseSequenceTransform LocalToRootTransform = GetSequencer()->GetFocusedMovieSceneSequenceTransform().Inverse();
1660   Записывает в StartTime значение LocalToRootTransform.TryTransformTime(StartTime).Get(StartTime)
1662   Объявляет — FMovieSceneContext MovieSceneContext = FMovieSceneContext(FMovieSceneEvaluationRange(StartTime, TickResolution), Player->GetPlaybackStatus()).SetHasJumped(true);
1664   Вызывает Player->GetEvaluationTemplate().EvaluateSynchronousBlocking(MovieSceneContext)
1665   Вызывает ControlRig->Evaluate_AnyThread()
1666   Возвращает true
1668 Возвращает false
```

<a id="sym-180692"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::HandleAltClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1671 · function

```
bool UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::HandleAltClick(FEditorViewportClient * InViewportClient,HNewMotionTrailProxy * Proxy,FInputClick Click)
```

AST · строки 1671–1732

```
1673 Объявляет — UMovieSceneControlRigParameterSection* Section = Cast<UMovieSceneControlRigParameterSection>(GetSection());
1674 Если (!Section)
1676   Возвращает false
1678 Объявляет — UControlRig* ControlRig = Section->GetControlRig();
1679 Если (!ControlRig)
1681   Возвращает false
1683 Объявляет — const FScopedTransaction Transaction(LOCTEXT("InsertKey", "Insert Key"));
1684 Вызывает Section->Modify()
1685 Вызывает ControlRig->Modify()
1686 Объявляет — FFrameRate TickResolution = GetSequencer()->GetFocusedTickResolution();
1687 Объявляет — FFrameRate DisplayResolution = GetSequencer()->GetFocusedDisplayRate();
1689 Объявляет — FRigControlModifiedContext Context;
1690 Записывает в Context.SetKey значение EControlRigSetKey::Always
1691 Объявляет — IMovieScenePlayer* Player = GetSequencer().Get();
1694 Объявляет — FFrameTime GlobalTime = FFrameTime(Proxy->CurrentFrame,0.0);
1695 Объявляет — FFrameTime DisplayTime = FFrameRate::TransformTime(GlobalTime, DisplayResolution, TickResolution);
1696 Записывает в DisplayTime значение DisplayTime.RoundToFrame()
1697 Записывает в GlobalTime значение FFrameRate::TransformTime(DisplayTime, TickResolution, DisplayResolution)
1699 Объявляет — FMovieSceneInverseSequenceTransform LocalToRootTransform = GetSequencer()->GetFocusedMovieSceneSequenceTransform().Inverse();
1700 Записывает в GlobalTime значение LocalToRootTransform.TryTransformTime(GlobalTime).Get(GlobalTime)
1702 Записывает в Context.LocalTime значение TickResolution.AsSeconds(GlobalTime)
1703 Записывает в Context.KeyMask значение (uint32)EControlRigContextChannelToKey::Translation
1704 Объявляет — FMovieSceneContext MovieSceneContext = FMovieSceneContext(FMovieSceneEvaluationRange(GlobalTime, TickResolution), Player->GetPlaybackStatus()).SetHasJumped(true);
1705 Вызывает GetSequencer()->GetEvaluationTemplate().EvaluateSynchronousBlocking(MovieSceneContext)
1706 Вызывает ControlRig->Evaluate_AnyThread()
1708 Объявляет — FTransform NewTransform(ControlRig->GetControlGlobalTransform(ControlName));
1711 Вызывает ControlRig->SetControlGlobalTransform(ControlName, NewTransform, true, Context, false /*undo*/, false /*bPrintPython*/, true/* bFixEulerFlips*/)
1714 Объявляет — FFrameTime StartTime = GetSequencer()->GetGlobalTime().Time;
1716 Записывает в MovieSceneContext значение FMovieSceneContext(FMovieSceneEvaluationRange(StartTime, TickResolution), Player->GetPlaybackStatus()).SetHasJumped(true)
1717 Вызывает Player->GetEvaluationTemplate().EvaluateSynchronousBlocking(MovieSceneContext)
1718 Вызывает ControlRig->Evaluate_AnyThread()
1721 Вызывает KeyTool->BuildKeys()
1722 Объявляет — FTrailKeyInfo* KeyInfo = KeyTool->FindKey(GlobalTime.RoundToFrame());
1723 Если (KeyInfo)
1725   Если (Click.bShiftIsDown == false && Click.bCtrlIsDown == false)
1727     Вызывает KeyTool->ClearSelection()
1727     Операция — ;
1729   Вызывает KeyTool->SelectKeyInfo(KeyInfo)
1731 Возвращает true
```

<a id="sym-180693"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::GetMotionTrailState

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1734 · function

```
TUniquePtr<FMovieSceneTransformTrail::FMotionTrailState> UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::GetMotionTrailState() const
```

AST · строки 1734–1741

```
1736 Объявляет — TUniquePtr<FMovieSceneControlRigTransformTrail::FMovieSceneControlRigTransformTrailState> State = MakeUnique<FMovieSceneControlRigTransformTrail::FMovieSceneControlRigTransformTrailState>();
1737 Вызывает State->SaveFromTrail(this)
1738 Записывает в State->Owner значение Cast<USkeletalMeshComponent>(Owner)
1739 Записывает в State->ControlName значение ControlName
1740 Возвращает MoveTemp(State)
```

<a id="sym-180694"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::FMovieSceneControlRigTransformTrailState::RestoreTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.cpp, строка 1743 · function

```
void UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::FMovieSceneControlRigTransformTrailState::RestoreTrail(FTrailHierarchy * InTrailHierarchy)
```

Границы Ctags · строки 1743–1768

```
1745 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
1747   Объявляет — FSequencerTrailHierarchy* TrailHierarchy = static_cast<FSequencerTrailHierarchy*>(InTrailHierarchy);
1748   Объявляет — USkeletalMeshComponent* SkelMeshComp = Owner.Pin().Get();
1749   Если (!SkelMeshComp)
1751     Завершает вызов без значения
1753   Объявляет — UMovieSceneControlRigParameterTrack* CRTrack = Cast< UMovieSceneControlRigParameterTrack>(MainTrack.Get());
1754   Если (!CRTrack || !CRTrack->GetControlRig())
1756     Завершает вызов без значения
1758   Объявляет — FGuid NewGuid = TrailHierarchy->AddControlRigTrail(SkelMeshComp, CRTrack->GetControlRig(), CRTrack, ControlName);
1759   Вызывает TrailHierarchy->PinTrail(NewGuid)
1760   Если (const TUniquePtr<FTrail>* Trail = TrailHierarchy->GetAllTrails().Find(NewGuid))
1762     Если (FMovieSceneTransformTrail* TransformTrail = static_cast<FMovieSceneTransformTrail*>(Trail->Get()))
1764       Вызывает SetToTrail(TransformTrail)
```

<a id="sym-180695"></a>

## UE::SequencerAnimTools::FOptionalParentSpace::FOptionalParentSpace

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 43 · function

```
UE::SequencerAnimTools::FOptionalParentSpace::FOptionalParentSpace()
```

AST · строки 43–43

```
43 Инициализирует — : bIsValid(false)
43 Записывает в ParentSpace.Actor.Actor значение nullptr
43 Записывает в ParentSpace.Actor.Component значение nullptr
```

<a id="sym-180696"></a>

## UE::SequencerAnimTools::FOptionalParentSpace::SetSpace

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 53 · prototype

```
void UE::SequencerAnimTools::FOptionalParentSpace::SetSpace(TSharedPtr<ISequencer> & InSequencerPtr,AActor * InActor,const FName & InComponentName)
```

[Разбор связанной реализации](symbols-0181.md#sym-180611)

Комментарий исходника

```
set space and make it valid
```

<a id="sym-180697"></a>

## UE::SequencerAnimTools::FOptionalParentSpace::ClearSpace

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 54 · prototype

```
void UE::SequencerAnimTools::FOptionalParentSpace::ClearSpace()
```

[Разбор связанной реализации](symbols-0181.md#sym-180613)

<a id="sym-180698"></a>

## UE::SequencerAnimTools::FOptionalParentSpace::GetComponentFromName

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 56 · prototype

```
USceneComponent * UE::SequencerAnimTools::FOptionalParentSpace::GetComponentFromName(const AActor * InActor,const FName & InComponentName)
```

[Разбор связанной реализации](symbols-0181.md#sym-180612)

<a id="sym-180699"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::FMovieSceneTransformTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 69 · prototype

```
UE::SequencerAnimTools::FMovieSceneTransformTrail::FMovieSceneTransformTrail(const FGuid & InBindingID,USceneComponent * SceneComponent,const bool bInIsVisible,TWeakObjectPtr<UMovieSceneTrack> InWeakTrack,TSharedPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0181.md#sym-180614)

<a id="sym-180700"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::~FMovieSceneTransformTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 70 · prototype

```
UE::SequencerAnimTools::FMovieSceneTransformTrail::~FMovieSceneTransformTrail()
```

[Разбор связанной реализации](symbols-0181.md#sym-180615)

<a id="sym-180701"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::UpdateTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 74 · prototype

```
FTrailCurrentStatus UE::SequencerAnimTools::FMovieSceneTransformTrail::UpdateTrail(const FNewSceneContext & NewSceneContext)
```

[Разбор связанной реализации](symbols-0181.md#sym-180630)

Комментарий исходника

```
Begin FTrail interface
```

<a id="sym-180702"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::Interp

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 75 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::Interp(const FFrameNumber & Time,FTransform & OutTransform,FTransform & OutParentTransform)
```

[Разбор связанной реализации](symbols-0181.md#sym-180631)

<a id="sym-180703"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::UpdateFinished

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 76 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::UpdateFinished(const TRange<FFrameNumber> & UpdatedRange,const TArray<int32> & IndicesToCalcluate,bool bDoneCalculating)
```

[Разбор связанной реализации](symbols-0181.md#sym-180617)

<a id="sym-180704"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::AddImportantTimes

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 77 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::AddImportantTimes(TSet<FFrameNumber> & InOutImportantTimes)
```

[Разбор связанной реализации](symbols-0181.md#sym-180623)

<a id="sym-180705"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetOffsetTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 78 · function

```
FTransform UE::SequencerAnimTools::FMovieSceneTransformTrail::GetOffsetTransform() const
```

AST · строки 78–78

```
78 Возвращает OffsetTransform
```

<a id="sym-180706"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::ClearOffsetTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 79 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::ClearOffsetTransform()
```

[Разбор связанной реализации](symbols-0181.md#sym-180650)

<a id="sym-180707"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::SetOffsetMode

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 80 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::SetOffsetMode()
```

[Разбор связанной реализации](symbols-0181.md#sym-180652)

<a id="sym-180708"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetOffsetMode

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 81 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::GetOffsetMode() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180651)

<a id="sym-180709"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetParentSpaceTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 83 · prototype

```
FTransform UE::SequencerAnimTools::FMovieSceneTransformTrail::GetParentSpaceTransform() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180621)

<a id="sym-180710"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::SetSpace

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 84 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::SetSpace(AActor * InActor,const FName & InComponentName)
```

[Разбор связанной реализации](symbols-0181.md#sym-180628)

<a id="sym-180711"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::ClearSpace

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 85 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::ClearSpace()
```

AST · строки 85–85

```
85 Вызывает ParentSpace.ClearSpace()
85 Вызывает ClearCachedData()
```

<a id="sym-180712"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::ClearCachedData

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 86 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::ClearCachedData()
```

[Разбор связанной реализации](symbols-0181.md#sym-180632)

<a id="sym-180713"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::ReadyToDrawTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 87 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::ReadyToDrawTrail(FColorState & ColorState,const FCurrentFramesInfo * InCurrentFramesInfo,bool bIsEvaluating,bool bIsPinned)
```

[Разбор связанной реализации](symbols-0181.md#sym-180634)

<a id="sym-180714"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::ActorChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 88 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::ActorChanged(AActor * InActor)
```

[Разбор связанной реализации](symbols-0181.md#sym-180626)

<a id="sym-180715"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::Render

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 90 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::Render(const FGuid & Guid,const FSceneView * View,FPrimitiveDrawInterface * PDI,bool bTrailIsEvaluating)
```

[Разбор связанной реализации](symbols-0181.md#sym-180638)

<a id="sym-180716"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::RenderEvaluating

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 91 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::RenderEvaluating(const FGuid & Guid,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0181.md#sym-180639)

<a id="sym-180717"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::DrawHUD

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 92 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::DrawHUD(const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0181.md#sym-180635)

<a id="sym-180718"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::HandleClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 94 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::HandleClick(const FGuid & Guid,FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,FInputClick Click)
```

[Разбор связанной реализации](symbols-0181.md#sym-180641)

<a id="sym-180719"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::IsAnythingSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 95 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::IsAnythingSelected() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180647)

<a id="sym-180720"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::IsAnythingSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 96 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::IsAnythingSelected(FVector & OutVectorPosition,FQuat & OutRotation) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180643)

<a id="sym-180721"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::IsAnythingSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 97 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::IsAnythingSelected(TArray<FVector> & OutVectorPositions) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180642)

<a id="sym-180722"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::IsTrailSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 98 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::IsTrailSelected() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180648)

<a id="sym-180723"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::StartTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 99 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::StartTracking()
```

[Разбор связанной реализации](symbols-0181.md#sym-180654)

<a id="sym-180724"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::ApplyDelta

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 100 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::ApplyDelta(const FVector & Pos,const FRotator & Rot,const FVector & WidgetLocation,bool bApplyToOffset)
```

[Разбор связанной реализации](symbols-0181.md#sym-180656)

<a id="sym-180725"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::EndTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 101 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::EndTracking()
```

[Разбор связанной реализации](symbols-0181.md#sym-180657)

<a id="sym-180726"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::IsTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 102 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::IsTracking() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180653)

<a id="sym-180727"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::HasStartedEvaluating

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 104 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::HasStartedEvaluating()
```

[Разбор связанной реализации](symbols-0181.md#sym-180616)

<a id="sym-180728"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::TranslateSelectedKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 105 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::TranslateSelectedKeys(bool bRight)
```

[Разбор связанной реализации](symbols-0181.md#sym-180644)

<a id="sym-180729"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::DeleteSelectedKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 106 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::DeleteSelectedKeys()
```

[Разбор связанной реализации](symbols-0181.md#sym-180645)

<a id="sym-180730"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::SelectNone

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 107 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::SelectNone()
```

[Разбор связанной реализации](symbols-0181.md#sym-180646)

<a id="sym-180731"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetChannelOffset

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 108 · function

```
int32 UE::SequencerAnimTools::FMovieSceneTransformTrail::GetChannelOffset() const
```

AST · строки 108–108

```
108 Возвращает 0
```

<a id="sym-180732"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetKeyTimes

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 109 · prototype

```
TArray<FFrameNumber> UE::SequencerAnimTools::FMovieSceneTransformTrail::GetKeyTimes() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180658)

<a id="sym-180733"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetSelectedKeyTimes

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 110 · prototype

```
TArray<FFrameNumber> UE::SequencerAnimTools::FMovieSceneTransformTrail::GetSelectedKeyTimes() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180659)

<a id="sym-180734"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::ForceEvaluateNextTick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 111 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::ForceEvaluateNextTick()
```

[Разбор связанной реализации](symbols-0181.md#sym-180625)

<a id="sym-180735"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetColor

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 112 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::GetColor(const FFrameNumber & CurrentTime,FColorState & InOutColorState)
```

[Разбор связанной реализации](symbols-0181.md#sym-180633)

<a id="sym-180736"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::HandleObjectsChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 113 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::HandleObjectsChanged(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-0181.md#sym-180620)

<a id="sym-180737"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::UpdateNeedsEvaluation

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 118 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::UpdateNeedsEvaluation(const FGuid & InTrailGuid,FSequencerTrailHierarchy * SequencerHierarchy)
```

[Разбор связанной реализации](symbols-0181.md#sym-180660)

Комментарий исходника

```
New Virtuals
```

<a id="sym-180738"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetSequencer

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 120 · function

```
TSharedPtr<ISequencer> UE::SequencerAnimTools::FMovieSceneTransformTrail::GetSequencer() const
```

Возвращает результат WeakSequencer.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает WeakSequencer.Pin()
```

<a id="sym-180739"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetCachedHierarchyGuid

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 121 · function

```
FGuid UE::SequencerAnimTools::FMovieSceneTransformTrail::GetCachedHierarchyGuid() const
```

AST · строки 121–121

```
121 Возвращает CachedHierarchyGuid
```

<a id="sym-180740"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetSection

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 122 · prototype

```
UMovieSceneSection * UE::SequencerAnimTools::FMovieSceneTransformTrail::GetSection() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180624)

<a id="sym-180741"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::SetOffsetTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 124 · function

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::SetOffsetTransform(const FTransform & InOffsetTransform)
```

AST · строки 124–124

```
124 Записывает в OffsetTransform значение InOffsetTransform
124 Вызывает ClearCachedData()
```

<a id="sym-180742"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetTransformDependencies

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 125 · function

```
const UE::AIE::FSequencerTransformDependencies & UE::SequencerAnimTools::FMovieSceneTransformTrail::GetTransformDependencies()
```

Границы Ctags · строки 125–125

```
125 Возвращает TransformDependencies
```

<a id="sym-180743"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::HandleAltClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 131 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::HandleAltClick(FEditorViewportClient * InViewportClient,HNewMotionTrailProxy * Proxy,FInputClick Click)
```

[Разбор связанной реализации](symbols-0181.md#sym-180640)

<a id="sym-180744"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::InternalDrawTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 134 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::InternalDrawTrail(const FGuid & Guid,const FSceneView * View,FPrimitiveDrawInterface * PDI,const FDrawCacheData & InDrawData,bool bHitTesting,bool bTrailIsEvaluating) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180637)

Комментарий исходника

```
internal draw trail
```

<a id="sym-180745"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetOverrideColor

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 137 · prototype

```
TOptional<FLinearColor> UE::SequencerAnimTools::FMovieSceneTransformTrail::GetOverrideColor() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180636)

Комментарий исходника

```
if selected or selected and offset mode we draw different colors
```

<a id="sym-180746"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::CheckAndUpdateObjects

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 141 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::CheckAndUpdateObjects()
```

[Разбор связанной реализации](symbols-0181.md#sym-180619)

Комментарий исходника

```
do to spawnables, etc.. objects that we have may have been deleted or recreated, need to update them if they have
```

<a id="sym-180747"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::GetBoundObjects

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 142 · prototype

```
TArray<UObject * > UE::SequencerAnimTools::FMovieSceneTransformTrail::GetBoundObjects(TSharedPtr<ISequencer> & InSequencerPtr,const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0181.md#sym-180618)

<a id="sym-180748"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::CalculateUpdatedOffset

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 144 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::CalculateUpdatedOffset()
```

[Разбор связанной реализации](symbols-0181.md#sym-180655)

<a id="sym-180749"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::TrailOrSpaceHasChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 163 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::TrailOrSpaceHasChanged()
```

[Разбор связанной реализации](symbols-0181.md#sym-180629)

<a id="sym-180750"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::ExitOffsetMode

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 164 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::ExitOffsetMode()
```

[Разбор связанной реализации](symbols-0181.md#sym-180649)

<a id="sym-180751"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::BindingHasChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 165 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneTransformTrail::BindingHasChanged(const FGuid & InBinding,const USceneComponent * InComponent,UE::AIE::FSequencerTransformDependencies & InDependencies)
```

[Разбор связанной реализации](symbols-0181.md#sym-180627)

<a id="sym-180752"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::FMovieSceneTransformTrailState::SaveFromTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 201 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::FMovieSceneTransformTrailState::SaveFromTrail(const FMovieSceneTransformTrail * InTrail)
```

[Разбор связанной реализации](symbols-0181.md#sym-180661)

<a id="sym-180753"></a>

## UE::SequencerAnimTools::FMovieSceneTransformTrail::FMovieSceneTransformTrailState::SetToTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 202 · prototype

```
void UE::SequencerAnimTools::FMovieSceneTransformTrail::FMovieSceneTransformTrailState::SetToTrail(FMovieSceneTransformTrail * InTrail) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180662)

<a id="sym-180754"></a>

## UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::FMovieSceneComponentTransformTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 213 · function

```
UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::FMovieSceneComponentTransformTrail(const FGuid & InBindingID,USceneComponent * InComponent,const bool bInIsVisible,TWeakObjectPtr<UMovieSceneTrack> InWeakTrack,TSharedPtr<ISequencer> InSequencer)
```

AST · строки 213–217

```
214 Инициализирует — : FMovieSceneTransformTrail(InBindingID, InComponent, bInIsVisible, InWeakTrack, InSequencer), Component(InComponent)
216 Пустое тело функции.
```

<a id="sym-180755"></a>

## UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::UpdateNeedsEvaluation

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 220 · prototype

```
void UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::UpdateNeedsEvaluation(const FGuid & InTrailGuid,FSequencerTrailHierarchy * SequencerHierarchy)
```

[Разбор связанной реализации](symbols-0181.md#sym-180663)

Комментарий исходника

```
new
```

<a id="sym-180756"></a>

## UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::GetName

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 221 · prototype

```
FText UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::GetName() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180665)

<a id="sym-180757"></a>

## UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::GetMotionTrailState

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 222 · prototype

```
TUniquePtr<FMotionTrailState> UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::GetMotionTrailState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-180758"></a>

## UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::HandleObjectsChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 223 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::HandleObjectsChanged(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-0181.md#sym-180664)

<a id="sym-180759"></a>

## UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::StartTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 229 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::StartTracking()
```

[Разбор связанной реализации](symbols-0181.md#sym-180666)

Комментарий исходника

```
Begin FMovieSceneTransformTrail interface
```

<a id="sym-180760"></a>

## UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::ApplyDelta

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 230 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::ApplyDelta(const FVector & Pos,const FRotator & Rot,const FVector & WidgetLocation,bool bApplyToOffset)
```

[Разбор связанной реализации](symbols-0181.md#sym-180667)

<a id="sym-180761"></a>

## UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::EndTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 231 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::EndTracking()
```

[Разбор связанной реализации](symbols-0181.md#sym-180668)

<a id="sym-180762"></a>

## UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::HandleAltClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 234 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::HandleAltClick(FEditorViewportClient * InViewportClient,HNewMotionTrailProxy * Proxy,FInputClick Click)
```

[Разбор связанной реализации](symbols-0181.md#sym-180669)

<a id="sym-180763"></a>

## UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::FMovieSceneComponentTransformTrailState::RestoreTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 241 · prototype

```
void UE::SequencerAnimTools::FMovieSceneComponentTransformTrail::FMovieSceneComponentTransformTrailState::RestoreTrail(FTrailHierarchy * TrailHierarchy)
```

[Разбор связанной реализации](symbols-0181.md#sym-180671)

<a id="sym-180764"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::FMovieSceneSocketTransformTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 253 · function

```
UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::FMovieSceneSocketTransformTrail(const FGuid & InBindingID,USceneComponent * InComponent,const FName & InSocketName,const bool bInIsVisible,TWeakObjectPtr<UMovieSceneTrack> InWeakTrack,TSharedPtr<ISequencer> InSequencer)
```

AST · строки 253–259

```
256 Инициализирует — : FMovieSceneTransformTrail(InBindingID, InComponent, bInIsVisible, InWeakTrack, InSequencer), Component(InComponent), SocketName(InSocketName)
258 Пустое тело функции.
```

<a id="sym-180765"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::UpdateNeedsEvaluation

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 262 · prototype

```
void UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::UpdateNeedsEvaluation(const FGuid & InTrailGuid,FSequencerTrailHierarchy * SequencerHierarchy)
```

[Разбор связанной реализации](symbols-0181.md#sym-180672)

Комментарий исходника

```
new
```

<a id="sym-180766"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::GetName

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 263 · prototype

```
FText UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::GetName() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180674)

<a id="sym-180767"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::GetMotionTrailState

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 264 · prototype

```
TUniquePtr<FMotionTrailState> UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::GetMotionTrailState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-180768"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::HandleObjectsChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 265 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::HandleObjectsChanged(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-0181.md#sym-180673)

<a id="sym-180769"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::StartTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 270 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::StartTracking()
```

[Разбор связанной реализации](symbols-0181.md#sym-180675)

Комментарий исходника

```
Begin FMovieSceneTransformTrail interface
```

<a id="sym-180770"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::ApplyDelta

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 271 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::ApplyDelta(const FVector & Pos,const FRotator & Rot,const FVector & WidgetLocation,bool bApplyToOffset)
```

[Разбор связанной реализации](symbols-0181.md#sym-180676)

<a id="sym-180771"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::EndTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 272 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::EndTracking()
```

[Разбор связанной реализации](symbols-0181.md#sym-180677)

<a id="sym-180772"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::DrawHUD

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 273 · prototype

```
void UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::DrawHUD(const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0181.md#sym-180678)

<a id="sym-180773"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::HandleClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 275 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::HandleClick(const FGuid & Guid,FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,FInputClick Click)
```

[Разбор связанной реализации](symbols-0181.md#sym-180679)

<a id="sym-180774"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::IsAnythingSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 276 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::IsAnythingSelected() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180681)

<a id="sym-180775"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::IsAnythingSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 277 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::IsAnythingSelected(FVector & OutVectorPosition,FQuat & OutRotation) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180680)

<a id="sym-180776"></a>

## UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::FMovieSceneSocketTransformTrailState::RestoreTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 291 · prototype

```
void UE::SequencerAnimTools::FMovieSceneSocketTransformTrail::FMovieSceneSocketTransformTrailState::RestoreTrail(FTrailHierarchy * TrailHierarchy)
```

[Разбор связанной реализации](symbols-0181.md#sym-180683)

<a id="sym-180777"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::FMovieSceneControlRigTransformTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 299 · prototype

```
UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::FMovieSceneControlRigTransformTrail(const FGuid & InBindingID,USceneComponent * SceneComponent,const bool bInIsVisible,TWeakObjectPtr<UMovieSceneTrack> InWeakTrack,TSharedPtr<ISequencer> InSequencer,const FName & InControlName,TSharedPtr<UE::AIE::FArrayOfTransforms> & InParentArrayOfTransforms)
```

[Разбор связанной реализации](symbols-0181.md#sym-180684)

<a id="sym-180778"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::UpdateNeedsEvaluation

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 302 · prototype

```
void UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::UpdateNeedsEvaluation(const FGuid & InTrailGuid,FSequencerTrailHierarchy * SequencerHierarchy)
```

[Разбор связанной реализации](symbols-0181.md#sym-180685)

<a id="sym-180779"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::GetName

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 303 · prototype

```
FText UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::GetName() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180686)

<a id="sym-180780"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::GetMotionTrailState

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 304 · prototype

```
TUniquePtr<FMotionTrailState> UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::GetMotionTrailState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-180781"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::StartTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 306 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::StartTracking()
```

[Разбор связанной реализации](symbols-0181.md#sym-180687)

<a id="sym-180782"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::ApplyDelta

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 307 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::ApplyDelta(const FVector & Pos,const FRotator & Rot,const FVector & WidgetLocation,bool bApplyToOffset)
```

[Разбор связанной реализации](symbols-0181.md#sym-180689)

<a id="sym-180783"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::EndTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 308 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::EndTracking()
```

[Разбор связанной реализации](symbols-0181.md#sym-180691)

<a id="sym-180784"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::GetChannelOffset

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 309 · prototype

```
int32 UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::GetChannelOffset() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180688)

<a id="sym-180785"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::HandleAltClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 312 · prototype

```
bool UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::HandleAltClick(FEditorViewportClient * InViewportClient,HNewMotionTrailProxy * Proxy,FInputClick Click)
```

[Разбор связанной реализации](symbols-0181.md#sym-180692)

<a id="sym-180786"></a>

## UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::FMovieSceneControlRigTransformTrailState::RestoreTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/MovieSceneTransformTrail.h, строка 326 · prototype

```
void UE::SequencerAnimTools::FMovieSceneControlRigTransformTrail::FMovieSceneControlRigTransformTrailState::RestoreTrail(FTrailHierarchy * TrailHierarchy)
```

[Разбор связанной реализации](symbols-0181.md#sym-180694)

<a id="sym-180787"></a>

## UE::SequencerAnimTools::FColorState::Setup

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 37 · function

```
void UE::SequencerAnimTools::FColorState::Setup(FTrailHierarchy * TrailHierarchy)
```

AST · строки 37–46

```
39 Записывает в Options значение UMotionTrailToolOptions::GetTrailOptions()
40 Если (Options)
42   Записывает в SequencerTime значение TrailHierarchy->GetLocalTime()
43   Записывает в TicksPerFrame значение TrailHierarchy->GetFramesPerFrame()
44   Записывает в StartFrame значение TrailHierarchy->GetCurrentFramesInfo() ? TrailHierarchy->GetCurrentFramesInfo()->CurrentFrameTimes.StartFrame : TrailHierarchy->GetViewFrameRange().GetLowerBoundValue()
```

<a id="sym-180788"></a>

## UE::SequencerAnimTools::FColorState::GetStyle

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 48 · function

```
EMotionTrailTrailStyle UE::SequencerAnimTools::FColorState::GetStyle() const
```

AST · строки 48–67

```
50 Если (Options)
52   Возвращает Options->TrailStyle
54 Возвращает PinnedStyle
```

<a id="sym-180789"></a>

## UE::SequencerAnimTools::FColorState::ReadyForTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 69 · function

```
void UE::SequencerAnimTools::FColorState::ReadyForTrail(bool bInIsPinned,EMotionTrailTrailStyle InPinnedStyle)
```

AST · строки 69–75

```
71 Записывает в bFirstFrame значение true
72 Записывает в bIsPinned значение bInIsPinned
73 Записывает в PinnedStyle значение InPinnedStyle
74 Записывает в CalculatedColor значение FColor(0xffffff)
```

<a id="sym-180790"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::GetLocalTime

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 77 · function

```
FFrameNumber UE::SequencerAnimTools::FSequencerTrailHierarchy::GetLocalTime() const
```

AST · строки 77–84

```
79 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
81   Возвращает Sequencer->GetLocalTime().Time.GetFrame()
83 Возвращает FFrameNumber(0)
```

<a id="sym-180791"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::FSequencerTrailHierarchy

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 91 · function

```
UE::SequencerAnimTools::FSequencerTrailHierarchy::FSequencerTrailHierarchy(TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 91–105

```
92 Инициализирует — : FTrailHierarchy() , WeakSequencer(InWeakSequencer) , ObjectsTracked() , ControlsTracked() , HierarchyRenderer(MakeUnique<FTrailHierarchyRenderer>(this, UMotionTrailToolOptions::GetTrailOptions())) , OnActorAddedToSequencerHandle() , OnSelectionChangedHandle() , OnViewOptionsChangedHandle() , ControlRigDelegateHandles() , SavedWidgetMode(UE::Widget::WM_Translate) , SavedCoordSystem(COORD_Local)
104 Записывает в TrailCategory значение ETrailCategory::Transform | ETrailCategory::ControlRig
```

<a id="sym-180792"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::Initialize

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 106 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::Initialize()
```

AST · строки 106–234

```
108 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
109 Если (!Sequencer)
111   Завершает вызов без значения
113 Объявляет — UMotionTrailToolOptions* Settings = UMotionTrailToolOptions::GetTrailOptions();
114 Если (!Settings)
116   Завершает вызов без значения
118 Объявляет — TArray<FGuid> SequencerSelectedObjects;
119 Вызывает Sequencer->GetSelectedObjects(SequencerSelectedObjects)
120 Вызывает UpdateSequencerBindings(SequencerSelectedObjects, [this](UObject* Object, FTrail*, FGuid Guid) { VisibilityManager.Selected.Add(Guid); })
125 Записывает в OnSelectionChangedHandle значение Sequencer->GetSelectionChangedObjectGuids().AddLambda([this](TArray<FGuid> NewSelection) { TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin(); check(Sequencer); TSet<FGuid> OldSelected = VisibilityManager.Selected; TSet<FGuid> NewSelected; auto SetVisibleFunc = [this, &NewSelected](UObject* Object, FTrail* TrailPtr, FGuid Guid) { NewSelected.Add(Guid); }; UpdateSequencerBindings(NewSelection, SetVisibleFunc); for (FGuid Guid : OldSelected) { if (NewSelected.Find(Guid) == nullptr) { RemoveTrailIfNotAlwaysVisible(Guid); } } VisibilityManager.Selected = NewSelected; })
149 Записывает в OnViewOptionsChangedHandle значение Settings->OnDisplayPropertyChanged.AddLambda([this, Settings](FName PropertyName) { if (PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, EvalsPerFrame)) { for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails()) { GuidTrailPair.Value->ForceEvaluateNextTick(); } } if (PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, TrailStyle) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, DefaultColor) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, TimePreColor) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, TimePostColor) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, DashPreColor) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, DashPostColor) ) { for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails()) { GuidTrailPair.Value->ClearCachedData(); } } else if (PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowSelectedTrails)) { if (Settings->bShowSelectedTrails == false) { TArray<FGuid> TrailsToRemove; //if trail is not visible we just get rid of it // <parent, current> for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails()) { if(GetVisibilityManager().IsTrailAlwaysVisible(GuidTrailPair.Key) == false) { TrailsToRemove.Add(GuidTrailPair.Key); } } for (const FGuid& Key : TrailsToRemove) { RemoveTrail(Key); } } else { TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin(); if (Sequencer) { TArray<FGuid> SequencerSelectedObjects; Sequencer->GetSelectedObjects(SequencerSelectedObjects); UpdateSequencerBindings(SequencerSelectedObjects, [this](UObject* Object, FTrail*, FGuid Guid) { VisibilityManager.Selected.Add(Guid); }); } } } })
204 Записывает в OnObjectsReplacedHandle значение FCoreUObjectDelegates::OnObjectsReplaced.AddLambda([this](const TMap<UObject*, UObject*>& ReplacementMap) { for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails()) { if (GuidTrailPair.Value.IsValid()) { GuidTrailPair.Value->HandleObjectsChanged(ReplacementMap); } } })
215 Вызывает GEngine->OnLevelActorAdded().AddRaw(this, &FSequencerTrailHierarchy::OnActorChangedSomehow)
216 Вызывает GEngine->OnLevelActorDeleted().AddRaw(this, &FSequencerTrailHierarchy::OnActorChangedSomehow)
217 Вызывает GEngine->OnActorMoved().AddRaw(this, &FSequencerTrailHierarchy::OnActorChangedSomehow)
218 Вызывает GEngine->OnActorsMoved().AddRaw(this, &FSequencerTrailHierarchy::OnActorsChangedSomehow)
221 Вызывает RegisterMotionTrailOptionDelegates()
223 Если (PreviouslyPinnedTrails.Num() > 0)
225   Перебор — for (TUniquePtr <FTrail::FMotionTrailState >& PinnedState : PreviouslyPinnedTrails)
227     Если (PinnedState.IsValid())
229       Вызывает PinnedState->RestoreTrail(this)
232   Вызывает PreviouslyPinnedTrails.Reset()
```

<a id="sym-180793"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::Initialize::__anon13a33e270102

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 121 · function

```
UE::SequencerAnimTools::FSequencerTrailHierarchy::Initialize::__anon13a33e270102(UObject* Object, FTrail*, FGuid Guid)
```

Лямбда AST · строки 121–123

```
121 Захват лямбды — [this]
122 Вызывает VisibilityManager.Selected.Add(Guid)
```

<a id="sym-180794"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::Initialize::__anon13a33e270202

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 126 · function

```
UE::SequencerAnimTools::FSequencerTrailHierarchy::Initialize::__anon13a33e270202(TArray<FGuid> NewSelection)
```

Лямбда AST · строки 126–147

```
125 Захват лямбды — [this]
128 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
129 Вызывает check(Sequencer)
130 Объявляет — TSet<FGuid> OldSelected = VisibilityManager.Selected;
131 Объявляет — TSet<FGuid> NewSelected;
133 Объявляет — auto SetVisibleFunc = [this, &NewSelected](UObject* Object, FTrail* TrailPtr, FGuid Guid) { NewSelected.Add(Guid); };
137 Вызывает UpdateSequencerBindings(NewSelection, SetVisibleFunc)
138 Перебор — for (FGuid Guid : OldSelected)
140   Если (NewSelected.Find(Guid) == nullptr)
142     Вызывает RemoveTrailIfNotAlwaysVisible(Guid)
145 Записывает в VisibilityManager.Selected значение NewSelected
```

<a id="sym-180795"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::Initialize::__anon13a33e270202::__anon13a33e270302

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 133 · function

```
UE::SequencerAnimTools::FSequencerTrailHierarchy::Initialize::__anon13a33e270202::__anon13a33e270302(UObject* Object, FTrail* TrailPtr, FGuid Guid)
```

Лямбда AST · строки 133–135

```
133 Захват лямбды — [this, &NewSelected]
134 Вызывает NewSelected.Add(Guid)
```

<a id="sym-180796"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::Initialize::__anon13a33e270402

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 149 · function

```
UE::SequencerAnimTools::FSequencerTrailHierarchy::Initialize::__anon13a33e270402(FName PropertyName)
```

Лямбда AST · строки 149–202

```
149 Захват лямбды — [this, Settings]
150 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, EvalsPerFrame))
152   Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
154     Вызывает GuidTrailPair.Value->ForceEvaluateNextTick()
157 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, TrailStyle) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, DefaultColor) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, TimePreColor) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, TimePostColor) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, DashPreColor) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, DashPostColor) )
165   Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
167     Вызывает GuidTrailPair.Value->ClearCachedData()
170 Иначе
170   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowSelectedTrails))
172     Если (Settings->bShowSelectedTrails == false)
174       Объявляет — TArray<FGuid> TrailsToRemove;
176       Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
178         Если (GetVisibilityManager().IsTrailAlwaysVisible(GuidTrailPair.Key) == false)
180           Вызывает TrailsToRemove.Add(GuidTrailPair.Key)
183       Перебор — for (const FGuid& Key : TrailsToRemove)
185         Вызывает RemoveTrail(Key)
188     Иначе
190       Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
191       Если (Sequencer)
193         Объявляет — TArray<FGuid> SequencerSelectedObjects;
194         Вызывает Sequencer->GetSelectedObjects(SequencerSelectedObjects)
195         Вызывает UpdateSequencerBindings(SequencerSelectedObjects, [this](UObject* Object, FTrail*, FGuid Guid) { VisibilityManager.Selected.Add(Guid); })
```

<a id="sym-180797"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::Initialize::__anon13a33e270402::__anon13a33e270502

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 196 · function

```
UE::SequencerAnimTools::FSequencerTrailHierarchy::Initialize::__anon13a33e270402::__anon13a33e270502(UObject* Object, FTrail*, FGuid Guid)
```

Лямбда AST · строки 196–198

```
196 Захват лямбды — [this]
197 Вызывает VisibilityManager.Selected.Add(Guid)
```

<a id="sym-180798"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::Initialize::__anon13a33e270602

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 205 · function

```
UE::SequencerAnimTools::FSequencerTrailHierarchy::Initialize::__anon13a33e270602(const TMap<UObject*, UObject*>& ReplacementMap)
```

Лямбда AST · строки 205–213

```
204 Захват лямбды — [this]
206 Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
208   Если (GuidTrailPair.Value.IsValid())
210     Вызывает GuidTrailPair.Value->HandleObjectsChanged(ReplacementMap)
```

<a id="sym-180799"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::Destroy

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 236 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::Destroy()
```

AST · строки 236–295

```
238 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
239 Если (Sequencer)
241   Вызывает Sequencer->OnActorAddedToSequencer().Remove(OnActorAddedToSequencerHandle)
242   Вызывает Sequencer->GetSelectionChangedObjectGuids().Remove(OnSelectionChangedHandle)
243   Если (UMotionTrailToolOptions* Settings = UMotionTrailToolOptions::GetTrailOptions())
245     Вызывает Settings->OnDisplayPropertyChanged.Remove(OnViewOptionsChangedHandle)
249 Перебор — for (const TPair<UMovieSceneControlRigParameterTrack*, FControlRigDelegateHandles>& SectionHandlesPair : ControlRigDelegateHandles)
251   Объявляет — UMovieSceneControlRigParameterTrack* Track = (SectionHandlesPair.Key);
252   Если (Track && Track->GetControlRig())
254     Объявляет — URigHierarchy* RigHierarchy = Track->GetControlRig()->GetHierarchy();
255     Вызывает Track->GetControlRig()->ControlSelected().Remove(SectionHandlesPair.Value.OnControlSelected)
256     Вызывает RigHierarchy->OnModified().Remove(SectionHandlesPair.Value.OnHierarchyModified)
260 Вызывает PreviouslyPinnedTrails.Reset()
261 Если (GetAllTrails().Num() > 0)
264   Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
266     Если (VisibilityManager.IsTrailAlwaysVisible(GuidTrailPair.Key))
268       Объявляет — TUniquePtr<FTrail::FMotionTrailState> State = GuidTrailPair.Value->GetMotionTrailState();
269       Если (State.IsValid())
271         Вызывает PreviouslyPinnedTrails.Add(MoveTemp(State))
277 Вызывает ObjectsTracked.Reset()
278 Вызывает ControlsTracked.Reset()
279 Вызывает SocketsTracked.Reset()
280 Вызывает AllTrails.Reset()
282 Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
283 Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
284 Вызывает GEngine->OnActorMoved().RemoveAll(this)
285 Вызывает GEngine->OnActorsMoved().RemoveAll(this)
287 Вызывает VisibilityManager.Reset()
288 Вызывает UnRegisterMotionTrailOptionDelegates()
289 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.Remove(OnObjectsReplacedHandle)
291 Если (UMotionTrailToolOptions* Settings = UMotionTrailToolOptions::GetTrailOptions())
293   Вызывает Settings->ResetPinnedItems()
```

<a id="sym-180800"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnActorChangedSomehow

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 297 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnActorChangedSomehow(AActor * InActor)
```

AST · строки 297–303

```
299 Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
301   Вызывает GuidTrailPair.Value->ActorChanged(InActor)
```

<a id="sym-180801"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnActorsChangedSomehow

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 305 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnActorsChangedSomehow(TArray<AActor * > & InActors)
```

AST · строки 305–314

```
307 Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
309   Перебор — for (AActor* InActor : InActors)
311     Вызывает GuidTrailPair.Value->ActorChanged(InActor)
```

<a id="sym-180802"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::CalculateEvalRangeArray

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 316 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::CalculateEvalRangeArray()
```

AST · строки 316–332

```
318 Записывает в TicksPerSegment значение GetFramesPerFrame()
319 Вызывает CurrentFramesInfo.SetViewRange(TickViewRange, TickEvalRange == TickViewRange)
320 Если (LastTicksPerSegment != TicksPerSegment || TickEvalRange != LastTickEvalRange)
322   Записывает в LastTicksPerSegment значение TicksPerSegment
323   Записывает в LastTickEvalRange значение TickEvalRange
324   Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
326     Вызывает GuidTrailPair.Value->ForceEvaluateNextTick()
328   Вызывает CurrentFramesInfo.SetUpFrameTimes(TickEvalRange, TicksPerSegment)
```

<a id="sym-180803"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::GetFramesPerSegment

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 334 · function

```
FFrameNumber UE::SequencerAnimTools::FSequencerTrailHierarchy::GetFramesPerSegment() const
```

Возвращает результат GetFramesPerFrame без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает GetFramesPerFrame()
```

<a id="sym-180804"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::GetCurrentFramesInfo

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 339 · function

```
const FCurrentFramesInfo * UE::SequencerAnimTools::FSequencerTrailHierarchy::GetCurrentFramesInfo() const
```

Применяет унарный оператор & к CurrentFramesInfo и возвращает результат.

AST · строки 339–342

```
341 Возвращает &CurrentFramesInfo
```

<a id="sym-180805"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::GetFramesPerFrame

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 344 · function

```
FFrameNumber UE::SequencerAnimTools::FSequencerTrailHierarchy::GetFramesPerFrame() const
```

AST · строки 344–353

```
346 Объявляет — FFrameNumber FramesPerTick(0);
347 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
349   Записывает в FramesPerTick значение FFrameRate::TransformTime(FFrameNumber(1), Sequencer->GetFocusedDisplayRate(), Sequencer->GetFocusedTickResolution()).RoundToFrame()
352 Возвращает FramesPerTick
```

<a id="sym-180806"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::RemoveTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 355 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::RemoveTrail(const FGuid & Key)
```

AST · строки 355–381

```
357 Вызывает FTrailHierarchy::RemoveTrail(Key)
358 Если (UObject* const* FoundObject = ObjectsTracked.FindKey(Key))
360   Вызывает ObjectsTracked.Remove(*FoundObject)
362 Иначе
364   Перебор — for (TPair<USceneComponent*, TMap<FName, FGuid>>& CompMapPair : SocketsTracked)
366     Если (const FName* FoundBone = CompMapPair.Value.FindKey(Key))
368       Вызывает CompMapPair.Value.Remove(*FoundBone)
369       Завершает вызов без значения
372   Перебор — for (TPair<UControlRig*, FControlMapAndTransforms>& CompMapPair : ControlsTracked)
374     Если (const FName* FoundControl = CompMapPair.Value.NameToTrail.FindKey(Key))
376       Вызывает CompMapPair.Value.NameToTrail.Remove(*FoundControl)
377       Завершает вызов без значения
```

<a id="sym-180807"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::IsTrailEvaluating

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 383 · function

```
bool UE::SequencerAnimTools::FSequencerTrailHierarchy::IsTrailEvaluating(const FGuid & InGuid,bool bIndirectOnly) const
```

AST · строки 383–400

```
385 Если (EvaluatingTrails.Contains(InGuid))
387   Если (bIndirectOnly)
389     Если (const TUniquePtr<FTrail>* Trail = GetAllTrails().Find(InGuid))
391       Если (Trail->Get()->IsTracking())
393         Возвращает false
397   Возвращает true
399 Возвращает false
```

<a id="sym-180808"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::EvaluateSequencerAndSetTransforms

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 409 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::EvaluateSequencerAndSetTransforms()
```

AST · строки 409–487

```
411 Если (EvaluatingActors.Num() > 0 || EvaluatingControlRigs.Num() > 0)
413   Если (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin())
415     Объявляет — TSet<FFrameNumber> MustHaveTimes;
416     Объявляет — TSet<const UMovieSceneTrack*> DependentTracks;
417     Вызывает MustHaveTimes.Add(TickEvalRange.GetLowerBoundValue().Value)
418     Вызывает MustHaveTimes.Add(TickEvalRange.GetUpperBoundValue().Value)
419     Объявляет — FFrameNumber CurrentFrame = SequencerPtr->GetLocalTime().Time.GetFrame();
421     Если (TickViewRange.GetLowerBoundValue().Value != TickEvalRange.GetLowerBoundValue().Value)
423       Вызывает MustHaveTimes.Add(TickViewRange.GetLowerBoundValue().Value)
425     Если (TickViewRange.GetUpperBoundValue().Value != TickEvalRange.GetUpperBoundValue().Value)
427       Вызывает MustHaveTimes.Add(TickViewRange.GetUpperBoundValue().Value)
429     Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
431       Если (EvaluatingTrails.Contains(GuidTrailPair.Key))
433         Вызывает GuidTrailPair.Value->AddImportantTimes(MustHaveTimes)
434         Объявляет — const UE::AIE::FSequencerTransformDependencies& TransformDependencies = (static_cast<FMovieSceneTransformTrail*>(GuidTrailPair.Value.Get()))->GetTransformDependencies();
435         Перебор — for (const TPair<TWeakObjectPtr<UMovieSceneTrack>,FGuid>& Track : TransformDependencies.Tracks)
437           Если (Track.Key.IsValid())
439             Вызывает DependentTracks.Add(Track.Key.Get())
443       Иначе
445         Вызывает GuidTrailPair.Value->ClearCachedData()
448     Вызывает CurrentFramesInfo.AddMustHaveTimes(MustHaveTimes, CurrentFrame)
450     Объявляет — bool bKeepCalculating = false;
452     Объявляет — UWorld* World = GCurrentLevelEditingViewportClient ? GCurrentLevelEditingViewportClient->GetWorld() : nullptr;
453     Если (World && CurrentFramesInfo.CurrentFrameTimes.NumFrames > 0)
455       Записывает в bKeepCalculating значение CurrentFramesInfo.KeepCalculating()
457       Объявляет — const TArray<int32>& IndicesToCalcluate = CurrentFramesInfo.IndicesToCalculate();
458       Если (IndicesToCalcluate.Num() > 0)
460         Вызывает UE::AIE::FEvalHelpers::CalculateWorldTransforms(World, SequencerPtr.Get(), CurrentFramesInfo.CurrentFrameTimes, IndicesToCalcluate, EvaluatingActors, EvaluatingControlRigs)
462         Вызывает UE::AIE::FEvalHelpers::EvaluateSequencer(World, SequencerPtr.Get(), DependentTracks)
466     Объявляет — const TRange<FFrameNumber> Range = TickEvalRange;
467     Объявляет — const TArray<int32>& IndicesToCalcluate = CurrentFramesInfo.IndicesToCalculate();
468     Если (CurrentFramesInfo.TransformIndices.Num() > 0 || IndicesToCalcluate.Num() > 0)
470       Перебор — for (const FGuid& CurGuid : EvaluatingTrails)
472         Если (const TUniquePtr<FTrail>* Trail = GetAllTrails().Find(CurGuid))
474           Вызывает (*Trail)->UpdateFinished(Range, IndicesToCalcluate, (bKeepCalculating == false))
479     Если (bKeepCalculating == false)
481       Вызывает EvaluatingActors.Reset()
482       Вызывает EvaluatingControlRigs.Reset()
483       Вызывает EvaluatingTrails.Reset()
```

<a id="sym-180809"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::EvaluateActor

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 489 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::EvaluateActor(const FGuid & InGuid,FActorForWorldTransforms & Actor,TSharedPtr<FArrayOfTransforms> & WorldTransforms,TSharedPtr<FArrayOfTransforms> & ParentWorldTransforms)
```

AST · строки 489–508

```
491 Если (EvaluatingTrails.Contains(InGuid) == false)
493   Если (const TUniquePtr<FTrail>* Trail = GetAllTrails().Find(InGuid))
495     Вызывает (*Trail)->HasStartedEvaluating()
500 Вызывает CurrentFramesInfo.Reset()
502 Объявляет — FActorAndWorldTransforms ActorAndWorldTransforms(WorldTransforms, ParentWorldTransforms);
503 Записывает в ActorAndWorldTransforms.Actor значение Actor
504 Вызывает ActorAndWorldTransforms.SetNumOfTransforms(CurrentFramesInfo.CurrentFrameTimes.NumFrames)
505 Вызывает EvaluatingActors.Add(ActorAndWorldTransforms)
506 Вызывает EvaluatingTrails.Add(InGuid)
```

<a id="sym-180810"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::EvaluateControlRig

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 510 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::EvaluateControlRig(const FGuid & InGuid,UControlRig * ControlRig,const FName & ControlName,TSharedPtr<FArrayOfTransforms> & WorldTransforms)
```

AST · строки 510–542

```
512 Если (EvaluatingTrails.Contains(InGuid) == false)
514   Если (const TUniquePtr<FTrail>* Trail = GetAllTrails().Find(InGuid))
516     Вызывает (*Trail)->HasStartedEvaluating()
520 Вызывает CurrentFramesInfo.Reset()
522 Вызывает WorldTransforms->SetNum(CurrentFramesInfo.CurrentFrameTimes.NumFrames)
523 Если (FControlRigAndWorldTransforms* Existing = EvaluatingControlRigs.Find(ControlRig))
525   Вызывает Existing->SetNumOfTransforms(CurrentFramesInfo.CurrentFrameTimes.NumFrames)
526   Объявляет — TSharedPtr<FArrayOfTransforms>& ExistingArray = Existing->ControlAndWorldTransforms.FindOrAdd(ControlName);
527   Записывает в ExistingArray значение WorldTransforms
529 Иначе
531   Если (FControlMapAndTransforms* Map = ControlsTracked.Find(ControlRig))
533     Объявляет — FControlRigAndWorldTransforms ControlRigAndWorldTransforms;
534     Записывает в ControlRigAndWorldTransforms.ControlRig значение ControlRig
535     Записывает в ControlRigAndWorldTransforms.ParentTransforms значение Map->ArrayOfTransforms
536     Вызывает ControlRigAndWorldTransforms.ParentTransforms->SetNum(CurrentFramesInfo.CurrentFrameTimes.NumFrames)
537     Вызывает ControlRigAndWorldTransforms.ControlAndWorldTransforms.Add(ControlName, WorldTransforms)
538     Вызывает EvaluatingControlRigs.Add(ControlRig, ControlRigAndWorldTransforms)
541 Вызывает EvaluatingTrails.Add(InGuid)
```

<a id="sym-180811"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::Update

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 544 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::Update()
```

AST · строки 544–558

```
546 Объявляет — const FDateTime UpdateStartTime = FDateTime::Now();
549 Вызывает UpdateViewAndEvalRange()
551 Вызывает FTrailHierarchy::Update()
554 Вызывает EvaluateSequencerAndSetTransforms()
556 Объявляет — const FTimespan UpdateTimespan = FDateTime::Now() - UpdateStartTime;
557 Вызывает TimingStats.Add("FSequencerTrailHierarchy::Update", UpdateTimespan)
```

<a id="sym-180812"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnBindingVisibilityStateChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 560 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnBindingVisibilityStateChanged(UObject * BoundObject,const EBindingVisibilityState VisibilityState)
```

AST · строки 560–598

```
562 Объявляет — auto UpdateTrailVisibilityState = [this, VisibilityState](const FGuid& Guid) { if (VisibilityState == EBindingVisibilityState::AlwaysVisible) { VisibilityManager.AlwaysVisible.Add(Guid); } else if (VisibilityState == EBindingVisibilityState::VisibleWhenSelected) { VisibilityManager.AlwaysVisible.Remove(Guid); } };
573 Если (ObjectsTracked.Contains(BoundObject))
575   Вызывает UpdateTrailVisibilityState(ObjectsTracked[BoundObject])
578 Объявляет — USkeletalMeshComponent* SkelMeshComp = Cast<USkeletalMeshComponent>(BoundObject);
579 Если (!SkelMeshComp)
581   Завершает вызов без значения
584 Перебор — for (TPair<UControlRig*, FControlMapAndTransforms>& CompMapPair : ControlsTracked)
586   Если (UControlRig* ControlRig = CompMapPair.Key)
588     Если (ControlRig->GetObjectBinding() && ControlRig->GetObjectBinding()->GetBoundObject() == FControlRigObjectBinding::GetBindableObject(BoundObject))
590       Перебор — for (TPair<FName, FGuid> NameGuid : CompMapPair.Value.NameToTrail)
592         Вызывает UpdateTrailVisibilityState(NameGuid.Value)
594       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-180813"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnBindingVisibilityStateChanged::__anon13a33e270702

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 562 · function

```
UE::SequencerAnimTools::FSequencerTrailHierarchy::OnBindingVisibilityStateChanged::__anon13a33e270702(const FGuid& Guid)
```

Лямбда AST · строки 562–571

```
562 Захват лямбды — [this, VisibilityState]
563 Если (VisibilityState == EBindingVisibilityState::AlwaysVisible)
565   Вызывает VisibilityManager.AlwaysVisible.Add(Guid)
567 Иначе
567   Если (VisibilityState == EBindingVisibilityState::VisibleWhenSelected)
569     Вызывает VisibilityManager.AlwaysVisible.Remove(Guid)
```

<a id="sym-180814"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::UpdateSequencerBindings

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 600 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::UpdateSequencerBindings(const TArray<FGuid> & SequencerBindings,TFunctionRef<void (UObject *,FTrail *,FGuid)> OnUpdated)
```

AST · строки 600–764

```
602 Объявляет — const FDateTime StartTime = FDateTime::Now();
603 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.IsValid() ? WeakSequencer.Pin() : nullptr;
604 Если (!ensure(Sequencer))
606   Завершает вызов без значения
609 Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence() ? Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene() : nullptr;
610 Если (!ensure(MovieScene))
612   Завершает вызов без значения
615 Объявляет — TArray<AActor*> SelectedActors;
616 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(SelectedActors)
617 Объявляет — TArray<USceneComponent*> SelectedSceneComponents;
618 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<USceneComponent>(SelectedSceneComponents)
620 Перебор — for (FGuid BindingGuid : SequencerBindings)
622   Объявляет — bool bAddedControlRig = false;
623   Объявляет — const TArray<UMovieSceneTrack*> ControlRigTracks = MovieScene->FindTracks(UMovieSceneControlRigParameterTrack::StaticClass(), BindingGuid);
624   Перебор — for (UMovieSceneTrack* Track : ControlRigTracks)
626     Если (UMovieSceneControlRigParameterTrack* CRParameterTrack = Cast<UMovieSceneControlRigParameterTrack>(Track))
628       Перебор — for (TWeakObjectPtr<> BoundObject : Sequencer->FindBoundObjects(BindingGuid, Sequencer->GetFocusedTemplateID()))
630         Если (!BoundObject.IsValid())
632           Переходит к следующей итерации — continue;
635         Объявляет — USkeletalMeshComponent* BoundComponent = Cast<USkeletalMeshComponent>(BoundObject.Get());
636         Если (AActor* BoundActor = Cast<AActor>(BoundObject.Get()))
638           Записывает в BoundComponent значение BoundActor->FindComponentByClass<USkeletalMeshComponent>()
641         Если (!BoundComponent || !BoundComponent->GetSkeletalMeshAsset() || !BoundComponent->GetSkeletalMeshAsset()->GetSkeleton())
643           Переходит к следующей итерации — continue;
644         Операция — ;
647         Если (!ControlRigDelegateHandles.Contains(CRParameterTrack))
649           Вызывает RegisterControlRigDelegates(BoundComponent, CRParameterTrack)
650           Объявляет — UControlRig* ControlRig = CRParameterTrack->GetControlRig();
651           Если (ControlRig)
653             Объявляет — TArray<FName> Selected = ControlRig->CurrentControlSelection();
654             Перебор — for (const FName& ControlName : Selected)
656               Вызывает AddControlRigTrail(BoundComponent, ControlRig, CRParameterTrack, ControlName)
657               Записывает в bAddedControlRig значение true
664   Если (bAddedControlRig)
666     Вызывает ClearSelection()
667     Переходит к следующей итерации — continue;
669   Если (UMovieScene3DTransformTrack* TransformTrack = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->FindTrack<UMovieScene3DTransformTrack>(BindingGuid))
671     Перебор — for (TWeakObjectPtr<> BoundObject : Sequencer->FindBoundObjects(BindingGuid, Sequencer->GetFocusedTemplateID()))
673       Если (!BoundObject.IsValid())
675         Переходит к следующей итерации — continue;
686       Объявляет — USceneComponent* BoundComponent = Cast<USceneComponent>(BoundObject.Get());
687       Если (AActor* BoundActor = Cast<AActor>(BoundObject.Get()))
689         Если (SelectedActors.Contains(BoundActor) == false)
691           Переходит к следующей итерации — continue;
693         Записывает в BoundComponent значение BoundActor->GetRootComponent()
695       Иначе
695         Если (SelectedSceneComponents.Contains(BoundComponent) == false)
697           Переходит к следующей итерации — continue;
700       Если (!ObjectsTracked.Contains(BoundComponent))
702         Вызывает AddComponentToHierarchy(BindingGuid, BoundComponent, TransformTrack)
705       Если (!ObjectsTracked.Contains(BoundComponent))
707         Переходит к следующей итерации — continue;
710       Если (AllTrails.Contains(ObjectsTracked[BoundComponent]) && AllTrails[ObjectsTracked[BoundComponent]].IsValid())
712         Вызывает OnUpdated(BoundComponent, AllTrails[ObjectsTracked[BoundComponent]].Get(), ObjectsTracked[BoundComponent])
716   Если (UMovieSceneSkeletalAnimationTrack* AnimTrack = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->FindTrack<UMovieSceneSkeletalAnimationTrack>(BindingGuid))
718     Перебор — for (TWeakObjectPtr<> BoundObject : Sequencer->FindBoundObjects(BindingGuid, Sequencer->GetFocusedTemplateID()))
720       Если (!BoundObject.IsValid())
722         Переходит к следующей итерации — continue;
731       Объявляет — USkeletalMeshComponent* BoundComponent = Cast<USkeletalMeshComponent>(BoundObject.Get());
732       Если (AActor* BoundActor = Cast<AActor>(BoundObject.Get()))
734         Если (SelectedActors.Contains(BoundActor) == false)
736           Переходит к следующей итерации — continue;
738         Записывает в BoundComponent значение BoundActor->FindComponentByClass<USkeletalMeshComponent>()
740       Иначе
740         Если (SelectedSceneComponents.Contains(BoundComponent) == false)
742           Переходит к следующей итерации — continue;
745       Если (!BoundComponent || !BoundComponent->GetSkeletalMeshAsset() || !BoundComponent->GetSkeletalMeshAsset()->GetSkeleton())
747         Переходит к следующей итерации — continue;
752       Если (!ObjectsTracked.Contains(BoundComponent))
754         Если (UMovieScene3DTransformTrack* TransformTrack = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->FindTrack<UMovieScene3DTransformTrack>(BindingGuid))
756           Вызывает AddComponentToHierarchy(BindingGuid, BoundComponent, TransformTrack)
762 Объявляет — const FTimespan Timespan = FDateTime::Now() - StartTime;
763 Вызывает TimingStats.Add("FSequencerTrailHierarchy::UpdateSequencerBindings", Timespan)
```

<a id="sym-180815"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::CheckForChanges

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 767 · function

```
bool UE::SequencerAnimTools::FSequencerTrailHierarchy::CheckForChanges()
```

AST · строки 767–779

```
769 Объявляет — bool bHasChange = false;
770 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
772   Если (Sequencer->GetFocusedMovieSceneSequence() && Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene())
774     Записывает в bHasChange значение LastValidMovieSceneGuid != Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetSignature()
775     Записывает в LastValidMovieSceneGuid значение Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetSignature()
778 Возвращает bHasChange
```

<a id="sym-180816"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::UpdateViewAndEvalRange

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 781 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::UpdateViewAndEvalRange()
```

AST · строки 781–822

```
783 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
786   Объявляет — FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
787   Объявляет — FFrameRate DisplayRate = Sequencer->GetFocusedDisplayRate();
788   Если (UMotionTrailToolOptions* Settings = UMotionTrailToolOptions::GetTrailOptions())
791     Если (Settings->MotionTrailRange == EMotionTrailRange::SelectionRange && Sequencer->GetSelectionRange().IsEmpty() == false)
793       Записывает в TickEvalRange значение Sequencer->GetSelectionRange()
794       Записывает в TickViewRange значение TickEvalRange
796     Иначе
798       Объявляет — TOptional<TRange<FFrameNumber>> OptionalRange = Sequencer->GetSubSequenceRange();
799       Записывает в TickEvalRange значение OptionalRange.IsSet() ? OptionalRange.GetValue() : Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange()
800       Если (Settings->MotionTrailRange == EMotionTrailRange::SpecifiedRange)
802         Объявляет — FFrameTime SequenceTime = Sequencer->GetLocalTime().Time;
803         Объявляет — const FFrameNumber TicksBefore = FFrameRate::TransformTime(FFrameNumber(UMotionTrailToolOptions::GetTrailOptions()->FramesBefore), DisplayRate, TickResolution).FloorToFrame();
804         Объявляет — const FFrameNumber TicksAfter = FFrameRate::TransformTime(FFrameNumber(UMotionTrailToolOptions::GetTrailOptions()->FramesAfter), DisplayRate, TickResolution).FloorToFrame();
805         Записывает в TickViewRange значение TRange<FFrameNumber>(SequenceTime.GetFrame() - TicksBefore, SequenceTime.GetFrame() + TicksAfter)
806         Если (TickViewRange.GetLowerBoundValue() < TickEvalRange.GetLowerBoundValue())
808           Вызывает TickViewRange.SetLowerBoundValue(TickEvalRange.GetLowerBoundValue())
810         Если (TickViewRange.GetUpperBoundValue() > TickEvalRange.GetUpperBoundValue())
812           Вызывает TickViewRange.SetUpperBoundValue(TickEvalRange.GetUpperBoundValue())
815       Иначе
817         Записывает в TickViewRange значение TickEvalRange
```

<a id="sym-180817"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::AddComponentToHierarchy

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 824 · function

```
FGuid UE::SequencerAnimTools::FSequencerTrailHierarchy::AddComponentToHierarchy(const FGuid & InBindingGuid,USceneComponent * CompToAdd,UMovieScene3DTransformTrack * TransformTrack)
```

AST · строки 824–843

```
826 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
827 Вызывает check(Sequencer)
829 Объявляет — const FGuid CurTrailGuid = ObjectsTracked.FindOrAdd(CompToAdd, FGuid::NewGuid());
831 Объявляет — TUniquePtr<FTrail> CurTrail = MakeUnique<FMovieSceneComponentTransformTrail>(InBindingGuid, CompToAdd, false, TransformTrack, Sequencer);
832 Если (AllTrails.Contains(ObjectsTracked[CompToAdd]))
834   Вызывает AllTrails.Remove(ObjectsTracked[CompToAdd])
836 Вызывает CurTrail->ForceEvaluateNextTick()
838 Вызывает AddTrail(ObjectsTracked[CompToAdd], MoveTemp(CurTrail))
840 Вызывает ClearSelection()
842 Возвращает CurTrailGuid
```

<a id="sym-180818"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::AddControlRigTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 845 · function

```
FGuid UE::SequencerAnimTools::FSequencerTrailHierarchy::AddControlRigTrail(USkeletalMeshComponent * Component,UControlRig * ControlRig,UMovieSceneControlRigParameterTrack * CRParameterTrack,const FName & ControlName)
```

AST · строки 845–910

```
847 Объявляет — FGuid NewGuid;
848 Если (FRigControlElement* ControlElement = ControlRig->FindControl(ControlName))
850   Если (ControlElement->IsAnimationChannel())
852     Возвращает NewGuid
855 Если (ControlsTracked.Find(ControlRig) == nullptr)
857   Объявляет — FControlMapAndTransforms MapAndTransforms;
858   Записывает в MapAndTransforms.ArrayOfTransforms значение MakeShared<FArrayOfTransforms>()
860   Вызывает ControlsTracked.Add(ControlRig, MapAndTransforms)
862 Если (!ControlsTracked[ControlRig].NameToTrail.Contains(ControlName))
864   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
865   Если (Sequencer)
868     Объявляет — TArray<UMovieSceneControlRigParameterTrack*> Tracks;
869     Объявляет — const UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
870     Объявляет — const TArray<FMovieSceneBinding>& Bindings = MovieScene->GetBindings();
871     Объявляет — FGuid BindingID;
872     Перебор — for (const FMovieSceneBinding& Binding : Bindings)
874       Объявляет — TArray<UMovieSceneTrack*> FoundTracks = MovieScene->FindTracks(UMovieSceneControlRigParameterTrack::StaticClass(), Binding.GetObjectGuid(), NAME_None);
875       Перебор — for (UMovieSceneTrack* Track : FoundTracks)
877         Если (UMovieSceneControlRigParameterTrack* CRTrack = Cast<UMovieSceneControlRigParameterTrack>(Track))
879           Если (CRTrack->GetControlRig() == ControlRig)
881             Записывает в BindingID значение Binding.GetObjectGuid()
882             Выходит из ближайшего цикла или switch — break;
887     Объявляет — const FGuid ControlGuid = ControlsTracked.Find(ControlRig)->NameToTrail.FindOrAdd(ControlName, FGuid::NewGuid());
888     Объявляет — TUniquePtr<FTrail> CurTrail = MakeUnique<FMovieSceneControlRigTransformTrail>(BindingID,Component, false, CRParameterTrack, Sequencer, ControlName, ControlsTracked[ControlRig].ArrayOfTransforms);
890     Если (AllTrails.Contains(ControlGuid))
892       Вызывает AllTrails.Remove(ControlGuid)
893       Вызывает VisibilityManager.ControlSelected.Remove(ControlGuid)
895     Вызывает AddTrail(ControlGuid, MoveTemp(CurTrail))
896     Вызывает VisibilityManager.ControlSelected.Add(ControlGuid)
897     Записывает в NewGuid значение ControlGuid
900 Иначе
902   Объявляет — const FGuid* ControlGuid = ControlsTracked.Find(ControlRig)->NameToTrail.Find(ControlName);
903   Если (ControlGuid != nullptr)
905     Вызывает VisibilityManager.ControlSelected.Add(*ControlGuid)
906     Записывает в NewGuid значение *ControlGuid
909 Возвращает NewGuid
```

<a id="sym-180819"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::ClearSelection

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 912 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::ClearSelection()
```

AST · строки 912–922

```
914 Объявляет — const bool bShiftDown = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
915 Если (!bShiftDown)
917   Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
919     Вызывает GuidTrailPair.Value->SelectNone()
```

<a id="sym-180820"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::RegisterControlRigDelegates

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 924 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::RegisterControlRigDelegates(USkeletalMeshComponent * Component,UMovieSceneControlRigParameterTrack * CRParameterTrack)
```

AST · строки 924–1044

```
926 Если (CRParameterTrack == nullptr)
928   Завершает вызов без значения
930 Объявляет — UControlRig* ControlRig = CRParameterTrack->GetControlRig();
931 Если (Component == nullptr || ControlRig == nullptr || ControlRig->GetHierarchy() == nullptr)
933   Завершает вызов без значения
935 Объявляет — TWeakObjectPtr<USkeletalMeshComponent> WeakComponent = Component;
936 Объявляет — TWeakObjectPtr<UMovieSceneControlRigParameterTrack> WeakTrack = CRParameterTrack;
938 Объявляет — FControlRigDelegateHandles& DelegateHandles = ControlRigDelegateHandles.Add(CRParameterTrack);
940 Записывает в DelegateHandles.OnControlSelected значение ControlRig->ControlSelected().AddLambda([this, WeakComponent, WeakTrack](UControlRig* ControlRig, FRigControlElement* ControlElement, bool bSelected) { TStrongObjectPtr<USkeletalMeshComponent> ComponentPtr = WeakComponent.Pin(); TStrongObjectPtr<UMovieSceneControlRigParameterTrack> TrackPtr = WeakTrack.Pin(); TSharedPtr <ISequencer> SequencerPtr = WeakSequencer.Pin(); if (!ComponentPtr || !TrackPtr || !SequencerPtr) { return; } if (ControlElement->Settings.ControlType != ERigControlType::Transform && ControlElement->Settings.ControlType != ERigControlType::TransformNoScale && ControlElement->Settings.ControlType != ERigControlType::EulerTransform) { return; } if (bSelected) { AddControlRigTrail(ComponentPtr.Get(), ControlRig, TrackPtr.Get(), ControlElement->GetFName()); } if (ControlsTracked.Find(ControlRig) != nullptr) { if (ControlsTracked[ControlRig].NameToTrail.Contains(ControlElement->GetFName())) { if (bSelected == false) { const FGuid TrailGuid = ControlsTracked[ControlRig].NameToTrail[ControlElement->GetFName()]; VisibilityManager.ControlSelected.Remove(TrailGuid); RemoveTrailIfNotAlwaysVisible(TrailGuid); } } } //check to see if the seleced control rig is sill selected TArray<FGuid> TrailsToRemove; for (TPair<UControlRig*, FControlMapAndTransforms>& CompMapPair : ControlsTracked) { UControlRig* TrackedControlRig = CompMapPair.Key; for (TPair<FName, FGuid> NameGuid : CompMapPair.Value.NameToTrail) { if (TrackedControlRig->IsControlSelected(NameGuid.Key) == false) { FGuid TrailGuid = NameGuid.Value; TrailsToRemove.Add(TrailGuid); } } } for (const FGuid TrailGuid: TrailsToRemove) { VisibilityManager.ControlSelected.Remove(TrailGuid); RemoveTrailIfNotAlwaysVisible(TrailGuid); } ClearSelection(); } )
1002 Объявляет — URigHierarchy* RigHierarchy = ControlRig->GetHierarchy();
1003 Записывает в DelegateHandles.OnHierarchyModified значение RigHierarchy->OnModified().AddLambda( [this, ControlRig](ERigHierarchyNotification InNotif, URigHierarchy* InHierarchy, const FRigNotificationSubject& InSubject) { TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin(); if (Sequencer.IsValid() == false) { return; } const FRigControlElement* ControlElement = Cast<FRigControlElement>(InSubject.Element); if(ControlElement == nullptr) { return; } if(InNotif == ERigHierarchyNotification::ElementRemoved) { if (!ControlsTracked.Contains(ControlRig) || !ControlsTracked[ControlRig].NameToTrail.Contains(ControlElement->GetFName())) // We only care about controls { return; } const FGuid TrailGuid = ControlsTracked[ControlRig].NameToTrail[ControlElement->GetFName()]; RemoveTrail(TrailGuid); } else if(InNotif == ERigHierarchyNotification::ElementRenamed) { const FName OldName = InHierarchy->GetPreviousName(ControlElement->GetKey()); if (!ControlsTracked.Contains(ControlRig) || !ControlsTracked[ControlRig].NameToTrail.Contains(OldName)) { return; } const FGuid TempTrailGuid = ControlsTracked[ControlRig].NameToTrail[OldName]; ControlsTracked[ControlRig].NameToTrail.Remove(OldName); ControlsTracked[ControlRig].NameToTrail.Add(ControlElement->GetFName(), TempTrailGuid); } } )
```

<a id="sym-180821"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::RegisterControlRigDelegates::__anon13a33e270802

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 941 · function

```
UE::SequencerAnimTools::FSequencerTrailHierarchy::RegisterControlRigDelegates::__anon13a33e270802(UControlRig* ControlRig, FRigControlElement* ControlElement, bool bSelected)
```

Лямбда AST · строки 941–996

```
940 Захват лямбды — [this, WeakComponent, WeakTrack]
942 Объявляет — TStrongObjectPtr<USkeletalMeshComponent> ComponentPtr = WeakComponent.Pin();
943 Объявляет — TStrongObjectPtr<UMovieSceneControlRigParameterTrack> TrackPtr = WeakTrack.Pin();
944 Объявляет — TSharedPtr <ISequencer> SequencerPtr = WeakSequencer.Pin();
945 Если (!ComponentPtr || !TrackPtr || !SequencerPtr)
947   Завершает вызов без значения
950 Если (ControlElement->Settings.ControlType != ERigControlType::Transform && ControlElement->Settings.ControlType != ERigControlType::TransformNoScale && ControlElement->Settings.ControlType != ERigControlType::EulerTransform)
954   Завершает вызов без значения
957 Если (bSelected)
959   Вызывает AddControlRigTrail(ComponentPtr.Get(), ControlRig, TrackPtr.Get(), ControlElement->GetFName())
962 Если (ControlsTracked.Find(ControlRig) != nullptr)
964   Если (ControlsTracked[ControlRig].NameToTrail.Contains(ControlElement->GetFName()))
966     Если (bSelected == false)
968       Объявляет — const FGuid TrailGuid = ControlsTracked[ControlRig].NameToTrail[ControlElement->GetFName()];
969       Вызывает VisibilityManager.ControlSelected.Remove(TrailGuid)
970       Вызывает RemoveTrailIfNotAlwaysVisible(TrailGuid)
976 Объявляет — TArray<FGuid> TrailsToRemove;
977 Перебор — for (TPair<UControlRig*, FControlMapAndTransforms>& CompMapPair : ControlsTracked)
979   Объявляет — UControlRig* TrackedControlRig = CompMapPair.Key;
980   Перебор — for (TPair<FName, FGuid> NameGuid : CompMapPair.Value.NameToTrail)
982     Если (TrackedControlRig->IsControlSelected(NameGuid.Key) == false)
984       Объявляет — FGuid TrailGuid = NameGuid.Value;
985       Вызывает TrailsToRemove.Add(TrailGuid)
989 Перебор — for (const FGuid TrailGuid: TrailsToRemove)
991   Вызывает VisibilityManager.ControlSelected.Remove(TrailGuid)
992   Вызывает RemoveTrailIfNotAlwaysVisible(TrailGuid)
995 Вызывает ClearSelection()
```

<a id="sym-180822"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::RegisterControlRigDelegates::__anon13a33e270902

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 1005 · function

```
UE::SequencerAnimTools::FSequencerTrailHierarchy::RegisterControlRigDelegates::__anon13a33e270902(ERigHierarchyNotification InNotif, URigHierarchy* InHierarchy, const FRigNotificationSubject& InSubject)
```

Лямбда AST · строки 1005–1042

```
1004 Захват лямбды — [this, ControlRig]
1007 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
1008 Если (Sequencer.IsValid() == false)
1010   Завершает вызов без значения
1013 Объявляет — const FRigControlElement* ControlElement = Cast<FRigControlElement>(InSubject.Element);
1014 Если (ControlElement == nullptr)
1016   Завершает вызов без значения
1019 Если (InNotif == ERigHierarchyNotification::ElementRemoved)
1021   Если (!ControlsTracked.Contains(ControlRig) || !ControlsTracked[ControlRig].NameToTrail.Contains(ControlElement->GetFName()))
1023     Завершает вызов без значения
1026   Объявляет — const FGuid TrailGuid = ControlsTracked[ControlRig].NameToTrail[ControlElement->GetFName()];
1027   Вызывает RemoveTrail(TrailGuid)
1029 Иначе
1029   Если (InNotif == ERigHierarchyNotification::ElementRenamed)
1031     Объявляет — const FName OldName = InHierarchy->GetPreviousName(ControlElement->GetKey());
1033     Если (!ControlsTracked.Contains(ControlRig) || !ControlsTracked[ControlRig].NameToTrail.Contains(OldName))
1035       Завершает вызов без значения
1038     Объявляет — const FGuid TempTrailGuid = ControlsTracked[ControlRig].NameToTrail[OldName];
1039     Вызывает ControlsTracked[ControlRig].NameToTrail.Remove(OldName)
1040     Вызывает ControlsTracked[ControlRig].NameToTrail.Add(ControlElement->GetFName(), TempTrailGuid)
```

<a id="sym-180823"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::RegisterMotionTrailOptionDelegates

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 1046 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::RegisterMotionTrailOptionDelegates()
```

AST · строки 1046–1059

```
1048 Если (UMotionTrailToolOptions* TrailOptions = UMotionTrailToolOptions::GetTrailOptions())
1050   Вызывает TrailOptions->OnPinSelection.AddRaw(this, &FSequencerTrailHierarchy::OnPinSelection)
1051   Вызывает TrailOptions->OnUnPinSelection.AddRaw(this, &FSequencerTrailHierarchy::OnUnPinSelection)
1052   Вызывает TrailOptions->OnPinComponent.AddRaw(this, &FSequencerTrailHierarchy::OnPinComponent)
1053   Вызывает TrailOptions->OnDeletePinned.AddRaw(this, &FSequencerTrailHierarchy::OnDeletePinned)
1054   Вызывает TrailOptions->OnDeleteAllPinned.AddRaw(this, &FSequencerTrailHierarchy::OnDeleteAllPinned)
1055   Вызывает TrailOptions->OnPutPinnedInSpace.AddRaw(this, &FSequencerTrailHierarchy::OnPutPinnedInSpace)
1056   Вызывает TrailOptions->OnSetLinearColor.AddRaw(this, &FSequencerTrailHierarchy::OnSetLinearColor)
1057   Вызывает TrailOptions->OnSetHasOffset.AddRaw(this, &FSequencerTrailHierarchy::OnSetHasOffset)
```

<a id="sym-180824"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::UnRegisterMotionTrailOptionDelegates

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 1061 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::UnRegisterMotionTrailOptionDelegates()
```

AST · строки 1061–1074

```
1063 Если (UMotionTrailToolOptions* TrailOptions = UMotionTrailToolOptions::GetTrailOptions())
1065   Вызывает TrailOptions->OnPinSelection.RemoveAll(this)
1066   Вызывает TrailOptions->OnUnPinSelection.RemoveAll(this)
1067   Вызывает TrailOptions->OnPinComponent.RemoveAll(this)
1068   Вызывает TrailOptions->OnDeletePinned.RemoveAll(this)
1069   Вызывает TrailOptions->OnDeleteAllPinned.RemoveAll(this)
1070   Вызывает TrailOptions->OnPutPinnedInSpace.RemoveAll(this)
1071   Вызывает TrailOptions->OnSetLinearColor.RemoveAll(this)
1072   Вызывает TrailOptions->OnSetHasOffset.RemoveAll(this)
```

<a id="sym-180825"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::PinTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 1076 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::PinTrail(FGuid InGuid)
```

AST · строки 1076–1104

```
1078 Если (const TUniquePtr<FTrail>* Trail = GetAllTrails().Find(InGuid))
1080   Если (UMotionTrailToolOptions* Settings = UMotionTrailToolOptions::GetTrailOptions())
1082     Если (Settings->GetNumPinned() >= Settings->MaxNumberPinned)
1084       Вызывает UE_LOGF(LogTemp, Warning, "MotionTrails: Cannot Pin trail %ls Max number reached. Please delete pinned trail if you want to add this one.", *(*Trail)->GetName().ToString())
1085       Завершает вызов без значения
1088     Вызывает VisibilityManager.SetTrailAlwaysVisible(InGuid, true)
1089     Если ((*Trail)->GetDrawInfo())
1091       Вызывает (*Trail)->GetDrawInfo()->SetColor(Settings->DefaultColor)
1092       Вызывает (*Trail)->GetDrawInfo()->SetStyle(Settings->TrailStyle)
1094       Объявляет — UMotionTrailToolOptions::FPinnedTrail PinnedTrail;
1095       Записывает в PinnedTrail.TrailGuid значение InGuid
1096       Записывает в PinnedTrail.TrailName значение (*Trail)->GetName()
1097       Записывает в PinnedTrail.TrailColor значение (*Trail)->GetDrawInfo()->GetColor()
1098       Записывает в PinnedTrail.bHasOffset значение (*Trail)->HasOffsetTransform()
1099       Записывает в PinnedTrail.Category значение ETrailCategory::Transform | ETrailCategory::ControlRig
1100       Вызывает Settings->AddPinned(PinnedTrail)
```

<a id="sym-180826"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnPinSelection

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 1106 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnPinSelection(ETrailCategory Category)
```

AST · строки 1106–1120

```
1108 Если (!EnumHasAnyFlags(Category, ETrailCategory::Transform | ETrailCategory::ControlRig))
1110   Завершает вызов без значения
1113 Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
1115   Если (VisibilityManager.IsTrailAlwaysVisible(GuidTrailPair.Key) == false)
1117     Вызывает PinTrail(GuidTrailPair.Key)
```

<a id="sym-180827"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnUnPinSelection

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 1122 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnUnPinSelection(ETrailCategory Category)
```

AST · строки 1122–1148

```
1124 Если (!EnumHasAnyFlags(Category, ETrailCategory::Transform | ETrailCategory::ControlRig))
1126   Завершает вызов без значения
1129 Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
1131   Если (VisibilityManager.IsTrailAlwaysVisible(GuidTrailPair.Key) == true && (VisibilityManager.ControlSelected.Contains(GuidTrailPair.Key) || VisibilityManager.Selected.Contains(GuidTrailPair.Key)))
1134     Если (UMotionTrailToolOptions* Settings = UMotionTrailToolOptions::GetTrailOptions())
1136       Объявляет — int32 Index = Settings->GetIndexFromGuid(GuidTrailPair.Key);
1137       Если (Index != INDEX_NONE)
1139         Вызывает Settings->DeletePinned(Index)
1142     Иначе
1144       Вызывает VisibilityManager.SetTrailAlwaysVisible(GuidTrailPair.Key, false)
```

<a id="sym-180828"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnPinComponent

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 1150 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnPinComponent(USceneComponent * InSceneComponent,FName InSocketName)
```

Передаёт управление PinComponent с аргументами InSceneComponent, InSocketName. Сам вызов записан как отдельная инструкция.

AST · строки 1150–1153

```
1152 Вызывает PinComponent(InSceneComponent, InSocketName)
```

<a id="sym-180829"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::PinComponent

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 1155 · function

```
FGuid UE::SequencerAnimTools::FSequencerTrailHierarchy::PinComponent(USceneComponent * InSceneComponent,FName InSocketName)
```

AST · строки 1155–1232

```
1157 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
1158 Вызывает check(Sequencer)
1159 Объявляет — TArray<FMovieSceneObjectBindingID> Bindings;
1160 Вызывает Sequencer->GetEvaluationState()->FilterObjectBindings(InSceneComponent, *Sequencer, &Bindings)
1161 Если (Bindings.Num() <= 0)
1163   Объявляет — AActor* ParentActor = InSceneComponent->GetOwner();
1164   Вызывает Sequencer->GetEvaluationState()->FilterObjectBindings(ParentActor, *Sequencer, &Bindings)
1167 Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
1168 Объявляет — TWeakObjectPtr<UMovieSceneTrack> MainTrack = nullptr;
1169 Если (Bindings.Num() > 0)
1171   Объявляет — const FMovieSceneObjectBindingID Binding = Bindings[0];
1172   Объявляет — TArray<UMovieSceneTrack*> FoundCRTracks = MovieScene->FindTracks(UMovieSceneControlRigParameterTrack::StaticClass(), Binding.GetGuid(), NAME_None);
1173   Объявляет — TArray<UMovieSceneTrack*> FoundSkelAnimTracks = MovieScene->FindTracks(UMovieSceneSkeletalAnimationTrack::StaticClass(), Binding.GetGuid(), NAME_None);
1174   Объявляет — TArray<UMovieSceneTrack*> FoundTransformTracks = MovieScene->FindTracks(UMovieScene3DTransformTrack::StaticClass(), Binding.GetGuid(), NAME_None);
1176   Если (FoundCRTracks.Num() > 0)
1178     Записывает в MainTrack значение FoundCRTracks[0]
1180   Иначе
1180     Если (FoundSkelAnimTracks.Num() > 0 && FoundSkelAnimTracks[0]->GetAllSections().Num() > 0)
1182       Записывает в MainTrack значение FoundSkelAnimTracks[0]
1184     Иначе
1184       Если (FoundTransformTracks.Num() > 0)
1186         Записывает в MainTrack значение FoundTransformTracks[0]
1189 Если (MainTrack.IsValid() == false)
1191   Вызывает UE_LOGF(LogTemp, Warning, "MotionTrails: No binding or tracks for pinned component. Please make sure it is added to Sequencer.")
1192   Возвращает FGuid()
1195 Объявляет — TMap<FName, FGuid>& BoneNameGuidPair = SocketsTracked.FindOrAdd(InSceneComponent);
1196 Объявляет — const FGuid* Guid = BoneNameGuidPair.Find(InSocketName);
1197 Если (Guid)
1199   Если (AllTrails.Contains(*Guid))
1201     Вызывает AllTrails.Remove(*Guid)
1203   Вызывает VisibilityManager.AlwaysVisible.Remove(*Guid)
1206 Объявляет — const FMovieSceneObjectBindingID Binding = Bindings[0];
1207 Объявляет — TUniquePtr<FTrail> CurTrail = MakeUnique<FMovieSceneSocketTransformTrail>(Binding.GetGuid(), InSceneComponent, InSocketName, false, MainTrack, Sequencer);
1209 Вызывает CurTrail->ForceEvaluateNextTick()
1210 Объявляет — const FGuid BoneGuid = FGuid::NewGuid();
1211 Вызывает BoneNameGuidPair.Add(InSocketName, BoneGuid)
1212 Вызывает VisibilityManager.AlwaysVisible.Add(BoneGuid)
1213 Если (UMotionTrailToolOptions* Settings = UMotionTrailToolOptions::GetTrailOptions())
1215   Если (CurTrail->GetDrawInfo())
1217     Вызывает CurTrail->GetDrawInfo()->SetColor(Settings->DefaultColor)
1218     Вызывает CurTrail->GetDrawInfo()->SetStyle(Settings->TrailStyle)
1220     Объявляет — UMotionTrailToolOptions::FPinnedTrail Trail;
1221     Записывает в Trail.TrailGuid значение BoneGuid
1222     Записывает в Trail.TrailName значение CurTrail->GetName()
1223     Записывает в Trail.TrailColor значение CurTrail->GetDrawInfo()->GetColor()
1224     Записывает в Trail.bHasOffset значение CurTrail->HasOffsetTransform()
1225     Записывает в Trail.Category значение ETrailCategory::Transform | ETrailCategory::ControlRig
1226     Вызывает Settings->AddPinned(Trail)
1230 Вызывает AddTrail(BoneGuid, MoveTemp(CurTrail))
1231 Возвращает BoneGuid
```

<a id="sym-180830"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnDeletePinned

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 1234 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnDeletePinned(FGuid InGuid)
```

AST · строки 1234–1241

```
1236 Вызывает VisibilityManager.SetTrailAlwaysVisible(InGuid, false)
1237 Если (VisibilityManager.ControlSelected.Contains(InGuid) == false && VisibilityManager.Selected.Contains(InGuid) == false)
1239   Вызывает RemoveTrail(InGuid)
```

<a id="sym-180831"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnDeleteAllPinned

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 1243 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnDeleteAllPinned(ETrailCategory Category)
```

AST · строки 1243–1259

```
1245 Если (!EnumHasAnyFlags(Category, ETrailCategory::Transform | ETrailCategory::ControlRig))
1247   Завершает вызов без значения
1250 Объявляет — TArray<FGuid> AlwaysVisibleTrails = VisibilityManager.AlwaysVisible.Array();
1251 Перебор — for (const FGuid& Guid: AlwaysVisibleTrails)
1253   Если (VisibilityManager.ControlSelected.Contains(Guid) == false && VisibilityManager.Selected.Contains(Guid) == false)
1255     Вызывает RemoveTrail(Guid)
1258 Вызывает VisibilityManager.AlwaysVisible.Reset()
```

<a id="sym-180832"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnPutPinnedInSpace

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 1261 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnPutPinnedInSpace(FGuid InGuid,AActor * InActor,FName InComponentName)
```

AST · строки 1261–1280

```
1263 Если (const TUniquePtr<FTrail>* Trail = GetAllTrails().Find(InGuid))
1265   Если ((*Trail).IsValid())
1267     Если (InActor)
1269       Вызывает (*Trail)->SetSpace(InActor, InComponentName)
1270       Вызывает (*Trail)->ForceEvaluateNextTick()
1273     Иначе
1275       Вызывает (*Trail)->ClearSpace()
1276       Вызывает (*Trail)->ForceEvaluateNextTick()
```

<a id="sym-180833"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnSetLinearColor

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 1282 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnSetLinearColor(FGuid InGuid,FLinearColor Color)
```

AST · строки 1282–1294

```
1284 Если (const TUniquePtr<FTrail>* Trail = GetAllTrails().Find(InGuid))
1286   Если ((*Trail).IsValid())
1288     Если (FTrajectoryDrawInfo* CurDrawInfo = (*Trail)->GetDrawInfo())
1290       Вызывает CurDrawInfo->SetColor(Color)
```

<a id="sym-180834"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnSetHasOffset

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.cpp, строка 1296 · function

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnSetHasOffset(FGuid InGuid,bool bOffset)
```

AST · строки 1296–1328

```
1298 Если (const TUniquePtr<FTrail>* Trail = GetAllTrails().Find(InGuid))
1300   Если ((*Trail).IsValid())
1302     Если (bOffset != (*Trail)->GetOffsetMode())
1304       Если (bOffset == false)
1306         Вызывает GLevelEditorModeTools().SetWidgetMode(SavedWidgetMode)
1307         Вызывает GLevelEditorModeTools().SetCoordSystem(SavedCoordSystem)
1308         Вызывает (*Trail)->ClearOffsetTransform()
1310       Иначе
1312         Записывает в SavedWidgetMode значение GLevelEditorModeTools().GetWidgetMode()
1313         Записывает в SavedCoordSystem значение GLevelEditorModeTools().GetCoordSystem()
1314         Вызывает GLevelEditorModeTools().SetWidgetMode(UE::Widget::WM_Translate)
1315         Вызывает GLevelEditorModeTools().SetCoordSystem(COORD_Local)
1316         Вызывает (*Trail)->SetOffsetMode()
1319     Иначе
1321       Если (bOffset == false)
1323         Вызывает (*Trail)->ClearOffsetTransform()
```

<a id="sym-180835"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::FSequencerTrailHierarchy

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 45 · prototype

```
UE::SequencerAnimTools::FSequencerTrailHierarchy::FSequencerTrailHierarchy(TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-0181.md#sym-180791)

<a id="sym-180836"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::EvaluateActor

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 48 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::EvaluateActor(const FGuid & InKey,FActorForWorldTransforms & InActor,TSharedPtr<UE::AIE::FArrayOfTransforms> & WorldTransforms,TSharedPtr<UE::AIE::FArrayOfTransforms> & ParentWorldTransforms)
```

Комментарий исходника

```
New
```

<a id="sym-180837"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::EvaluateControlRig

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 49 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::EvaluateControlRig(const FGuid & InKey,UControlRig * InControlRig,const FName & InControlName,TSharedPtr<UE::AIE::FArrayOfTransforms> & WorldTransforms)
```

Реализация для этой записи пока не установлена.

<a id="sym-180838"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::Initialize

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 52 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::Initialize()
```

[Разбор связанной реализации](symbols-0181.md#sym-180792)

Комментарий исходника

```
FTrailHierarchy interface
```

<a id="sym-180839"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::Destroy

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 53 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::Destroy()
```

[Разбор связанной реализации](symbols-0181.md#sym-180799)

<a id="sym-180840"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::GetRenderer

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 54 · function

```
ITrailHierarchyRenderer * UE::SequencerAnimTools::FSequencerTrailHierarchy::GetRenderer() const
```

Возвращает результат HierarchyRenderer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает HierarchyRenderer.Get()
```

<a id="sym-180841"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::GetFramesPerFrame

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 55 · prototype

```
FFrameNumber UE::SequencerAnimTools::FSequencerTrailHierarchy::GetFramesPerFrame() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180805)

<a id="sym-180842"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::GetFramesPerSegment

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 56 · prototype

```
FFrameNumber UE::SequencerAnimTools::FSequencerTrailHierarchy::GetFramesPerSegment() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180803)

<a id="sym-180843"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::GetCurrentFramesInfo

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 57 · prototype

```
const FCurrentFramesInfo * UE::SequencerAnimTools::FSequencerTrailHierarchy::GetCurrentFramesInfo() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180804)

<a id="sym-180844"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::CheckForChanges

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 58 · prototype

```
bool UE::SequencerAnimTools::FSequencerTrailHierarchy::CheckForChanges()
```

[Разбор связанной реализации](symbols-0181.md#sym-180815)

<a id="sym-180845"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::RemoveTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 60 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::RemoveTrail(const FGuid & InTrailGuid)
```

[Разбор связанной реализации](symbols-0181.md#sym-180806)

<a id="sym-180846"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::Update

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 61 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::Update()
```

[Разбор связанной реализации](symbols-0181.md#sym-180811)

<a id="sym-180847"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::CalculateEvalRangeArray

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 62 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::CalculateEvalRangeArray()
```

[Разбор связанной реализации](symbols-0181.md#sym-180802)

<a id="sym-180848"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::IsTrailEvaluating

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 63 · prototype

```
bool UE::SequencerAnimTools::FSequencerTrailHierarchy::IsTrailEvaluating(const FGuid & InTrailGuid,bool bIndirectlyOnly) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180807)

<a id="sym-180849"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnBindingVisibilityStateChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 67 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnBindingVisibilityStateChanged(UObject * BoundObject,const EBindingVisibilityState VisibilityState)
```

[Разбор связанной реализации](symbols-0181.md#sym-180812)

<a id="sym-180850"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnActorChangedSomehow

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 69 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnActorChangedSomehow(AActor * InActor)
```

[Разбор связанной реализации](symbols-0181.md#sym-180800)

Комментарий исходника

```
called when added moved, deleted, added, all of which may need a refresh of a motion trail
```

<a id="sym-180851"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnActorsChangedSomehow

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 70 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnActorsChangedSomehow(TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-0181.md#sym-180801)

<a id="sym-180852"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::GetLocalTime

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 72 · prototype

```
FFrameNumber UE::SequencerAnimTools::FSequencerTrailHierarchy::GetLocalTime() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180790)

<a id="sym-180853"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::AddComponentToHierarchy

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 74 · prototype

```
FGuid UE::SequencerAnimTools::FSequencerTrailHierarchy::AddComponentToHierarchy(const FGuid & InBindingGuid,USceneComponent * CompToAdd,UMovieScene3DTransformTrack * TransformTrack)
```

[Разбор связанной реализации](symbols-0181.md#sym-180817)

<a id="sym-180854"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::AddControlRigTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 75 · prototype

```
FGuid UE::SequencerAnimTools::FSequencerTrailHierarchy::AddControlRigTrail(USkeletalMeshComponent * Component,UControlRig * ControlRig,UMovieSceneControlRigParameterTrack * CRTrack,const FName & ControlName)
```

[Разбор связанной реализации](symbols-0181.md#sym-180818)

<a id="sym-180855"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::PinComponent

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 76 · prototype

```
FGuid UE::SequencerAnimTools::FSequencerTrailHierarchy::PinComponent(USceneComponent * InSceneComponent,FName InSocketName)
```

[Разбор связанной реализации](symbols-0181.md#sym-180829)

<a id="sym-180856"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::UpdateSequencerBindings

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 82 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::UpdateSequencerBindings(const TArray<FGuid> & SequencerBindings,TFunctionRef<void (UObject *,FTrail *,FGuid)> OnUpdated)
```

[Разбор связанной реализации](symbols-0181.md#sym-180814)

<a id="sym-180857"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::UpdateViewAndEvalRange

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 83 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::UpdateViewAndEvalRange()
```

[Разбор связанной реализации](symbols-0181.md#sym-180816)

<a id="sym-180858"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::RegisterControlRigDelegates

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 85 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::RegisterControlRigDelegates(USkeletalMeshComponent * Component,UMovieSceneControlRigParameterTrack * CRParameterTrack)
```

[Разбор связанной реализации](symbols-0181.md#sym-180820)

<a id="sym-180859"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::EvaluateSequencerAndSetTransforms

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 124 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::EvaluateSequencerAndSetTransforms()
```

[Разбор связанной реализации](symbols-0181.md#sym-180808)

<a id="sym-180860"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::PinTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 128 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::PinTrail(FGuid InGuid)
```

[Разбор связанной реализации](symbols-0181.md#sym-180825)

<a id="sym-180861"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::ClearSelection

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 137 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::ClearSelection()
```

[Разбор связанной реализации](symbols-0181.md#sym-180819)

<a id="sym-180862"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::RegisterMotionTrailOptionDelegates

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 138 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::RegisterMotionTrailOptionDelegates()
```

[Разбор связанной реализации](symbols-0181.md#sym-180823)

<a id="sym-180863"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::UnRegisterMotionTrailOptionDelegates

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 139 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::UnRegisterMotionTrailOptionDelegates()
```

[Разбор связанной реализации](symbols-0181.md#sym-180824)

<a id="sym-180864"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnPinSelection

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 140 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnPinSelection(ETrailCategory Category)
```

[Разбор связанной реализации](symbols-0181.md#sym-180826)

<a id="sym-180865"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnUnPinSelection

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 141 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnUnPinSelection(ETrailCategory Category)
```

[Разбор связанной реализации](symbols-0181.md#sym-180827)

<a id="sym-180866"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnDeleteAllPinned

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 142 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnDeleteAllPinned(ETrailCategory Category)
```

[Разбор связанной реализации](symbols-0181.md#sym-180831)

<a id="sym-180867"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnPinComponent

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 143 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnPinComponent(USceneComponent * InSceneComponent,FName SocketName)
```

[Разбор связанной реализации](symbols-0181.md#sym-180828)

<a id="sym-180868"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnDeletePinned

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 144 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnDeletePinned(FGuid InGuid)
```

[Разбор связанной реализации](symbols-0181.md#sym-180830)

<a id="sym-180869"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnPutPinnedInSpace

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 145 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnPutPinnedInSpace(FGuid InGuid,AActor * InActor,FName InComponentName)
```

[Разбор связанной реализации](symbols-0181.md#sym-180832)

<a id="sym-180870"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnSetLinearColor

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 146 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnSetLinearColor(FGuid InGuid,FLinearColor Color)
```

[Разбор связанной реализации](symbols-0181.md#sym-180833)

<a id="sym-180871"></a>

## UE::SequencerAnimTools::FSequencerTrailHierarchy::OnSetHasOffset

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Sequencer/SequencerTrailHierarchy.h, строка 147 · prototype

```
void UE::SequencerAnimTools::FSequencerTrailHierarchy::OnSetHasOffset(FGuid InGuid,bool bOffset)
```

[Разбор связанной реализации](symbols-0181.md#sym-180834)

<a id="sym-180872"></a>

## FEditPivotCommands::RegisterCommands

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 48 · function

```
void FEditPivotCommands::RegisterCommands()
```

AST · строки 48–52

```
50 Вызывает UI_COMMAND(ResetPivot, "Reset Pivot To Original", "Reset pivot back to original location", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control|EModifierKey::Shift|EModifierKey::Alt, EKeys::G))
51 Вызывает UI_COMMAND(ToggleFreePivot, "Toggle Edit/Pose", "Toggle gizmo to move freely or to pivot the selection", EUserInterfaceActionType::Button, FInputChord(EKeys::P))
```

<a id="sym-180873"></a>

## UE::AIE::PivotTool::CurrentControlSelection

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 61 · function

```
TArray<FName> UE::AIE::PivotTool::CurrentControlSelection(UControlRig * InControlRig)
```

AST · строки 61–88

```
63 Объявляет — TArray<FName> Names;
64 Если (InControlRig)
74   Объявляет — TArray<FName> SelectedControls = InControlRig->CurrentControlSelection();
75   Перебор — for (const FName& Name : SelectedControls)
77     Если (FRigControlElement* Element = InControlRig->FindControl(Name))
79       Если (Element->IsAnimationChannel() == false)
81         Вызывает Names.Add(Name)
87 Возвращает Names
```

<a id="sym-180874"></a>

## UE::AIE::PivotTool::GetBoundComponent

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 90 · function

```
USceneComponent * UE::AIE::PivotTool::GetBoundComponent(const UControlRig * InControlRig)
```

AST · строки 90–94

```
92 Объявляет — const TSharedPtr<IControlRigObjectBinding>& ObjectBinding = InControlRig ? InControlRig->GetObjectBinding() : nullptr;
93 Возвращает ObjectBinding.IsValid() ? Cast<USceneComponent>(ObjectBinding->GetBoundObject()) : nullptr
```

<a id="sym-180875"></a>

## UE::AIE::PivotTool::GetBoundComponentTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 96 · function

```
FTransform UE::AIE::PivotTool::GetBoundComponentTransform(const UControlRig * InControlRig)
```

AST · строки 96–100

```
98 Объявляет — USceneComponent* HostingComponent = GetBoundComponent(InControlRig);
99 Возвращает HostingComponent ? HostingComponent->GetComponentTransform() : FTransform::Identity
```

<a id="sym-180876"></a>

## UE::AIE::PivotTool::GetControlWorldSpaceTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 103 · function

```
FTransform UE::AIE::PivotTool::GetControlWorldSpaceTransform(UControlRig * ControlRig,const FName & Control)
```

AST · строки 103–117

```
105 Объявляет — FTransform WorldTransform = FTransform::Identity;
106 Если (ControlRig && ControlRig->GetHierarchy())
108   Если (FRigTransformElement* ControlElement = ControlRig->FindControl(Control))
110     Объявляет — const FTransform ParentTransform = GetBoundComponentTransform(ControlRig);
112     Записывает в WorldTransform значение ControlRig->GetHierarchy()->GetTransform(ControlElement, ERigTransformType::CurrentGlobal)
113     Записывает в WorldTransform значение WorldTransform * ParentTransform
116 Возвращает WorldTransform
```

<a id="sym-180877"></a>

## GetControlRigsAndSequencer

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 120 · function

```
void GetControlRigsAndSequencer(TArray<TWeakObjectPtr<UControlRig>> & ControlRigs,TWeakPtr<ISequencer> & SequencerPtr,ULevelSequence ** LevelSequence)
```

AST · строки 120–145

```
122 Записывает в *LevelSequence значение ULevelSequenceEditorBlueprintLibrary::GetFocusedLevelSequence()
124 Объявляет — ULevelSequence* SequencerLevelSequence = ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence();
125 Если (*LevelSequence && SequencerLevelSequence)
127   Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(SequencerLevelSequence, false);
128   Объявляет — ILevelSequenceEditorToolkit* LevelSequenceEditor = static_cast<ILevelSequenceEditorToolkit*>(AssetEditor);
129   Записывает в SequencerPtr значение LevelSequenceEditor ? LevelSequenceEditor->GetSequencer() : nullptr
130   Если (SequencerPtr.IsValid())
133     Объявляет — TArray<UControlRig*> TempControlRigs;
134     Объявляет — FControlRigEditMode* ControlRigEditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
135     Если (ControlRigEditMode)
137       Записывает в TempControlRigs значение ControlRigEditMode->GetControlRigsArray(false /*bIsVisible*/)
139     Перебор — for (UControlRig* ControlRig : TempControlRigs)
141       Вызывает ControlRigs.Add(ControlRig)
```

<a id="sym-180878"></a>

## USequencerPivotToolBuilder::CanBuildTool

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 146 · function

```
bool USequencerPivotToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 146–175

```
150 Если (USequencerPivotTool::LastSelectedObjects.LastSelectedControlRigs.Num() > 0 || USequencerPivotTool::LastSelectedObjects.LastSelectedActors.Num() > 0)
152   Возвращает true
154 Объявляет — ULevelSequence* LevelSequence;
155 Объявляет — TArray<TWeakObjectPtr<UControlRig>> ControlRigs;
156 Объявляет — TWeakPtr<ISequencer> SequencerPtr;
157 Вызывает GetControlRigsAndSequencer(ControlRigs, SequencerPtr, &LevelSequence)
159 Перебор — for (TWeakObjectPtr<UControlRig> ControlRig : ControlRigs)
161   Если (ControlRig.IsValid() && ControlRig->CurrentControlSelection().Num() > 0)
163     Возвращает true
167 Объявляет — TArray<AActor*> SelectedActors;
168 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects(SelectedActors)
169 Если (SelectedActors.Num() > 0)
171   Возвращает true
174 Возвращает false
```

<a id="sym-180879"></a>

## USequencerPivotToolBuilder::BuildTool

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 177 · function

```
UInteractiveTool * USequencerPivotToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 177–182

```
179 Объявляет — USequencerPivotTool* NewTool = NewObject<USequencerPivotTool>(SceneState.ToolManager);
180 Вызывает NewTool->SetWorld(SceneState.World, SceneState.GizmoManager)
181 Возвращает NewTool
```

<a id="sym-180880"></a>

## FControlRigMappings::GetWorldTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 187 · function

```
TOptional<FTransform> FControlRigMappings::GetWorldTransform(const FName & Name) const
```

AST · строки 187–206

```
190 Объявляет — TOptional<FTransform> WorldTransform;
191 Если (ControlRig.IsValid() && ControlRig->GetHierarchy())
193   Если (FRigTransformElement* ControlElement = ControlRig->FindControl(Name))
195     Объявляет — const FTransform* LocalTransform = PivotTransforms.Find(Name);
196     Если (LocalTransform)
198       Объявляет — const FTransform ToWorldTransform = UE::AIE::PivotTool::GetBoundComponentTransform(ControlRig.Get());
200       Объявляет — FTransform CurrentTransform = ControlRig->GetHierarchy()->GetTransform(ControlElement, ERigTransformType::CurrentGlobal);
201       Записывает в WorldTransform значение (*LocalTransform) * CurrentTransform * ToWorldTransform
205 Возвращает WorldTransform
```

<a id="sym-180881"></a>

## FControlRigMappings::SetFromWorldTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 208 · function

```
void FControlRigMappings::SetFromWorldTransform(const FName & Name,const FTransform & WorldTransform)
```

AST · строки 208–221

```
210 Если (ControlRig.IsValid() && ControlRig->GetHierarchy())
212   Если (FRigTransformElement* ControlElement = ControlRig->FindControl(Name))
214     Объявляет — FTransform ToWorldTransform = UE::AIE::PivotTool::GetBoundComponentTransform(ControlRig.Get());
215     Объявляет — FTransform GlobalTransform = ControlRig->GetHierarchy()->GetTransform(ControlElement, ERigTransformType::CurrentGlobal) * ToWorldTransform;
217     Объявляет — FTransform LocalTransform = WorldTransform.GetRelativeTransform(GlobalTransform);
218     Вызывает PivotTransforms.Add(Name, LocalTransform)
```

<a id="sym-180882"></a>

## FControlRigMappings::GetAllControls

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 223 · function

```
TArray<FName> FControlRigMappings::GetAllControls() const
```

AST · строки 223–231

```
225 Объявляет — TArray<FName> Controls;
226 Перебор — for (const TPair<FName, FTransform>& Pair : PivotTransforms)
228   Вызывает Controls.Add(Pair.Key)
230 Возвращает Controls
```

<a id="sym-180883"></a>

## FControlRigMappings::SelectControls

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 233 · function

```
void FControlRigMappings::SelectControls()
```

AST · строки 233–242

```
235 Если (ControlRig.IsValid())
237   Перебор — for (TPair<FName, FTransform>& Pair : PivotTransforms)
239     Вызывает ControlRig->SelectControl(Pair.Key, true)
```

<a id="sym-180884"></a>

## FControlRigMappings::IsAnyControlDeselected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 244 · function

```
bool FControlRigMappings::IsAnyControlDeselected() const
```

AST · строки 244–258

```
246 Если (ControlRig.IsValid())
248   Перебор — for (const TPair<FName, FTransform>& Pair : PivotTransforms)
250     Если (ControlRig->IsControlSelected(Pair.Key) == false)
252       Возвращает true
255   Возвращает false
257 Возвращает true
```

<a id="sym-180885"></a>

## FActorMappings::GetWorldTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 260 · function

```
TOptional<FTransform> FActorMappings::GetWorldTransform() const
```

AST · строки 260–269

```
262 Объявляет — TOptional<FTransform> Transform;
263 Если (Actor.IsValid())
265   Объявляет — FTransform ActorTransform = Actor->ActorToWorld();
266   Записывает в Transform значение PivotTransform * ActorTransform
268 Возвращает Transform
```

<a id="sym-180886"></a>

## FActorMappings::SetFromWorldTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 271 · function

```
void FActorMappings::SetFromWorldTransform(const FTransform & WorldTransform)
```

AST · строки 271–280

```
273 Если (Actor.IsValid())
275   Объявляет — FTransform ActorTransform = Actor->ActorToWorld();
276   Объявляет — FTransform LocalTransform = WorldTransform.GetRelativeTransform(ActorTransform);
277   Записывает в PivotTransform значение LocalTransform
```

<a id="sym-180887"></a>

## FActorMappings::SelectActors

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 281 · function

```
void FActorMappings::SelectActors()
```

AST · строки 281–288

```
283 Если (Actor.IsValid())
285   Вызывает GEditor->SelectActor(Actor.Get(), true, true)
286   Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-180888"></a>

## HSequencerPivotProxy::DECLARE_HIT_PROXY

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 297 · prototype

```
HSequencerPivotProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-180889"></a>

## HSequencerPivotProxy::HSequencerPivotProxy

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 299 · function

```
HSequencerPivotProxy::HSequencerPivotProxy(EHitProxyPriority InPriority=HPP_Foreground)
```

AST · строки 299–301

```
299 Инициализирует — : HHitProxy(InPriority)
301 Пустое тело функции.
```

<a id="sym-180890"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 304 · prototype

```
IMPLEMENT_HIT_PROXY(HSequencerPivotProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-180891"></a>

## USequencerPivotTool::SetWorld

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 310 · function

```
void USequencerPivotTool::SetWorld(UWorld * World,UInteractiveGizmoManager * InGizmoManager)
```

AST · строки 310–314

```
312 Записывает в TargetWorld значение World
313 Записывает в GizmoManager значение InGizmoManager
```

<a id="sym-180892"></a>

## USequencerPivotTool::Setup

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 316 · function

```
void USequencerPivotTool::Setup()
```

AST · строки 316–403

```
319 Объявляет — FModifierKeysState KeyState = FSlateApplication::Get().GetModifierKeys();
320 Записывает в bShiftPressedWhenStarted значение KeyState.IsShiftDown()
321 Записывает в bCtrlPressedWhenStarted значение KeyState.IsControlDown()
322 Если (bCtrlPressedWhenStarted)
324   Записывает в bShiftPressedWhenStarted значение false
328 Вызывает UInteractiveTool::Setup()
330 Записывает в ClickBehavior значение NewObject<USingleClickInputBehavior>(this)
334 Вызывает ClickBehavior->Modifiers.RegisterModifier(-1, FInputDeviceState::IsCtrlKeyDown)
335 Вызывает ClickBehavior->Initialize(this)
336 Вызывает AddInputBehavior(ClickBehavior)
338 Записывает в TransformProxy значение NewObject<UTransformProxy>(this)
340 Вызывает TransformProxy->OnTransformChanged.AddUObject(this, &USequencerPivotTool::GizmoTransformChanged)
341 Вызывает TransformProxy->OnBeginTransformEdit.AddUObject(this, &USequencerPivotTool::GizmoTransformStarted)
342 Вызывает TransformProxy->OnEndTransformEdit.AddUObject(this, &USequencerPivotTool::GizmoTransformEnded)
344 Объявляет — FSequencerAnimToolHelpers::FGizmoData GizmoData;
345 Записывает в GizmoData.Owner значение this
346 Записывает в GizmoData.TransformProxy значение TransformProxy
347 Записывает в GizmoData.ToolManager значение GetToolManager()
348 Записывает в GizmoData.GizmoManager значение GizmoManager
349 Записывает в GizmoData.InstanceIdentifier значение TEXT("PivotToolGizmoIdentifier")
350 Вызывает FSequencerAnimToolHelpers::CreateGizmo(GizmoData, TransformGizmo, TRSGizmo)
352 Если (GLevelEditorModeTools().GetShowWidget())
354   Записывает в bSetShowWidget значение true
355   Вызывает GLevelEditorModeTools().SetShowWidget(false)
358 Вызывает GetControlRigsAndSequencer(ControlRigs, SequencerPtr, &LevelSequence)
360 Вызывает UpdateTransformAndSelectionOnEntering()
362 Объявляет — TArray<AActor*> SelectedActors;
363 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects(SelectedActors)
364 Вызывает Actors.SetNum(0)
365 Перебор — for (AActor* Actor : SelectedActors)
367   Вызывает Actors.Add(Actor)
370 Вызывает UpdateGizmoTransform()
371 Вызывает UpdateGizmoVisibility()
373 Перебор — for (TWeakObjectPtr<UControlRig>& ControlRig : ControlRigs)
375   Если (ControlRig.IsValid())
377     Вызывает ControlRig->ControlSelected().AddUObject(this, &USequencerPivotTool::HandleControlSelected)
381 Записывает в OnEditorSelectionChangedHandle значение USelection::SelectionChangedEvent.AddUObject(this, &USequencerPivotTool::OnEditorSelectionChanged)
383 Вызывает SaveLastSelected()
384 Вызывает SavePivotTransforms()
386 Записывает в CommandBindings значение MakeShareable(new FUICommandList)
388 Объявляет — const FEditPivotCommands& Commands = FEditPivotCommands::Get();
390 Вызывает CommandBindings->MapAction( Commands.ResetPivot, FExecuteAction::CreateUObject(this, &USequencerPivotTool::ResetPivot) )
394 Вызывает CommandBindings->MapAction( Commands.ToggleFreePivot, FExecuteAction::CreateUObject(this, &USequencerPivotTool::TogglePivotMode) )
398 Вызывает SetPivotMode(false)
399 Вызывает CreateAndShowPivotOverlay()
401 Вызывает Keyframer.Initialize()
402 Вызывает ConstraintsCache.RegisterNotifications()
```

<a id="sym-180893"></a>

## USequencerPivotTool::SetPivotMode

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 405 · function

```
void USequencerPivotTool::SetPivotMode(bool bVal)
```

AST · строки 405–414

```
407 Записывает в bInPivotMode значение bVal
408 Если (bInPivotMode == false)
410   Объявляет — FEditorModeTools& ModeManager = GLevelEditorModeTools();
411   Вызывает ModeManager.SetCoordSystem(COORD_Local)
413 Вызывает Keyframer.Enable(bInPivotMode)
```

<a id="sym-180894"></a>

## USequencerPivotTool::OnTick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 416 · function

```
void USequencerPivotTool::OnTick(float DeltaTime)
```

AST · строки 416–423

```
418 Если (bGizmoBeingDragged == false)
420   Вызывает SetGizmoBasedOnSelection(true)
421   Вызывает UpdateGizmoTransform()
```

<a id="sym-180895"></a>

## USequencerPivotTool::ResetPivot

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 425 · function

```
void USequencerPivotTool::ResetPivot()
```

AST · строки 425–430

```
427 Вызывает SetGizmoBasedOnSelection(false)
428 Вызывает UpdateGizmoTransform()
429 Вызывает SavePivotTransforms()
```

<a id="sym-180896"></a>

## USequencerPivotTool::SaveLastSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 434 · function

```
void USequencerPivotTool::SaveLastSelected()
```

AST · строки 434–463

```
436 Вызывает LastSelectedObjects.LastSelectedControlRigs.SetNum(0)
437 Вызывает LastSelectedObjects.LastSelectedActors.SetNum(0)
439 Перебор — for (TWeakObjectPtr<UControlRig>& ControlRig : ControlRigs)
441   Если (ControlRig.IsValid())
443     Объявляет — TArray<FName> SelectedControls = UE::AIE::PivotTool::CurrentControlSelection(ControlRig.Get());
444     Перебор — for (const FName& Name : SelectedControls)
446       Объявляет — FControlRigMappings Mapping;
447       Записывает в Mapping.ControlRig значение ControlRig
448       Вызывает Mapping.SetFromWorldTransform(Name, GizmoTransform)
449       Вызывает LastSelectedObjects.LastSelectedControlRigs.Add(Mapping)
453 Перебор — for (TWeakObjectPtr<AActor>& Actor : Actors)
455   Если (Actor.IsValid())
457     Объявляет — FActorMappings Mapping;
458     Записывает в Mapping.Actor значение Actor
459     Вызывает Mapping.SetFromWorldTransform(GizmoTransform)
460     Вызывает LastSelectedObjects.LastSelectedActors.Add(Mapping)
```

<a id="sym-180897"></a>

## USequencerPivotTool::UpdateTransformAndSelectionOnEntering

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 467 · function

```
void USequencerPivotTool::UpdateTransformAndSelectionOnEntering()
```

AST · строки 467–485

```
470 Объявляет — bool bhaveSomethingSelected = SetGizmoBasedOnSelection(!bShiftPressedWhenStarted && !bCtrlPressedWhenStarted);
472 Если (bhaveSomethingSelected == false)
474   Перебор — for (FControlRigMappings& Mappings : LastSelectedObjects.LastSelectedControlRigs)
476     Вызывает Mappings.SelectControls()
478   Перебор — for (FActorMappings& ActorMappings : LastSelectedObjects.LastSelectedActors)
480     Вызывает ActorMappings.SelectActors()
483   Вызывает SetGizmoBasedOnSelection(!bShiftPressedWhenStarted && !bCtrlPressedWhenStarted)
```

<a id="sym-180898"></a>

## USequencerPivotTool::ProcessCommandBindings

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 487 · function

```
bool USequencerPivotTool::ProcessCommandBindings(const FKey Key,const bool bRepeat) const
```

AST · строки 487–495

```
489 Если (CommandBindings.IsValid())
491   Объявляет — FModifierKeysState KeyState = FSlateApplication::Get().GetModifierKeys();
492   Возвращает CommandBindings->ProcessCommandBindings(Key, KeyState, bRepeat)
494 Возвращает false
```

<a id="sym-180899"></a>

## USequencerPivotTool::SetGizmoBasedOnSelection

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 497 · function

```
bool USequencerPivotTool::SetGizmoBasedOnSelection(bool bUseSaved)
```

AST · строки 497–582

```
500 Записывает в GizmoTransform значение FTransform::Identity
501 Объявляет — FVector Location(0.0f, 0.0f, 0.0f);
502 Объявляет — ISequencer* Sequencer = SequencerPtr.Pin().Get();
503 Если (Sequencer == nullptr)
505   Возвращает false
507 Объявляет — const FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
508 Объявляет — const FFrameTime FrameTime = Sequencer->GetLocalTime().ConvertTo(TickResolution);
510 Объявляет — bool bHaveSomethingSelected = false;
511 Объявляет — FVector AverageLocation(0.0f);
512 Объявляет — int NumLocations = 0;
513 Перебор — for (TWeakObjectPtr<UControlRig>& ControlRig : ControlRigs)
515   Если (ControlRig.IsValid() == false)
517     Переходит к следующей итерации — continue;
519   Объявляет — FControlRigMappings* Mappings = SavedPivotLocations.ControlRigMappings.Find(ControlRig);
520   Объявляет — TArray<FName> SelectedControls = UE::AIE::PivotTool::CurrentControlSelection(ControlRig.Get());
522   Перебор — for (const FName& Name : SelectedControls)
524     Записывает в bHaveSomethingSelected значение true
525     Объявляет — bool bHasSavedPivot = false;
526     Если (bUseSaved && Mappings)
528       Объявляет — TOptional<FTransform>WorldTransform = Mappings->GetWorldTransform(Name);
529       Если (WorldTransform.IsSet())
531         Записывает в GizmoTransform значение WorldTransform.GetValue()
532         Записывает в bHasSavedPivot значение true
535     Если (bHasSavedPivot == false)
537       Объявляет — UControlRig* RealControlRig = Cast<UControlRig>(ControlRig.Get());
538       Записывает в GizmoTransform значение UE::AIE::PivotTool::GetControlWorldSpaceTransform(RealControlRig, Name)
540       Обновляет AverageLocation операцией += с GizmoTransform.GetLocation()
541       Операция — NumLocations++
547 Объявляет — TArray<AActor*> SelectedActors;
548 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects(SelectedActors)
549 Перебор — for (AActor* SelectedActor : SelectedActors)
551   Записывает в bHaveSomethingSelected значение true
552   Объявляет — FActorMappings* Mappings = SavedPivotLocations.ActorMappings.Find(SelectedActor);
553   Если (bUseSaved && Mappings)
556     Объявляет — TOptional<FTransform>WorldTransform = Mappings->GetWorldTransform();
557     Если (WorldTransform.IsSet())
559       Записывает в GizmoTransform значение WorldTransform.GetValue()
561     Иначе
563       Записывает в GizmoTransform значение UControlRigSequencerEditorLibrary::GetActorWorldTransform(LevelSequence, SelectedActor, FrameTime.RoundToFrame(), EMovieSceneTimeUnit::TickResolution)
567   Иначе
569     Записывает в GizmoTransform значение UControlRigSequencerEditorLibrary::GetActorWorldTransform(LevelSequence,SelectedActor, FrameTime.RoundToFrame(), EMovieSceneTimeUnit::TickResolution)
571     Обновляет AverageLocation операцией += с GizmoTransform.GetLocation()
572     Операция — NumLocations++
575 Если (bCtrlPressedWhenStarted && NumLocations > 1)
577   Обновляет AverageLocation операцией /= с (float)(NumLocations)
578   Вызывает GizmoTransform.SetLocation(AverageLocation)
580 Вызывает GizmoTransform.SetScale3D(FVector(1.0f, 1.0f, 1.0f))
581 Возвращает bHaveSomethingSelected
```

<a id="sym-180900"></a>

## USequencerPivotTool::Shutdown

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 583 · function

```
void USequencerPivotTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 583–596

```
585 Если (bSetShowWidget.IsSet() && bSetShowWidget.GetValue() == true)
587   Вызывает GLevelEditorModeTools().SetShowWidget(true)
589 Вызывает GizmoManager->DestroyAllGizmosByOwner(this)
590 Вызывает RemoveDelegates()
591 Вызывает RemoveAndDestroyPivotOverlay()
593 Вызывает InteractionDependencies.Reset()
594 Вызывает ConstraintsCache.UnregisterNotifications()
595 Вызывает ConstraintsCache.Reset()
```

<a id="sym-180901"></a>

## USequencerPivotTool::DeactivateMe

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 598 · function

```
void USequencerPivotTool::DeactivateMe()
```

AST · строки 598–659

```
601 Объявляет — bool bDeactivate = true;
602 Если (GIsTransacting)
604   Записывает в bDeactivate значение false
605   Перебор — for (FControlRigMappings& Mappings : LastSelectedObjects.LastSelectedControlRigs)
607     Если (Mappings.ControlRig.IsValid())
609       Записывает в bDeactivate значение Mappings.IsAnyControlDeselected()
611     Иначе
613       Записывает в bDeactivate значение true
614       Выходит из ближайшего цикла или switch — break;
618   Если (bDeactivate == false)
620     Объявляет — TArray<AActor*> SelectedActors;
621     Вызывает GEditor->GetSelectedActors()->GetSelectedObjects(SelectedActors)
623     Перебор — for (FActorMappings& ActorMappings : LastSelectedObjects.LastSelectedActors)
626       Если (ActorMappings.Actor.IsValid())
628         Если (SelectedActors.Contains(ActorMappings.Actor.Get()) == false)
630           Записывает в bDeactivate значение true
631           Выходит из ближайшего цикла или switch — break;
634       Иначе
636         Записывает в bDeactivate значение true
637         Выходит из ближайшего цикла или switch — break;
642 Если (bDeactivate)
644   Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor")))
646     Объявляет — TSharedPtr<ILevelEditor> LevelEditorPtr = LevelEditorModule->GetLevelEditorInstance().Pin();
648     Если (LevelEditorPtr.IsValid())
650       Объявляет — FString ActiveToolName = LevelEditorPtr->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->GetActiveToolName(EToolSide::Left);
651       Если (ActiveToolName == TEXT("SequencerPivotTool"))
653         Вызывает LevelEditorPtr->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->DeactivateTool(EToolSide::Left, EToolShutdownType::Completed)
```

<a id="sym-180902"></a>

## USequencerPivotTool::OnEditorSelectionChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 661 · function

```
void USequencerPivotTool::OnEditorSelectionChanged(UObject * NewSelection)
```

Передаёт управление DeactivateMe без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 661–674

```
663 Вызывает DeactivateMe()
```

<a id="sym-180903"></a>

## USequencerPivotTool::HandleControlSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 676 · function

```
void USequencerPivotTool::HandleControlSelected(UControlRig * Subject,FRigControlElement * InControl,bool bSelected)
```

Передаёт управление DeactivateMe без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 676–679

```
678 Вызывает DeactivateMe()
```

<a id="sym-180904"></a>

## USequencerPivotTool::RemoveDelegates

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 681 · function

```
void USequencerPivotTool::RemoveDelegates()
```

AST · строки 681–693

```
683 Перебор — for (TWeakObjectPtr<UControlRig>& ControlRig : ControlRigs)
685   Если (ControlRig.IsValid())
687     Вызывает ControlRig->ControlSelected().RemoveAll(this)
691 Вызывает USelection::SelectionChangedEvent.Remove(OnEditorSelectionChangedHandle)
692 Вызывает OnEditorSelectionChangedHandle.Reset()
```

<a id="sym-180905"></a>

## USequencerPivotTool::GizmoTransformStarted

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 695 · function

```
void USequencerPivotTool::GizmoTransformStarted(UTransformProxy * Proxy)
```

AST · строки 695–757

```
697 Объявляет — using namespace UE::AIE::PivotTool;
699 Вызывает Keyframer.Enable(bInPivotMode)
700 Вызывает InteractionDependencies.Reset()
701 Записывает в TransformContext значение FControlRigInteractionTransformContext()
703 Вызывает ControlRigDrags.SetNum(0)
705 Объявляет — ISequencer* Sequencer = SequencerPtr.Pin().Get();
706 Если (Sequencer && LevelSequence)
708   Объявляет — const bool bHandleTransaction = GEditor && !GIsTransacting && GEditor->CanTransact() && !GEditor->IsTransactionActive();
709   Если (bHandleTransaction)
711     Записывает в Transaction значение MakeUnique<FScopedTransaction>(LOCTEXT("USequencerPivotToolTransaction", "Transform"))
714   Перебор — for (TWeakObjectPtr<UControlRig>& WeakControlRig : ControlRigs)
716     Вызывает PrepareRigForManipulation(WeakControlRig.Get())
719   Перебор — for (TWeakObjectPtr<AActor>& Actor : Actors)
721     Вызывает PrepareActorForManipulation(Actor.Get())
725 Записывает в StartDragTransform значение Proxy->GetTransform()
726 Записывает в bGizmoBeingDragged значение true
727 Записывает в bManipulatorMadeChange значение false
728 Записывает в GizmoTransform значение StartDragTransform
730 Вызывает InteractionScopes.Reset()
732 Если (bInPivotMode)
734   Объявляет — TMap<UControlRig*, int32> RigToScopeIndex;
735   Цикл — for(int32 IndexA = 0; IndexA < ControlRigDrags.Num(); IndexA++)
737     Объявляет — const FControlRigSelectionDuringDrag& ControlRigDrag = ControlRigDrags[IndexA];
740     Объявляет — const int32 ScopeIndex = RigToScopeIndex.FindOrAdd(ControlRigDrag.ControlRig, InteractionScopes.Num());
741     Если (!InteractionScopes.IsValidIndex(ScopeIndex))
744       Объявляет — TArray<FRigElementKey> Keys = {FRigElementKey(ControlRigDrag.ControlName, ERigElementType::Control)};
745       Цикл — for(int32 IndexB = IndexA + 1; IndexB < ControlRigDrags.Num(); IndexB++)
747         Если (ControlRigDrags[IndexB].ControlRig != ControlRigDrag.ControlRig)
749           Переходит к следующей итерации — continue;
751         Вызывает Keys.Add(FRigElementKey(ControlRigDrags[IndexB].ControlName, ERigElementType::Control))
753       Вызывает InteractionScopes.Emplace(MakeShareable(new FControlRigInteractionScope(ControlRigDrag.ControlRig, Keys)))
```

<a id="sym-180906"></a>

## SetLocation

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 763 · function

```
void SetLocation(AActor * Actor,const FVector & NewLocation,const TOptional<FQuat> & NewQuat)
```

AST · строки 763–789

```
765 Если (Actor != nullptr)
767   Если (USceneComponent* RootComponent = Actor->GetRootComponent())
769     Вызывает GEditor->BroadcastBeginObjectMovement(*Actor)
770     Объявляет — FProperty* TransformProperty = FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeLocationPropertyName());
771     Объявляет — FEditPropertyChain PropertyChain;
772     Вызывает PropertyChain.AddHead(TransformProperty)
773     Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.Broadcast(Actor, PropertyChain)
774     Вызывает RootComponent->SetWorldLocation(NewLocation)
775     Если (NewQuat.IsSet())
777       Вызывает RootComponent->SetWorldRotation(NewQuat.GetValue())
779     Объявляет — FPropertyChangedEvent PropertyChangedEvent(TransformProperty, EPropertyChangeType::ValueSet);
781     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(Actor, PropertyChangedEvent)
782     Вызывает GUnrealEd->UpdatePivotLocationForSelection()
783     Вызывает GUnrealEd->SetPivotMovedIndependently(false)
784     Объявляет — const bool bFinished = false;
785     Вызывает Actor->PostEditMove(bFinished)
786     Вызывает GEditor->BroadcastEndObjectMovement(*Actor)
```

<a id="sym-180907"></a>

## USequencerPivotTool::SetControlTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 791 · function

```
void USequencerPivotTool::SetControlTransform(const FControlRigSelectionDuringDrag & InControlDrag)
```

AST · строки 791–872

```
793 Объявляет — UControlRig* ControlRig = InControlDrag.ControlRig;
794 Если (!ControlRig || InControlDrag.ControlName == NAME_None)
796   Завершает вызов без значения
799 Объявляет — const bool bFixEulerFlips = (!ControlRig->IsAdditive() || ControlRig->IsA<UFKControlRig>()) && TransformContext.bRotation;
800 Объявляет — UE::ControlRigEditMode::FInteractionDependencyCache* Dependencies = InteractionDependencies.Find(ControlRig);
801 Объявляет — auto EvaluateRigIfNeeded = [Dependencies, &InControlDrag]() { // skip compensation and evaluate the rig to force notifications: auto-key and constraints updates (among others) are based on // UControlRig::OnControlModified being broadcast but this only happens on evaluation for additive rigs. // constraint compensation is disabled while manipulating in that case to avoid re-entrant evaluations TGuardValue<bool> CompensateGuard(FMovieSceneConstraintChannelHelper::bDoNotCompensate, true); if (InControlDrag.ControlRig->IsAdditive()) { InControlDrag.ControlRig->Evaluate_AnyThread(); } else if (Dependencies) { if (Dependencies->HasDownwardDependencies({InControlDrag.ControlName, ERigElementType::Control}) || Dependencies->CheckAndUpdateParentsPoseVersion()) { InControlDrag.ControlRig->Evaluate_AnyThread(); } } };
822 Объявляет — const bool bDeferAutokey = Keyframer.IsEnabled();
823 Объявляет — const uint32 ControlHash = UTransformableControlHandle::ComputeHash(ControlRig, InControlDrag.ControlName);
824 Объявляет — const bool bNeedsConstraintPostProcess = ConstraintsCache.HasAnyActiveConstraint(ControlHash, TargetWorld);
825 Объявляет — static const TArray< TWeakObjectPtr<UTickableConstraint> > EmptyConstraints;
826 Объявляет — const TArray< TWeakObjectPtr<UTickableConstraint> >& Constraints = bNeedsConstraintPostProcess ? ConstraintsCache.Get(ControlHash, TargetWorld) : EmptyConstraints;
829 Объявляет — FRigControlModifiedContext Context;
830 Записывает в Context.bConstraintUpdate значение true
831 Записывает в Context.SetKey значение bDeferAutokey ? EControlRigSetKey::Never : EControlRigSetKey::DoNotCare
833 Объявляет — USceneComponent* Component = UE::AIE::PivotTool::GetBoundComponent(ControlRig);
834 Объявляет — const FTransform& ComponentTransform = Component ? Component->GetComponentTransform() : FTransform::Identity;
836 Объявляет — const FTransform Global = InControlDrag.CurrentTransform.GetRelativeTransform(ComponentTransform);
838 Объявляет — constexpr bool bNotify = true, bSetupUndo = true, bPrintPythonCommands = false;
839 Вызывает ControlRig->SetControlGlobalTransform( InControlDrag.ControlName, Global, bNotify, Context, bSetupUndo, bPrintPythonCommands, bFixEulerFlips)
841 Вызывает EvaluateRigIfNeeded()
843 Объявляет — UE::AnimationEditMode::FControlKeyframeData KeyframeData;
844 Записывает в KeyframeData.LocalTransform значение ControlRig->GetControlLocalTransform(InControlDrag.ControlName)
846 Если (bNeedsConstraintPostProcess)
849   Объявляет — const TOptional<FTransform> RelativeTransform = UE::TransformConstraintUtil::GetConstraintsRelativeTransform(Constraints, KeyframeData.LocalTransform, InControlDrag.CurrentTransform);
851   Если (RelativeTransform)
853     Записывает в KeyframeData.LocalTransform значение *RelativeTransform
854     Записывает в KeyframeData.bConstraintSpace значение true
857   Объявляет — FRigControlModifiedContext LocalContext = Context;
858   Записывает в LocalContext.bConstraintUpdate значение false
860   Вызывает ControlRig->SetControlLocalTransform(InControlDrag.ControlName, KeyframeData.LocalTransform, bNotify, LocalContext, bSetupUndo, bFixEulerFlips)
861   Вызывает EvaluateRigIfNeeded()
864 Если (bNeedsConstraintPostProcess || ConstraintsCache.HasAnyActiveConstraint(Component, TargetWorld))
866   Объявляет — TGuardValue<bool> CompensateGuard(FMovieSceneConstraintChannelHelper::bDoNotCompensate, true);
867   Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(TargetWorld);
868   Вызывает Controller.EvaluateAllConstraints()
871 Вызывает Keyframer.Store(ControlHash, MoveTemp(KeyframeData))
```

<a id="sym-180908"></a>

## USequencerPivotTool::SetControlTransform::__anon5e3a200d0102

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 802 · function

```
USequencerPivotTool::SetControlTransform::__anon5e3a200d0102()
```

Лямбда AST · строки 802–820

```
801 Захват лямбды — [Dependencies, &InControlDrag]
806 Объявляет — TGuardValue<bool> CompensateGuard(FMovieSceneConstraintChannelHelper::bDoNotCompensate, true);
808 Если (InControlDrag.ControlRig->IsAdditive())
810   Вызывает InControlDrag.ControlRig->Evaluate_AnyThread()
812 Иначе
812   Если (Dependencies)
814     Если (Dependencies->HasDownwardDependencies({InControlDrag.ControlName, ERigElementType::Control}) || Dependencies->CheckAndUpdateParentsPoseVersion())
817       Вызывает InControlDrag.ControlRig->Evaluate_AnyThread()
```

<a id="sym-180909"></a>

## USequencerPivotTool::GizmoTransformChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 874 · function

```
void USequencerPivotTool::GizmoTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

AST · строки 874–1005

```
876 Если (!bGizmoBeingDragged)
878   Завершает вызов без значения
880 Записывает в bManipulatorMadeChange значение true
882 Объявляет — FModifierKeysState KeyState = FSlateApplication::Get().GetModifierKeys();
883 Объявляет — bool bAlsoCalcRotation = KeyState.IsShiftDown() == false;
884 Записывает в GizmoTransform значение Transform
885 Объявляет — FTransform Diff = Transform.GetRelativeTransform(StartDragTransform);
886 Записывает в TransformContext.bRotation значение (Diff.GetRotation().IsIdentity(1e-4f) == false)
887 Записывает в TransformContext.bTranslation значение (Diff.GetTranslation().IsNearlyZero() == false)
889 Если (TransformContext.bRotation || TransformContext.bTranslation)
891   Объявляет — int32 Index = 0;
892   Перебор — for (FControlRigSelectionDuringDrag& ControlDrag : ControlRigDrags)
894     Если (!bInPivotMode)
896       Записывает в ControlDrag.CurrentTransform значение Transform
898     Иначе
898       Если (!bShiftPressedWhenStarted || Index != (ControlRigDrags.Num() - 1))
900         Если (TransformContext.bRotation)
902           Объявляет — FVector LocDiff = ControlDrag.CurrentTransform.GetLocation() - Transform.GetLocation();
903           Если (LocDiff.IsNearlyZero(1e-4f) == false)
905             Записывает в LocDiff значение StartDragTransform.InverseTransformPosition(ControlDrag.CurrentTransform.GetLocation())
906             Объявляет — FVector RotatedDiff = Diff.GetRotation().RotateVector(LocDiff);
907             Объявляет — FVector NewLocation = StartDragTransform.TransformPosition(RotatedDiff);
908             Вызывает ControlDrag.CurrentTransform.SetLocation(NewLocation)
911           Если (bAlsoCalcRotation)
913             Объявляет — FQuat StartDragRot = StartDragTransform.GetRotation();
914             Объявляет — FQuat ActorDragRot = ControlDrag.CurrentTransform.GetRotation().Inverse();
915             Объявляет — FQuat ParentRot = ActorDragRot * StartDragRot;
916             Записывает в ParentRot значение ParentRot.Inverse()
917             Объявляет — FQuat CurrentDragRot = Transform.GetRotation();
918             Объявляет — FQuat OptQuat = CurrentDragRot * ParentRot;
919             Вызывает OptQuat.EnforceShortestArcWith(ControlDrag.CurrentTransform.GetRotation())
920             Вызывает ControlDrag.CurrentTransform.SetRotation(OptQuat)
923           Вызывает SetControlTransform(ControlDrag)
925         Иначе
925           Если (TransformContext.bTranslation)
927             Объявляет — FVector DiffTranslation = StartDragTransform.GetRotation().RotateVector(Diff.GetTranslation());
928             Вызывает ControlDrag.CurrentTransform.AddToTranslation(DiffTranslation)
929             Вызывает SetControlTransform(ControlDrag)
932       Иначе
934         Вызывает SetControlTransform(ControlDrag)
937     Операция — ++Index
940   Записывает в Index значение 0
941   Перебор — for (FActorSelectonDuringDrag& ActorDrag : ActorDrags)
943     Если (bInPivotMode == false)
945       Записывает в ActorDrag.CurrentTransform значение Transform
947     Иначе
947       Если (!bShiftPressedWhenStarted || Index != (ActorDrags.Num() - 1))
949         Если (TransformContext.bRotation)
951           Объявляет — FVector LocDiff = ActorDrag.CurrentTransform.GetLocation() - Transform.GetLocation();
952           Если (LocDiff.IsNearlyZero(1e-4f) == false)
954             Записывает в LocDiff значение StartDragTransform.InverseTransformPosition(ActorDrag.CurrentTransform.GetLocation())
955             Объявляет — FVector RotatedDiff = Diff.GetRotation().RotateVector(LocDiff);
956             Объявляет — FVector NewLocation = StartDragTransform.TransformPosition(RotatedDiff);
957             Вызывает ActorDrag.CurrentTransform.SetLocation(NewLocation)
958             Объявляет — TOptional <FQuat> OptQuat;
959             Если (bAlsoCalcRotation)
961               Объявляет — FQuat StartDragRot = StartDragTransform.GetRotation();
962               Объявляет — FQuat ActorDragRot = ActorDrag.CurrentTransform.GetRotation().Inverse();
963               Объявляет — FQuat ParentRot = ActorDragRot * StartDragRot;
964               Записывает в ParentRot значение ParentRot.Inverse()
965               Объявляет — FQuat CurrentDragRot = Transform.GetRotation();
966               Записывает в OptQuat значение CurrentDragRot * ParentRot
967               Вызывает ActorDrag.CurrentTransform.SetRotation(OptQuat.GetValue())
969             Вызывает SetLocation(ActorDrag.Actor, NewLocation, OptQuat)
971           Иначе
971             Если (bAlsoCalcRotation)
973               Объявляет — FQuat StartDragRot = StartDragTransform.GetRotation();
974               Объявляет — FQuat ActorDragRot = ActorDrag.CurrentTransform.GetRotation().Inverse();
975               Объявляет — FQuat ParentRot = ActorDragRot * StartDragRot;
976               Записывает в ParentRot значение ParentRot.Inverse()
977               Объявляет — FQuat CurrentDragRot = Transform.GetRotation();
978               Объявляет — FQuat OptQuat = CurrentDragRot * ParentRot;
979               Вызывает OptQuat.EnforceShortestArcWith(ActorDrag.CurrentTransform.GetRotation())
980               Вызывает ActorDrag.CurrentTransform.SetRotation(OptQuat)
981               Вызывает SetLocation(ActorDrag.Actor, ActorDrag.CurrentTransform.GetLocation(), OptQuat)
984         Иначе
984           Если (TransformContext.bTranslation)
986             Объявляет — FVector DiffTranslation = StartDragTransform.GetRotation().RotateVector(Diff.GetTranslation());
987             Вызывает ActorDrag.CurrentTransform.AddToTranslation(DiffTranslation)
988             Объявляет — const FVector NewLocation = ActorDrag.CurrentTransform.GetLocation();
989             Объявляет — TOptional <FQuat> OptQuat;
990             Вызывает SetLocation(ActorDrag.Actor, NewLocation, OptQuat)
993       Иначе
995         Объявляет — TOptional <FQuat> OptQuat;
996         Вызывает SetLocation(ActorDrag.Actor, ActorDrag.CurrentTransform.GetLocation(),OptQuat)
998     Операция — ++Index
1002 Записывает в StartDragTransform значение Transform
1004 Вызывает UpdateBoundComponents()
```

<a id="sym-180910"></a>

## USequencerPivotTool::GizmoTransformEnded

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1007 · function

```
void USequencerPivotTool::GizmoTransformEnded(UTransformProxy * Proxy)
```

AST · строки 1007–1037

```
1009 Объявляет — const bool bFinalizeTransaction = Transaction && bManipulatorMadeChange;
1011 Записывает в bGizmoBeingDragged значение false
1012 Записывает в bManipulatorMadeChange значение false
1016 Перебор — for (const TSharedPtr<FControlRigInteractionScope>& InteractionScope: InteractionScopes)
1018   Вызывает Keyframer.Apply(*InteractionScope, TransformContext)
1020 Вызывает Keyframer.Finalize(TargetWorld)
1021 Вызывает Keyframer.Reset()
1024 Если (Transaction)
1026   Если (!bFinalizeTransaction)
1028     Вызывает Transaction->Cancel()
1030   Вызывает Transaction.Reset()
1033 Вызывает InteractionScopes.Reset()
1034 Вызывает UpdateGizmoTransform()
1035 Вызывает SavePivotTransforms()
1036 Вызывает InteractionDependencies.Reset()
```

<a id="sym-180911"></a>

## USequencerPivotTool::SavePivotTransforms

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1039 · function

```
void USequencerPivotTool::SavePivotTransforms()
```

AST · строки 1039–1058

```
1041 Перебор — for (FControlRigMappings& LastObject : LastSelectedObjects.LastSelectedControlRigs)
1043   Объявляет — FControlRigMappings& Mappings = SavedPivotLocations.ControlRigMappings.FindOrAdd(LastObject.ControlRig);
1044   Записывает в Mappings.ControlRig значение LastObject.ControlRig
1045   Объявляет — TArray<FName> LastNames = LastObject.GetAllControls();
1046   Перебор — for (const FName& Name : LastNames)
1048     Вызывает Mappings.SetFromWorldTransform(Name,GizmoTransform)
1052 Перебор — for (FActorMappings& LastObject : LastSelectedObjects.LastSelectedActors)
1054   Объявляет — FActorMappings& Mappings = SavedPivotLocations.ActorMappings.FindOrAdd(LastObject.Actor);
1055   Записывает в Mappings.Actor значение LastObject.Actor
1056   Вызывает Mappings.SetFromWorldTransform(GizmoTransform)
```

<a id="sym-180912"></a>

## USequencerPivotTool::UpdateGizmoVisibility

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1061 · function

```
void USequencerPivotTool::UpdateGizmoVisibility()
```

AST · строки 1061–1072

```
1063 Если (TransformGizmo)
1065   Вызывает TransformGizmo->SetVisibility(true)
1068 Если (TRSGizmo)
1070   Вызывает TRSGizmo->SetVisibility(true)
```

<a id="sym-180913"></a>

## USequencerPivotTool::UpdateGizmoTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1074 · function

```
void USequencerPivotTool::UpdateGizmoTransform()
```

AST · строки 1074–1109

```
1076 Объявляет — FEditorModeTools& ModeManager = GLevelEditorModeTools();
1084 Если (TransformGizmo)
1087   Вызывает TransformGizmo->ReinitializeGizmoTransform(GizmoTransform)
1090 Если (TRSGizmo)
1092   Объявляет — UInteractiveToolManager* ToolManager = GetToolManager();
1093   Объявляет — const IToolsContextQueriesAPI* ToolsContextQueries = ToolManager ? ToolManager->GetContextQueriesAPI() : nullptr;
1094   Объявляет — const bool bWorld = ToolsContextQueries ? ToolsContextQueries->GetCurrentCoordinateSystem() == EToolContextCoordinateSystem::World : false;
1097   Объявляет — TGuardValue<bool> PivotModeGuard(TransformProxy->bSetPivotMode, true);
1098   Если (bWorld)
1100     Объявляет — const FTransform TransformNoRot(FQuat::Identity, GizmoTransform.GetTranslation(), GizmoTransform.GetScale3D());
1101     Вызывает TransformProxy->SetTransform(TransformNoRot)
1103   Иначе
1105     Вызывает TransformProxy->SetTransform(GizmoTransform)
```

<a id="sym-180914"></a>

## USequencerPivotTool::IsHitByClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1111 · function

```
FInputRayHit USequencerPivotTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 1111–1123

```
1114 Объявляет — FModifierKeysState KeyState = FSlateApplication::Get().GetModifierKeys();
1115 Записывает в bPickingPivotLocation значение KeyState.IsControlDown()
1116 Если (bPickingPivotLocation == true)
1118   Объявляет — FVector Temp;
1119   Объявляет — FInputRayHit Result = FindRayHit(ClickPos.WorldRay, Temp);
1120   Возвращает Result
1122 Возвращает FInputRayHit()
```

<a id="sym-180915"></a>

## USequencerPivotTool::OnClicked

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1125 · function

```
void USequencerPivotTool::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 1125–1138

```
1127 Если (bPickingPivotLocation)
1129   Объявляет — FVector HitLocation;
1130   Объявляет — FInputRayHit Result = FindRayHit(ClickPos.WorldRay, HitLocation);
1131   Если (Result.bHit)
1133     Вызывает GizmoTransform.SetLocation(HitLocation)
1134     Вызывает UpdateGizmoTransform()
1135     Вызывает SavePivotTransforms()
```

<a id="sym-180916"></a>

## USequencerPivotTool::FindRayHit

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1140 · function

```
FInputRayHit USequencerPivotTool::FindRayHit(const FRay & WorldRay,FVector & HitPos)
```

AST · строки 1140–1155

```
1143 Если (TargetWorld)
1145   Объявляет — FCollisionObjectQueryParams QueryParams(FCollisionObjectQueryParams::AllObjects);
1146   Объявляет — FHitResult Result;
1147   Объявляет — bool bHitWorld = TargetWorld->LineTraceSingleByObjectType(Result, WorldRay.Origin, WorldRay.PointAt(999999), QueryParams);
1148   Если (bHitWorld)
1150     Записывает в HitPos значение Result.ImpactPoint
1151     Возвращает FInputRayHit(Result.Distance)
1154 Возвращает FInputRayHit()
```

<a id="sym-180917"></a>

## USequencerPivotTool::OnPropertyModified

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1159 · function

```
void USequencerPivotTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 1159–1163

```
1160 Пустое тело функции.
```

<a id="sym-180918"></a>

## USequencerPivotTool::Render

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1169 · function

```
void USequencerPivotTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 1169–1204

```
1171 Если (RenderAPI == nullptr)
1173   Завершает вызов без значения
1175 Если (bPickingPivotLocation == false )
1177   Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
1179   Объявляет — const bool bHitTesting = PDI && PDI->IsHitTesting();
1180   Объявляет — float KeySize = 20.0f;
1182   Если (RenderAPI->GetSceneView())
1184     Объявляет — const bool bIsPerspective = (RenderAPI->GetSceneView()->ViewMatrices.GetViewToClip().M[3][3] < 1.0f) ? true : false;
1185     Если (bIsPerspective)
1187       Объявляет — const float ZoomFactor = FMath::Min<float>(RenderAPI->GetSceneView()->ViewMatrices.GetViewToClip().M[0][0], RenderAPI->GetSceneView()->ViewMatrices.GetViewToClip().M[1][1]);
1188       Записывает в KeySize значение KeySize / ZoomFactor
1191   Объявляет — const FLinearColor Color = FLinearColor(1.0f, 0.0f, 0.0f);
1192   Если (bHitTesting)
1194     Вызывает PDI->SetHitProxy(new HSequencerPivotProxy())
1197   Вызывает PDI->DrawPoint(GizmoTransform.GetLocation(), Color, KeySize, SDPG_MAX)
1199   Если (bHitTesting)
1201     Вызывает PDI->SetHitProxy(nullptr)
```

<a id="sym-180919"></a>

## SPivotOverlayWidget::SLATE_BEGIN_ARGS

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1212 · function

```
SPivotOverlayWidget::SLATE_BEGIN_ARGS(SPivotOverlayWidget)
```

AST · строки 1212–1212

```
1212 Пустое тело функции.
```

<a id="sym-180920"></a>

## SPivotOverlayWidget::SLATE_ARGUMENT

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1213 · function

```
SPivotOverlayWidget::SLATE_ARGUMENT(USequencerPivotTool *,InPivotTool)
```

Границы Ctags · строки 1213–1217

```
1216 Пустое тело функции.
```

<a id="sym-180921"></a>

## SPivotOverlayWidget::Construct

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1219 · function

```
void SPivotOverlayWidget::Construct(const FArguments & InArgs)
```

AST · строки 1219–1263

```
1221 Записывает в OwningPivotTool значение InArgs._InPivotTool
1222 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("EditorViewport.OverlayBrush")) .Padding(10.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0.0f, 0.0f, 0.0f, 2.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText.Important") .Text(LOCTEXT("PivotTool", "Pivot Tool")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SUniformGridPanel) .SlotPadding(2) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .OnClicked_Raw(this, &SPivotOverlayWidget::OnButtonClicked) .Text(LOCTEXT("Edit", "Edit")) .ToolTipText(LOCTEXT("Edit_Tooltip","When in edit mode you can move the pivot location freely without changing the object's transform")) .ButtonColorAndOpacity(this, &SPivotOverlayWidget::GetEditColor) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .OnClicked_Raw(this, &SPivotOverlayWidget::OnButtonClicked) .Text(LOCTEXT("Pose", "Pose")) .ToolTipText(LOCTEXT("Pose_Tooltip", "In pose mode you will rotate or translate the object about its pivot")) .ButtonColorAndOpacity(this, &SPivotOverlayWidget::GetPoseColor) ] ] ] ]
```

<a id="sym-180922"></a>

## SPivotOverlayWidget::OnButtonClicked

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1268 · function

```
FReply SPivotOverlayWidget::OnButtonClicked()
```

AST · строки 1268–1276

```
1270 Если (OwningPivotTool.IsValid())
1272   Вызывает OwningPivotTool.Get()->TogglePivotMode()
1273   Возвращает FReply::Handled()
1275 Возвращает FReply::Unhandled()
```

<a id="sym-180923"></a>

## SPivotOverlayWidget::GetEditColor

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1278 · function

```
FSlateColor SPivotOverlayWidget::GetEditColor() const
```

AST · строки 1278–1285

```
1280 Если (OwningPivotTool.IsValid())
1282   Возвращает OwningPivotTool.Get()->IsInPivotMode() ? FStyleColors::Transparent : FStyleColors::Select
1284 Возвращает FStyleColors::Transparent
```

<a id="sym-180924"></a>

## SPivotOverlayWidget::GetPoseColor

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1287 · function

```
FSlateColor SPivotOverlayWidget::GetPoseColor() const
```

AST · строки 1287–1294

```
1289 Если (OwningPivotTool.IsValid())
1291   Возвращает OwningPivotTool.Get()->IsInPivotMode() ? FStyleColors::Select : FStyleColors::Transparent
1293 Возвращает FStyleColors::Transparent
```

<a id="sym-180925"></a>

## SPivotOverlayWidget::OnMouseButtonDown

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1296 · function

```
FReply SPivotOverlayWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1296–1299

```
1298 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-180926"></a>

## SPivotOverlayWidget::OnDragDetected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1301 · function

```
FReply SPivotOverlayWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1301–1321

```
1304 Объявляет — const FVector2D TabGrabScreenSpaceOffset = MouseEvent.GetScreenSpacePosition() - MyGeometry.GetAbsolutePosition();
1306 Объявляет — FOnInViewportUIDropped OnUIDropped = FOnInViewportUIDropped::CreateRaw(this, &SPivotOverlayWidget::FinishDraggingWidget);
1308 Объявляет — TSharedRef<FInViewportUIDragOperation> DragDropOperation = FInViewportUIDragOperation::New( SharedThis(this), TabGrabScreenSpaceOffset, GetDesiredSize(), OnUIDropped );
1316 Если (OwningPivotTool.IsValid())
1318   Вызывает OwningPivotTool.Get()->TryRemovePivotOverlay()
1320 Возвращает FReply::Handled().BeginDragDrop(DragDropOperation)
```

<a id="sym-180927"></a>

## SPivotOverlayWidget::FinishDraggingWidget

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1323 · function

```
void SPivotOverlayWidget::FinishDraggingWidget(const FVector2D InLocation)
```

AST · строки 1323–1337

```
1325 Если (OwningPivotTool.IsValid())
1327   Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor")))
1329     Объявляет — TSharedPtr<IAssetViewport> ActiveLevelViewport = LevelEditorModule->GetFirstActiveViewport();
1330     Если (ActiveLevelViewport.IsValid())
1332       Вызывает OwningPivotTool.Get()->UpdatePivotOverlayLocation(InLocation, ActiveLevelViewport)
1333       Вызывает OwningPivotTool.Get()->TryShowPivotOverlay()
```

<a id="sym-180928"></a>

## GetActiveViewportSize

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1340 · function

```
FVector2f GetActiveViewportSize(TSharedPtr<IAssetViewport> & ActiveViewport)
```

AST · строки 1340–1353

```
1342 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( ActiveViewport->GetActiveViewport(), ActiveViewport->GetAssetViewportClient().GetScene(), ActiveViewport->GetAssetViewportClient().EngineShowFlags) .SetRealtimeUpdate(ActiveViewport->GetAssetViewportClient().IsRealtime()));
1348 Объявляет — FSceneView* SceneView = ActiveViewport->GetAssetViewportClient().CalcSceneView(&ViewFamily);
1349 Объявляет — const float InvDpiScale = 1.0f / ActiveViewport->GetAssetViewportClient().GetDPIScale();
1350 Объявляет — const float MaxX = SceneView->UnscaledViewRect.Width() * InvDpiScale;
1351 Объявляет — const float MaxY = SceneView->UnscaledViewRect.Height() * InvDpiScale;
1352 Возвращает FVector2f(MaxX, MaxY)
```

<a id="sym-180929"></a>

## USequencerPivotTool::CreateAndShowPivotOverlay

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1355 · function

```
void USequencerPivotTool::CreateAndShowPivotOverlay()
```

AST · строки 1355–1393

```
1357 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor")))
1359   Объявляет — TSharedPtr<IAssetViewport> ActiveLevelViewport = LevelEditorModule->GetFirstActiveViewport();
1360   Если (ActiveLevelViewport.IsValid())
1362     Объявляет — FVector2f NewWidgetLocation = LastPivotOverlayLocation;
1364     Если (NewWidgetLocation.IsZero())
1366       Объявляет — const FVector2f ActiveViewportSize = GetActiveViewportSize(ActiveLevelViewport);
1367       Записывает в NewWidgetLocation.X значение ActiveViewportSize.X / 2.0f
1368       Записывает в NewWidgetLocation.Y значение 50.0f
1371     Вызывает UpdatePivotOverlayLocation(FVector2D(NewWidgetLocation), ActiveLevelViewport)
1373     Объявляет — TAttribute<FMargin> MarginPadding = TAttribute<FMargin>::Create(TAttribute<FMargin>::FGetter::CreateUObject(this, &USequencerPivotTool::GetPivotOverlayPadding));
1375     Операция — SAssignNew(PivotWidget, SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Top) .HAlign(HAlign_Left) .Padding(MarginPadding) [ SNew(SPivotOverlayWidget) .InPivotTool(this) ]
1387     Если (PivotWidget)
1389       Вызывает ActiveLevelViewport->AddOverlayWidget(PivotWidget.ToSharedRef())
```

<a id="sym-180930"></a>

## USequencerPivotTool::GetPivotOverlayPadding

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1395 · function

```
FMargin USequencerPivotTool::GetPivotOverlayPadding() const
```

Возвращает результат FMargin с аргументами LastPivotOverlayLocation.X, LastPivotOverlayLocation.Y, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1395–1398

```
1397 Возвращает FMargin(LastPivotOverlayLocation.X, LastPivotOverlayLocation.Y, 0, 0)
```

<a id="sym-180931"></a>

## USequencerPivotTool::RemoveAndDestroyPivotOverlay

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1400 · function

```
void USequencerPivotTool::RemoveAndDestroyPivotOverlay()
```

AST · строки 1400–1423

```
1402 Если (PivotWidget.IsValid() == false)
1404   Завершает вызов без значения
1406 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor")))
1408   Если (TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule->GetFirstLevelEditor())
1410     Перебор — for (TSharedPtr<SLevelViewport> LevelViewport : LevelEditor->GetViewports())
1412       Если (LevelViewport.IsValid())
1414         Если (PivotWidget)
1416           Вызывает LevelViewport->RemoveOverlayWidget(PivotWidget.ToSharedRef())
1420     Вызывает PivotWidget.Reset()
```

<a id="sym-180932"></a>

## USequencerPivotTool::TryRemovePivotOverlay

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1425 · function

```
void USequencerPivotTool::TryRemovePivotOverlay()
```

AST · строки 1425–1447

```
1427 Если (PivotWidget.IsValid() == false)
1429   Завершает вызов без значения
1431 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor")))
1433   Если (TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule->GetFirstLevelEditor())
1435     Перебор — for (TSharedPtr<SLevelViewport> LevelViewport : LevelEditor->GetViewports())
1437       Если (LevelViewport.IsValid())
1439         Если (PivotWidget)
1441           Вызывает LevelViewport->RemoveOverlayWidget(PivotWidget.ToSharedRef())
```

<a id="sym-180933"></a>

## USequencerPivotTool::TryShowPivotOverlay

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1449 · function

```
void USequencerPivotTool::TryShowPivotOverlay()
```

AST · строки 1449–1462

```
1451 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor")))
1453   Объявляет — TSharedPtr<IAssetViewport> ActiveLevelViewport = LevelEditorModule->GetFirstActiveViewport();
1454   Если (ActiveLevelViewport.IsValid())
1456     Если (PivotWidget)
1458       Вызывает ActiveLevelViewport->AddOverlayWidget(PivotWidget.ToSharedRef())
```

<a id="sym-180934"></a>

## USequencerPivotTool::UpdatePivotOverlayLocation

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1464 · function

```
void USequencerPivotTool::UpdatePivotOverlayLocation(const FVector2D InLocation,TSharedPtr<IAssetViewport> ActiveLevelViewport)
```

AST · строки 1464–1482

```
1466 Объявляет — const FVector2f ActiveViewportSize = GetActiveViewportSize(ActiveLevelViewport);
1467 Объявляет — FVector2f ScreenPos = UE::Slate::CastToVector2f(InLocation);
1469 Объявляет — const float EdgeFactor = 0.97f;
1470 Объявляет — const float MinX = ActiveViewportSize.X * (1 - EdgeFactor);
1471 Объявляет — const float MinY = ActiveViewportSize.Y * (1 - EdgeFactor);
1472 Объявляет — const float MaxX = ActiveViewportSize.X * EdgeFactor;
1473 Объявляет — const float MaxY = ActiveViewportSize.Y * EdgeFactor;
1474 Объявляет — const bool bOutside = ScreenPos.X < MinX || ScreenPos.X > MaxX || ScreenPos.Y < MinY || ScreenPos.Y > MaxY;
1475 Если (bOutside)
1478   Записывает в ScreenPos.X значение ActiveViewportSize.X / 2.0f
1479   Записывает в ScreenPos.Y значение 50.0f
1481 Записывает в LastPivotOverlayLocation значение ScreenPos
```

<a id="sym-180935"></a>

## USequencerPivotTool::PrepareRigForManipulation

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1484 · function

```
void USequencerPivotTool::PrepareRigForManipulation(UControlRig * InControlRig)
```

AST · строки 1484–1625

```
1486 Объявляет — using namespace UE::AIE::PivotTool;
1488 Объявляет — URigHierarchy* Hierarchy = InControlRig ? InControlRig->GetHierarchy() : nullptr;
1489 Если (!Hierarchy)
1491   Завершает вызов без значения
1494 Объявляет — const TArray<FName> SelectedControls = CurrentControlSelection(InControlRig);
1495 Если (SelectedControls.IsEmpty())
1497   Завершает вызов без значения
1501 Объявляет — TArray<FRigControlElement*> Controls;
1502 Вызывает Controls.Reserve(SelectedControls.Num())
1503 Перебор — for (const FName& Name : SelectedControls)
1505   Если (FRigControlElement* ControlElement = InControlRig->FindControl(Name))
1508     Если (FRigControlElement* ParentControlElement = Cast<FRigControlElement>(Hierarchy->GetFirstParent(ControlElement)))
1510       Если (InControlRig->IsControlSelected(ParentControlElement->GetFName()) && ( ControlElement->Settings.ControlType == ERigControlType::Bool || ControlElement->Settings.ControlType == ERigControlType::Float || ControlElement->Settings.ControlType == ERigControlType::ScaleFloat || ControlElement->Settings.ControlType == ERigControlType::Integer) )
1517         Переходит к следующей итерации — continue;
1520     Вызывает Controls.Add(ControlElement)
1524 Если (Controls.IsEmpty())
1526   Завершает вызов без значения
1529 Вызывает Hierarchy->Modify()
1532 Объявляет — FRigControlElement* LastControl = nullptr;
1533 Если (bShiftPressedWhenStarted && !Controls.IsEmpty())
1535   Записывает в LastControl значение Controls.Last()
1536   Вызывает Controls.RemoveAt(Controls.Num() - 1)
1540 Вызывает Algo::Sort(Controls, [Hierarchy](const FRigControlElement* Control0, const FRigControlElement* Control1) { constexpr bool bRecursive = true; const FRigBaseElementParentArray& Parents = Hierarchy->GetParents(Control0, bRecursive); const FRigBaseElementParentArray& OtherParents = Hierarchy->GetParents(Control1, bRecursive); int32 Index = Parents.Num(), OtherIndex = OtherParents.Num(); auto HasCommonAncestor = [&Index, &Parents, &OtherIndex, &OtherParents, Control1, Control0]() { if (!Parents.IsEmpty() && !OtherParents.IsEmpty()) { FRigBaseElement* CommonAncestor = nullptr; while (Index > 0 && OtherIndex > 0 && Parents[Index-1] == OtherParents[OtherIndex-1]) { CommonAncestor = Parents[Index-1]; --Index; --OtherIndex; } return CommonAncestor != nullptr; } return false; }; // if common ancestor, compare depths if (HasCommonAncestor() && Index != OtherIndex) { return OtherIndex > Index; } // otherwise, compare indices if (Control1->GetIndex() > Control0->GetIndex()) { return true; } return false; })
1579 Если (LastControl)
1581   Вызывает Controls.Add(LastControl)
1584 Объявляет — UE::ControlRigEditMode::FInteractionDependencyCache& NewDependency = InteractionDependencies.Add(InControlRig);
1585 Записывает в NewDependency.WeakHierarchy значение Hierarchy
1587 Объявляет — const FRigDependenciesProviderForControlRig DependencyProvider(InControlRig);
1588 Цикл — for (int32 Index = 0; Index < Controls.Num(); ++Index)
1590   Объявляет — FRigControlElement* Control = Controls[Index];
1592   Объявляет — FControlRigSelectionDuringDrag ControlDrag;
1593   Записывает в ControlDrag.LevelSequence значение LevelSequence
1594   Записывает в ControlDrag.ControlName значение Control->GetFName()
1595   Записывает в ControlDrag.ControlRig значение InControlRig
1596   Записывает в ControlDrag.CurrentTransform значение GetControlWorldSpaceTransform(ControlDrag.ControlRig, ControlDrag.ControlName)
1597   Вызывает ControlRigDrags.Add(ControlDrag)
1599   Цикл — for (int32 NextIndex = Index+1; NextIndex < Controls.Num(); ++NextIndex)
1601     Объявляет — FRigControlElement* OtherControl = Controls[NextIndex];
1602     Если (Hierarchy->IsParentedTo(Control, OtherControl, DependencyProvider))
1604       Вызывает NewDependency.Parents.Add(OtherControl->GetKey())
1605       Вызывает NewDependency.Children.Add(Control->GetKey())
1607     Иначе
1607       Если (Hierarchy->IsParentedTo(OtherControl, Control, DependencyProvider))
1609         Вызывает NewDependency.Parents.Add(Control->GetKey())
1610         Вызывает NewDependency.Children.Add(OtherControl->GetKey())
1615   Объявляет — const FRigBaseElementParentArray Parents = Hierarchy->GetParents(Control);
1616   Вызывает NewDependency.ParentsPoseVersion.Reserve(Parents.Num())
1617   Перебор — for (const FRigBaseElement* Parent: Parents)
1619     Если (const FRigTransformElement* TransformParent = Cast<FRigTransformElement>(Parent))
1621       Записывает в NewDependency.ParentsPoseVersion.FindOrAdd(Parent->GetIndex()) значение Hierarchy->GetPoseVersion(TransformParent)
```

<a id="sym-180936"></a>

## USequencerPivotTool::PrepareRigForManipulation::__anon5e3a200d0202

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1541 · function

```
USequencerPivotTool::PrepareRigForManipulation::__anon5e3a200d0202(const FRigControlElement* Control0, const FRigControlElement* Control1)
```

Лямбда AST · строки 1541–1576

```
1540 Захват лямбды — [Hierarchy]
1542 Объявляет — constexpr bool bRecursive = true;
1543 Объявляет — const FRigBaseElementParentArray& Parents = Hierarchy->GetParents(Control0, bRecursive);
1544 Объявляет — const FRigBaseElementParentArray& OtherParents = Hierarchy->GetParents(Control1, bRecursive);
1546 Объявляет — int32 Index = Parents.Num(), OtherIndex = OtherParents.Num();
1547 Объявляет — auto HasCommonAncestor = [&Index, &Parents, &OtherIndex, &OtherParents, Control1, Control0]() { if (!Parents.IsEmpty() && !OtherParents.IsEmpty()) { FRigBaseElement* CommonAncestor = nullptr; while (Index > 0 && OtherIndex > 0 && Parents[Index-1] == OtherParents[OtherIndex-1]) { CommonAncestor = Parents[Index-1]; --Index; --OtherIndex; } return CommonAncestor != nullptr; } return false; };
1564 Если (HasCommonAncestor() && Index != OtherIndex)
1566   Возвращает OtherIndex > Index
1570 Если (Control1->GetIndex() > Control0->GetIndex())
1572   Возвращает true
1575 Возвращает false
```

<a id="sym-180937"></a>

## USequencerPivotTool::PrepareRigForManipulation::__anon5e3a200d0202::__anon5e3a200d0302

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1548 · function

```
USequencerPivotTool::PrepareRigForManipulation::__anon5e3a200d0202::__anon5e3a200d0302()
```

Лямбда AST · строки 1548–1561

```
1547 Захват лямбды — [&Index, &Parents, &OtherIndex, &OtherParents, Control1, Control0]
1549 Если (!Parents.IsEmpty() && !OtherParents.IsEmpty())
1551   Объявляет — FRigBaseElement* CommonAncestor = nullptr;
1552   Цикл с условием — while (Index > 0 && OtherIndex > 0 && Parents[Index-1] == OtherParents[OtherIndex-1])
1554     Записывает в CommonAncestor значение Parents[Index-1]
1555     Операция — --Index
1556     Операция — --OtherIndex
1558   Возвращает CommonAncestor != nullptr
1560 Возвращает false
```

<a id="sym-180938"></a>

## USequencerPivotTool::PrepareActorForManipulation

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1627 · function

```
void USequencerPivotTool::PrepareActorForManipulation(AActor * InActor)
```

AST · строки 1627–1649

```
1629 Если (!InActor)
1631   Завершает вызов без значения
1634 Если (USceneComponent* RootComponent = InActor->GetRootComponent())
1636   Если (RootComponent->HasAnyFlags(RF_DefaultSubObject))
1639     Вызывает RootComponent->SetFlags(RF_Transactional)
1641   Вызывает RootComponent->Modify()
1644 Объявляет — FActorSelectonDuringDrag ActorDrag;
1645 Записывает в ActorDrag.LevelSequence значение LevelSequence
1646 Записывает в ActorDrag.Actor значение InActor
1647 Записывает в ActorDrag.CurrentTransform значение InActor->GetTransform()
1648 Вызывает ActorDrags.Add(ActorDrag)
```

<a id="sym-180939"></a>

## USequencerPivotTool::UpdateBoundComponents

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1651 · function

```
void USequencerPivotTool::UpdateBoundComponents()
```

AST · строки 1651–1695

```
1653 Если (!bManipulatorMadeChange)
1655   Завершает вызов без значения
1658 Перебор — for (const TSharedPtr<FControlRigInteractionScope>& InteractionScope: InteractionScopes)
1660   Если (UControlRig* ControlRig = InteractionScope->GetControlRig())
1662     Объявляет — USceneComponent* SceneComponent = UE::AIE::PivotTool::GetBoundComponent(ControlRig);
1663     Если (UControlRigComponent* ControlRigComponent = Cast<UControlRigComponent>(SceneComponent))
1665       Вызывает ControlRigComponent->Update()
1667     Иначе
1667       Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(SceneComponent))
1669         Если (!ControlRig->ContainsSimulation())
1671           Объявляет — constexpr float DeltaTime = 0.f;
1672           Объявляет — constexpr bool bIncludeFromChildActors = true, bDoNotNeedValidRootMotion = false;
1673           Объявляет — const AActor* Parent = SkeletalMeshComponent->GetOwner();
1674           Цикл с условием — while (Parent)
1676             Вызывает Parent->ForEachComponent<USkeletalMeshComponent>(bIncludeFromChildActors, [](USkeletalMeshComponent* SkeletalMeshToUpdate) { if (SkeletalMeshToUpdate) { SkeletalMeshToUpdate->TickAnimation(DeltaTime, bDoNotNeedValidRootMotion); SkeletalMeshToUpdate->RefreshBoneTransforms(); SkeletalMeshToUpdate->RefreshFollowerComponents (); SkeletalMeshToUpdate->UpdateComponentToWorld(); SkeletalMeshToUpdate->FinalizeBoneTransform(); SkeletalMeshToUpdate->MarkRenderTransformDirty(); SkeletalMeshToUpdate->MarkRenderDynamicDataDirty(); } })
1689             Записывает в Parent значение Parent->GetAttachParentActor()
```

<a id="sym-180940"></a>

## USequencerPivotTool::UpdateBoundComponents::__anon5e3a200d0402

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimEditPivotTool.cpp, строка 1677 · function

```
USequencerPivotTool::UpdateBoundComponents::__anon5e3a200d0402(USkeletalMeshComponent* SkeletalMeshToUpdate)
```

Лямбда AST · строки 1677–1688

```
1676 Захват лямбды — []
1678 Если (SkeletalMeshToUpdate)
1680   Вызывает SkeletalMeshToUpdate->TickAnimation(DeltaTime, bDoNotNeedValidRootMotion)
1681   Вызывает SkeletalMeshToUpdate->RefreshBoneTransforms()
1682   Вызывает SkeletalMeshToUpdate->RefreshFollowerComponents ()
1683   Вызывает SkeletalMeshToUpdate->UpdateComponentToWorld()
1684   Вызывает SkeletalMeshToUpdate->FinalizeBoneTransform()
1685   Вызывает SkeletalMeshToUpdate->MarkRenderTransformDirty()
1686   Вызывает SkeletalMeshToUpdate->MarkRenderDynamicDataDirty()
```

<a id="sym-180941"></a>

## UE::SequencerAnimTools::FSequencerAnimToolsModule::StartupModule

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimToolsModule.cpp, строка 24 · function

```
void UE::SequencerAnimTools::FSequencerAnimToolsModule::StartupModule()
```

AST · строки 24–34

```
26 Объявляет — UMotionTrailToolOptions* MotionTrailOptions = GetMutableDefault<UMotionTrailToolOptions>();
27 Если (MotionTrailOptions)
29   Вызывает MotionTrailOptions->OnDisplayPropertyChanged.AddRaw(this, &FSequencerAnimToolsModule::OnMotionTralOptionChanged)
31 Вызывает FEditPivotCommands::Register()
32 Вызывает FMotionTrailCommands::Register()
```

<a id="sym-180942"></a>

## UE::SequencerAnimTools::FSequencerAnimToolsModule::ShutdownModule

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimToolsModule.cpp, строка 36 · function

```
void UE::SequencerAnimTools::FSequencerAnimToolsModule::ShutdownModule()
```

AST · строки 36–48

```
45 Вызывает FEditPivotCommands::Unregister()
46 Вызывает FMotionTrailCommands::Unregister()
```

<a id="sym-180943"></a>

## UE::SequencerAnimTools::FSequencerAnimToolsModule::OnMotionTralOptionChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerAnimToolsModule.cpp, строка 50 · function

```
void UE::SequencerAnimTools::FSequencerAnimToolsModule::OnMotionTralOptionChanged(FName PropertyName)
```

AST · строки 50–88

```
52 Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor"));
53 Объявляет — UMotionTrailToolOptions* MotionTrailOptions = GetMutableDefault<UMotionTrailToolOptions>();
54 Если (MotionTrailOptions && LevelEditorModule)
56   Объявляет — TWeakPtr<ILevelEditor> LevelEditorPtr = LevelEditorModule->GetLevelEditorInstance();
57   Если (PropertyName == FName("bShowTrails") && LevelEditorPtr.IsValid())
59     Объявляет — static bool bIsChangingTrail = false;
61     Если (bIsChangingTrail == false)
63       Записывает в bIsChangingTrail значение true
64       Если (FLevelEditorSequencerIntegration::Get().GetSequencers().Num() > 0)
66         Если (MotionTrailOptions->bShowTrails)
68           Вызывает LevelEditorPtr.Pin()->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->SelectActiveToolType(EToolSide::Left, TEXT("SequencerMotionTrail"))
69           Вызывает LevelEditorPtr.Pin()->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->ActivateTool(EToolSide::Left)
71         Иначе
73           Если (Cast<UMotionTrailTool>(LevelEditorPtr.Pin()->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->ActiveLeftTool))
75             Вызывает LevelEditorPtr.Pin()->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->DeactivateTool(EToolSide::Left, EToolShutdownType::Completed)
80       Иначе
82         Записывает в MotionTrailOptions->bShowTrails значение false
84       Записывает в bIsChangingTrail значение false
```

<a id="sym-180944"></a>

## USequencerToolsEditMode::USequencerToolsEditMode

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerToolsEditMode.cpp, строка 23 · function

```
USequencerToolsEditMode::USequencerToolsEditMode()
```

AST · строки 23–34

```
24 Инициализирует — : bDeactivateOnPIEStartStateToRestore(false) , bDeactivateOnSaveWorldToRestore(false)
28 Записывает в Info значение FEditorModeInfo( ModeName, LOCTEXT("ModeName", "Sequencer Tools"), FSlateIcon(), false )
```

<a id="sym-180945"></a>

## USequencerToolsEditMode::~USequencerToolsEditMode

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerToolsEditMode.cpp, строка 36 · function

```
USequencerToolsEditMode::~USequencerToolsEditMode()
```

AST · строки 36–39

```
37 Пустое тело функции.
```

<a id="sym-180946"></a>

## USequencerToolsEditMode::Enter

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerToolsEditMode.cpp, строка 41 · function

```
void USequencerToolsEditMode::Enter()
```

AST · строки 41–63

```
43 Вызывает Super::Enter()
45 Вызывает Owner->OnEditorModeIDChanged().AddUObject(this, &USequencerToolsEditMode::LocalOnModeActivated)
47 Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor"));
49 Если (LevelEditorModule)
51   Объявляет — TWeakPtr<ILevelEditor> LevelEditorPtr = LevelEditorModule->GetLevelEditorInstance();
53   Если (LevelEditorPtr.IsValid())
55     Вызывает LevelEditorPtr.Pin()->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->RegisterToolType(TEXT("SequencerMotionTrail"), NewObject<UMotionTrailToolBuilder>(this))
56     Вызывает LevelEditorPtr.Pin()->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->RegisterToolType(TEXT("SequencerPivotTool"), NewObject<USequencerPivotToolBuilder>(this))
57     Вызывает LevelEditorPtr.Pin()->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->ConfigureChangeTrackingMode(EToolChangeTrackingMode::FullUndoRedo)
60     Вызывает UE::TransformGizmoUtil::RegisterTransformGizmoContextObject(GetInteractiveToolsContext(EToolsContextScope::EdMode))
```

<a id="sym-180947"></a>

## USequencerToolsEditMode::Exit

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerToolsEditMode.cpp, строка 65 · function

```
void USequencerToolsEditMode::Exit()
```

AST · строки 65–84

```
67 Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor"));
69 Если (LevelEditorModule)
71   Объявляет — TWeakPtr<ILevelEditor> LevelEditorPtr = LevelEditorModule->GetLevelEditorInstance();
73   Если (LevelEditorPtr.IsValid())
75     Вызывает LevelEditorPtr.Pin()->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->UnregisterToolType(TEXT("SequencerMotionTrail"))
76     Вызывает LevelEditorPtr.Pin()->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->UnregisterToolType(TEXT("SequencerPivotTool"))
78     Вызывает UE::TransformGizmoUtil::DeregisterTransformGizmoContextObject(GetInteractiveToolsContext(EToolsContextScope::EdMode))
81 Вызывает Owner->OnEditorModeIDChanged().RemoveAll(this)
83 Вызывает Super::Exit()
```

<a id="sym-180948"></a>

## USequencerToolsEditMode::LocalOnModeActivated

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerToolsEditMode.cpp, строка 86 · function

```
void USequencerToolsEditMode::LocalOnModeActivated(const FEditorModeID & InID,bool bIsActive)
```

AST · строки 86–105

```
88 Если (InID == GetID())
90   Объявляет — UEditorInteractiveToolsContext* EditorInteractiveToolsContext = GetInteractiveToolsContext(EToolsContextScope::Editor);
91   Если (bIsActive)
93     Записывает в bDeactivateOnPIEStartStateToRestore значение EditorInteractiveToolsContext->GetDeactivateToolsOnPIEStart()
94     Вызывает EditorInteractiveToolsContext->SetDeactivateToolsOnPIEStart(false)
96     Записывает в bDeactivateOnSaveWorldToRestore значение EditorInteractiveToolsContext->GetDeactivateToolsOnSaveWorld()
97     Вызывает EditorInteractiveToolsContext->SetDeactivateToolsOnSaveWorld(false)
99   Иначе
101     Вызывает EditorInteractiveToolsContext->SetDeactivateToolsOnPIEStart(bDeactivateOnPIEStartStateToRestore)
102     Вызывает EditorInteractiveToolsContext->SetDeactivateToolsOnSaveWorld(bDeactivateOnSaveWorldToRestore)
```

<a id="sym-180949"></a>

## USequencerToolsEditMode::IsCompatibleWith

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerToolsEditMode.cpp, строка 107 · function

```
bool USequencerToolsEditMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 107–111

```
110 Возвращает true
```

<a id="sym-180950"></a>

## USequencerToolsEditMode::InputKey

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/SequencerToolsEditMode.cpp, строка 114 · function

```
bool USequencerToolsEditMode::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

AST · строки 114–136

```
116 Если (InEvent != IE_Released)
119   Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor")))
121     Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule->GetLevelEditorInstance().Pin();
123     Если (LevelEditor.IsValid())
125       Если (IBaseSequencerAnimTool* Tool = Cast<IBaseSequencerAnimTool>(LevelEditor->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->GetActiveTool(EToolSide::Left)))
127         Если (Tool->ProcessCommandBindings(InKey, (InEvent == IE_Repeat)))
129           Возвращает true
135 Возвращает UBaseLegacyWidgetEdMode::InputKey(InViewportClient, InViewport, InKey, InEvent)
```

<a id="sym-180951"></a>

## UE::SequencerAnimTools::FTrail::HandleObjectsChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/Trail.cpp, строка 10 · function

```
bool UE::SequencerAnimTools::FTrail::HandleObjectsChanged(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 10–18

```
12 Если (UObject*const* NewObject = ReplacementMap.Find(Owner.Get()))
14   Записывает в Owner значение *NewObject
15   Возвращает true
17 Возвращает false
```

<a id="sym-180952"></a>

## UE::SequencerAnimTools::IMPLEMENT_HIT_PROXY

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 32 · prototype

```
UE::SequencerAnimTools::IMPLEMENT_HIT_PROXY(HBaseTrailProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-180953"></a>

## UE::SequencerAnimTools::IMPLEMENT_HIT_PROXY

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 33 · prototype

```
UE::SequencerAnimTools::IMPLEMENT_HIT_PROXY(HNewMotionTrailProxy,HBaseTrailProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-180954"></a>

## UE::SequencerAnimTools::FTrail::GetColor

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 36 · function

```
void UE::SequencerAnimTools::FTrail::GetColor(const FFrameNumber & CurrentTime,FColorState & State)
```

AST · строки 36–73

```
38 Если (State.GetStyle() == EMotionTrailTrailStyle::Time)
40   Если (CurrentTime < State.SequencerTime)
42     Записывает в State.CalculatedColor значение State.Options->TimePreColor
44   Иначе
46     Записывает в State.CalculatedColor значение State.Options->TimePostColor
49 Иначе
49   Если (State.GetStyle() == EMotionTrailTrailStyle::Dashed)
52     Если (State.bFirstFrame == true)
54       Записывает в State.bFirstFrame значение false
57     Объявляет — const int32 Index = (CurrentTime.Value - State.StartFrame.Value) / State.TicksPerFrame.Value;
59     Если (Index % 2 == 0)
61       Записывает в State.CalculatedColor значение State.Options->DashPreColor
63     Иначе
65       Записывает в State.CalculatedColor значение State.Options->DashPostColor
68   Иначе
70     Записывает в State.CalculatedColor значение State.Options->DefaultColor
```

<a id="sym-180955"></a>

## UE::SequencerAnimTools::FTrailHierarchyRenderer::Render

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 75 · function

```
void UE::SequencerAnimTools::FTrailHierarchyRenderer::Render(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 75–119

```
78 Если (CachedOptions)
81   Объявляет — const FDateTime RenderStartTime = FDateTime::Now();
83   Объявляет — const int32 NumEvalTimes = int32((OwningHierarchy->GetViewFrameRange().GetUpperBoundValue().Value - OwningHierarchy->GetViewFrameRange().GetLowerBoundValue().Value) / OwningHierarchy->GetFramesPerFrame().Value) + 1;
84   Если (NumEvalTimes <= 1)
86     Завершает вызов без значения
88   Объявляет — int32 NumLinesReserveSize = int32(NumEvalTimes * OwningHierarchy->GetAllTrails().Num() * 1.3);
89   Вызывает PDI->AddReserveLines(SDPG_Foreground, NumLinesReserveSize)
91   Объявляет — FColorState ColorState;
92   Вызывает ColorState.Setup(OwningHierarchy)
93   Объявляет — const FCurrentFramesInfo* CurrentFramesInfo = OwningHierarchy->GetCurrentFramesInfo();
94   Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : OwningHierarchy->GetAllTrails())
96     Объявляет — FTrajectoryDrawInfo* CurDrawInfo = GuidTrailPair.Value->GetDrawInfo();
97     Если (CurDrawInfo && OwningHierarchy->GetVisibilityManager().IsTrailVisible(GuidTrailPair.Key, GuidTrailPair.Value.Get(), CachedOptions->bShowSelectedTrails))
99       Если (OwningHierarchy->IsTrailEvaluating(GuidTrailPair.Key, true))
101         Вызывает GuidTrailPair.Value->RenderEvaluating(GuidTrailPair.Key, View, PDI)
102         Переходит к следующей итерации — continue;
104       Если (GuidTrailPair.Value.Get()->GetCacheState() != ETrailCacheState::UpToDate)
106         Переходит к следующей итерации — continue;
110       Объявляет — const bool bTrailDirectlyEvaluating = OwningHierarchy->IsTrailEvaluating(GuidTrailPair.Key, false);
111       Вызывает GuidTrailPair.Value->ReadyToDrawTrail(ColorState, CurrentFramesInfo, bTrailDirectlyEvaluating, OwningHierarchy->GetVisibilityManager().IsTrailAlwaysVisible(GuidTrailPair.Key))
112       Вызывает GuidTrailPair.Value->Render(GuidTrailPair.Key, View, PDI, bTrailDirectlyEvaluating)
116   Объявляет — const FTimespan RenderTimespan = FDateTime::Now() - RenderStartTime;
117   Вызывает OwningHierarchy->GetTimingStats().Add("FTrailHierarchyRenderer::Render", RenderTimespan)
```

<a id="sym-180956"></a>

## UE::SequencerAnimTools::FTrailHierarchyRenderer::DrawHUD

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 121 · function

```
void UE::SequencerAnimTools::FTrailHierarchyRenderer::DrawHUD(const FSceneView * View,FCanvas * Canvas)
```

AST · строки 121–182

```
124 Если (CachedOptions && CachedOptions->bShowMarks)
126   Объявляет — const FDateTime DrawHUDStartTime = FDateTime::Now();
127   Объявляет — const FFrameNumber FramesPerMark = OwningHierarchy->GetFramesPerFrame();
129   Объявляет — const int32 NumMarksPerTrail = int32((OwningHierarchy->GetViewFrameRange().GetUpperBoundValue().Value - OwningHierarchy->GetViewFrameRange().GetLowerBoundValue().Value) / FramesPerMark.Value) + 1;
130   Если (NumMarksPerTrail <= 1)
132     Завершает вызов без значения
134   Объявляет — const int32 PredictedNumMarks = int32(NumMarksPerTrail * OwningHierarchy->GetAllTrails().Num() * 1.3);
136   Вызывает Canvas->GetBatchedElements(FCanvas::EElementType::ET_Line)->AddReserveLines(PredictedNumMarks)
137   Объявляет — FTrailScreenSpaceTransform Transform(View, Canvas->GetDPIScale());
138   Объявляет — const FCurrentFramesInfo* CurrentFramesInfo = OwningHierarchy->GetCurrentFramesInfo();
140   Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : OwningHierarchy->GetAllTrails())
142     Если (OwningHierarchy->GetVisibilityManager().IsTrailVisible(GuidTrailPair.Key, GuidTrailPair.Value.Get(), CachedOptions->bShowSelectedTrails))
144       Если (OwningHierarchy->IsTrailEvaluating(GuidTrailPair.Key, false) || GuidTrailPair.Value.Get()->GetCacheState() != ETrailCacheState::UpToDate)
146         Переходит к следующей итерации — continue;
148       Объявляет — TArray<FVector2D> Marks, MarkNormals;
149       Вызывает GuidTrailPair.Value->GetTickPointsForDisplay(Transform, *CurrentFramesInfo, false, Marks, MarkNormals)
150       Если (Marks.Num() > 0)
152         Объявляет — FColorState ColorState;
153         Вызывает ColorState.Setup(OwningHierarchy)
154         Объявляет — const FLinearColor Color = UMotionTrailToolOptions::GetTrailOptions()->MarkColor;
155         Объявляет — const FLinearColor CurrentFrameMarkColor = UMotionTrailToolOptions::GetTrailOptions()->CurrentFrameMarkColor;
156         Цикл — for (int32 Idx = 0; Idx < Marks.Num(); Idx++)
158           Объявляет — const FFrameNumber Frame = CurrentFramesInfo->CurrentFrameTimes.CalculateFrame(Idx);
160           Объявляет — const FVector2D StartPoint = Marks[Idx] - MarkNormals[Idx] * UMotionTrailToolOptions::GetTrailOptions()->MarkSize;
161           Объявляет — const FVector2D EndPoint = Marks[Idx] + MarkNormals[Idx] * UMotionTrailToolOptions::GetTrailOptions()->MarkSize;
162           Объявляет — FCanvasLineItem LineItem = FCanvasLineItem(StartPoint, EndPoint);
163           Если (ColorState.SequencerTime != Frame)
165             Вызывает LineItem.SetColor(Color)
167           Иначе
169             Вызывает LineItem.SetColor(CurrentFrameMarkColor)
171           Вызывает Canvas->DrawItem(LineItem)
175     Вызывает GuidTrailPair.Value->DrawHUD(View, Canvas)
179   Объявляет — const FTimespan DrawHUDTimespan = FDateTime::Now() - DrawHUDStartTime;
180   Вызывает OwningHierarchy->GetTimingStats().Add("FTrailHierarchyRenderer::DrawHUD", DrawHUDTimespan)
```

<a id="sym-180957"></a>

## UE::SequencerAnimTools::STrailOptionsPopup::SLATE_BEGIN_ARGS

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 188 · function

```
UE::SequencerAnimTools::STrailOptionsPopup::SLATE_BEGIN_ARGS(STrailOptionsPopup)
```

AST · строки 188–189

```
189 Пустое тело функции.
```

<a id="sym-180958"></a>

## UE::SequencerAnimTools::STrailOptionsPopup::SetPinned

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 201 · function

```
void UE::SequencerAnimTools::STrailOptionsPopup::SetPinned(ECheckBoxState NewState)
```

AST · строки 201–225

```
203 Объявляет — UMotionTrailToolOptions* Settings = UMotionTrailToolOptions::GetTrailOptions();
204 Если (NewState == ECheckBoxState::Checked)
206   Вызывает Settings->PinSelection()
208 Иначе
210   Если (Settings->GetNumPinned() > 0)
212     Цикл — for (int32 Index = 0; Index < Settings->GetNumPinned(); ++Index)
214       Если (UMotionTrailToolOptions::FPinnedTrail* Trail = Settings->GetPinnedTrail(Index))
216         Если (Trail->TrailGuid == TrailGuid)
218           Вызывает Settings->DeletePinned(Index)
219           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-180959"></a>

## UE::SequencerAnimTools::STrailOptionsPopup::IsTrailAlwaysVisible

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 226 · function

```
ECheckBoxState UE::SequencerAnimTools::STrailOptionsPopup::IsTrailAlwaysVisible() const
```

AST · строки 226–233

```
228 Если (VisibilityManager)
230   Возвращает VisibilityManager->IsTrailAlwaysVisible(TrailGuid) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
232 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-180960"></a>

## UE::SequencerAnimTools::STrailOptionsPopup::ShowOptions

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 235 · function

```
FReply UE::SequencerAnimTools::STrailOptionsPopup::ShowOptions()
```

AST · строки 235–240

```
237 Объявляет — const FName ControlRigMotionTrailTab("ControlRigMotionTrailTab");
238 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(ControlRigMotionTrailTab)
239 Возвращает FReply::Handled()
```

<a id="sym-180961"></a>

## UE::SequencerAnimTools::STrailOptionsPopup::Construct

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 242 · function

```
void UE::SequencerAnimTools::STrailOptionsPopup::Construct(const FArguments & InArgs)
```

AST · строки 242–281

```
244 Записывает в VisibilityManager значение InArgs._InVisibilityManager
245 Записывает в TrailGuid значение InArgs._InTrailGuid
247 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Menu.Background"))) .Padding(5) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 1.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .OnCheckStateChanged(this, &STrailOptionsPopup::SetPinned) .IsChecked(this, &STrailOptionsPopup::IsTrailAlwaysVisible) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .AutoWrapText(true) .Text(LOCTEXT("Pinned", "Pinned")) ] ] ] ]
```

<a id="sym-180962"></a>

## UE::SequencerAnimTools::FTrailHierarchy::OpenContextMenu

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 284 · function

```
void UE::SequencerAnimTools::FTrailHierarchy::OpenContextMenu(const FGuid & TrailGuid)
```

AST · строки 284–309

```
285 Пустое тело функции.
```

<a id="sym-180963"></a>

## UE::SequencerAnimTools::FTrailHierarchy::IsHitByClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 311 · function

```
bool UE::SequencerAnimTools::FTrailHierarchy::IsHitByClick(HHitProxy * InHitProxy)
```

AST · строки 311–322

```
313 Если (InHitProxy)
315   Если (HBaseTrailProxy* HitProxy = HitProxyCast<HBaseTrailProxy>(InHitProxy))
317     Возвращает true
321 Возвращает false
```

<a id="sym-180964"></a>

## UE::SequencerAnimTools::FTrailHierarchy::HandleClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 324 · function

```
bool UE::SequencerAnimTools::FTrailHierarchy::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy,FInputClick Click)
```

AST · строки 324–363

```
326 Объявляет — bool bClickIsHandled = false;
328 Если (HNewMotionTrailProxy* HitProxy = HitProxyCast<HNewMotionTrailProxy>(InHitProxy))
330   Если (Click.bIsRightMouse)
332     Вызывает OpenContextMenu(HitProxy->Guid)
333     Возвращает true
338 Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair :GetAllTrails())
340   Объявляет — bool bIsClickHandled = GuidTrailPair.Value->HandleClick(GuidTrailPair.Key, InViewportClient, InHitProxy, Click);
341   Если (bIsClickHandled)
343     Записывает в bClickIsHandled значение true
347 Если (bClickIsHandled)
349   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("HandleClick", "Handle Click"), !GIsTransacting);
351   Если (UMotionTrailToolOptions::GetTrailOptions()->bShowSelectedTrails == false && Click.bShiftIsDown == false)
354     Если (FControlRigEditMode* ControlRigEditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName)))
356       Вызывает ControlRigEditMode->ClearSelection()
362 Возвращает bClickIsHandled
```

<a id="sym-180965"></a>

## UE::SequencerAnimTools::FTrailHierarchy::IsAnythingSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 365 · function

```
bool UE::SequencerAnimTools::FTrailHierarchy::IsAnythingSelected() const
```

AST · строки 365–376

```
367 Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
369   Объявляет — bool bHandled = GuidTrailPair.Value->IsAnythingSelected();
370   Если (bHandled)
372     Возвращает true
375 Возвращает false
```

<a id="sym-180966"></a>

## UE::SequencerAnimTools::FTrailHierarchy::IsAnythingSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 378 · function

```
bool UE::SequencerAnimTools::FTrailHierarchy::IsAnythingSelected(FVector & OutVectorPosition,FQuat & OutRotation) const
```

AST · строки 378–408

```
380 Записывает в OutVectorPosition значение FVector::ZeroVector
381 Записывает в OutRotation значение FQuat::Identity
382 Объявляет — int NumSelected = 0;
383 Объявляет — TOptional<FQuat> NewRotation;
384 Объявляет — FQuat LocalRotation;
385 Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
387   Объявляет — FVector Location;
388   Объявляет — bool bHandled = GuidTrailPair.Value->IsAnythingSelected(Location,LocalRotation);
389   Если (bHandled)
391     Обновляет OutVectorPosition операцией += с Location
392     Если (NewRotation.IsSet() == false)
394       Записывает в NewRotation значение LocalRotation
396     Операция — ++NumSelected
400 Если (NumSelected > 0)
402   Обновляет OutVectorPosition операцией /= с (double)NumSelected
403   Записывает в OutRotation значение NewRotation.GetValue()
406 Возвращает (NumSelected > 0)
```

<a id="sym-180967"></a>

## UE::SequencerAnimTools::FTrailHierarchy::IsAnythingSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 410 · function

```
bool UE::SequencerAnimTools::FTrailHierarchy::IsAnythingSelected(TArray<FVector> & OutVectorPositions,bool bAllPositions) const
```

AST · строки 410–431

```
412 Вызывает OutVectorPositions.SetNum(0)
413 Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
415   Если (bAllPositions == false)
417     Объявляет — FVector Location;
418     Объявляет — FQuat Rotation;
419     Объявляет — bool bHandled = GuidTrailPair.Value->IsAnythingSelected(Location,Rotation);
420     Если (bHandled)
422       Вызывает OutVectorPositions.Add(Location)
425   Иначе
427     Вызывает GuidTrailPair.Value->IsAnythingSelected(OutVectorPositions)
430 Возвращает (OutVectorPositions.Num() > 0)
```

<a id="sym-180968"></a>

## UE::SequencerAnimTools::FTrailHierarchy::IsSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 434 · function

```
bool UE::SequencerAnimTools::FTrailHierarchy::IsSelected(const FGuid & Key) const
```

AST · строки 434–442

```
436 Объявляет — const TUniquePtr<FTrail>* Trail = GetAllTrails().Find(Key);
437 Если (Trail != nullptr)
439   Возвращает (*Trail)->IsAnythingSelected()
441 Возвращает false
```

<a id="sym-180969"></a>

## UE::SequencerAnimTools::FTrailHierarchy::SelectNone

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 443 · function

```
void UE::SequencerAnimTools::FTrailHierarchy::SelectNone()
```

AST · строки 443–449

```
445 Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
447   Вызывает GuidTrailPair.Value->SelectNone()
```

<a id="sym-180970"></a>

## UE::SequencerAnimTools::FTrailHierarchy::TranslateSelectedKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 450 · function

```
void UE::SequencerAnimTools::FTrailHierarchy::TranslateSelectedKeys(bool bRight)
```

AST · строки 450–456

```
452 Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
454   Вызывает GuidTrailPair.Value->TranslateSelectedKeys(bRight)
```

<a id="sym-180971"></a>

## UE::SequencerAnimTools::FTrailHierarchy::DeleteSelectedKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 458 · function

```
void UE::SequencerAnimTools::FTrailHierarchy::DeleteSelectedKeys()
```

AST · строки 458–464

```
460 Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
462   Вызывает GuidTrailPair.Value->DeleteSelectedKeys()
```

<a id="sym-180972"></a>

## UE::SequencerAnimTools::FTrailHierarchy::IsVisible

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 466 · function

```
bool UE::SequencerAnimTools::FTrailHierarchy::IsVisible(const FGuid & Key) const
```

AST · строки 466–473

```
468 Если (UMotionTrailToolOptions::GetTrailOptions()->bShowSelectedTrails == true)
470   Возвращает AllTrails.Contains(Key)
472 Иначе
472   Возвращает VisibilityManager.IsTrailAlwaysVisible(Key)
```

<a id="sym-180973"></a>

## UE::SequencerAnimTools::FTrailHierarchy::IsAlwaysVisible

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 475 · function

```
bool UE::SequencerAnimTools::FTrailHierarchy::IsAlwaysVisible(const FGuid Key) const
```

Возвращает результат VisibilityManager.IsTrailAlwaysVisible с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–478

```
477 Возвращает VisibilityManager.IsTrailAlwaysVisible(Key)
```

<a id="sym-180974"></a>

## UE::SequencerAnimTools::FTrailHierarchy::BoxSelect

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 480 · function

```
bool UE::SequencerAnimTools::FTrailHierarchy::BoxSelect(FBox & InBox,bool InSelect)
```

AST · строки 480–492

```
482 Объявляет — bool bIsHandled = false;
483 Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
485   Объявляет — bool bHandled = GuidTrailPair.Value->BoxSelect(InBox,InSelect);
486   Если (bHandled)
488     Записывает в bIsHandled значение true
491 Возвращает bIsHandled
```

<a id="sym-180975"></a>

## UE::SequencerAnimTools::FTrailHierarchy::FrustumSelect

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 493 · function

```
bool UE::SequencerAnimTools::FTrailHierarchy::FrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,bool InSelect)
```

AST · строки 493–505

```
495 Объявляет — bool bIsHandled = false;
496 Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
498   Объявляет — bool bHandled = GuidTrailPair.Value->FrustumSelect(InFrustum,InViewportClient,InSelect);
499   Если (bHandled)
501     Записывает в bIsHandled значение true
504 Возвращает bIsHandled
```

<a id="sym-180976"></a>

## UE::SequencerAnimTools::FTrailHierarchy::StartTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 508 · function

```
bool UE::SequencerAnimTools::FTrailHierarchy::StartTracking()
```

AST · строки 508–520

```
510 Объявляет — bool bIsHandled = false;
511 Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
513   Объявляет — bool bHandled = GuidTrailPair.Value->StartTracking();
514   Если (bHandled)
516     Записывает в bIsHandled значение true
519 Возвращает bIsHandled
```

<a id="sym-180977"></a>

## UE::SequencerAnimTools::FTrailHierarchy::ApplyDelta

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 522 · function

```
bool UE::SequencerAnimTools::FTrailHierarchy::ApplyDelta(const FVector & Pos,const FRotator & Rot,const FVector & WidgetLocation,bool bApplyToOffset)
```

AST · строки 522–534

```
524 Объявляет — bool bIsHandled = false;
525 Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
527   Объявляет — bool bHandled = GuidTrailPair.Value->ApplyDelta(Pos,Rot,WidgetLocation,bApplyToOffset);
528   Если (bHandled)
530     Записывает в bIsHandled значение true
533 Возвращает bIsHandled
```

<a id="sym-180978"></a>

## UE::SequencerAnimTools::FTrailHierarchy::EndTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 536 · function

```
bool UE::SequencerAnimTools::FTrailHierarchy::EndTracking()
```

AST · строки 536–548

```
538 Объявляет — bool bIsHandled = false;
539 Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
541   Объявляет — bool bHandled = GuidTrailPair.Value->EndTracking();
542   Если (bHandled)
544     Записывает в bIsHandled значение true
547 Возвращает bIsHandled
```

<a id="sym-180979"></a>

## UE::SequencerAnimTools::FTrailHierarchy::CalculateEvalRangeArray

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 551 · function

```
void UE::SequencerAnimTools::FTrailHierarchy::CalculateEvalRangeArray()
```

AST · строки 551–565

```
554 Записывает в TicksPerSegment значение GetFramesPerFrame()
556 Если (LastTicksPerSegment != TicksPerSegment || TickEvalRange != LastTickEvalRange)
558   Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
560     Вызывает GuidTrailPair.Value->ForceEvaluateNextTick()
562   Записывает в LastTicksPerSegment значение TicksPerSegment
563   Записывает в LastTickEvalRange значение TickEvalRange
```

<a id="sym-180980"></a>

## UE::SequencerAnimTools::FTrailHierarchy::Update

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 566 · function

```
void UE::SequencerAnimTools::FTrailHierarchy::Update()
```

AST · строки 566–617

```
569 Объявляет — const FDateTime UpdateStartTime = FDateTime::Now();
571 Вызывает CalculateEvalRangeArray()
572 Вызывает VisibilityManager.InactiveMask.Reset()
573 Объявляет — TArray<FGuid> DeadTrails;
575 Объявляет — const bool bCheckForChange = CheckForChanges();
577 Перебор — for (const TPair<FGuid, TUniquePtr<FTrail>>& GuidTrailPair : GetAllTrails())
580   Объявляет — const FGuid CurGuid = GuidTrailPair.Key;
581   Объявляет — FTrail::FNewSceneContext SceneContext = { bCheckForChange, CurGuid, this };
586   Если (!AllTrails.Contains(CurGuid))
588     Переходит к следующей итерации — continue;
591   Если (IsVisible(GuidTrailPair.Key) == false)
593     Переходит к следующей итерации — continue;
596   Объявляет — FTrailCurrentStatus Status = AllTrails[CurGuid]->UpdateTrail(SceneContext);
598   Если (Status.CacheState == ETrailCacheState::Dead)
600     Вызывает DeadTrails.Add(CurGuid)
602   Если (Status.CacheState == ETrailCacheState::NotUpdated)
604     Вызывает VisibilityManager.InactiveMask.Add(CurGuid)
609 Перебор — for (const FGuid& TrailGuid : DeadTrails)
611   Вызывает RemoveTrail(TrailGuid)
614 Объявляет — const FTimespan UpdateTimespan = FDateTime::Now() - UpdateStartTime;
615 Вызывает TimingStats.Add("FTrailHierarchy::Update", UpdateTimespan)
```

<a id="sym-180981"></a>

## UE::SequencerAnimTools::FTrailHierarchy::AddTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 619 · function

```
void UE::SequencerAnimTools::FTrailHierarchy::AddTrail(const FGuid & Key,TUniquePtr<FTrail> && TrailPtr)
```

AST · строки 619–622

```
621 Вызывает AllTrails.Add(Key, MoveTemp(TrailPtr))
```

<a id="sym-180982"></a>

## UE::SequencerAnimTools::FTrailHierarchy::RemoveTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 624 · function

```
void UE::SequencerAnimTools::FTrailHierarchy::RemoveTrail(const FGuid & Key)
```

Передаёт управление AllTrails.Remove с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 624–627

```
626 Вызывает AllTrails.Remove(Key)
```

<a id="sym-180983"></a>

## UE::SequencerAnimTools::FTrailHierarchy::RemoveTrailIfNotAlwaysVisible

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrailHierarchy.cpp, строка 629 · function

```
void UE::SequencerAnimTools::FTrailHierarchy::RemoveTrailIfNotAlwaysVisible(const FGuid & Key)
```

AST · строки 629–635

```
631 Если (IsAlwaysVisible(Key) == false)
633   Вызывает RemoveTrail(Key)
```

<a id="sym-180984"></a>

## UE::SequencerAnimTools::FTrailScreenSpaceTransform::ProjectPoint

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrajectoryDrawInfo.cpp, строка 25 · function

```
TOptional<FVector2D> UE::SequencerAnimTools::FTrailScreenSpaceTransform::ProjectPoint(const FVector & Point) const
```

AST · строки 25–39

```
28 Объявляет — FVector2D PixelLocation;
29 Объявляет — const FVector4 ScreenPoint = View->WorldToScreen(Point);
30 Если (ScreenPoint.W > 0.0)
32   Если (View->ScreenToPixel(ScreenPoint, PixelLocation))
34     Обновляет PixelLocation операцией /= с DPIScale
35     Возвращает PixelLocation
38 Возвращает TOptional<FVector2D>()
```

<a id="sym-180985"></a>

## UE::SequencerAnimTools::FFrameCalculator::SetUpFrameCalculator

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrajectoryDrawInfo.cpp, строка 47 · function

```
void UE::SequencerAnimTools::FFrameCalculator::SetUpFrameCalculator(const UE::AIE::FFrameTimeByIndex & InCurrentFrameTimes,TRange<FFrameNumber> ViewRange)
```

AST · строки 47–69

```
49 Записывает в CurrentFrameTimes значение InCurrentFrameTimes
51 Если (ViewRange.GetLowerBoundValue() < InCurrentFrameTimes.StartFrame)
53   Вызывает ViewRange.SetLowerBoundValue(InCurrentFrameTimes.StartFrame)
55 Если (ViewRange.GetUpperBoundValue() > InCurrentFrameTimes.EndFrame)
57   Вызывает ViewRange.SetUpperBoundValue(InCurrentFrameTimes.EndFrame)
60 Объявляет — TRange<FFrameNumber> Range = ViewRange;
61 Вызывает Ranges.SetNum(0)
62 Вызывает Ranges.Add(Range)
63 Записывает в CurrentRangeStartIndex значение 0
64 Записывает в CurrentRangeEndIndex значение InCurrentFrameTimes.NumFrames - 1
66 Вызывает Reset()
67 Вызывает CalculateStartEndIndices()
68 Записывает в NumOfBuckets значение FMath::FloorToInt32((float)(CurrentRangeEndIndex + 1 - CurrentRangeStartIndex) / (float)(IndicesToCalculatePerBucket)) + 1
```

<a id="sym-180986"></a>

## UE::SequencerAnimTools::FFrameCalculator::CalculateStartEndIndices

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrajectoryDrawInfo.cpp, строка 71 · function

```
void UE::SequencerAnimTools::FFrameCalculator::CalculateStartEndIndices()
```

AST · строки 71–80

```
73 Если (CurrentRange < Ranges.Num())
75   Объявляет — TRange<FFrameNumber>& Range = Ranges[CurrentRange];
76   Записывает в CurrentRangeStartIndex значение CurrentFrameTimes.CalculateIndex(Range.GetLowerBoundValue())
77   Записывает в CurrentRangeEndIndex значение CurrentFrameTimes.CalculateIndex(Range.GetUpperBoundValue())
```

<a id="sym-180987"></a>

## UE::SequencerAnimTools::FFrameCalculator::AddMustHaveIndices

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrajectoryDrawInfo.cpp, строка 81 · function

```
void UE::SequencerAnimTools::FFrameCalculator::AddMustHaveIndices(const TArray<int32> & InMustHaveIndices)
```

Выполняет присваивание MustHaveIndices из InMustHaveIndices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в MustHaveIndices значение InMustHaveIndices
```

<a id="sym-180988"></a>

## UE::SequencerAnimTools::FFrameCalculator::Reset

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrajectoryDrawInfo.cpp, строка 86 · function

```
void UE::SequencerAnimTools::FFrameCalculator::Reset()
```

AST · строки 86–91

```
88 Записывает в CurrentRange значение 0
89 Записывает в CurrentBucket значение 0
90 Вызывает IndicesToCalculate.SetNum(0)
```

<a id="sym-180989"></a>

## UE::SequencerAnimTools::FFrameCalculator::CalculateIndices

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrajectoryDrawInfo.cpp, строка 95 · function

```
bool UE::SequencerAnimTools::FFrameCalculator::CalculateIndices()
```

AST · строки 95–133

```
97 Вызывает IndicesToCalculate.SetNum(0)
99 Если (FSlateApplication::Get().GetPressedMouseButtons().Contains(EKeys::LeftMouseButton) == true || FSlateApplication::Get().GetPressedMouseButtons().Contains(EKeys::MiddleMouseButton) == true || FSlateApplication::Get().GetPressedMouseButtons().Contains(EKeys::RightMouseButton) == true )
104   Записывает в CurrentBucket значение -1
105   Записывает в CurrentRange значение 0
106   Возвращает true
108 Если (CurrentBucket == -1 && MustHaveIndices.Num() > 0)
110   Вызывает IndicesToCalculate.Append(MustHaveIndices)
111   Операция — ++CurrentBucket
114 Цикл — for (int32 Index = 0; Index < IndicesToCalculatePerBucket; ++Index)
116   Объявляет — const int32 CalculatedIndex = CurrentRangeStartIndex + CurrentBucket + (Index * NumOfBuckets);
117   Если (CalculatedIndex <= CurrentRangeEndIndex)
119     Вызывает IndicesToCalculate.Add(CalculatedIndex)
122 Операция — ++CurrentBucket
123 Если (CurrentBucket > NumOfBuckets)
125   Операция — ++CurrentRange
126   Если (CurrentRange >= Ranges.Num())
128     Возвращает false
130   Вызывает CalculateStartEndIndices()
132 Возвращает true
```

<a id="sym-180990"></a>

## UE::SequencerAnimTools::FCurrentFramesInfo::SetViewRange

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrajectoryDrawInfo.cpp, строка 140 · function

```
void UE::SequencerAnimTools::FCurrentFramesInfo::SetViewRange(const TRange<FFrameNumber> & InViewRange,bool bInViewRangeIsEvalRange)
```

AST · строки 140–144

```
142 Записывает в ViewRange значение InViewRange
143 Записывает в bViewRangeIsEvalRange значение bInViewRangeIsEvalRange
```

<a id="sym-180991"></a>

## UE::SequencerAnimTools::FCurrentFramesInfo::SetUpFrameTimes

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrajectoryDrawInfo.cpp, строка 145 · function

```
void UE::SequencerAnimTools::FCurrentFramesInfo::SetUpFrameTimes(const TRange<FFrameNumber> & InEvalFrameRange,const FFrameNumber & InFrameStep)
```

AST · строки 145–153

```
147 Записывает в CurrentFrameTimes значение UE::AIE::FFrameTimeByIndex(InEvalFrameRange.GetLowerBoundValue(), InEvalFrameRange.GetUpperBoundValue(), InFrameStep)
148 Вызывает SortedTransformIndices.Reserve(CurrentFrameTimes.NumFrames)
149 Вызывает TransformIndices.Reserve(CurrentFrameTimes.NumFrames)
150 Вызывает TransformIndices.Reset()
152 Вызывает FrameCalculator.SetUpFrameCalculator(CurrentFrameTimes, InEvalFrameRange)
```

<a id="sym-180992"></a>

## UE::SequencerAnimTools::FCurrentFramesInfo::AddMustHaveTimes

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrajectoryDrawInfo.cpp, строка 155 · function

```
void UE::SequencerAnimTools::FCurrentFramesInfo::AddMustHaveTimes(const TSet<FFrameNumber> & InMustHaveTimes,const FFrameNumber & CurrentFrame)
```

AST · строки 155–170

```
157 Объявляет — TArray<int32> MustHaveIndices;
158 Объявляет — int32 CurrentIndex = CurrentFrameTimes.CalculateIndex(CurrentFrame);
159 Перебор — for (const FFrameNumber& FrameNumber : InMustHaveTimes)
161   Объявляет — int32 Index = CurrentFrameTimes.CalculateIndex(FrameNumber);
162   Если (Index != CurrentIndex)
164     Вызывает MustHaveIndices.Add(Index)
168 Вызывает MustHaveIndices.Add(CurrentIndex)
169 Вызывает FrameCalculator.AddMustHaveIndices(MustHaveIndices)
```

<a id="sym-180993"></a>

## UE::SequencerAnimTools::FCurrentFramesInfo::IndicesToCalculate

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrajectoryDrawInfo.cpp, строка 172 · function

```
const TArray<int32> & UE::SequencerAnimTools::FCurrentFramesInfo::IndicesToCalculate() const
```

Границы Ctags · строки 172–175

```
174 Возвращает FrameCalculator.IndicesToCalculate
```

<a id="sym-180994"></a>

## UE::SequencerAnimTools::FCurrentFramesInfo::KeepCalculating

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrajectoryDrawInfo.cpp, строка 177 · function

```
bool UE::SequencerAnimTools::FCurrentFramesInfo::KeepCalculating()
```

AST · строки 177–188

```
179 Объявляет — const bool bKeep = FrameCalculator.CalculateIndices();
180 Перебор — for (int32 Index : FrameCalculator.IndicesToCalculate)
182   Объявляет — const FFrameNumber FrameNumber = CurrentFrameTimes.CalculateFrame(Index);
183   Вызывает SortedTransformIndices.Add(Index, FrameNumber)
185 Вызывает SortedTransformIndices.GenerateKeyArray(TransformIndices)
186 Вызывает SortedTransformIndices.GenerateValueArray(CurrentFrames)
187 Возвращает bKeep
```

<a id="sym-180995"></a>

## UE::SequencerAnimTools::FCurrentFramesInfo::Reset

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrajectoryDrawInfo.cpp, строка 190 · function

```
void UE::SequencerAnimTools::FCurrentFramesInfo::Reset()
```

AST · строки 190–196

```
192 Вызывает FrameCalculator.Reset()
193 Вызывает SortedTransformIndices.Reset()
194 Вызывает TransformIndices.Reset()
195 Вызывает CurrentFrames.SetNum(0)
```

<a id="sym-180996"></a>

## UE::SequencerAnimTools::FTrajectoryDrawInfo::GetTrajectoryPointsForDisplay

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrajectoryDrawInfo.cpp, строка 203 · function

```
void UE::SequencerAnimTools::FTrajectoryDrawInfo::GetTrajectoryPointsForDisplay(const FTransform & OffsetTransform,const FTransform & ParentSpaceTransform,const FCurrentFramesInfo & InCurrentFramesInfo,bool bIsEvaluating,TArray<FVector> & OutPoints,TArray<FFrameNumber> & OutFrames)
```

AST · строки 203–269

```
205 Если (ArrayOfTransforms.IsValid() == false || ArrayOfTransforms->Transforms.Num() == 0 || InCurrentFramesInfo.TransformIndices.Num() == 0 || InCurrentFramesInfo.TransformIndices.Num() != InCurrentFramesInfo.CurrentFrames.Num())
207   Завершает вызов без значения
211 Если (bIsEvaluating == false )
213   Вызывает OutPoints.Reserve(InCurrentFramesInfo.TransformIndices.Num())
214   Вызывает OutPoints.SetNum(0)
215   Вызывает OutFrames.Reserve(InCurrentFramesInfo.TransformIndices.Num())
216   Вызывает OutFrames.SetNum(0)
217   Объявляет — const int32 StartIndex = InCurrentFramesInfo.CurrentFrameTimes.CalculateIndex(InCurrentFramesInfo.ViewRange.GetLowerBoundValue());
218   Объявляет — const int32 EndIndex = InCurrentFramesInfo.CurrentFrameTimes.CalculateIndex(InCurrentFramesInfo.ViewRange.GetUpperBoundValue());
219   Цикл — for (int64 Index = StartIndex; Index <= EndIndex; ++Index)
221     Объявляет — const FFrameNumber Frame = InCurrentFramesInfo.CurrentFrameTimes.CalculateFrame(Index);
222     Объявляет — FVector Position = ParentSpaceTransform.TransformPosition(ArrayOfTransforms->Transforms[Index].GetLocation());
223     Записывает в Position значение OffsetTransform.TransformPosition(Position)
224     Вызывает OutPoints.Add(Position)
225     Вызывает OutFrames.Add(Frame)
228 Иначе
230   Если (InCurrentFramesInfo.bViewRangeIsEvalRange)
232     Вызывает OutPoints.SetNum(InCurrentFramesInfo.TransformIndices.Num())
233     Вызывает OutFrames.SetNum(InCurrentFramesInfo.TransformIndices.Num())
234     Цикл — for (int32 Index = 0; Index < InCurrentFramesInfo.TransformIndices.Num(); ++Index)
236       Объявляет — const int32 TransformIndex = InCurrentFramesInfo.TransformIndices[Index];
237       Объявляет — FVector Position = ParentSpaceTransform.TransformPosition(ArrayOfTransforms->Transforms[TransformIndex].GetLocation());
238       Записывает в Position значение OffsetTransform.TransformPosition(Position)
239       Записывает в OutPoints[Index] значение Position
240       Записывает в OutFrames[Index] значение InCurrentFramesInfo.CurrentFrames[Index]
243   Иначе
245     Вызывает OutPoints.Reserve(InCurrentFramesInfo.TransformIndices.Num())
246     Вызывает OutPoints.SetNum(0)
247     Вызывает OutFrames.Reserve(InCurrentFramesInfo.TransformIndices.Num())
248     Вызывает OutFrames.SetNum(0)
249     Объявляет — const int32 StartIndex = InCurrentFramesInfo.CurrentFrameTimes.CalculateIndex(InCurrentFramesInfo.ViewRange.GetLowerBoundValue());
250     Объявляет — const int32 EndIndex = InCurrentFramesInfo.CurrentFrameTimes.CalculateIndex(InCurrentFramesInfo.ViewRange.GetUpperBoundValue());
251     Цикл — for (int32 Index = 0; Index < InCurrentFramesInfo.TransformIndices.Num(); ++Index)
253       Объявляет — const int32 TransformIndex = InCurrentFramesInfo.TransformIndices[Index];
254       Если (TransformIndex >= StartIndex && TransformIndex <= EndIndex)
256         Объявляет — FVector Position = ParentSpaceTransform.TransformPosition(ArrayOfTransforms->Transforms[TransformIndex].GetLocation());
257         Записывает в Position значение OffsetTransform.TransformPosition(Position)
258         Вызывает OutPoints.Add(Position)
259         Вызывает OutFrames.Add(InCurrentFramesInfo.CurrentFrames[Index])
262       Иначе
262         Если (TransformIndex > EndIndex)
264           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-180997"></a>

## UE::SequencerAnimTools::FTrajectoryDrawInfo::GetTickPointsForDisplay

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrajectoryDrawInfo.cpp, строка 271 · function

```
void UE::SequencerAnimTools::FTrajectoryDrawInfo::GetTickPointsForDisplay(const FTransform & OffsetTransform,const FTransform & ParentSpaceTransform,const FTrailScreenSpaceTransform & InScreenSpaceTransform,const FCurrentFramesInfo & InCurrentFramesInfo,bool bIsEvaluating,TArray<FVector2D> & Ticks,TArray<FVector2D> & TickNormals)
```

AST · строки 271–299

```
273 Если (ArrayOfTransforms.IsValid() == false || ArrayOfTransforms->Transforms.Num() == 0 || InCurrentFramesInfo.TransformIndices.Num() == 0 || InCurrentFramesInfo.TransformIndices.Num() != InCurrentFramesInfo.CurrentFrames.Num())
275   Завершает вызов без значения
277 Объявляет — const FVector PrevInterpolated = GetPoint(OffsetTransform, ParentSpaceTransform, InCurrentFramesInfo, InCurrentFramesInfo.CurrentFrameTimes.StartFrame);
278 Объявляет — TOptional<FVector2D> PrevProjected = InScreenSpaceTransform.ProjectPoint(PrevInterpolated);
279 Объявляет — const int32 StartIndex = InCurrentFramesInfo.CurrentFrameTimes.CalculateIndex(InCurrentFramesInfo.ViewRange.GetLowerBoundValue());
280 Объявляет — const int32 EndIndex = InCurrentFramesInfo.CurrentFrameTimes.CalculateIndex(InCurrentFramesInfo.ViewRange.GetUpperBoundValue());
281 Цикл — for (int64 Index = StartIndex; Index < EndIndex; ++Index)
283   Объявляет — const FFrameNumber Frame = InCurrentFramesInfo.CurrentFrameTimes.CalculateFrame(Index);
284   Объявляет — FVector Interpolated = GetPoint(OffsetTransform, ParentSpaceTransform, InCurrentFramesInfo, Frame);
286   Объявляет — TOptional<FVector2D> Projected = InScreenSpaceTransform.ProjectPoint(Interpolated);
288   Если (Projected && PrevProjected)
290     Вызывает Ticks.Add(Projected.GetValue())
292     Объявляет — FVector2D Diff = Projected.GetValue() - PrevProjected.GetValue();
293     Вызывает Diff.Normalize()
295     Вызывает TickNormals.Add(FVector2D(-Diff.Y, Diff.X))
297   Записывает в PrevProjected значение Projected
```

<a id="sym-180998"></a>

## UE::SequencerAnimTools::FTrajectoryDrawInfo::GetPoint

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Private/TrajectoryDrawInfo.cpp, строка 301 · function

```
FVector UE::SequencerAnimTools::FTrajectoryDrawInfo::GetPoint(const FTransform & OffsetTransform,const FTransform & ParentSpaceTransform,const FCurrentFramesInfo & InCurrentFramesInfo,const FFrameNumber & InTime)
```

AST · строки 301–312

```
303 Если (InCurrentFramesInfo.TransformIndices.Num() > 0 && (InCurrentFramesInfo.TransformIndices.Num() == InCurrentFramesInfo.CurrentFrames.Num()))
305   Объявляет — FTransform Transform = ArrayOfTransforms->Interp(InTime, InCurrentFramesInfo.TransformIndices, InCurrentFramesInfo.CurrentFrames);
306   Объявляет — FVector Position = ParentSpaceTransform.TransformPosition(Transform.GetLocation());
307   Записывает в Position значение OffsetTransform.TransformPosition(Position)
309   Возвращает Position
311 Возвращает FVector(0.0,0.0,0.0)
```

<a id="sym-180999"></a>

## IBaseSequencerAnimTool::GENERATED_IINTERFACE_BODY

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/BaseSequencerAnimTool.h, строка 25 · function

```
IBaseSequencerAnimTool::GENERATED_IINTERFACE_BODY()
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 25–26

```
26 Возвращает false
```

<a id="sym-181000"></a>

## FSequencerAnimToolHelpers::CreateGizmo

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/BaseSequencerAnimTool.h, строка 40 · prototype

```
UE_API void FSequencerAnimToolHelpers::CreateGizmo(const FGizmoData & InData,TObjectPtr<UCombinedTransformGizmo> & OutCombinedGizmo,TObjectPtr<UTransformGizmo> & OutTRSGizmo)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 110](symbols-0181.md#sym-180492) · [строка 350](symbols-0181.md#sym-180892)

