# Записи 1867001–1868000

[По модулям](README.md) · [Предыдущий том](symbols-1867.md) · [Следующий том](symbols-1869.md)

<a id="sym-1867001"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFaceChildFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 394 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFaceChildFaces(Index parentFace) const
```

Возвращает результат ConstIndexArray с аргументами &_faceChildFaceIndices[_faceChildFaceCountsAndOffsets[2*parentFace+1]], _faceChildFaceCountsAndOffsets[2*parentFace]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–398

```
396 Возвращает ConstIndexArray(&_faceChildFaceIndices[_faceChildFaceCountsAndOffsets[2*parentFace+1]], _faceChildFaceCountsAndOffsets[2*parentFace])
```

<a id="sym-1867002"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFaceChildFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 401 · function

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFaceChildFaces(Index parentFace)
```

Возвращает результат IndexArray с аргументами &_faceChildFaceIndices[_faceChildFaceCountsAndOffsets[2*parentFace+1]], _faceChildFaceCountsAndOffsets[2*parentFace]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–405

```
403 Возвращает IndexArray(&_faceChildFaceIndices[_faceChildFaceCountsAndOffsets[2*parentFace+1]], _faceChildFaceCountsAndOffsets[2*parentFace])
```

<a id="sym-1867003"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFaceChildEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 408 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFaceChildEdges(Index parentFace) const
```

Возвращает результат ConstIndexArray с аргументами &_faceChildEdgeIndices[_faceChildEdgeCountsAndOffsets[2*parentFace+1]], _faceChildEdgeCountsAndOffsets[2*parentFace]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–412

```
410 Возвращает ConstIndexArray(&_faceChildEdgeIndices[_faceChildEdgeCountsAndOffsets[2*parentFace+1]], _faceChildEdgeCountsAndOffsets[2*parentFace])
```

<a id="sym-1867004"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFaceChildEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 414 · function

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getFaceChildEdges(Index parentFace)
```

Возвращает результат IndexArray с аргументами &_faceChildEdgeIndices[_faceChildEdgeCountsAndOffsets[2*parentFace+1]], _faceChildEdgeCountsAndOffsets[2*parentFace]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–418

```
416 Возвращает IndexArray(&_faceChildEdgeIndices[_faceChildEdgeCountsAndOffsets[2*parentFace+1]], _faceChildEdgeCountsAndOffsets[2*parentFace])
```

<a id="sym-1867005"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getEdgeChildEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 421 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getEdgeChildEdges(Index parentEdge) const
```

Возвращает результат ConstIndexArray с аргументами &_edgeChildEdgeIndices[parentEdge*2], 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–424

```
423 Возвращает ConstIndexArray(&_edgeChildEdgeIndices[parentEdge*2], 2)
```

<a id="sym-1867006"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getEdgeChildEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/refinement.h, строка 427 · function

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::Refinement::getEdgeChildEdges(Index parentEdge)
```

Возвращает результат IndexArray с аргументами &_edgeChildEdgeIndices[parentEdge*2], 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает IndexArray(&_edgeChildEdgeIndices[parentEdge*2], 2)
```

<a id="sym-1867007"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::SparseSelector

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/sparseSelector.h, строка 43 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::SparseSelector(Refinement & refine)
```

AST · строки 43–43

```
43 Инициализирует — : _refine(&refine), _selected(false)
43 Пустое тело функции.
```

<a id="sym-1867008"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::~SparseSelector

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/sparseSelector.h, строка 44 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::~SparseSelector()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1867009"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::setRefinement

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/sparseSelector.h, строка 46 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::setRefinement(Refinement & refine)
```

AST · строки 46–46

```
46 Записывает в _refine значение &refine
```

<a id="sym-1867010"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::getRefinement

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/sparseSelector.h, строка 47 · function

```
Refinement & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::getRefinement() const
```

Границы Ctags · строки 47–47

```
47 Возвращает *_refine
```

<a id="sym-1867011"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::isSelectionEmpty

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/sparseSelector.h, строка 49 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::isSelectionEmpty() const
```

Возвращает результат применения оператора ! к _selected.

AST · строки 49–49

```
49 Возвращает !_selected
```

<a id="sym-1867012"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::selectVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/sparseSelector.h, строка 55 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::selectVertex(Index pVertex)
```

Комментарий исходника

```

Methods for selecting (and marking) components for refinement.  All component indices
refer to components in the parent:
```

<a id="sym-1867013"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::selectEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/sparseSelector.h, строка 56 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::selectEdge(Index pEdge)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867014"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::selectFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/sparseSelector.h, строка 57 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::selectFace(Index pFace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867015"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::SparseSelector

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/sparseSelector.h, строка 60 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::SparseSelector()
```

AST · строки 60–60

```
60 Инициализирует — : _refine(0), _selected(false)
60 Пустое тело функции.
```

<a id="sym-1867016"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::wasVertexSelected

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/sparseSelector.h, строка 62 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::wasVertexSelected(Index pVertex) const
```

AST · строки 62–62

```
62 Возвращает _refine->getParentVertexSparseTag(pVertex)._selected
```

<a id="sym-1867017"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::wasEdgeSelected

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/sparseSelector.h, строка 63 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::wasEdgeSelected(Index pEdge) const
```

AST · строки 63–63

```
63 Возвращает _refine->getParentEdgeSparseTag(pEdge)._selected
```

<a id="sym-1867018"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::wasFaceSelected

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/sparseSelector.h, строка 64 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::wasFaceSelected(Index pFace) const
```

AST · строки 64–64

```
64 Возвращает _refine->getParentFaceSparseTag(pFace)._selected
```

<a id="sym-1867019"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::markVertexSelected

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/sparseSelector.h, строка 66 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::markVertexSelected(Index pVertex) const
```

AST · строки 66–66

```
66 Записывает в _refine->getParentVertexSparseTag(pVertex)._selected значение true
```

<a id="sym-1867020"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::markEdgeSelected

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/sparseSelector.h, строка 67 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::markEdgeSelected(Index pEdge) const
```

AST · строки 67–67

```
67 Записывает в _refine->getParentEdgeSparseTag(pEdge)._selected значение true
```

<a id="sym-1867021"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::markFaceSelected

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/sparseSelector.h, строка 68 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::markFaceSelected(Index pFace) const
```

AST · строки 68–68

```
68 Записывает в _refine->getParentFaceSparseTag(pFace)._selected значение true
```

<a id="sym-1867022"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::initializeSelection

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/sparseSelector.h, строка 70 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::SparseSelector::initializeSelection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1867023"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::StackBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 40 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::StackBuffer()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867041)

Комментарий исходника

```
Constructors and destructor -- declared inline below:
```

<a id="sym-1867024"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::StackBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 41 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::StackBuffer(size_type size)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867042)

<a id="sym-1867025"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::~StackBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 42 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::~StackBuffer()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867043)

<a id="sym-1867026"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::operator TYPE const*

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 50 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::operator TYPE const*() const
```

Границы Ctags · строки 50–50

```
50 Возвращает _data
```

<a id="sym-1867027"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::operator TYPE*

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 51 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::operator TYPE*()
```

Границы Ctags · строки 51–51

```
51 Возвращает _data
```

<a id="sym-1867028"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::GetSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 53 · function

```
size_type OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::GetSize() const
```

AST · строки 53–53

```
53 Возвращает _size
```

<a id="sym-1867029"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::SetSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 55 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::SetSize(size_type size)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867045)

<a id="sym-1867030"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::Reserve

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 56 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::Reserve(size_type capacity)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867044)

<a id="sym-1867031"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::StackBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 60 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::StackBuffer(const StackBuffer<TYPE,SIZE,POD_TYPE> &)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1867032"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::operator =

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 61 · function

```
StackBuffer & OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::operator =(const StackBuffer<TYPE,SIZE,POD_TYPE> &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 61–61

```
61 Возвращает *this
```

<a id="sym-1867033"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::allocate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 63 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::allocate(size_type capacity)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867037)

<a id="sym-1867034"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::deallocate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 64 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::deallocate()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867038)

<a id="sym-1867035"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::construct

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 65 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::construct()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867039)

<a id="sym-1867036"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::destruct

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 66 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::destruct()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867040)

<a id="sym-1867037"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::allocate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 85 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::allocate(size_type capacity)
```

AST · строки 85–94

```
90 Записывает в _dynamicData значение static_cast<char*>(::operator new(capacity * sizeof(TYPE)))
92 Записывает в _data значение reinterpret_cast<TYPE*>(_dynamicData)
93 Записывает в _capacity значение capacity
```

<a id="sym-1867038"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::deallocate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 98 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::deallocate()
```

AST · строки 98–104

```
100 Вызывает ::operator delete(_dynamicData)
102 Записывает в _data значение reinterpret_cast<TYPE*>(_staticData)
103 Записывает в _capacity значение SIZE
```

<a id="sym-1867039"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::construct

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 114 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::construct()
```

AST · строки 114–119

```
116 Цикл — for (size_type i = 0; i < _size; ++i)
117   Операция — (void) new (&_data[i]) TYPE
```

<a id="sym-1867040"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::destruct

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 122 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::destruct()
```

AST · строки 122–127

```
124 Цикл — for (size_type i = 0; i < _size; ++i)
125   Вызывает _data[i].~TYPE()
```

<a id="sym-1867041"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::StackBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 134 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::StackBuffer()
```

AST · строки 134–140

```
134 Инициализирует — : _data(reinterpret_cast<TYPE*>(_staticData)), _size(0), _capacity(SIZE), _dynamicData(0)
138 Пустое тело функции.
```

<a id="sym-1867042"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::StackBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 144 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::StackBuffer(size_type size)
```

AST · строки 144–156

```
144 Инициализирует — : _data(reinterpret_cast<TYPE*>(_staticData)), _size(size), _capacity(SIZE), _dynamicData(0)
150 Если (size > SIZE)
151   Вызывает allocate(size)
153 Если (!POD_TYPE)
154   Вызывает construct()
```

<a id="sym-1867043"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::~StackBuffer

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 160 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::~StackBuffer()
```

AST · строки 160–166

```
162 Если (!POD_TYPE)
163   Вызывает destruct()
165 Вызывает deallocate()
```

<a id="sym-1867044"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::Reserve

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 173 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::Reserve(size_type capacity)
```

AST · строки 173–182

```
175 Если (capacity > _capacity)
176   Если (!POD_TYPE)
177     Вызывает destruct()
179   Вызывает deallocate()
180   Вызывает allocate(capacity)
```

<a id="sym-1867045"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::SetSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/stackBuffer.h, строка 186 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Vtr::internal::StackBuffer::SetSize(size_type size)
```

AST · строки 186–201

```
188 Если (!POD_TYPE)
189   Вызывает destruct()
191 Если (size == 0)
192   Вызывает deallocate()
193 Иначе
193   Если (size > _capacity)
194     Вызывает deallocate()
195     Вызывает allocate(size)
197 Записывает в _size значение size
198 Если (!POD_TYPE)
199   Вызывает construct()
```

<a id="sym-1867046"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Vtr::IndexIsValid

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/vtr/types.h, строка 41 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Vtr::IndexIsValid(Index index)
```

AST · строки 41–41

```
41 Возвращает (index != INDEX_INVALID)
```

<a id="sym-1867047"></a>

## openvdb::OPENVDB_VERSION_NAME::Exception::Exception

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Exceptions.h, строка 20 · prototype

```
openvdb::OPENVDB_VERSION_NAME::Exception::Exception(const Exception &)
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1867048"></a>

## openvdb::OPENVDB_VERSION_NAME::Exception::Exception

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Exceptions.h, строка 21 · prototype

```
openvdb::OPENVDB_VERSION_NAME::Exception::Exception(Exception &&)
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1867049"></a>

## openvdb::OPENVDB_VERSION_NAME::Exception::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Exceptions.h, строка 22 · prototype

```
Exception & openvdb::OPENVDB_VERSION_NAME::Exception::operator =(const Exception &)
```

Явное объявление · строки 22–22

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1867050"></a>

## openvdb::OPENVDB_VERSION_NAME::Exception::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Exceptions.h, строка 23 · prototype

```
Exception & openvdb::OPENVDB_VERSION_NAME::Exception::operator =(Exception &&)
```

Явное объявление · строки 23–23

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1867051"></a>

## openvdb::OPENVDB_VERSION_NAME::Exception::~Exception

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Exceptions.h, строка 24 · prototype

```
openvdb::OPENVDB_VERSION_NAME::Exception::~Exception()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1867052"></a>

## openvdb::OPENVDB_VERSION_NAME::Exception::what

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Exceptions.h, строка 26 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::Exception::what() const
```

AST · строки 26–30

```
28 Защищённый блок — try
28   Возвращает mMessage.c_str()
28   Обработчик исключения — catch (...)
29 Возвращает nullptr
```

<a id="sym-1867053"></a>

## openvdb::OPENVDB_VERSION_NAME::Exception::Exception

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Exceptions.h, строка 33 · function

```
openvdb::OPENVDB_VERSION_NAME::Exception::Exception()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1867054"></a>

## openvdb::OPENVDB_VERSION_NAME::Exception::Exception

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Exceptions.h, строка 34 · function

```
openvdb::OPENVDB_VERSION_NAME::Exception::Exception(const char * eType,const std::string * const msg=nullptr)
```

AST · строки 34–40

```
36 Защищённый блок — try
37   Если (eType)
37     Записывает в mMessage значение eType
38   Если (msg)
38     Обновляет mMessage операцией += с ": " + (*msg)
39   Обработчик исключения — catch (...)
```

<a id="sym-1867055"></a>

## openvdb::OPENVDB_VERSION_NAME::OPENVDB_EXCEPTION

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Exceptions.h, строка 56 · prototype

```
openvdb::OPENVDB_VERSION_NAME::OPENVDB_EXCEPTION(ArithmeticError)
```

[Одноимённые определения макроса](macros.md#macro-1610)

<a id="sym-1867056"></a>

## openvdb::OPENVDB_VERSION_NAME::OPENVDB_EXCEPTION

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Exceptions.h, строка 57 · prototype

```
openvdb::OPENVDB_VERSION_NAME::OPENVDB_EXCEPTION(IndexError)
```

[Одноимённые определения макроса](macros.md#macro-1610)

<a id="sym-1867057"></a>

## openvdb::OPENVDB_VERSION_NAME::OPENVDB_EXCEPTION

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Exceptions.h, строка 58 · prototype

```
openvdb::OPENVDB_VERSION_NAME::OPENVDB_EXCEPTION(IoError)
```

[Одноимённые определения макроса](macros.md#macro-1610)

<a id="sym-1867058"></a>

## openvdb::OPENVDB_VERSION_NAME::OPENVDB_EXCEPTION

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Exceptions.h, строка 59 · prototype

```
openvdb::OPENVDB_VERSION_NAME::OPENVDB_EXCEPTION(KeyError)
```

[Одноимённые определения макроса](macros.md#macro-1610)

<a id="sym-1867059"></a>

## openvdb::OPENVDB_VERSION_NAME::OPENVDB_EXCEPTION

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Exceptions.h, строка 60 · prototype

```
openvdb::OPENVDB_VERSION_NAME::OPENVDB_EXCEPTION(LookupError)
```

[Одноимённые определения макроса](macros.md#macro-1610)

<a id="sym-1867060"></a>

## openvdb::OPENVDB_VERSION_NAME::OPENVDB_EXCEPTION

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Exceptions.h, строка 61 · prototype

```
openvdb::OPENVDB_VERSION_NAME::OPENVDB_EXCEPTION(NotImplementedError)
```

[Одноимённые определения макроса](macros.md#macro-1610)

<a id="sym-1867061"></a>

## openvdb::OPENVDB_VERSION_NAME::OPENVDB_EXCEPTION

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Exceptions.h, строка 62 · prototype

```
openvdb::OPENVDB_VERSION_NAME::OPENVDB_EXCEPTION(ReferenceError)
```

[Одноимённые определения макроса](macros.md#macro-1610)

<a id="sym-1867062"></a>

## openvdb::OPENVDB_VERSION_NAME::OPENVDB_EXCEPTION

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Exceptions.h, строка 63 · prototype

```
openvdb::OPENVDB_VERSION_NAME::OPENVDB_EXCEPTION(RuntimeError)
```

[Одноимённые определения макроса](macros.md#macro-1610)

<a id="sym-1867063"></a>

## openvdb::OPENVDB_VERSION_NAME::OPENVDB_EXCEPTION

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Exceptions.h, строка 64 · prototype

```
openvdb::OPENVDB_VERSION_NAME::OPENVDB_EXCEPTION(TypeError)
```

[Одноимённые определения макроса](macros.md#macro-1610)

<a id="sym-1867064"></a>

## openvdb::OPENVDB_VERSION_NAME::OPENVDB_EXCEPTION

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Exceptions.h, строка 65 · prototype

```
openvdb::OPENVDB_VERSION_NAME::OPENVDB_EXCEPTION(ValueError)
```

[Одноимённые определения макроса](macros.md#macro-1610)

<a id="sym-1867065"></a>

## openvdb::OPENVDB_VERSION_NAME::createGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 36 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::createGrid(const typename GridType::ValueType & background)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867344)

Комментарий исходника

```
@brief Create a new grid of type @c GridType with a given background value.

@note Calling createGrid<GridType>(background) is equivalent to calling
GridType::create(background).
```

<a id="sym-1867066"></a>

## openvdb::OPENVDB_VERSION_NAME::createGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 43 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::createGrid()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867345)

Комментарий исходника

```
@brief Create a new grid of type @c GridType with background value zero.

@note Calling createGrid<GridType>() is equivalent to calling GridType::create().
```

<a id="sym-1867067"></a>

## openvdb::OPENVDB_VERSION_NAME::createGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 51 · prototype

```
Grid<typename TreePtrType::element_type>::Ptr openvdb::OPENVDB_VERSION_NAME::createGrid(TreePtrType)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867346)

Комментарий исходника

```
@brief Create a new grid of the appropriate type that wraps the given tree.

@note This function can be called without specifying the template argument,
i.e., as createGrid(tree).
```

<a id="sym-1867068"></a>

## openvdb::OPENVDB_VERSION_NAME::createLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 69 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::createLevelSet(Real voxelSize=1.0,Real halfWidth=LEVEL_SET_HALF_WIDTH)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867347)

Комментарий исходника

```
@brief Create a new grid of type @c GridType classified as a "Level Set",
i.e., a narrow-band level set.

@note @c GridType::ValueType must be a floating-point scalar.

@param voxelSize  the size of a voxel in world units
@param halfWidth  the half width of the narrow band in voxel units

@details The voxel size and the narrow band half width define the grid's
background value as halfWidth*voxelWidth.  The transform is linear
with a uniform scaling only corresponding to the specified voxel size.

@note It is generally advisable to specify a half-width of the narrow band
that is larger than one voxel unit, otherwise zero crossings are not guaranteed.
```

<a id="sym-1867069"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::~GridBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 86 · function

```
openvdb::OPENVDB_VERSION_NAME::GridBase::~GridBase()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1867070"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::copyGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 94 · prototype

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::GridBase::copyGrid()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867071"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::copyGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 97 · prototype

```
GridBase::ConstPtr openvdb::OPENVDB_VERSION_NAME::GridBase::copyGrid() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867072"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::copyGridWithNewTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 100 · prototype

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::GridBase::copyGridWithNewTree() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867073"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::copyGridReplacingMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 104 · prototype

```
GridBase::ConstPtr openvdb::OPENVDB_VERSION_NAME::GridBase::copyGridReplacingMetadata(const MetaMap & meta) const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867074"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::copyGridReplacingTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 109 · prototype

```
GridBase::ConstPtr openvdb::OPENVDB_VERSION_NAME::GridBase::copyGridReplacingTransform(math::Transform::Ptr xform) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867075"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::copyGridReplacingMetadataAndTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 113 · prototype

```
GridBase::ConstPtr openvdb::OPENVDB_VERSION_NAME::GridBase::copyGridReplacingMetadataAndTransform(const MetaMap & meta,math::Transform::Ptr xform) const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867076"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::deepCopyGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 117 · prototype

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::GridBase::deepCopyGrid() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867077"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::createGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 126 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::GridBase::createGrid(const Name & type)
```

Комментарий исходника

```
Create a new grid of the given (registered) type.
```

<a id="sym-1867078"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::isRegistered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 129 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::GridBase::isRegistered(const Name & type)
```

Комментарий исходника

```
Return @c true if the given grid type name is registered.
```

<a id="sym-1867079"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::clearRegistry

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 132 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::clearRegistry()
```

Комментарий исходника

```
Clear the grid type registry.
```

<a id="sym-1867080"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::type

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 140 · prototype

```
Name openvdb::OPENVDB_VERSION_NAME::GridBase::type() const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867081"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::valueType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 142 · prototype

```
Name openvdb::OPENVDB_VERSION_NAME::GridBase::valueType() const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867082"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::isType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 146 · function

```
bool openvdb::OPENVDB_VERSION_NAME::GridBase::isType() const
```

AST · строки 146–146

```
146 Возвращает (this->type() == GridType::gridType())
```

<a id="sym-1867083"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 154 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::GridBase::grid(const GridBase::Ptr &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867292)

Комментарий исходника

```
@{
@brief Return the result of downcasting a GridBase pointer to a Grid pointer
of the specified type, or return a null pointer if the types are incompatible.
```

<a id="sym-1867084"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 156 · prototype

```
GridType::ConstPtr openvdb::OPENVDB_VERSION_NAME::GridBase::grid(const GridBase::ConstPtr &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867293)

<a id="sym-1867085"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::constGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 158 · prototype

```
GridType::ConstPtr openvdb::OPENVDB_VERSION_NAME::GridBase::constGrid(const GridBase::Ptr &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867294)

<a id="sym-1867086"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::constGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 160 · prototype

```
GridType::ConstPtr openvdb::OPENVDB_VERSION_NAME::GridBase::constGrid(const GridBase::ConstPtr &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867295)

<a id="sym-1867087"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::baseTreePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 168 · prototype

```
TreeBase::Ptr openvdb::OPENVDB_VERSION_NAME::GridBase::baseTreePtr()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867296)

Комментарий исходника

```
@brief Return a pointer to this grid's tree, which might be
shared with other grids.  The pointer is guaranteed to be non-null.
```

<a id="sym-1867088"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::baseTreePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 171 · function

```
TreeBase::ConstPtr openvdb::OPENVDB_VERSION_NAME::GridBase::baseTreePtr() const
```

Возвращает результат this->constBaseTreePtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает this->constBaseTreePtr()
```

<a id="sym-1867089"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::constBaseTreePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 174 · prototype

```
TreeBase::ConstPtr openvdb::OPENVDB_VERSION_NAME::GridBase::constBaseTreePtr() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867090"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::isTreeUnique

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 177 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::GridBase::isTreeUnique() const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867091"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::baseTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 183 · function

```
TreeBase & openvdb::OPENVDB_VERSION_NAME::GridBase::baseTree()
```

Границы Ctags · строки 183–183

```
183 Возвращает const_cast<TreeBase&>(this->constBaseTree())
```

<a id="sym-1867092"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::baseTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 188 · function

```
const TreeBase & openvdb::OPENVDB_VERSION_NAME::GridBase::baseTree() const
```

Возвращает результат this->constBaseTree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 188–188

```
188 Возвращает this->constBaseTree()
```

<a id="sym-1867093"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::constBaseTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 193 · function

```
const TreeBase & openvdb::OPENVDB_VERSION_NAME::GridBase::constBaseTree() const
```

Границы Ctags · строки 193–193

```
193 Возвращает *(this->constBaseTreePtr())
```

<a id="sym-1867094"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::setTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 201 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::setTree(TreeBase::Ptr)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867095"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::newTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 204 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::newTree()
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867096"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 209 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::GridBase::empty() const
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867097"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 211 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::clear()
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867098"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::pruneGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 222 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::pruneGrid(float tolerance=0.0)
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867099"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::clipGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 228 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::clipGrid(const BBoxd &)
```

Комментарий исходника

```
@brief Clip this grid to the given world-space bounding box.
@details Voxels that lie outside the bounding box are set to the background.
@warning Clipping a level set will likely produce a grid that is
no longer a valid level set.
```

<a id="sym-1867100"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 234 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::clip(const CoordBBox &)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867101"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 262 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::GridBase::apply(OpT &) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867348)

Комментарий исходника

```
@{
@brief If this grid resolves to one of the listed grid types,
invoke the given functor on the resolved grid.
@return @c false if this grid's type is not one of the listed types

@par Example:
@code
using AllowedGridTypes = openvdb::TypeList<
openvdb::Int32Grid, openvdb::Int64Grid,
openvdb::FloatGrid, openvdb::DoubleGrid>;

const openvdb::CoordBBox bbox{
openvdb::Coord{0,0,0}, openvdb::Coord{10,10,10}};

// Fill the grid if it is one of the allowed types.
myGridBasePtr->apply<AllowedGridTypes>(
[&bbox](auto& grid) { // C++14
using GridType = typename std::decay<decltype(grid)>::type;
grid.fill(bbox, typename GridType::ValueType(1));
}
);
@endcode

@see @vdblink::TypeList TypeList@endlink
```

<a id="sym-1867102"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 263 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::GridBase::apply(OpT &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867349)

Комментарий исходника

```
@{
@brief If this grid resolves to one of the listed grid types,
invoke the given functor on the resolved grid.
@return @c false if this grid's type is not one of the listed types

@par Example:
@code
using AllowedGridTypes = openvdb::TypeList<
openvdb::Int32Grid, openvdb::Int64Grid,
openvdb::FloatGrid, openvdb::DoubleGrid>;

const openvdb::CoordBBox bbox{
openvdb::Coord{0,0,0}, openvdb::Coord{10,10,10}};

// Fill the grid if it is one of the allowed types.
myGridBasePtr->apply<AllowedGridTypes>(
[&bbox](auto& grid) { // C++14
using GridType = typename std::decay<decltype(grid)>::type;
grid.fill(bbox, typename GridType::ValueType(1));
}
);
@endcode

@see @vdblink::TypeList TypeList@endlink
```

<a id="sym-1867103"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 264 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::GridBase::apply(const OpT &) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867350)

Комментарий исходника

```
@{
@brief If this grid resolves to one of the listed grid types,
invoke the given functor on the resolved grid.
@return @c false if this grid's type is not one of the listed types

@par Example:
@code
using AllowedGridTypes = openvdb::TypeList<
openvdb::Int32Grid, openvdb::Int64Grid,
openvdb::FloatGrid, openvdb::DoubleGrid>;

const openvdb::CoordBBox bbox{
openvdb::Coord{0,0,0}, openvdb::Coord{10,10,10}};

// Fill the grid if it is one of the allowed types.
myGridBasePtr->apply<AllowedGridTypes>(
[&bbox](auto& grid) { // C++14
using GridType = typename std::decay<decltype(grid)>::type;
grid.fill(bbox, typename GridType::ValueType(1));
}
);
@endcode

@see @vdblink::TypeList TypeList@endlink
```

<a id="sym-1867104"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 265 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::GridBase::apply(const OpT &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867351)

Комментарий исходника

```
@{
@brief If this grid resolves to one of the listed grid types,
invoke the given functor on the resolved grid.
@return @c false if this grid's type is not one of the listed types

@par Example:
@code
using AllowedGridTypes = openvdb::TypeList<
openvdb::Int32Grid, openvdb::Int64Grid,
openvdb::FloatGrid, openvdb::DoubleGrid>;

const openvdb::CoordBBox bbox{
openvdb::Coord{0,0,0}, openvdb::Coord{10,10,10}};

// Fill the grid if it is one of the allowed types.
myGridBasePtr->apply<AllowedGridTypes>(
[&bbox](auto& grid) { // C++14
using GridType = typename std::decay<decltype(grid)>::type;
grid.fill(bbox, typename GridType::ValueType(1));
}
);
@endcode

@see @vdblink::TypeList TypeList@endlink
```

<a id="sym-1867105"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::getName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 272 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::GridBase::getName() const
```

Комментарий исходника

```
Return this grid's user-specified name.
```

<a id="sym-1867106"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::setName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 274 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::setName(const std::string &)
```

Комментарий исходника

```
Specify a name for this grid.
```

<a id="sym-1867107"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::getCreator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 277 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::GridBase::getCreator() const
```

Комментарий исходника

```
Return the user-specified description of this grid's creator.
```

<a id="sym-1867108"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::setCreator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 279 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::setCreator(const std::string &)
```

Комментарий исходника

```
Provide a description of this grid's creator.
```

<a id="sym-1867109"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::saveFloatAsHalf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 283 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::GridBase::saveFloatAsHalf() const
```

Комментарий исходника

```
@brief Return @c true if this grid should be written out with floating-point
voxel values (including components of vectors) quantized to 16 bits.
```

<a id="sym-1867110"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::setSaveFloatAsHalf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 284 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::setSaveFloatAsHalf(bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867111"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::getGridClass

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 289 · prototype

```
GridClass openvdb::OPENVDB_VERSION_NAME::GridBase::getGridClass() const
```

Комментарий исходника

```
@brief Return the class of volumetric data (level set, fog volume, etc.)
that is stored in this grid.
@sa gridClassToString, gridClassToMenuName, stringToGridClass
```

<a id="sym-1867112"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::setGridClass

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 293 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::setGridClass(GridClass)
```

Комментарий исходника

```
@brief Specify the class of volumetric data (level set, fog volume, etc.)
that is stored in this grid.
@sa gridClassToString, gridClassToMenuName, stringToGridClass
```

<a id="sym-1867113"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::clearGridClass

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 295 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::clearGridClass()
```

Комментарий исходника

```
Remove the setting specifying the class of this grid's volumetric data.
```

<a id="sym-1867114"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::gridClassToString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 300 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::GridBase::gridClassToString(GridClass)
```

Комментарий исходника

```
Return the metadata string value for the given class of volumetric data.
```

<a id="sym-1867115"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::gridClassToMenuName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 302 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::GridBase::gridClassToMenuName(GridClass)
```

Комментарий исходника

```
Return a formatted string version of the grid class.
```

<a id="sym-1867116"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::stringToGridClass

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 307 · prototype

```
GridClass openvdb::OPENVDB_VERSION_NAME::GridBase::stringToGridClass(const std::string &)
```

Комментарий исходника

```
@brief Return the class of volumetric data specified by the given string.
@details If the string is not one of the ones returned by
@vdblink::GridBase::gridClassToString() gridClassToString@endlink,
return @c GRID_UNKNOWN.
```

<a id="sym-1867117"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::getVectorType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 315 · prototype

```
VecType openvdb::OPENVDB_VERSION_NAME::GridBase::getVectorType() const
```

Комментарий исходника

```
@brief Return the type of vector data (invariant, covariant, etc.) stored
in this grid, assuming that this grid contains a vector-valued tree.
@sa vecTypeToString, vecTypeExamples, vecTypeDescription, stringToVecType
```

<a id="sym-1867118"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::setVectorType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 319 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::setVectorType(VecType)
```

Комментарий исходника

```
@brief Specify the type of vector data (invariant, covariant, etc.) stored
in this grid, assuming that this grid contains a vector-valued tree.
@sa vecTypeToString, vecTypeExamples, vecTypeDescription, stringToVecType
```

<a id="sym-1867119"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::clearVectorType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 321 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::clearVectorType()
```

Комментарий исходника

```
Remove the setting specifying the type of vector data stored in this grid.
```

<a id="sym-1867120"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::vecTypeToString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 326 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::GridBase::vecTypeToString(VecType)
```

Комментарий исходника

```
Return the metadata string value for the given type of vector data.
```

<a id="sym-1867121"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::vecTypeExamples

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 329 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::GridBase::vecTypeExamples(VecType)
```

Комментарий исходника

```
Return a string listing examples of the given type of vector data
(e.g., "Gradient/Normal", given VEC_COVARIANT).
```

<a id="sym-1867122"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::vecTypeDescription

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 332 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::GridBase::vecTypeDescription(VecType)
```

Комментарий исходника

```
@brief Return a string describing how the given type of vector data is affected
by transformations (e.g., "Does not transform", given VEC_INVARIANT).
```

<a id="sym-1867123"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::stringToVecType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 333 · prototype

```
VecType openvdb::OPENVDB_VERSION_NAME::GridBase::stringToVecType(const std::string &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867124"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::isInWorldSpace

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 341 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::GridBase::isInWorldSpace() const
```

Комментарий исходника

```
Return @c true if this grid's voxel values are in world space and should be
affected by transformations, @c false if they are in local space and should
not be affected by transformations.
```

<a id="sym-1867125"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::setIsInWorldSpace

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 343 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::setIsInWorldSpace(bool)
```

Комментарий исходника

```
Specify whether this grid's voxel values are in world space or in local space.
```

<a id="sym-1867126"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::activeVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 369 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::GridBase::activeVoxelCount() const
```

Явное объявление · строки 369–369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867127"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::evalActiveVoxelBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 373 · prototype

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::GridBase::evalActiveVoxelBoundingBox() const
```

Явное объявление · строки 373–373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867128"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::evalActiveVoxelDim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 376 · prototype

```
Coord openvdb::OPENVDB_VERSION_NAME::GridBase::evalActiveVoxelDim() const
```

Явное объявление · строки 376–376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867129"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 379 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::GridBase::memUsage() const
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867130"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::addStatsMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 385 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::addStatsMetadata()
```

Комментарий исходника

```
@brief Add metadata to this grid comprising the current values
of statistics like the active voxel count and bounding box.
@note This metadata is not automatically kept up-to-date with
changes to this grid.
```

<a id="sym-1867131"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::getStatsMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 391 · prototype

```
MetaMap::Ptr openvdb::OPENVDB_VERSION_NAME::GridBase::getStatsMetadata() const
```

Комментарий исходника

```
@brief Return a new MetaMap containing just the metadata that
was added to this grid with @vdblink::GridBase::addStatsMetadata()
addStatsMetadata@endlink.
@details If @vdblink::GridBase::addStatsMetadata() addStatsMetadata@endlink
was never called on this grid, return an empty MetaMap.
```

<a id="sym-1867132"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::transformPtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 402 · function

```
math::Transform::Ptr openvdb::OPENVDB_VERSION_NAME::GridBase::transformPtr()
```

AST · строки 402–402

```
402 Возвращает mTransform
```

<a id="sym-1867133"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::transformPtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 403 · function

```
math::Transform::ConstPtr openvdb::OPENVDB_VERSION_NAME::GridBase::transformPtr() const
```

AST · строки 403–403

```
403 Возвращает mTransform
```

<a id="sym-1867134"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::constTransformPtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 404 · function

```
math::Transform::ConstPtr openvdb::OPENVDB_VERSION_NAME::GridBase::constTransformPtr() const
```

AST · строки 404–404

```
404 Возвращает mTransform
```

<a id="sym-1867135"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 411 · function

```
math::Transform & openvdb::OPENVDB_VERSION_NAME::GridBase::transform()
```

Границы Ctags · строки 411–411

```
411 Возвращает *mTransform
```

<a id="sym-1867136"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 412 · function

```
const math::Transform & openvdb::OPENVDB_VERSION_NAME::GridBase::transform() const
```

Границы Ctags · строки 412–412

```
412 Возвращает *mTransform
```

<a id="sym-1867137"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::constTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 413 · function

```
const math::Transform & openvdb::OPENVDB_VERSION_NAME::GridBase::constTransform() const
```

Границы Ctags · строки 413–413

```
413 Возвращает *mTransform
```

<a id="sym-1867138"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::setTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 427 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::setTransform(math::Transform::Ptr)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867297)

Комментарий исходника

```
@brief Associate the given transform with this grid, in place of
its existing transform.
@throw ValueError if the transform pointer is null
@note Invalidates all references previously returned by
@vdblink::GridBase::transform() transform@endlink
or @vdblink::GridBase::constTransform() constTransform@endlink.
```

<a id="sym-1867139"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 430 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::GridBase::voxelSize() const
```

AST · строки 430–430

```
430 Возвращает transform().voxelSize()
```

<a id="sym-1867140"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 433 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::GridBase::voxelSize(const Vec3d & xyz) const
```

AST · строки 433–433

```
433 Возвращает transform().voxelSize(xyz)
```

<a id="sym-1867141"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::hasUniformVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 435 · function

```
bool openvdb::OPENVDB_VERSION_NAME::GridBase::hasUniformVoxels() const
```

Возвращает результат mTransform->hasUniformScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–435

```
435 Возвращает mTransform->hasUniformScale()
```

<a id="sym-1867142"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::indexToWorld

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 437 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::GridBase::indexToWorld(const Vec3d & xyz) const
```

AST · строки 437–437

```
437 Возвращает transform().indexToWorld(xyz)
```

<a id="sym-1867143"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::indexToWorld

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 439 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::GridBase::indexToWorld(const Coord & ijk) const
```

AST · строки 439–439

```
439 Возвращает transform().indexToWorld(ijk)
```

<a id="sym-1867144"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::worldToIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 441 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::GridBase::worldToIndex(const Vec3d & xyz) const
```

AST · строки 441–441

```
441 Возвращает transform().worldToIndex(xyz)
```

<a id="sym-1867145"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::readTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 451 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::readTopology(std::istream &)
```

Явное объявление · строки 451–451

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867146"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::writeTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 454 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::writeTopology(std::ostream &) const
```

Явное объявление · строки 454–454

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867147"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 457 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::readBuffers(std::istream &)
```

Явное объявление · строки 457–457

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867148"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 459 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::readBuffers(std::istream &,const CoordBBox &)
```

Явное объявление · строки 459–459

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867149"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::readNonresidentBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 465 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::readNonresidentBuffers() const
```

Явное объявление · строки 465–465

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867150"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 467 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::writeBuffers(std::ostream &) const
```

Явное объявление · строки 467–467

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867151"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::readTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 470 · function

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::readTransform(std::istream & is)
```

AST · строки 470–470

```
470 Вызывает transform().read(is)
```

<a id="sym-1867152"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::writeTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 472 · function

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::writeTransform(std::ostream & os) const
```

AST · строки 472–472

```
472 Вызывает transform().write(os)
```

<a id="sym-1867153"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 475 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::print(std::ostream &=std::cout,int verboseLevel=1) const
```

Явное объявление · строки 475–475

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867154"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::GridBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 482 · function

```
openvdb::OPENVDB_VERSION_NAME::GridBase::GridBase()
```

AST · строки 482–482

```
482 Инициализирует — : mTransform(math::Transform::createLinearTransform())
482 Пустое тело функции.
```

<a id="sym-1867155"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::GridBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 486 · prototype

```
openvdb::OPENVDB_VERSION_NAME::GridBase::GridBase(const MetaMap & meta,math::Transform::Ptr xform)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867291)

Комментарий исходника

```
@brief Initialize with metadata and a transform.
@throw ValueError if the transform pointer is null
```

<a id="sym-1867156"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::GridBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 489 · function

```
openvdb::OPENVDB_VERSION_NAME::GridBase::GridBase(const GridBase & other)
```

AST · строки 489–489

```
489 Инициализирует — : MetaMap(other), mTransform(other.mTransform->copy())
489 Пустое тело функции.
```

<a id="sym-1867157"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::GridBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 492 · function

```
openvdb::OPENVDB_VERSION_NAME::GridBase::GridBase(GridBase & other,ShallowCopy)
```

AST · строки 492–492

```
492 Инициализирует — : MetaMap(other), mTransform(other.mTransform)
492 Пустое тело функции.
```

<a id="sym-1867158"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::registerGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 495 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::registerGrid(const Name & type,GridFactory)
```

Комментарий исходника

```
Register a grid type along with a factory function.
```

<a id="sym-1867159"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::unregisterGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 497 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::unregisterGrid(const Name & type)
```

Комментарий исходника

```
Remove a grid type from the registry.
```

<a id="sym-1867160"></a>

## openvdb::OPENVDB_VERSION_NAME::GridNamePred::GridNamePred

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 532 · function

```
openvdb::OPENVDB_VERSION_NAME::GridNamePred::GridNamePred(const Name & _name)
```

AST · строки 532–532

```
532 Инициализирует — : name(_name)
532 Пустое тело функции.
```

<a id="sym-1867161"></a>

## openvdb::OPENVDB_VERSION_NAME::GridNamePred::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 533 · function

```
bool openvdb::OPENVDB_VERSION_NAME::GridNamePred::operator ()(const GridBase::ConstPtr & g) const
```

AST · строки 533–533

```
533 Возвращает g && g->getName() == name
```

<a id="sym-1867162"></a>

## openvdb::OPENVDB_VERSION_NAME::findGridByName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 540 · function

```
GridPtrContainerT::value_type openvdb::OPENVDB_VERSION_NAME::findGridByName(const GridPtrContainerT & container,const Name & name)
```

AST · строки 540–546

```
542 Операция — using GridPtrT = typename GridPtrContainerT::value_type;
543 Объявляет — typename GridPtrContainerT::const_iterator it = std::find_if(container.begin(), container.end(), GridNamePred(name));
545 Возвращает (it == container.end() ? GridPtrT() : *it)
```

<a id="sym-1867163"></a>

## openvdb::OPENVDB_VERSION_NAME::findGridByName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 551 · function

```
GridPtrT openvdb::OPENVDB_VERSION_NAME::findGridByName(const std::map<KeyT,GridPtrT> & container,const Name & name)
```

AST · строки 551–561

```
553 Операция — using GridPtrMapT = std::map<KeyT, GridPtrT>;
554 Цикл — for (typename GridPtrMapT::const_iterator it = container.begin(), end = container.end(); it != end; ++it)
557   Объявляет — const GridPtrT& grid = it->second;
558   Если (grid && grid->getName() == name)
558     Возвращает grid
560 Возвращает GridPtrT()
```

<a id="sym-1867164"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 606 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::Grid::create(const ValueType & background)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867307)

Комментарий исходника

```
Return a new grid with the given background value.
```

<a id="sym-1867165"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 608 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::Grid::create()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867306)

Комментарий исходника

```
Return a new grid with background value zero.
```

<a id="sym-1867166"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 611 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::Grid::create(TreePtrType)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867308)

Комментарий исходника

```
@brief Return a new grid that contains the given tree.
@throw ValueError if the tree pointer is null
```

<a id="sym-1867167"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 614 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::Grid::create(const GridBase & other)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867309)

Комментарий исходника

```
@brief Return a new, empty grid with the same transform and metadata as the
given grid and with background value zero.
```

<a id="sym-1867168"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::Grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 618 · prototype

```
openvdb::OPENVDB_VERSION_NAME::Grid::Grid()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867298)

Комментарий исходника

```
Construct a new grid with background value zero.
```

<a id="sym-1867169"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::Grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 620 · prototype

```
openvdb::OPENVDB_VERSION_NAME::Grid::Grid(const ValueType & background)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867299)

Комментарий исходника

```
Construct a new grid with the given background value.
```

<a id="sym-1867170"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::Grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 624 · prototype

```
openvdb::OPENVDB_VERSION_NAME::Grid::Grid(TreePtrType)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867300)

Комментарий исходника

```
@brief Construct a new grid that shares the given tree and associates with it
an identity linear transform.
@throw ValueError if the tree pointer is null
```

<a id="sym-1867171"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::Grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 626 · prototype

```
openvdb::OPENVDB_VERSION_NAME::Grid::Grid(const Grid &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867302)

Комментарий исходника

```
Deep copy another grid's metadata, transform and tree.
```

<a id="sym-1867172"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::Grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 633 · prototype

```
openvdb::OPENVDB_VERSION_NAME::Grid::Grid(const Grid<OtherTreeType> &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867303)

Комментарий исходника

```
@brief Deep copy the metadata, transform and tree of another grid whose tree
configuration is the same as this grid's but whose value type is different.
Cast the other grid's values to this grid's value type.
@throw TypeError if the other grid's tree configuration doesn't match this grid's
or if this grid's ValueType is not constructible from the other grid's ValueType.
```

<a id="sym-1867173"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::Grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 635 · prototype

```
openvdb::OPENVDB_VERSION_NAME::Grid::Grid(Grid &,ShallowCopy)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867304)

Комментарий исходника

```
Deep copy another grid's metadata and transform, but share its tree.
```

<a id="sym-1867174"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::Grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 638 · prototype

```
openvdb::OPENVDB_VERSION_NAME::Grid::Grid(const GridBase &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867305)

Комментарий исходника

```
@brief Deep copy another grid's metadata and transform, but construct a new tree
with background value zero.
```

<a id="sym-1867175"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::~Grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 640 · function

```
openvdb::OPENVDB_VERSION_NAME::Grid::~Grid()
```

AST · строки 640–640

```
640 Пустое тело функции.
```

<a id="sym-1867176"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 643 · prototype

```
Grid & openvdb::OPENVDB_VERSION_NAME::Grid::operator =(const Grid &)
```

Явное объявление · строки 643–643

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1867177"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 650 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::Grid::copy()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867314)

Комментарий исходника

```
@brief Return a new grid of the same type as this grid whose metadata and
transform are deep copies of this grid's and whose tree is shared with this grid.
```

<a id="sym-1867178"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 653 · prototype

```
ConstPtr openvdb::OPENVDB_VERSION_NAME::Grid::copy() const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867310)

Комментарий исходника

```
@brief Return a new grid of the same type as this grid whose metadata and
transform are deep copies of this grid's and whose tree is shared with this grid.
```

<a id="sym-1867179"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copyWithNewTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 656 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::Grid::copyWithNewTree() const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867315)

Комментарий исходника

```
@brief Return a new grid of the same type as this grid whose metadata and
transform are deep copies of this grid's and whose tree is default-constructed.
```

<a id="sym-1867180"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copyGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 660 · prototype

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::Grid::copyGrid()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867316)

Комментарий исходника

```
@brief Return a new grid of the same type as this grid whose metadata is a
deep copy of this grid's and whose tree and transform are shared with this grid.
```

<a id="sym-1867181"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copyGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 663 · prototype

```
GridBase::ConstPtr openvdb::OPENVDB_VERSION_NAME::Grid::copyGrid() const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867317)

Комментарий исходника

```
@brief Return a new grid of the same type as this grid whose metadata is a
deep copy of this grid's and whose tree and transform are shared with this grid.
```

<a id="sym-1867182"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copyGridWithNewTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 666 · prototype

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::Grid::copyGridWithNewTree() const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867321)

Комментарий исходника

```
@brief Return a new grid of the same type as this grid whose metadata and
transform are deep copies of this grid's and whose tree is default-constructed.
```

<a id="sym-1867183"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copyReplacingMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 674 · prototype

```
ConstPtr openvdb::OPENVDB_VERSION_NAME::Grid::copyReplacingMetadata(const MetaMap & meta) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867311)

Комментарий исходника

```
@brief Return a new grid of the same type as this grid whose tree and transform
is shared with this grid and whose metadata is provided as an argument.
```

<a id="sym-1867184"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copyReplacingTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 679 · prototype

```
ConstPtr openvdb::OPENVDB_VERSION_NAME::Grid::copyReplacingTransform(math::Transform::Ptr xform) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867312)

Комментарий исходника

```
@brief Return a new grid of the same type as this grid whose tree is shared with
this grid, whose metadata is a deep copy of this grid's and whose transform is
provided as an argument.
@throw ValueError if the transform pointer is null
```

<a id="sym-1867185"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copyReplacingMetadataAndTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 683 · prototype

```
ConstPtr openvdb::OPENVDB_VERSION_NAME::Grid::copyReplacingMetadataAndTransform(const MetaMap & meta,math::Transform::Ptr xform) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867313)

Комментарий исходника

```
@brief Return a new grid of the same type as this grid whose tree is shared with
this grid and whose transform and metadata are provided as arguments.
@throw ValueError if the transform pointer is null
```

<a id="sym-1867186"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copyGridReplacingMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 688 · prototype

```
GridBase::ConstPtr openvdb::OPENVDB_VERSION_NAME::Grid::copyGridReplacingMetadata(const MetaMap & meta) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867318)

Комментарий исходника

```
@brief Return a new grid of the same type as this grid whose tree and transform
is shared with this grid and whose metadata is provided as an argument.
```

<a id="sym-1867187"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copyGridReplacingTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 693 · prototype

```
GridBase::ConstPtr openvdb::OPENVDB_VERSION_NAME::Grid::copyGridReplacingTransform(math::Transform::Ptr xform) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867319)

Комментарий исходника

```
@brief Return a new grid of the same type as this grid whose tree is shared with
this grid, whose metadata is a deep copy of this grid's and whose transform is
provided as an argument.
@throw ValueError if the transform pointer is null
```

<a id="sym-1867188"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copyGridReplacingMetadataAndTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 697 · prototype

```
GridBase::ConstPtr openvdb::OPENVDB_VERSION_NAME::Grid::copyGridReplacingMetadataAndTransform(const MetaMap & meta,math::Transform::Ptr xform) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867320)

Комментарий исходника

```
@brief Return a new grid of the same type as this grid whose tree is shared with
this grid and whose transform and metadata are provided as arguments.
@throw ValueError if the transform pointer is null
```

<a id="sym-1867189"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::deepCopy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 701 · function

```
Ptr openvdb::OPENVDB_VERSION_NAME::Grid::deepCopy() const
```

AST · строки 701–701

```
701 Возвращает Ptr(new Grid(*this))
```

<a id="sym-1867190"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::deepCopyGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 703 · function

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::Grid::deepCopyGrid() const
```

Возвращает результат this->deepCopy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 703–703

```
703 Возвращает this->deepCopy()
```

<a id="sym-1867191"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::type

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 709 · function

```
Name openvdb::OPENVDB_VERSION_NAME::Grid::type() const
```

Возвращает результат this->gridType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 709–709

```
709 Возвращает this->gridType()
```

<a id="sym-1867192"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::gridType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 711 · function

```
Name openvdb::OPENVDB_VERSION_NAME::Grid::gridType()
```

Возвращает результат TreeType::treeType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 711–711

```
711 Возвращает TreeType::treeType()
```

<a id="sym-1867193"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::valueType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 714 · function

```
Name openvdb::OPENVDB_VERSION_NAME::Grid::valueType() const
```

AST · строки 714–714

```
714 Возвращает tree().valueType()
```

<a id="sym-1867194"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::background

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 722 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::Grid::background() const
```

Возвращает результат mTree->background без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 722–722

```
722 Возвращает mTree->background()
```

<a id="sym-1867195"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 725 · function

```
bool openvdb::OPENVDB_VERSION_NAME::Grid::empty() const
```

AST · строки 725–725

```
725 Возвращает tree().empty()
```

<a id="sym-1867196"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 727 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::clear()
```

AST · строки 727–727

```
727 Вызывает tree().clear()
```

<a id="sym-1867197"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::getAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 732 · function

```
Accessor openvdb::OPENVDB_VERSION_NAME::Grid::getAccessor()
```

Возвращает результат mTree->getAccessor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 732–732

```
732 Возвращает mTree->getAccessor()
```

<a id="sym-1867198"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::getUnsafeAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 740 · function

```
UnsafeAccessor openvdb::OPENVDB_VERSION_NAME::Grid::getUnsafeAccessor()
```

Возвращает результат mTree->getUnsafeAccessor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 740–740

```
740 Возвращает mTree->getUnsafeAccessor()
```

<a id="sym-1867199"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::getAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 742 · function

```
ConstAccessor openvdb::OPENVDB_VERSION_NAME::Grid::getAccessor() const
```

Возвращает результат mTree->getConstAccessor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 742–742

```
742 Возвращает mTree->getConstAccessor()
```

<a id="sym-1867200"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::getConstAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 744 · function

```
ConstAccessor openvdb::OPENVDB_VERSION_NAME::Grid::getConstAccessor() const
```

Возвращает результат mTree->getConstAccessor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 744–744

```
744 Возвращает mTree->getConstAccessor()
```

<a id="sym-1867201"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::getConstUnsafeAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 752 · function

```
ConstUnsafeAccessor openvdb::OPENVDB_VERSION_NAME::Grid::getConstUnsafeAccessor() const
```

Возвращает результат mTree->getConstUnsafeAccessor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 752–752

```
752 Возвращает mTree->getConstUnsafeAccessor()
```

<a id="sym-1867202"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::beginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 755 · function

```
ValueOnIter openvdb::OPENVDB_VERSION_NAME::Grid::beginValueOn()
```

AST · строки 755–755

```
755 Возвращает tree().beginValueOn()
```

<a id="sym-1867203"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::beginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 757 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::Grid::beginValueOn() const
```

AST · строки 757–757

```
757 Возвращает tree().cbeginValueOn()
```

<a id="sym-1867204"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::cbeginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 759 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::Grid::cbeginValueOn() const
```

AST · строки 759–759

```
759 Возвращает tree().cbeginValueOn()
```

<a id="sym-1867205"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::beginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 761 · function

```
ValueOffIter openvdb::OPENVDB_VERSION_NAME::Grid::beginValueOff()
```

AST · строки 761–761

```
761 Возвращает tree().beginValueOff()
```

<a id="sym-1867206"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::beginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 763 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::Grid::beginValueOff() const
```

AST · строки 763–763

```
763 Возвращает tree().cbeginValueOff()
```

<a id="sym-1867207"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::cbeginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 765 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::Grid::cbeginValueOff() const
```

AST · строки 765–765

```
765 Возвращает tree().cbeginValueOff()
```

<a id="sym-1867208"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::beginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 767 · function

```
ValueAllIter openvdb::OPENVDB_VERSION_NAME::Grid::beginValueAll()
```

AST · строки 767–767

```
767 Возвращает tree().beginValueAll()
```

<a id="sym-1867209"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::beginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 769 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::Grid::beginValueAll() const
```

AST · строки 769–769

```
769 Возвращает tree().cbeginValueAll()
```

<a id="sym-1867210"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::cbeginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 771 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::Grid::cbeginValueAll() const
```

AST · строки 771–771

```
771 Возвращает tree().cbeginValueAll()
```

<a id="sym-1867211"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::sparseFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 786 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Grid::sparseFill(const CoordBBox & bbox,const ValueType & value,bool active=true)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867325)

Комментарий исходника

```
@brief Set all voxels within a given axis-aligned box to a constant value.
@param bbox    inclusive coordinates of opposite corners of an axis-aligned box
@param value   the value to which to set voxels within the box
@param active  if true, mark voxels within the box as active,
otherwise mark them as inactive
@note This operation generates a sparse, but not always optimally sparse,
representation of the filled box.  Follow fill operations with a prune()
operation for optimal sparseness.
```

<a id="sym-1867212"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 795 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Grid::fill(const CoordBBox & bbox,const ValueType & value,bool active=true)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867326)

Комментарий исходника

```
@brief Set all voxels within a given axis-aligned box to a constant value.
@param bbox    inclusive coordinates of opposite corners of an axis-aligned box
@param value   the value to which to set voxels within the box
@param active  if true, mark voxels within the box as active,
otherwise mark them as inactive
@note This operation generates a sparse, but not always optimally sparse,
representation of the filled box.  Follow fill operations with a prune()
operation for optimal sparseness.
```

<a id="sym-1867213"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::denseFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 803 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Grid::denseFill(const CoordBBox & bbox,const ValueType & value,bool active=true)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867327)

Комментарий исходника

```
@brief Set all voxels within a given axis-aligned box to a constant value
and ensure that those voxels are all represented at the leaf level.
@param bbox    inclusive coordinates of opposite corners of an axis-aligned box.
@param value   the value to which to set voxels within the box.
@param active  if true, mark voxels within the box as active,
otherwise mark them as inactive.
```

<a id="sym-1867214"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::pruneGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 806 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Grid::pruneGrid(float tolerance=0.0)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867328)

Комментарий исходника

```
Reduce the memory footprint of this grid by increasing its sparseness.
```

<a id="sym-1867215"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 812 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Grid::clip(const CoordBBox &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867329)

Комментарий исходника

```
@brief Clip this grid to the given index-space bounding box.
@details Voxels that lie outside the bounding box are set to the background.
@warning Clipping a level set will likely produce a grid that is
no longer a valid level set.
```

<a id="sym-1867216"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 819 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Grid::merge(Grid & other,MergePolicy policy=MERGE_ACTIVE_STATES)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867330)

Комментарий исходника

```
@brief Efficiently merge another grid into this grid using one of several schemes.
@details This operation is primarily intended to combine grids that are mostly
non-overlapping (for example, intermediate grids from computations that are
parallelized across disjoint regions of space).
@warning This operation always empties the other grid.
```

<a id="sym-1867217"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::topologyUnion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 835 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Grid::topologyUnion(const Grid<OtherTreeType> & other)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867331)

Комментарий исходника

```
@brief Union this grid's set of active values with the active values
of the other grid, whose value type may be different.
@details The resulting state of a value is active if the corresponding value
was already active OR if it is active in the other grid. Also, a resulting
value maps to a voxel if the corresponding value already mapped to a voxel
OR if it is a voxel in the other grid. Thus, a resulting value can only
map to a tile if the corresponding value already mapped to a tile
AND if it is a tile value in the other grid.

@note This operation modifies only active states, not values.
Specifically, active tiles and voxels in this grid are not changed, and
tiles or voxels that were inactive in this grid but active in the other grid
are marked as active in this grid but left with their original values.
```

<a id="sym-1867218"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::topologyIntersection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 850 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Grid::topologyIntersection(const Grid<OtherTreeType> & other)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867332)

Комментарий исходника

```
@brief Intersect this grid's set of active values with the active values
of the other grid, whose value type may be different.
@details The resulting state of a value is active only if the corresponding
value was already active AND if it is active in the other tree. Also, a
resulting value maps to a voxel if the corresponding value
already mapped to an active voxel in either of the two grids
and it maps to an active tile or voxel in the other grid.

@note This operation can delete branches of this grid that overlap with
inactive tiles in the other grid.  Also, because it can deactivate voxels,
it can create leaf nodes with no active values.  Thus, it is recommended
to prune this grid after calling this method.
```

<a id="sym-1867219"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::topologyDifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 863 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Grid::topologyDifference(const Grid<OtherTreeType> & other)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867333)

Комментарий исходника

```
@brief Difference this grid's set of active values with the active values
of the other grid, whose value type may be different.
@details After this method is called, voxels in this grid will be active
only if they were active to begin with and if the corresponding voxels
in the other grid were inactive.

@note This operation can delete branches of this grid that overlap with
active tiles in the other grid.  Also, because it can deactivate voxels,
it can create leaf nodes with no active values.  Thus, it is recommended
to prune this grid after calling this method.
```

<a id="sym-1867220"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::activeVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 871 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::Grid::activeVoxelCount() const
```

AST · строки 871–871

```
871 Возвращает tree().activeVoxelCount()
```

<a id="sym-1867221"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::evalActiveVoxelBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 873 · prototype

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::Grid::evalActiveVoxelBoundingBox() const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867334)

Комментарий исходника

```
Return the axis-aligned bounding box of all active voxels.
```

<a id="sym-1867222"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::evalActiveVoxelDim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 875 · prototype

```
Coord openvdb::OPENVDB_VERSION_NAME::Grid::evalActiveVoxelDim() const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867335)

Комментарий исходника

```
Return the dimensions of the axis-aligned bounding box of all active voxels.
```

<a id="sym-1867223"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 879 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::Grid::memUsage() const
```

AST · строки 879–879

```
879 Возвращает tree().memUsage()
```

<a id="sym-1867224"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::treePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 890 · function

```
TreePtrType openvdb::OPENVDB_VERSION_NAME::Grid::treePtr()
```

AST · строки 890–890

```
890 Возвращает mTree
```

<a id="sym-1867225"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::treePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 891 · function

```
ConstTreePtrType openvdb::OPENVDB_VERSION_NAME::Grid::treePtr() const
```

AST · строки 891–891

```
891 Возвращает mTree
```

<a id="sym-1867226"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::constTreePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 892 · function

```
ConstTreePtrType openvdb::OPENVDB_VERSION_NAME::Grid::constTreePtr() const
```

AST · строки 892–892

```
892 Возвращает mTree
```

<a id="sym-1867227"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::constBaseTreePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 893 · function

```
TreeBase::ConstPtr openvdb::OPENVDB_VERSION_NAME::Grid::constBaseTreePtr() const
```

AST · строки 893–893

```
893 Возвращает mTree
```

<a id="sym-1867228"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::isTreeUnique

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 897 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::Grid::isTreeUnique() const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867322)

Комментарий исходника

```
@}
@brief Return true if tree is not shared with another grid.
@note This is a virtual function with ABI=8
```

<a id="sym-1867229"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 904 · function

```
TreeType & openvdb::OPENVDB_VERSION_NAME::Grid::tree()
```

Границы Ctags · строки 904–904

```
904 Возвращает *mTree
```

<a id="sym-1867230"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 905 · function

```
const TreeType & openvdb::OPENVDB_VERSION_NAME::Grid::tree() const
```

Границы Ctags · строки 905–905

```
905 Возвращает *mTree
```

<a id="sym-1867231"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 906 · function

```
const TreeType & openvdb::OPENVDB_VERSION_NAME::Grid::constTree() const
```

Границы Ctags · строки 906–906

```
906 Возвращает *mTree
```

<a id="sym-1867232"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::setTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 919 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Grid::setTree(TreeBase::Ptr)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867323)

Комментарий исходника

```
@brief Associate the given tree with this grid, in place of its existing tree.
@throw ValueError if the tree pointer is null
@throw TypeError if the tree is not of type TreeType
@note Invalidates all references previously returned by baseTree(),
constBaseTree(), tree() or constTree().
```

<a id="sym-1867233"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::newTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 923 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Grid::newTree()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867324)

Комментарий исходника

```
@brief Associate a new, empty tree with this grid, in place of its existing tree.
@note The new tree has the same background value as the existing tree.
```

<a id="sym-1867234"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::readTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 933 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Grid::readTopology(std::istream &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867336)

Комментарий исходника

```
@brief Read the grid topology from a stream.
This will read only the grid structure, not the actual data buffers.
```

<a id="sym-1867235"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::writeTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 936 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Grid::writeTopology(std::ostream &) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867337)

Комментарий исходника

```
@brief Write the grid topology to a stream.
This will write only the grid structure, not the actual data buffers.
```

<a id="sym-1867236"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 939 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Grid::readBuffers(std::istream &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867338)

Комментарий исходника

```
Read all data buffers for this grid.
```

<a id="sym-1867237"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 941 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Grid::readBuffers(std::istream &,const CoordBBox &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867339)

Комментарий исходника

```
Read all of this grid's data buffers that intersect the given index-space bounding box.
```

<a id="sym-1867238"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::readNonresidentBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 947 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Grid::readNonresidentBuffers() const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867340)

Комментарий исходника

```
@brief Read all of this grid's data buffers that are not yet resident in memory
(because delayed loading is in effect).
@details If this grid was read from a memory-mapped file, this operation
disconnects the grid from the file.
@sa io::File::open, io::MappedFile
```

<a id="sym-1867239"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 949 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Grid::writeBuffers(std::ostream &) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867341)

Комментарий исходника

```
Write out all data buffers for this grid.
```

<a id="sym-1867240"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 952 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Grid::print(std::ostream &=std::cout,int verboseLevel=1) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867343)

Комментарий исходника

```
Output a human-readable description of this grid.
```

<a id="sym-1867241"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::hasMultiPassIO

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 959 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::Grid::hasMultiPassIO()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867342)

Комментарий исходника

```
@brief Return @c true if grids of this type require multiple I/O passes
to read and write data buffers.
@sa HasMultiPassIO
```

<a id="sym-1867242"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::isRegistered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 966 · function

```
bool openvdb::OPENVDB_VERSION_NAME::Grid::isRegistered()
```

AST · строки 966–966

```
966 Возвращает GridBase::isRegistered(Grid::gridType())
```

<a id="sym-1867243"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::registerGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 968 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::registerGrid()
```

AST · строки 968–968

```
968 Вызывает GridBase::registerGrid(Grid::gridType(), Grid::factory)
```

<a id="sym-1867244"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::unregisterGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 970 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::unregisterGrid()
```

AST · строки 970–970

```
970 Вызывает GridBase::unregisterGrid(Grid::gridType())
```

<a id="sym-1867245"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::Grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 977 · prototype

```
openvdb::OPENVDB_VERSION_NAME::Grid::Grid(TreePtrType tree,const MetaMap & meta,math::Transform::Ptr xform)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867301)

Комментарий исходника

```
Deep copy metadata, but share tree and transform.
```

<a id="sym-1867246"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::factory

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 980 · function

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::Grid::factory()
```

Возвращает результат Grid::create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 980–980

```
980 Возвращает Grid::create()
```

<a id="sym-1867247"></a>

## openvdb::OPENVDB_VERSION_NAME::gridPtrCast

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 998 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::gridPtrCast(const GridBase::Ptr & grid)
```

AST · строки 998–1001

```
1000 Возвращает GridBase::grid<GridType>(grid)
```

<a id="sym-1867248"></a>

## openvdb::OPENVDB_VERSION_NAME::gridConstPtrCast

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1014 · function

```
GridType::ConstPtr openvdb::OPENVDB_VERSION_NAME::gridConstPtrCast(const GridBase::ConstPtr & grid)
```

AST · строки 1014–1017

```
1016 Возвращает GridBase::constGrid<GridType>(grid)
```

<a id="sym-1867249"></a>

## openvdb::OPENVDB_VERSION_NAME::deepCopyTypedGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1031 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::deepCopyTypedGrid(const GridBase::ConstPtr & grid)
```

AST с фрагментами · строки 1031–1035

```
1033 Если (!grid || !grid->isType<GridType>())
1033   Возвращает typename GridType::Ptr()
1034 Возвращает gridPtrCast<GridType>(grid->deepCopyGrid())
```

<a id="sym-1867250"></a>

## openvdb::OPENVDB_VERSION_NAME::deepCopyTypedGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1040 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::deepCopyTypedGrid(const GridBase & grid)
```

AST с фрагментами · строки 1040–1044

```
1042 Если (!grid.isType<GridType>())
1042   Возвращает typename GridType::Ptr()
1043 Возвращает gridPtrCast<GridType>(grid.deepCopyGrid())
```

<a id="sym-1867251"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1072 · function

```
NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree(NonConstTreeType & t)
```

Границы Ctags · строки 1072–1072

```
1072 Возвращает t
```

<a id="sym-1867252"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1073 · function

```
NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree(NonConstGridType & g)
```

Возвращает результат g.tree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1073–1073

```
1073 Возвращает g.tree()
```

<a id="sym-1867253"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1074 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree(const NonConstTreeType & t)
```

Границы Ctags · строки 1074–1074

```
1074 Возвращает t
```

<a id="sym-1867254"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1075 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree(const NonConstGridType & g)
```

Возвращает результат g.tree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1075–1075

```
1075 Возвращает g.tree()
```

<a id="sym-1867255"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1076 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree(NonConstTreeType & t)
```

Границы Ctags · строки 1076–1076

```
1076 Возвращает t
```

<a id="sym-1867256"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1077 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree(NonConstGridType & g)
```

Возвращает результат g.constTree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1077–1077

```
1077 Возвращает g.constTree()
```

<a id="sym-1867257"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1078 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree(const NonConstTreeType & t)
```

Границы Ctags · строки 1078–1078

```
1078 Возвращает t
```

<a id="sym-1867258"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1079 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree(const NonConstGridType & g)
```

Возвращает результат g.constTree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1079–1079

```
1079 Возвращает g.constTree()
```

<a id="sym-1867259"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1102 · function

```
NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree(NonConstTreeType & t)
```

Границы Ctags · строки 1102–1102

```
1102 Возвращает t
```

<a id="sym-1867260"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1103 · function

```
NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree(NonConstGridType & g)
```

Возвращает результат g.tree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1103–1103

```
1103 Возвращает g.tree()
```

<a id="sym-1867261"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1104 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree(const NonConstTreeType & t)
```

Границы Ctags · строки 1104–1104

```
1104 Возвращает t
```

<a id="sym-1867262"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1105 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree(const NonConstGridType & g)
```

Возвращает результат g.tree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1105–1105

```
1105 Возвращает g.tree()
```

<a id="sym-1867263"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1106 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree(NonConstTreeType & t)
```

Границы Ctags · строки 1106–1106

```
1106 Возвращает t
```

<a id="sym-1867264"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1107 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree(NonConstGridType & g)
```

Возвращает результат g.constTree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1107–1107

```
1107 Возвращает g.constTree()
```

<a id="sym-1867265"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1108 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree(const NonConstTreeType & t)
```

Границы Ctags · строки 1108–1108

```
1108 Возвращает t
```

<a id="sym-1867266"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1109 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree(const NonConstGridType & g)
```

Возвращает результат g.constTree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1109–1109

```
1109 Возвращает g.constTree()
```

<a id="sym-1867267"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1131 · function

```
NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree(NonConstTreeType & t)
```

Границы Ctags · строки 1131–1131

```
1131 Возвращает t
```

<a id="sym-1867268"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1132 · function

```
NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree(NonConstGridType & g)
```

Возвращает результат g.tree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1132–1132

```
1132 Возвращает g.tree()
```

<a id="sym-1867269"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1133 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree(const NonConstTreeType & t)
```

Границы Ctags · строки 1133–1133

```
1133 Возвращает t
```

<a id="sym-1867270"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1134 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree(const NonConstGridType & g)
```

Возвращает результат g.tree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1134–1134

```
1134 Возвращает g.tree()
```

<a id="sym-1867271"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1135 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree(NonConstTreeType & t)
```

Границы Ctags · строки 1135–1135

```
1135 Возвращает t
```

<a id="sym-1867272"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1136 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree(NonConstGridType & g)
```

Возвращает результат g.constTree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1136–1136

```
1136 Возвращает g.constTree()
```

<a id="sym-1867273"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1137 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree(const NonConstTreeType & t)
```

Границы Ctags · строки 1137–1137

```
1137 Возвращает t
```

<a id="sym-1867274"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1138 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree(const NonConstGridType & g)
```

Возвращает результат g.constTree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1138–1138

```
1138 Возвращает g.constTree()
```

<a id="sym-1867275"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1160 · function

```
NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree(NonConstTreeType & t)
```

Границы Ctags · строки 1160–1160

```
1160 Возвращает t
```

<a id="sym-1867276"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1161 · function

```
NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree(NonConstGridType & g)
```

Возвращает результат g.tree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1161–1161

```
1161 Возвращает g.tree()
```

<a id="sym-1867277"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1162 · function

```
NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree(NonConstAccessorType & a)
```

Возвращает результат a.tree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1162–1162

```
1162 Возвращает a.tree()
```

<a id="sym-1867278"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1163 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree(ConstAccessorType & a)
```

Возвращает результат a.tree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1163–1163

```
1163 Возвращает a.tree()
```

<a id="sym-1867279"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1164 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree(const NonConstTreeType & t)
```

Границы Ctags · строки 1164–1164

```
1164 Возвращает t
```

<a id="sym-1867280"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1165 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree(const NonConstGridType & g)
```

Возвращает результат g.tree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1165–1165

```
1165 Возвращает g.tree()
```

<a id="sym-1867281"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1166 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree(const NonConstAccessorType & a)
```

Возвращает результат a.tree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1166–1166

```
1166 Возвращает a.tree()
```

<a id="sym-1867282"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1167 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::tree(const ConstAccessorType & a)
```

Возвращает результат a.tree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1167–1167

```
1167 Возвращает a.tree()
```

<a id="sym-1867283"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1168 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree(NonConstTreeType & t)
```

Границы Ctags · строки 1168–1168

```
1168 Возвращает t
```

<a id="sym-1867284"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1169 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree(NonConstGridType & g)
```

Возвращает результат g.constTree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1169–1169

```
1169 Возвращает g.constTree()
```

<a id="sym-1867285"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1170 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree(NonConstAccessorType & a)
```

Возвращает результат a.tree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1170–1170

```
1170 Возвращает a.tree()
```

<a id="sym-1867286"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1171 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree(ConstAccessorType & a)
```

Возвращает результат a.tree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1171–1171

```
1171 Возвращает a.tree()
```

<a id="sym-1867287"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1172 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree(const NonConstTreeType & t)
```

Границы Ctags · строки 1172–1172

```
1172 Возвращает t
```

<a id="sym-1867288"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1173 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree(const NonConstGridType & g)
```

Возвращает результат g.constTree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1173–1173

```
1173 Возвращает g.constTree()
```

<a id="sym-1867289"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1174 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree(const NonConstAccessorType & a)
```

Возвращает результат a.tree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1174–1174

```
1174 Возвращает a.tree()
```

<a id="sym-1867290"></a>

## openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1175 · function

```
const NonConstTreeType & openvdb::OPENVDB_VERSION_NAME::TreeAdapter::constTree(const ConstAccessorType & a)
```

Возвращает результат a.tree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1175–1175

```
1175 Возвращает a.tree()
```

<a id="sym-1867291"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::GridBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1211 · function

```
openvdb::OPENVDB_VERSION_NAME::GridBase::GridBase(const MetaMap & meta,math::Transform::Ptr xform)
```

AST · строки 1211–1216

```
1212 Инициализирует — : MetaMap(meta) , mTransform(xform)
1215 Если (!xform)
1215   Вызывает OPENVDB_THROW(ValueError, "Transform pointer is null")
```

<a id="sym-1867292"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1220 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::GridBase::grid(const GridBase::Ptr & grid)
```

AST с фрагментами · строки 1220–1228

```
1224 Если (grid && grid->type() == GridType::gridType())
1225   Возвращает StaticPtrCast<GridType>(grid)
1227 Возвращает typename GridType::Ptr()
```

<a id="sym-1867293"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1233 · function

```
GridType::ConstPtr openvdb::OPENVDB_VERSION_NAME::GridBase::grid(const GridBase::ConstPtr & grid)
```

AST · строки 1233–1237

```
1235 Возвращает ConstPtrCast<const GridType>( GridBase::grid<GridType>(ConstPtrCast<GridBase>(grid)))
```

<a id="sym-1867294"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::constGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1242 · function

```
GridType::ConstPtr openvdb::OPENVDB_VERSION_NAME::GridBase::constGrid(const GridBase::Ptr & grid)
```

AST · строки 1242–1245

```
1244 Возвращает ConstPtrCast<const GridType>(GridBase::grid<GridType>(grid))
```

<a id="sym-1867295"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::constGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1250 · function

```
GridType::ConstPtr openvdb::OPENVDB_VERSION_NAME::GridBase::constGrid(const GridBase::ConstPtr & grid)
```

AST · строки 1250–1254

```
1252 Возвращает ConstPtrCast<const GridType>( GridBase::grid<GridType>(ConstPtrCast<GridBase>(grid)))
```

<a id="sym-1867296"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::baseTreePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1258 · function

```
TreeBase::Ptr openvdb::OPENVDB_VERSION_NAME::GridBase::baseTreePtr()
```

AST · строки 1258–1261

```
1260 Возвращает ConstPtrCast<TreeBase>(this->constBaseTreePtr())
```

<a id="sym-1867297"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::setTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1265 · function

```
void openvdb::OPENVDB_VERSION_NAME::GridBase::setTransform(math::Transform::Ptr xform)
```

AST · строки 1265–1269

```
1267 Если (!xform)
1267   Вызывает OPENVDB_THROW(ValueError, "Transform pointer is null")
1268 Записывает в mTransform значение xform
```

<a id="sym-1867298"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::Grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1276 · function

```
openvdb::OPENVDB_VERSION_NAME::Grid::Grid()
```

AST · строки 1276–1278

```
1276 Инициализирует — : mTree(new TreeType)
1277 Пустое тело функции.
```

<a id="sym-1867299"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::Grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1282 · function

```
openvdb::OPENVDB_VERSION_NAME::Grid::Grid(const ValueType & background)
```

AST · строки 1282–1284

```
1282 Инициализирует — : mTree(new TreeType(background))
1283 Пустое тело функции.
```

<a id="sym-1867300"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::Grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1288 · function

```
openvdb::OPENVDB_VERSION_NAME::Grid::Grid(TreePtrType tree)
```

AST · строки 1288–1291

```
1288 Инициализирует — : mTree(tree)
1290 Если (!tree)
1290   Вызывает OPENVDB_THROW(ValueError, "Tree pointer is null")
```

<a id="sym-1867301"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::Grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1295 · function

```
openvdb::OPENVDB_VERSION_NAME::Grid::Grid(TreePtrType tree,const MetaMap & meta,math::Transform::Ptr xform)
```

AST · строки 1295–1300

```
1295 Инициализирует — : GridBase(meta, xform), mTree(tree)
1299 Если (!tree)
1299   Вызывает OPENVDB_THROW(ValueError, "Tree pointer is null")
```

<a id="sym-1867302"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::Grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1304 · function

```
openvdb::OPENVDB_VERSION_NAME::Grid::Grid(const Grid & other)
```

AST · строки 1304–1308

```
1304 Инициализирует — : GridBase(other), mTree(StaticPtrCast<TreeType>(other.mTree->copy()))
1307 Пустое тело функции.
```

<a id="sym-1867303"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::Grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1313 · function

```
openvdb::OPENVDB_VERSION_NAME::Grid::Grid(const Grid<OtherTreeType> & other)
```

AST · строки 1313–1317

```
1313 Инициализирует — : GridBase(other), mTree(new TreeType(other.constTree()))
1316 Пустое тело функции.
```

<a id="sym-1867304"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::Grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1321 · function

```
openvdb::OPENVDB_VERSION_NAME::Grid::Grid(Grid & other,ShallowCopy)
```

AST · строки 1321–1325

```
1321 Инициализирует — : GridBase(other), mTree(other.mTree)
1324 Пустое тело функции.
```

<a id="sym-1867305"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::Grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1329 · function

```
openvdb::OPENVDB_VERSION_NAME::Grid::Grid(const GridBase & other)
```

AST · строки 1329–1333

```
1329 Инициализирует — : GridBase(other), mTree(new TreeType)
1332 Пустое тело функции.
```

<a id="sym-1867306"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1339 · function

```
Grid<TreeT>::Ptr openvdb::OPENVDB_VERSION_NAME::Grid::create()
```

AST · строки 1339–1342

```
1341 Возвращает Grid::create(zeroVal<ValueType>())
```

<a id="sym-1867307"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1348 · function

```
Grid<TreeT>::Ptr openvdb::OPENVDB_VERSION_NAME::Grid::create(const ValueType & background)
```

AST · строки 1348–1351

```
1350 Возвращает Ptr(new Grid(background))
```

<a id="sym-1867308"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1357 · function

```
Grid<TreeT>::Ptr openvdb::OPENVDB_VERSION_NAME::Grid::create(TreePtrType tree)
```

AST · строки 1357–1360

```
1359 Возвращает Ptr(new Grid(tree))
```

<a id="sym-1867309"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1366 · function

```
Grid<TreeT>::Ptr openvdb::OPENVDB_VERSION_NAME::Grid::create(const GridBase & other)
```

AST · строки 1366–1369

```
1368 Возвращает Ptr(new Grid(other))
```

<a id="sym-1867310"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1377 · function

```
Grid<TreeT>::ConstPtr openvdb::OPENVDB_VERSION_NAME::Grid::copy() const
```

AST · строки 1377–1380

```
1379 Возвращает ConstPtr{new Grid{*const_cast<Grid*>(this), ShallowCopy{}}}
```

<a id="sym-1867311"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copyReplacingMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1385 · function

```
Grid<TreeT>::ConstPtr openvdb::OPENVDB_VERSION_NAME::Grid::copyReplacingMetadata(const MetaMap & meta) const
```

AST · строки 1385–1391

```
1387 Объявляет — math::Transform::Ptr transformPtr = ConstPtrCast<math::Transform>( this->constTransformPtr());
1389 Объявляет — TreePtrType treePtr = ConstPtrCast<TreeT>(this->constTreePtr());
1390 Возвращает ConstPtr{new Grid<TreeT>{treePtr, meta, transformPtr}}
```

<a id="sym-1867312"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copyReplacingTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1395 · function

```
Grid<TreeT>::ConstPtr openvdb::OPENVDB_VERSION_NAME::Grid::copyReplacingTransform(math::Transform::Ptr xform) const
```

Возвращает результат this->copyReplacingMetadataAndTransform с аргументами *this, xform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1395–1398

```
1397 Возвращает this->copyReplacingMetadataAndTransform(*this, xform)
```

<a id="sym-1867313"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copyReplacingMetadataAndTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1402 · function

```
Grid<TreeT>::ConstPtr openvdb::OPENVDB_VERSION_NAME::Grid::copyReplacingMetadataAndTransform(const MetaMap & meta,math::Transform::Ptr xform) const
```

AST · строки 1402–1407

```
1405 Объявляет — TreePtrType treePtr = ConstPtrCast<TreeT>(this->constTreePtr());
1406 Возвращает ConstPtr{new Grid<TreeT>{treePtr, meta, xform}}
```

<a id="sym-1867314"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1412 · function

```
Grid<TreeT>::Ptr openvdb::OPENVDB_VERSION_NAME::Grid::copy()
```

AST · строки 1412–1415

```
1414 Возвращает Ptr{new Grid{*this, ShallowCopy{}}}
```

<a id="sym-1867315"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copyWithNewTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1420 · function

```
Grid<TreeT>::Ptr openvdb::OPENVDB_VERSION_NAME::Grid::copyWithNewTree() const
```

AST · строки 1420–1425

```
1422 Объявляет — Ptr result{new Grid{*const_cast<Grid*>(this), ShallowCopy{}}};
1423 Вызывает result->newTree()
1424 Возвращает result
```

<a id="sym-1867316"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copyGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1430 · function

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::Grid::copyGrid()
```

Возвращает результат this->copy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1430–1433

```
1432 Возвращает this->copy()
```

<a id="sym-1867317"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copyGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1437 · function

```
GridBase::ConstPtr openvdb::OPENVDB_VERSION_NAME::Grid::copyGrid() const
```

Возвращает результат this->copy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1437–1440

```
1439 Возвращает this->copy()
```

<a id="sym-1867318"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copyGridReplacingMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1444 · function

```
GridBase::ConstPtr openvdb::OPENVDB_VERSION_NAME::Grid::copyGridReplacingMetadata(const MetaMap & meta) const
```

Возвращает результат this->copyReplacingMetadata с аргументами meta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1444–1447

```
1446 Возвращает this->copyReplacingMetadata(meta)
```

<a id="sym-1867319"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copyGridReplacingTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1451 · function

```
GridBase::ConstPtr openvdb::OPENVDB_VERSION_NAME::Grid::copyGridReplacingTransform(math::Transform::Ptr xform) const
```

Возвращает результат this->copyReplacingTransform с аргументами xform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1451–1454

```
1453 Возвращает this->copyReplacingTransform(xform)
```

<a id="sym-1867320"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copyGridReplacingMetadataAndTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1458 · function

```
GridBase::ConstPtr openvdb::OPENVDB_VERSION_NAME::Grid::copyGridReplacingMetadataAndTransform(const MetaMap & meta,math::Transform::Ptr xform) const
```

Возвращает результат this->copyReplacingMetadataAndTransform с аргументами meta, xform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1458–1462

```
1461 Возвращает this->copyReplacingMetadataAndTransform(meta, xform)
```

<a id="sym-1867321"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::copyGridWithNewTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1466 · function

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::Grid::copyGridWithNewTree() const
```

Возвращает результат this->copyWithNewTree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1466–1469

```
1468 Возвращает this->copyWithNewTree()
```

<a id="sym-1867322"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::isTreeUnique

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1477 · function

```
bool openvdb::OPENVDB_VERSION_NAME::Grid::isTreeUnique() const
```

AST · строки 1477–1480

```
1479 Возвращает mTree.use_count() == 1
```

<a id="sym-1867323"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::setTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1485 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::setTree(TreeBase::Ptr tree)
```

AST · строки 1485–1493

```
1487 Если (!tree)
1487   Вызывает OPENVDB_THROW(ValueError, "Tree pointer is null")
1488 Если (tree->type() != TreeType::treeType())
1489   Вызывает OPENVDB_THROW(TypeError, "Cannot assign a tree of type " + tree->type() + " to a grid of type " + this->type())
1492 Записывает в mTree значение StaticPtrCast<TreeType>(tree)
```

<a id="sym-1867324"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::newTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1498 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::newTree()
```

AST · строки 1498–1501

```
1500 Вызывает mTree.reset(new TreeType(this->background()))
```

<a id="sym-1867325"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::sparseFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1509 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::sparseFill(const CoordBBox & bbox,const ValueType & value,bool active)
```

AST · строки 1509–1512

```
1511 Вызывает tree().sparseFill(bbox, value, active)
```

<a id="sym-1867326"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1517 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::fill(const CoordBBox & bbox,const ValueType & value,bool active)
```

Передаёт управление this->sparseFill с аргументами bbox, value, active. Сам вызов записан как отдельная инструкция.

AST · строки 1517–1520

```
1519 Вызывает this->sparseFill(bbox, value, active)
```

<a id="sym-1867327"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::denseFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1524 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::denseFill(const CoordBBox & bbox,const ValueType & value,bool active)
```

AST · строки 1524–1527

```
1526 Вызывает tree().denseFill(bbox, value, active)
```

<a id="sym-1867328"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::pruneGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1531 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::pruneGrid(float tolerance)
```

AST · строки 1531–1535

```
1533 Объявляет — const auto value = math::cwiseAdd(zeroVal<ValueType>(), tolerance);
1534 Вызывает this->tree().prune(static_cast<ValueType>(value))
```

<a id="sym-1867329"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1539 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::clip(const CoordBBox & bbox)
```

AST · строки 1539–1542

```
1541 Вызывает tree().clip(bbox)
```

<a id="sym-1867330"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1546 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::merge(Grid & other,MergePolicy policy)
```

AST · строки 1546–1549

```
1548 Вызывает tree().merge(other.tree(), policy)
```

<a id="sym-1867331"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::topologyUnion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1555 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::topologyUnion(const Grid<OtherTreeType> & other)
```

AST · строки 1555–1558

```
1557 Вызывает tree().topologyUnion(other.tree())
```

<a id="sym-1867332"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::topologyIntersection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1564 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::topologyIntersection(const Grid<OtherTreeType> & other)
```

AST · строки 1564–1567

```
1566 Вызывает tree().topologyIntersection(other.tree())
```

<a id="sym-1867333"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::topologyDifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1573 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::topologyDifference(const Grid<OtherTreeType> & other)
```

AST · строки 1573–1576

```
1575 Вызывает tree().topologyDifference(other.tree())
```

<a id="sym-1867334"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::evalActiveVoxelBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1584 · function

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::Grid::evalActiveVoxelBoundingBox() const
```

AST · строки 1584–1589

```
1586 Объявляет — CoordBBox bbox;
1587 Вызывает tree().evalActiveVoxelBoundingBox(bbox)
1588 Возвращает bbox
```

<a id="sym-1867335"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::evalActiveVoxelDim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1594 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::Grid::evalActiveVoxelDim() const
```

AST · строки 1594–1599

```
1596 Объявляет — Coord dim;
1597 Объявляет — const bool nonempty = tree().evalActiveVoxelDim(dim);
1598 Возвращает (nonempty ? dim : Coord())
```

<a id="sym-1867336"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::readTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1610 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::readTopology(std::istream & is)
```

AST · строки 1610–1613

```
1612 Вызывает tree().readTopology(is, saveFloatAsHalf())
```

<a id="sym-1867337"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::writeTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1618 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::writeTopology(std::ostream & os) const
```

AST · строки 1618–1621

```
1620 Вызывает tree().writeTopology(os, saveFloatAsHalf())
```

<a id="sym-1867338"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1626 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::readBuffers(std::istream & is)
```

AST · строки 1626–1643

```
1628 Вызывает io::checkFormatVersion(is)
1630 Если (!hasMultiPassIO())
1631   Вызывает tree().readBuffers(is, saveFloatAsHalf())
1632 Иначе
1633   Объявляет — uint16_t numPasses = 1;
1634   Вызывает is.read(reinterpret_cast<char*>(&numPasses), sizeof(uint16_t))
1635   Объявляет — const io::StreamMetadata::Ptr meta = io::getStreamMetadataPtr(is);
1636   Вызывает OPENVDB_ASSERT(bool(meta))
1637   Цикл — for (uint16_t passIndex = 0; passIndex < numPasses; ++passIndex)
1638     Объявляет — uint32_t pass = (uint32_t(numPasses) << 16) | uint32_t(passIndex);
1639     Вызывает meta->setPass(pass)
1640     Вызывает tree().readBuffers(is, saveFloatAsHalf())
```

<a id="sym-1867339"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1650 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::readBuffers(std::istream & is,const CoordBBox & bbox)
```

AST · строки 1650–1670

```
1652 Вызывает io::checkFormatVersion(is)
1654 Если (!hasMultiPassIO())
1655   Вызывает tree().readBuffers(is, bbox, saveFloatAsHalf())
1656 Иначе
1657   Объявляет — uint16_t numPasses = 1;
1658   Вызывает is.read(reinterpret_cast<char*>(&numPasses), sizeof(uint16_t))
1659   Объявляет — const io::StreamMetadata::Ptr meta = io::getStreamMetadataPtr(is);
1660   Вызывает OPENVDB_ASSERT(bool(meta))
1661   Цикл — for (uint16_t passIndex = 0; passIndex < numPasses; ++passIndex)
1662     Объявляет — uint32_t pass = (uint32_t(numPasses) << 16) | uint32_t(passIndex);
1663     Вызывает meta->setPass(pass)
1664     Вызывает tree().readBuffers(is, saveFloatAsHalf())
1668   Вызывает tree().clip(bbox)
```

<a id="sym-1867340"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::readNonresidentBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1675 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::readNonresidentBuffers() const
```

AST · строки 1675–1678

```
1677 Вызывает tree().readNonresidentBuffers()
```

<a id="sym-1867341"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1683 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::writeBuffers(std::ostream & os) const
```

AST · строки 1683–1706

```
1685 Если (!hasMultiPassIO())
1686   Вызывает tree().writeBuffers(os, saveFloatAsHalf())
1687 Иначе
1689   Объявляет — const io::StreamMetadata::Ptr meta = io::getStreamMetadataPtr(os);
1690   Вызывает OPENVDB_ASSERT(bool(meta))
1691   Объявляет — uint16_t numPasses = 1;
1692   Вызывает meta->setCountingPasses(true)
1693   Вызывает meta->setPass(0)
1694   Вызывает tree().writeBuffers(os, saveFloatAsHalf())
1695   Записывает в numPasses значение static_cast<uint16_t>(meta->pass())
1696   Вызывает os.write(reinterpret_cast<const char*>(&numPasses), sizeof(uint16_t))
1697   Вызывает meta->setCountingPasses(false)
1700   Цикл — for (uint16_t passIndex = 0; passIndex < numPasses; ++passIndex)
1701     Объявляет — uint32_t pass = (uint32_t(numPasses) << 16) | uint32_t(passIndex);
1702     Вызывает meta->setPass(pass)
1703     Вызывает tree().writeBuffers(os, saveFloatAsHalf())
```

<a id="sym-1867342"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::hasMultiPassIO

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1712 · function

```
bool openvdb::OPENVDB_VERSION_NAME::Grid::hasMultiPassIO()
```

AST · строки 1712–1715

```
1714 Возвращает HasMultiPassIO<Grid>::value
```

<a id="sym-1867343"></a>

## openvdb::OPENVDB_VERSION_NAME::Grid::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1720 · function

```
void openvdb::OPENVDB_VERSION_NAME::Grid::print(std::ostream & os,int verboseLevel) const
```

AST · строки 1720–1739

```
1722 Вызывает tree().print(os, verboseLevel)
1724 Если (metaCount() > 0)
1725   Операция — os << "Additional metadata:" << std::endl
1726   Цикл — for (ConstMetaIterator it = beginMeta(), end = endMeta(); it != end; ++it)
1727     Операция — os << "  " << it->first
1728     Если (it->second)
1729       Объявляет — const std::string value = it->second->str();
1730       Если (!value.empty())
1730         Операция — os << ": " << value
1732     Операция — os << "\n"
1736 Операция — os << "Transform:" << std::endl
1737 Вызывает transform().print(os, /*indent=*/"  ")
1738 Операция — os << std::endl
```

<a id="sym-1867344"></a>

## openvdb::OPENVDB_VERSION_NAME::createGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1747 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::createGrid(const typename GridType::ValueType & background)
```

Возвращает результат GridType::create с аргументами background. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1747–1750

```
1749 Возвращает GridType::create(background)
```

<a id="sym-1867345"></a>

## openvdb::OPENVDB_VERSION_NAME::createGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1755 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::createGrid()
```

Возвращает результат GridType::create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1755–1758

```
1757 Возвращает GridType::create()
```

<a id="sym-1867346"></a>

## openvdb::OPENVDB_VERSION_NAME::createGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1763 · function

```
Grid<typename TreePtrType::element_type>::Ptr openvdb::OPENVDB_VERSION_NAME::createGrid(TreePtrType tree)
```

AST · строки 1763–1767

```
1765 Операция — using TreeType = typename TreePtrType::element_type;
1766 Возвращает Grid<TreeType>::create(tree)
```

<a id="sym-1867347"></a>

## openvdb::OPENVDB_VERSION_NAME::createLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1772 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::createLevelSet(Real voxelSize,Real halfWidth)
```

AST · строки 1772–1785

```
1774 Операция — using ValueType = typename GridType::ValueType;
1777 Операция — static_assert(openvdb::is_floating_point<ValueType>::value, "level-set grids must be floating-point-valued");
1780 Объявляет — typename GridType::Ptr grid = GridType::create( /*background=*/static_cast<ValueType>(voxelSize * halfWidth));
1782 Вызывает grid->setTransform(math::Transform::createLinearTransform(voxelSize))
1783 Вызывает grid->setGridClass(GRID_LEVEL_SET)
1784 Возвращает grid
```

<a id="sym-1867348"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1793 · function

```
bool openvdb::OPENVDB_VERSION_NAME::GridBase::apply(OpT & op) const
```

AST · строки 1793–1796

```
1795 Возвращает GridTypeListT::template apply<OpT&, const GridBase>(std::ref(op), *this)
```

<a id="sym-1867349"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1800 · function

```
bool openvdb::OPENVDB_VERSION_NAME::GridBase::apply(OpT & op)
```

AST · строки 1800–1803

```
1802 Возвращает GridTypeListT::template apply<OpT&, GridBase>(std::ref(op), *this)
```

<a id="sym-1867350"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1807 · function

```
bool openvdb::OPENVDB_VERSION_NAME::GridBase::apply(const OpT & op) const
```

AST · строки 1807–1810

```
1809 Возвращает GridTypeListT::template apply<const OpT&, const GridBase>(std::ref(op), *this)
```

<a id="sym-1867351"></a>

## openvdb::OPENVDB_VERSION_NAME::GridBase::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Grid.h, строка 1814 · function

```
bool openvdb::OPENVDB_VERSION_NAME::GridBase::apply(const OpT & op)
```

AST · строки 1814–1817

```
1816 Возвращает GridTypeListT::template apply<const OpT&, GridBase>(std::ref(op), *this)
```

<a id="sym-1867352"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::MetaMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 30 · function

```
openvdb::OPENVDB_VERSION_NAME::MetaMap::MetaMap()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1867353"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::MetaMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 31 · prototype

```
openvdb::OPENVDB_VERSION_NAME::MetaMap::MetaMap(const MetaMap & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867354"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::~MetaMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 32 · function

```
openvdb::OPENVDB_VERSION_NAME::MetaMap::~MetaMap()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1867355"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::copyMeta

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 35 · prototype

```
MetaMap::Ptr openvdb::OPENVDB_VERSION_NAME::MetaMap::copyMeta() const
```

Комментарий исходника

```
Return a copy of this map whose fields are shared with this map.
```

<a id="sym-1867356"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::deepCopyMeta

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 37 · prototype

```
MetaMap::Ptr openvdb::OPENVDB_VERSION_NAME::MetaMap::deepCopyMeta() const
```

Комментарий исходника

```
Return a deep copy of this map that shares no data with this map.
```

<a id="sym-1867357"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 40 · prototype

```
MetaMap & openvdb::OPENVDB_VERSION_NAME::MetaMap::operator =(const MetaMap &)
```

Комментарий исходника

```
Assign a deep copy of another map to this map.
```

<a id="sym-1867358"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::readMeta

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 43 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::MetaMap::readMeta(std::istream &)
```

Комментарий исходника

```
Unserialize metadata from the given stream.
```

<a id="sym-1867359"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::writeMeta

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 45 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::MetaMap::writeMeta(std::ostream &) const
```

Комментарий исходника

```
Serialize metadata to the given stream.
```

<a id="sym-1867360"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::insertMeta

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 54 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::MetaMap::insertMeta(const Name &,const Metadata & value)
```

Комментарий исходника

```
@brief Insert a new metadata field or overwrite the value of an existing field.
@details If a field with the given name doesn't already exist, add a new field.
Otherwise, if the new value's type is the same as the existing field's value type,
overwrite the existing value with new value.
@throw TypeError if a field with the given name already exists, but its value type
is not the same as the new value's
@throw ValueError if the given field name is empty.
```

<a id="sym-1867361"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::insertMeta

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 58 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::MetaMap::insertMeta(const MetaMap &)
```

Комментарий исходника

```
@brief Deep copy all of the metadata fields from the given map into this map.
@throw TypeError if any field in the given map has the same name as
but a different value type than one of this map's fields.
```

<a id="sym-1867362"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::removeMeta

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 61 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::MetaMap::removeMeta(const Name &)
```

Комментарий исходника

```
Remove the given metadata field if it exists.
```

<a id="sym-1867363"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 66 · prototype

```
Metadata::Ptr openvdb::OPENVDB_VERSION_NAME::MetaMap::operator [](const Name &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867380)

Комментарий исходника

```
@{
@brief Return a pointer to the metadata with the given name.
If no such field exists, return a null pointer.
```

<a id="sym-1867364"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 67 · prototype

```
Metadata::ConstPtr openvdb::OPENVDB_VERSION_NAME::MetaMap::operator [](const Name &) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867381)

<a id="sym-1867365"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::getMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 73 · prototype

```
T::Ptr openvdb::OPENVDB_VERSION_NAME::MetaMap::getMetadata(const Name &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867382)

Комментарий исходника

```
@{
@brief Return a pointer to a TypedMetadata object of type @c T and with the given name.
If no such field exists or if there is a type mismatch, return a null pointer.
```

<a id="sym-1867366"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::getMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 74 · prototype

```
T::ConstPtr openvdb::OPENVDB_VERSION_NAME::MetaMap::getMetadata(const Name &) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867383)

Комментарий исходника

```
@{
@brief Return a pointer to a TypedMetadata object of type @c T and with the given name.
If no such field exists or if there is a type mismatch, return a null pointer.
```

<a id="sym-1867367"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::metaValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 80 · prototype

```
T & openvdb::OPENVDB_VERSION_NAME::MetaMap::metaValue(const Name &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867385)

Комментарий исходника

```
@brief Return a reference to the value of type @c T stored in the given metadata field.
@throw LookupError if no field with the given name exists.
@throw TypeError if the given field is not of type @c T.
```

<a id="sym-1867368"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::metaValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 81 · prototype

```
const T & openvdb::OPENVDB_VERSION_NAME::MetaMap::metaValue(const Name &) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867386)

Комментарий исходника

```
@brief Return a reference to the value of type @c T stored in the given metadata field.
@throw LookupError if no field with the given name exists.
@throw TypeError if the given field is not of type @c T.
```

<a id="sym-1867369"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::beginMeta

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 84 · function

```
MetaIterator openvdb::OPENVDB_VERSION_NAME::MetaMap::beginMeta()
```

Возвращает результат mMeta.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает mMeta.begin()
```

<a id="sym-1867370"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::endMeta

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 85 · function

```
MetaIterator openvdb::OPENVDB_VERSION_NAME::MetaMap::endMeta()
```

Возвращает результат mMeta.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает mMeta.end()
```

<a id="sym-1867371"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::beginMeta

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 86 · function

```
ConstMetaIterator openvdb::OPENVDB_VERSION_NAME::MetaMap::beginMeta() const
```

Возвращает результат mMeta.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает mMeta.begin()
```

<a id="sym-1867372"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::endMeta

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 87 · function

```
ConstMetaIterator openvdb::OPENVDB_VERSION_NAME::MetaMap::endMeta() const
```

Возвращает результат mMeta.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает mMeta.end()
```

<a id="sym-1867373"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::clearMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 89 · function

```
void openvdb::OPENVDB_VERSION_NAME::MetaMap::clearMetadata()
```

Передаёт управление mMeta.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–89

```
89 Вызывает mMeta.clear()
```

<a id="sym-1867374"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::metaCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 91 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::MetaMap::metaCount() const
```

Возвращает результат mMeta.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает mMeta.size()
```

<a id="sym-1867375"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 94 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::MetaMap::str(const std::string & indent="") const
```

Комментарий исходника

```
Return a string describing this metadata map.  Prefix each line with @a indent.
```

<a id="sym-1867376"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 97 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::MetaMap::operator ==(const MetaMap & other) const
```

Комментарий исходника

```
Return @c true if the given map is equivalent to this map.
```

<a id="sym-1867377"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 99 · function

```
bool openvdb::OPENVDB_VERSION_NAME::MetaMap::operator !=(const MetaMap & other) const
```

AST · строки 99–99

```
99 Возвращает !(*this == other)
```

<a id="sym-1867378"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::getValidTypedMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 106 · prototype

```
TypedMetadata<T>::Ptr openvdb::OPENVDB_VERSION_NAME::MetaMap::getValidTypedMetadata(const Name &) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867384)

Комментарий исходника

```
@brief Return a pointer to TypedMetadata with the given template parameter.
@throw LookupError if no field with the given name is found.
@throw TypeError if the given field is not of type T.
```

<a id="sym-1867379"></a>

## openvdb::OPENVDB_VERSION_NAME::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 112 · prototype

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::operator <<(std::ostream &,const MetaMap &)
```

Комментарий исходника

```
Write a MetaMap to an output stream
```

<a id="sym-1867380"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 119 · function

```
Metadata::Ptr openvdb::OPENVDB_VERSION_NAME::MetaMap::operator [](const Name & name)
```

AST · строки 119–123

```
121 Объявляет — MetaIterator iter = mMeta.find(name);
122 Возвращает (iter == mMeta.end() ? Metadata::Ptr() : iter->second)
```

<a id="sym-1867381"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 126 · function

```
Metadata::ConstPtr openvdb::OPENVDB_VERSION_NAME::MetaMap::operator [](const Name & name) const
```

AST · строки 126–130

```
128 Объявляет — ConstMetaIterator iter = mMeta.find(name);
129 Возвращает (iter == mMeta.end() ? Metadata::Ptr() : iter->second)
```

<a id="sym-1867382"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::getMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 138 · function

```
T::Ptr openvdb::OPENVDB_VERSION_NAME::MetaMap::getMetadata(const Name & name)
```

AST с фрагментами · строки 138–151

```
140 Объявляет — ConstMetaIterator iter = mMeta.find(name);
141 Если (iter == mMeta.end())
141   Возвращает typename T::Ptr{}
147 Если (iter->second->typeName() == T::staticTypeName())
148   Возвращает StaticPtrCast<T, Metadata>(iter->second)
150 Возвращает typename T::Ptr{}
```

<a id="sym-1867383"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::getMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 155 · function

```
T::ConstPtr openvdb::OPENVDB_VERSION_NAME::MetaMap::getMetadata(const Name & name) const
```

AST с фрагментами · строки 155–168

```
157 Объявляет — ConstMetaIterator iter = mMeta.find(name);
158 Если (iter == mMeta.end())
158   Возвращает typename T::ConstPtr{}
164 Если (iter->second->typeName() == T::staticTypeName())
165   Возвращает StaticPtrCast<const T, const Metadata>(iter->second)
167 Возвращает typename T::ConstPtr{}
```

<a id="sym-1867384"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::getValidTypedMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 176 · function

```
TypedMetadata<T>::Ptr openvdb::OPENVDB_VERSION_NAME::MetaMap::getValidTypedMetadata(const Name & name) const
```

AST · строки 176–191

```
178 Объявляет — ConstMetaIterator iter = mMeta.find(name);
179 Если (iter == mMeta.end())
179   Вызывает OPENVDB_THROW(LookupError, "Cannot find metadata " << name)
185 Объявляет — typename TypedMetadata<T>::Ptr m;
186 Если (iter->second->typeName() == TypedMetadata<T>::staticTypeName())
187   Записывает в m значение StaticPtrCast<TypedMetadata<T>, Metadata>(iter->second)
189 Если (!m)
189   Вызывает OPENVDB_THROW(TypeError, "Invalid type for metadata " << name)
190 Возвращает m
```

<a id="sym-1867385"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::metaValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 199 · function

```
T & openvdb::OPENVDB_VERSION_NAME::MetaMap::metaValue(const Name & name)
```

AST · строки 199–203

```
201 Объявляет — typename TypedMetadata<T>::Ptr m = getValidTypedMetadata<T>(name);
202 Возвращает m->value()
```

<a id="sym-1867386"></a>

## openvdb::OPENVDB_VERSION_NAME::MetaMap::metaValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/MetaMap.h, строка 208 · function

```
const T & openvdb::OPENVDB_VERSION_NAME::MetaMap::metaValue(const Name & name) const
```

AST · строки 208–212

```
210 Объявляет — typename TypedMetadata<T>::Ptr m = getValidTypedMetadata<T>(name);
211 Возвращает m->value()
```

<a id="sym-1867387"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::Metadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 30 · function

```
openvdb::OPENVDB_VERSION_NAME::Metadata::Metadata()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1867388"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::~Metadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 31 · function

```
openvdb::OPENVDB_VERSION_NAME::Metadata::~Metadata()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1867389"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::Metadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 34 · prototype

```
openvdb::OPENVDB_VERSION_NAME::Metadata::Metadata(const Metadata &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1867390"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 35 · prototype

```
Metadata & openvdb::OPENVDB_VERSION_NAME::Metadata::operator =(const Metadata &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1867391"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::typeName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 38 · prototype

```
Name openvdb::OPENVDB_VERSION_NAME::Metadata::typeName() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867392"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 41 · prototype

```
Metadata::Ptr openvdb::OPENVDB_VERSION_NAME::Metadata::copy() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867393"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 44 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Metadata::copy(const Metadata & other)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867394"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 47 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::Metadata::str() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867395"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::asBool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 51 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::Metadata::asBool() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867396"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 54 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::Metadata::operator ==(const Metadata & other) const
```

Комментарий исходника

```
Return @c true if the given metadata is equivalent to this metadata.
```

<a id="sym-1867397"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 56 · function

```
bool openvdb::OPENVDB_VERSION_NAME::Metadata::operator !=(const Metadata & other) const
```

AST · строки 56–56

```
56 Возвращает !(*this == other)
```

<a id="sym-1867398"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 59 · prototype

```
Index32 openvdb::OPENVDB_VERSION_NAME::Metadata::size() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867399"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 62 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Metadata::read(std::istream &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867443)

Комментарий исходника

```
Unserialize this metadata from a stream.
```

<a id="sym-1867400"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 64 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Metadata::write(std::ostream &) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867444)

Комментарий исходника

```
Serialize this metadata to a stream.
```

<a id="sym-1867401"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::createMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 67 · prototype

```
Metadata::Ptr openvdb::OPENVDB_VERSION_NAME::Metadata::createMetadata(const Name & typeName)
```

Комментарий исходника

```
Create new metadata of the given type.
```

<a id="sym-1867402"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::isRegisteredType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 70 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::Metadata::isRegisteredType(const Name & typeName)
```

Комментарий исходника

```
Return @c true if the given type is known by the metadata type registry.
```

<a id="sym-1867403"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::clearRegistry

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 73 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Metadata::clearRegistry()
```

Комментарий исходника

```
Clear out the metadata registry.
```

<a id="sym-1867404"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::registerType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 76 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Metadata::registerType(const Name & typeName,Metadata::Ptr (* createMetadata)())
```

Комментарий исходника

```
Register the given metadata type along with a factory function.
```

<a id="sym-1867405"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::unregisterType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 77 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Metadata::unregisterType(const Name & typeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867406"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::readSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 81 · prototype

```
Index32 openvdb::OPENVDB_VERSION_NAME::Metadata::readSize(std::istream &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867442)

Комментарий исходника

```
Read the size of the metadata from a stream.
```

<a id="sym-1867407"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::writeSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 83 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Metadata::writeSize(std::ostream &) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867441)

Комментарий исходника

```
Write the size of the metadata to a stream.
```

<a id="sym-1867408"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::readValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 86 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Metadata::readValue(std::istream &,Index32 numBytes)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867409"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::writeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 88 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::Metadata::writeValue(std::ostream &) const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867410"></a>

## openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::UnknownMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 98 · function

```
openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::UnknownMetadata(const Name & typ="<unknown>")
```

AST · строки 98–98

```
98 Инициализирует — : mTypeName(typ)
98 Пустое тело функции.
```

<a id="sym-1867411"></a>

## openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::typeName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 100 · function

```
Name openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::typeName() const
```

AST · строки 100–100

```
100 Возвращает mTypeName
```

<a id="sym-1867412"></a>

## openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 101 · prototype

```
Metadata::Ptr openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867413"></a>

## openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 102 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::copy(const Metadata &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867414"></a>

## openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 103 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::str() const
```

AST · строки 103–103

```
103 Возвращает (mBytes.empty() ? "" : "<binary data>")
```

<a id="sym-1867415"></a>

## openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::asBool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 104 · function

```
bool openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::asBool() const
```

AST · строки 104–104

```
104 Возвращает !mBytes.empty()
```

<a id="sym-1867416"></a>

## openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 105 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::size() const
```

AST · строки 105–105

```
105 Возвращает static_cast<Index32>(mBytes.size())
```

<a id="sym-1867417"></a>

## openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 107 · function

```
void openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::setValue(const ByteVec & bytes)
```

Выполняет присваивание mBytes из bytes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–107

```
107 Записывает в mBytes значение bytes
```

<a id="sym-1867418"></a>

## openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::value

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 108 · function

```
const ByteVec & openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::value() const
```

Границы Ctags · строки 108–108

```
108 Возвращает mBytes
```

<a id="sym-1867419"></a>

## openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::readValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 111 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::readValue(std::istream &,Index32 numBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867420"></a>

## openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::writeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 112 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::UnknownMetadata::writeValue(std::ostream &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867421"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::TypedMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 128 · prototype

```
openvdb::OPENVDB_VERSION_NAME::TypedMetadata::TypedMetadata()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867445)

<a id="sym-1867422"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::TypedMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 129 · prototype

```
openvdb::OPENVDB_VERSION_NAME::TypedMetadata::TypedMetadata(const T & value)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867446)

<a id="sym-1867423"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::TypedMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 130 · prototype

```
openvdb::OPENVDB_VERSION_NAME::TypedMetadata::TypedMetadata(const TypedMetadata<T> & other)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867447)

<a id="sym-1867424"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::typeName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 133 · prototype

```
Name openvdb::OPENVDB_VERSION_NAME::TypedMetadata::typeName() const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867449)

<a id="sym-1867425"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 134 · prototype

```
Metadata::Ptr openvdb::OPENVDB_VERSION_NAME::TypedMetadata::copy() const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867453)

<a id="sym-1867426"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 135 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::TypedMetadata::copy(const Metadata & other)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867454)

<a id="sym-1867427"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 136 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::TypedMetadata::str() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1868.md#sym-1867457) · [вариант 2](symbols-1868.md#sym-1867463)

<a id="sym-1867428"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::asBool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 137 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::TypedMetadata::asBool() const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867458)

<a id="sym-1867429"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 138 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::TypedMetadata::size() const
```

AST · строки 138–138

```
138 Возвращает static_cast<Index32>(sizeof(T))
```

<a id="sym-1867430"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 141 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::TypedMetadata::setValue(const T &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867450)

Комментарий исходника

```
Set this metadata's value.
```

<a id="sym-1867431"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::value

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 143 · prototype

```
T & openvdb::OPENVDB_VERSION_NAME::TypedMetadata::value()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867451)

Комментарий исходника

```
Return this metadata's value.
```

<a id="sym-1867432"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::value

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 144 · prototype

```
const T & openvdb::OPENVDB_VERSION_NAME::TypedMetadata::value() const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867452)

<a id="sym-1867433"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::staticTypeName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 148 · function

```
Name openvdb::OPENVDB_VERSION_NAME::TypedMetadata::staticTypeName()
```

AST · строки 148–148

```
148 Возвращает typeNameAsString<T>()
```

<a id="sym-1867434"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::createMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 151 · prototype

```
Metadata::Ptr openvdb::OPENVDB_VERSION_NAME::TypedMetadata::createMetadata()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867459)

Комментарий исходника

```
Create new metadata of this type.
```

<a id="sym-1867435"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::registerType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 153 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::TypedMetadata::registerType()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867460)

<a id="sym-1867436"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::unregisterType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 154 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::TypedMetadata::unregisterType()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867461)

<a id="sym-1867437"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::isRegisteredType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 155 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::TypedMetadata::isRegisteredType()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867462)

<a id="sym-1867438"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::readValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 158 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::TypedMetadata::readValue(std::istream &,Index32 numBytes)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867455)

<a id="sym-1867439"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::writeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 159 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::TypedMetadata::writeValue(std::ostream &) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867456)

<a id="sym-1867440"></a>

## openvdb::OPENVDB_VERSION_NAME::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 166 · prototype

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::operator <<(std::ostream & ostr,const Metadata & metadata)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867464)

Комментарий исходника

```
Write a Metadata to an output stream
```

<a id="sym-1867441"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::writeSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 173 · function

```
void openvdb::OPENVDB_VERSION_NAME::Metadata::writeSize(std::ostream & os) const
```

AST · строки 173–177

```
175 Объявляет — const Index32 n = this->size();
176 Вызывает os.write(reinterpret_cast<const char*>(&n), sizeof(Index32))
```

<a id="sym-1867442"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::readSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 181 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::Metadata::readSize(std::istream & is)
```

AST · строки 181–186

```
183 Объявляет — Index32 n = 0;
184 Вызывает is.read(reinterpret_cast<char*>(&n), sizeof(Index32))
185 Возвращает n
```

<a id="sym-1867443"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 190 · function

```
void openvdb::OPENVDB_VERSION_NAME::Metadata::read(std::istream & is)
```

AST · строки 190–194

```
192 Объявляет — const Index32 numBytes = this->readSize(is);
193 Вызывает this->readValue(is, numBytes)
```

<a id="sym-1867444"></a>

## openvdb::OPENVDB_VERSION_NAME::Metadata::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 198 · function

```
void openvdb::OPENVDB_VERSION_NAME::Metadata::write(std::ostream & os) const
```

AST · строки 198–202

```
200 Вызывает this->writeSize(os)
201 Вызывает this->writeValue(os)
```

<a id="sym-1867445"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::TypedMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 210 · function

```
openvdb::OPENVDB_VERSION_NAME::TypedMetadata::TypedMetadata()
```

AST · строки 210–212

```
210 Инициализирует — : mValue(T())
211 Пустое тело функции.
```

<a id="sym-1867446"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::TypedMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 216 · function

```
openvdb::OPENVDB_VERSION_NAME::TypedMetadata::TypedMetadata(const T & value)
```

AST · строки 216–218

```
216 Инициализирует — : mValue(value)
217 Пустое тело функции.
```

<a id="sym-1867447"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::TypedMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 222 · function

```
openvdb::OPENVDB_VERSION_NAME::TypedMetadata::TypedMetadata(const TypedMetadata<T> & other)
```

AST · строки 222–226

```
222 Инициализирует — : Metadata(), mValue(other.mValue)
225 Пустое тело функции.
```

<a id="sym-1867448"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::~TypedMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 230 · function

```
openvdb::OPENVDB_VERSION_NAME::TypedMetadata::~TypedMetadata()
```

AST · строки 230–232

```
231 Пустое тело функции.
```

<a id="sym-1867449"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::typeName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 236 · function

```
Name openvdb::OPENVDB_VERSION_NAME::TypedMetadata::typeName() const
```

AST · строки 236–239

```
238 Возвращает TypedMetadata<T>::staticTypeName()
```

<a id="sym-1867450"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 243 · function

```
void openvdb::OPENVDB_VERSION_NAME::TypedMetadata::setValue(const T & val)
```

Выполняет присваивание mValue из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–246

```
245 Записывает в mValue значение val
```

<a id="sym-1867451"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::value

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 250 · function

```
T & openvdb::OPENVDB_VERSION_NAME::TypedMetadata::value()
```

AST · строки 250–253

```
252 Возвращает mValue
```

<a id="sym-1867452"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::value

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 257 · function

```
const T & openvdb::OPENVDB_VERSION_NAME::TypedMetadata::value() const
```

AST · строки 257–260

```
259 Возвращает mValue
```

<a id="sym-1867453"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 264 · function

```
Metadata::Ptr openvdb::OPENVDB_VERSION_NAME::TypedMetadata::copy() const
```

AST · строки 264–269

```
266 Объявляет — Metadata::Ptr metadata(new TypedMetadata<T>());
267 Вызывает metadata->copy(*this)
268 Возвращает metadata
```

<a id="sym-1867454"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 273 · function

```
void openvdb::OPENVDB_VERSION_NAME::TypedMetadata::copy(const Metadata & other)
```

AST · строки 273–278

```
275 Объявляет — const TypedMetadata<T>* t = dynamic_cast<const TypedMetadata<T>*>(&other);
276 Если (t == nullptr)
276   Вызывает OPENVDB_THROW(TypeError, "Incompatible type during copy")
277 Записывает в mValue значение t->mValue
```

<a id="sym-1867455"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::readValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 283 · function

```
void openvdb::OPENVDB_VERSION_NAME::TypedMetadata::readValue(std::istream & is,Index32 numBytes)
```

AST · строки 283–287

```
285 Вызывает OPENVDB_ASSERT(this->size() == numBytes)
286 Вызывает is.read(reinterpret_cast<char*>(&mValue), this->size())
```

<a id="sym-1867456"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::writeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 291 · function

```
void openvdb::OPENVDB_VERSION_NAME::TypedMetadata::writeValue(std::ostream & os) const
```

AST · строки 291–294

```
293 Вызывает os.write(reinterpret_cast<const char*>(&mValue), this->size())
```

<a id="sym-1867457"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 298 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::TypedMetadata::str() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_METADATA_HAS_BEEN_INCLUDED
```

AST · строки 298–303

```
300 Объявляет — std::ostringstream ostr;
301 Операция — ostr << mValue
302 Возвращает ostr.str()
```

<a id="sym-1867458"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::asBool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 307 · function

```
bool openvdb::OPENVDB_VERSION_NAME::TypedMetadata::asBool() const
```

AST · строки 307–310

```
309 Возвращает !math::isZero(mValue)
```

<a id="sym-1867459"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::createMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 314 · function

```
Metadata::Ptr openvdb::OPENVDB_VERSION_NAME::TypedMetadata::createMetadata()
```

AST · строки 314–318

```
316 Объявляет — Metadata::Ptr ret(new TypedMetadata<T>());
317 Возвращает ret
```

<a id="sym-1867460"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::registerType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 322 · function

```
void openvdb::OPENVDB_VERSION_NAME::TypedMetadata::registerType()
```

AST · строки 322–326

```
324 Вызывает Metadata::registerType(TypedMetadata<T>::staticTypeName(), TypedMetadata<T>::createMetadata)
```

<a id="sym-1867461"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::unregisterType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 330 · function

```
void openvdb::OPENVDB_VERSION_NAME::TypedMetadata::unregisterType()
```

AST · строки 330–333

```
332 Вызывает Metadata::unregisterType(TypedMetadata<T>::staticTypeName())
```

<a id="sym-1867462"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::isRegisteredType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 337 · function

```
bool openvdb::OPENVDB_VERSION_NAME::TypedMetadata::isRegisteredType()
```

AST · строки 337–340

```
339 Возвращает Metadata::isRegisteredType(TypedMetadata<T>::staticTypeName())
```

<a id="sym-1867463"></a>

## openvdb::OPENVDB_VERSION_NAME::TypedMetadata::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 345 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::TypedMetadata::str() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_METADATA_HAS_BEEN_INCLUDED
```

AST · строки 345–348

```
347 Возвращает (mValue ? "true" : "false")
```

<a id="sym-1867464"></a>

## openvdb::OPENVDB_VERSION_NAME::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 352 · function

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::operator <<(std::ostream & ostr,const Metadata & metadata)
```

AST · строки 352–356

```
354 Операция — ostr << metadata.str()
355 Возвращает ostr
```

<a id="sym-1867465"></a>

## openvdb::OPENVDB_VERSION_NAME::StringMetadata::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 384 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::StringMetadata::size() const
```

AST · строки 384–387

```
386 Возвращает static_cast<Index32>(mValue.size())
```

<a id="sym-1867466"></a>

## openvdb::OPENVDB_VERSION_NAME::StringMetadata::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 392 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::StringMetadata::str() const
```

AST · строки 392–395

```
394 Возвращает mValue
```

<a id="sym-1867467"></a>

## openvdb::OPENVDB_VERSION_NAME::StringMetadata::readValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 400 · function

```
void openvdb::OPENVDB_VERSION_NAME::StringMetadata::readValue(std::istream & is,Index32 size)
```

AST · строки 400–404

```
402 Вызывает mValue.resize(size, '\0')
403 Вызывает is.read(&mValue[0], size)
```

<a id="sym-1867468"></a>

## openvdb::OPENVDB_VERSION_NAME::StringMetadata::writeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Metadata.h, строка 408 · function

```
void openvdb::OPENVDB_VERSION_NAME::StringMetadata::writeValue(std::ostream & os) const
```

AST · строки 408–411

```
410 Вызывает os.write(reinterpret_cast<const char*>(&mValue[0]), this->size())
```

<a id="sym-1867469"></a>

## openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSApplyImpl::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 452 · function

```
bool openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSApplyImpl::apply(BaseT &,OpT &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 452–452

```
452 Возвращает false
```

<a id="sym-1867470"></a>

## openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSApplyImpl::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 468 · function

```
bool openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSApplyImpl::apply(BaseT & obj,OpT & op)
```

AST · строки 468–475

```
470 Если (obj.template isType<T>())
471   Вызывает op(static_cast<CastT&>(obj))
472   Возвращает true
474 Возвращает TSApplyImpl<OpT, BaseT, TypeList<Ts...>>::apply(obj, op)
```

<a id="sym-1867471"></a>

## openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSForEachImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 478 · function

```
void openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSForEachImpl()
```

AST · строки 478–478

```
478 Пустое тело функции.
```

<a id="sym-1867472"></a>

## openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSForEachImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 480 · function

```
void openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSForEachImpl()
```

AST · строки 480–480

```
480 Вызывает OpT<T>()()
480 Вызывает TSForEachImpl<OpT, Ts...>()
```

<a id="sym-1867473"></a>

## openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSForEachImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 482 · function

```
void openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSForEachImpl(OpT)
```

AST · строки 482–482

```
482 Пустое тело функции.
```

<a id="sym-1867474"></a>

## openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSForEachImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 484 · function

```
OPENVDB_FORCE_INLINE void openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSForEachImpl(OpT op)
```

AST · строки 484–486

```
485 Вызывает op(T())
485 Вызывает TSForEachImpl<OpT, Ts...>(op)
```

<a id="sym-1867475"></a>

## openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSForEachImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 493 · function

```
OPENVDB_FORCE_INLINE void openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSForEachImpl(OpT op,TupleT & tup)
```

AST · строки 493–501

```
497 Если (Iter<End)
498   Вызывает op(std::get<Iter>(tup))
499   Вызывает TSForEachImpl<Iter+1, End, OpT, TupleT>(op, tup)
```

<a id="sym-1867476"></a>

## openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSForEachIndexImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 504 · function

```
OPENVDB_FORCE_INLINE void openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSForEachIndexImpl(OpT op)
```

AST · строки 504–510

```
506 Если (Iter<End)
507   Вызывает op(std::integral_constant<std::size_t, Iter>())
508   Вызывает TSForEachIndexImpl<OpT, Iter+1, End>(op)
```

<a id="sym-1867477"></a>

## openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSEvalFirstIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 513 · function

```
OPENVDB_FORCE_INLINE RetT openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSEvalFirstIndex(OpT op,const RetT def)
```

AST · строки 513–520

```
515 Если (Iter<End)
516   Если (auto ret = op(std::integral_constant<std::size_t, Iter>()))
516     Возвращает ret
517   Возвращает TSEvalFirstIndex<OpT, RetT, Iter+1, End>(op, def)
519 Иначе
519   Возвращает def
```

<a id="sym-1867478"></a>

## openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSEvalFirstPredImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 524 · function

```
OPENVDB_FORCE_INLINE void openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSEvalFirstPredImpl(Pred pred,OpT op,TupleT & tup)
```

AST · строки 524–534

```
529 Если (Iter<End)
530   Объявляет — constexpr auto Idx = std::integral_constant<std::size_t, Iter>();
531   Если (pred(Idx))
531     Вызывает op(std::get<Idx>(tup))
532   Иначе
532     Вызывает TSEvalFirstPredImpl<Pred, OpT, TupleT, Iter+1, End>(pred, op, tup)
```

<a id="sym-1867479"></a>

## openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSEvalFirstPredImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 538 · function

```
OPENVDB_FORCE_INLINE RetT openvdb::OPENVDB_VERSION_NAME::typelist_internal::TSEvalFirstPredImpl(Pred pred,OpT op,TupleT & tup,RetT def)
```

AST · строки 538–551

```
544 Если (Iter<End)
545   Объявляет — constexpr auto Idx = std::integral_constant<std::size_t, Iter>();
546   Если (pred(Idx))
546     Возвращает op(std::get<Idx>(tup))
547   Иначе
547     Возвращает TSEvalFirstPredImpl <Pred, OpT, TupleT, RetT, Iter+1, End>(pred, op, tup, def)
550 Иначе
550   Возвращает def
```

<a id="sym-1867480"></a>

## openvdb::OPENVDB_VERSION_NAME::foreachIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 560 · function

```
OPENVDB_TYPELIST_FORCE_INLINE auto openvdb::OPENVDB_VERSION_NAME::foreachIndex(OpT op)
```

AST · строки 560–563

```
562 Вызывает typelist_internal::TSForEachIndexImpl<OpT, Start, End>(op)
```

<a id="sym-1867481"></a>

## openvdb::OPENVDB_VERSION_NAME::evalFirstIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 566 · function

```
OPENVDB_TYPELIST_FORCE_INLINE RetT openvdb::OPENVDB_VERSION_NAME::evalFirstIndex(OpT op,const RetT def=RetT ())
```

AST · строки 566–569

```
568 Возвращает typelist_internal::TSEvalFirstIndex<OpT, RetT, Start, End>(op, def)
```

<a id="sym-1867482"></a>

## openvdb::OPENVDB_VERSION_NAME::TypeList::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 756 · function

```
OPENVDB_TYPELIST_FORCE_INLINE void openvdb::OPENVDB_VERSION_NAME::TypeList::foreach()
```

AST · строки 756–758

```
757 Вызывает typelist_internal::TSForEachImpl<OpT, Ts...>()
```

<a id="sym-1867483"></a>

## openvdb::OPENVDB_VERSION_NAME::TypeList::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 781 · function

```
OPENVDB_TYPELIST_FORCE_INLINE void openvdb::OPENVDB_VERSION_NAME::TypeList::foreach(OpT op)
```

AST · строки 781–783

```
782 Вызывает typelist_internal::TSForEachImpl<OpT, Ts...>(op)
```

<a id="sym-1867484"></a>

## openvdb::OPENVDB_VERSION_NAME::TypeList::foreachIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 786 · function

```
OPENVDB_TYPELIST_FORCE_INLINE void openvdb::OPENVDB_VERSION_NAME::TypeList::foreachIndex(OpT op)
```

AST · строки 786–788

```
787 Вызывает foreachIndex<OpT, 0, Size>(op)
```

<a id="sym-1867485"></a>

## openvdb::OPENVDB_VERSION_NAME::TypeList::foreachIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 791 · function

```
OPENVDB_TYPELIST_FORCE_INLINE RetT openvdb::OPENVDB_VERSION_NAME::TypeList::foreachIndex(OpT op,RetT def)
```

AST · строки 791–793

```
792 Возвращает foreachIndex<OpT, RetT, 0, Size>(op, def)
```

<a id="sym-1867486"></a>

## openvdb::OPENVDB_VERSION_NAME::TypeList::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 831 · function

```
OPENVDB_TYPELIST_FORCE_INLINE bool openvdb::OPENVDB_VERSION_NAME::TypeList::apply(OpT op,BaseT & obj)
```

AST · строки 831–833

```
832 Возвращает typelist_internal::TSApplyImpl<OpT, BaseT, Self>::apply(obj, op)
```

<a id="sym-1867487"></a>

## openvdb::OPENVDB_VERSION_NAME::TupleList::TupleList

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 855 · prototype

```
openvdb::OPENVDB_VERSION_NAME::TupleList::TupleList()
```

Явное объявление · строки 855–855

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1867488"></a>

## openvdb::OPENVDB_VERSION_NAME::TupleList::TupleList

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 856 · function

```
openvdb::OPENVDB_VERSION_NAME::TupleList::TupleList(Ts &&...args)
```

AST · строки 856–856

```
856 Инициализирует — : mTuple(std::forward<Ts>(args)...)
856 Пустое тело функции.
```

<a id="sym-1867489"></a>

## openvdb::OPENVDB_VERSION_NAME::TupleList::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 858 · function

```
auto openvdb::OPENVDB_VERSION_NAME::TupleList::size()
```

AST · строки 858–858

```
858 Возвращает std::tuple_size_v<TupleT>
```

<a id="sym-1867490"></a>

## openvdb::OPENVDB_VERSION_NAME::TupleList::tuple

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 859 · function

```
TupleT & openvdb::OPENVDB_VERSION_NAME::TupleList::tuple()
```

Границы Ctags · строки 859–859

```
859 Возвращает mTuple
```

<a id="sym-1867491"></a>

## openvdb::OPENVDB_VERSION_NAME::TupleList::tuple

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 860 · function

```
TupleT & openvdb::OPENVDB_VERSION_NAME::TupleList::tuple() const
```

Границы Ctags · строки 860–860

```
860 Возвращает mTuple
```

<a id="sym-1867492"></a>

## openvdb::OPENVDB_VERSION_NAME::TupleList::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 862 · function

```
auto & openvdb::OPENVDB_VERSION_NAME::TupleList::get()
```

Границы Ctags · строки 862–862

```
862 Возвращает std::get<Idx>(mTuple)
```

<a id="sym-1867493"></a>

## openvdb::OPENVDB_VERSION_NAME::TupleList::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 863 · function

```
auto & openvdb::OPENVDB_VERSION_NAME::TupleList::get() const
```

Границы Ctags · строки 863–863

```
863 Возвращает std::get<Idx>(mTuple)
```

<a id="sym-1867494"></a>

## openvdb::OPENVDB_VERSION_NAME::TupleList::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 881 · function

```
OPENVDB_TYPELIST_FORCE_INLINE void openvdb::OPENVDB_VERSION_NAME::TupleList::foreach(OpT op)
```

AST · строки 881–883

```
882 Вызывает typelist_internal::TSForEachImpl<0, AsTypeList::Size>(op, mTuple)
```

<a id="sym-1867495"></a>

## openvdb::OPENVDB_VERSION_NAME::TupleList::evalFirstPred

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 909 · function

```
OPENVDB_TYPELIST_FORCE_INLINE void openvdb::OPENVDB_VERSION_NAME::TupleList::evalFirstPred(Pred pred,OpT op)
```

AST · строки 909–914

```
911 Вызывает typelist_internal::TSEvalFirstPredImpl <Pred, OpT, TupleT, 0, AsTypeList::Size> (pred, op, mTuple)
```

<a id="sym-1867496"></a>

## openvdb::OPENVDB_VERSION_NAME::TupleList::evalFirstPred

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 941 · function

```
OPENVDB_TYPELIST_FORCE_INLINE RetT openvdb::OPENVDB_VERSION_NAME::TupleList::evalFirstPred(Pred pred,OpT op,RetT def)
```

AST · строки 941–946

```
943 Возвращает typelist_internal::TSEvalFirstPredImpl <Pred, OpT, TupleT, RetT, 0, AsTypeList::Size> (pred, op, mTuple, def)
```

<a id="sym-1867497"></a>

## openvdb::OPENVDB_VERSION_NAME::TupleList::TupleList

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 960 · prototype

```
openvdb::OPENVDB_VERSION_NAME::TupleList::TupleList()
```

Явное объявление · строки 960–960

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1867498"></a>

## openvdb::OPENVDB_VERSION_NAME::TupleList::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 962 · function

```
auto openvdb::OPENVDB_VERSION_NAME::TupleList::size()
```

AST · строки 962–962

```
962 Возвращает std::tuple_size_v<TupleT>
```

<a id="sym-1867499"></a>

## openvdb::OPENVDB_VERSION_NAME::TupleList::tuple

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 963 · function

```
TupleT & openvdb::OPENVDB_VERSION_NAME::TupleList::tuple()
```

Границы Ctags · строки 963–963

```
963 Возвращает mTuple
```

<a id="sym-1867500"></a>

## openvdb::OPENVDB_VERSION_NAME::TupleList::tuple

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 964 · function

```
const TupleT & openvdb::OPENVDB_VERSION_NAME::TupleList::tuple() const
```

Границы Ctags · строки 964–964

```
964 Возвращает mTuple
```

<a id="sym-1867501"></a>

## openvdb::OPENVDB_VERSION_NAME::TupleList::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 966 · function

```
auto & openvdb::OPENVDB_VERSION_NAME::TupleList::get()
```

Границы Ctags · строки 966–966

```
966 Возвращает std::get<Idx>(mTuple)
```

<a id="sym-1867502"></a>

## openvdb::OPENVDB_VERSION_NAME::TupleList::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 967 · function

```
auto & openvdb::OPENVDB_VERSION_NAME::TupleList::get() const
```

Границы Ctags · строки 967–967

```
967 Возвращает std::get<Idx>(mTuple)
```

<a id="sym-1867503"></a>

## openvdb::OPENVDB_VERSION_NAME::TupleList::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 969 · function

```
void openvdb::OPENVDB_VERSION_NAME::TupleList::foreach(OpT)
```

AST · строки 969–969

```
969 Пустое тело функции.
```

<a id="sym-1867504"></a>

## openvdb::OPENVDB_VERSION_NAME::TupleList::evalFirstPred

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 970 · function

```
void openvdb::OPENVDB_VERSION_NAME::TupleList::evalFirstPred(Pred,OpT)
```

AST · строки 970–970

```
970 Пустое тело функции.
```

<a id="sym-1867505"></a>

## openvdb::OPENVDB_VERSION_NAME::TupleList::evalFirstPred

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/TypeList.h, строка 972 · function

```
RetT openvdb::OPENVDB_VERSION_NAME::TupleList::evalFirstPred(Pred,OpT,RetT def)
```

AST · строки 972–972

```
972 Возвращает def
```

<a id="sym-1867506"></a>

## openvdb::OPENVDB_VERSION_NAME::ConstPtrCast

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 107 · function

```
SharedPtr<T> openvdb::OPENVDB_VERSION_NAME::ConstPtrCast(const SharedPtr<U> & ptr)
```

AST · строки 107–107

```
107 Возвращает std::const_pointer_cast<T, U>(ptr)
```

<a id="sym-1867507"></a>

## openvdb::OPENVDB_VERSION_NAME::DynamicPtrCast

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 117 · function

```
SharedPtr<T> openvdb::OPENVDB_VERSION_NAME::DynamicPtrCast(const SharedPtr<U> & ptr)
```

AST · строки 117–117

```
117 Возвращает std::dynamic_pointer_cast<T, U>(ptr)
```

<a id="sym-1867508"></a>

## openvdb::OPENVDB_VERSION_NAME::StaticPtrCast

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 127 · function

```
SharedPtr<T> openvdb::OPENVDB_VERSION_NAME::StaticPtrCast(const SharedPtr<U> & ptr)
```

AST · строки 127–127

```
127 Возвращает std::static_pointer_cast<T, U>(ptr)
```

<a id="sym-1867509"></a>

## openvdb::OPENVDB_VERSION_NAME::PointIndex::PointIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 143 · function

```
openvdb::OPENVDB_VERSION_NAME::PointIndex::PointIndex(IntType i=IntType (0))
```

AST · строки 143–143

```
143 Инициализирует — : mIndex(i)
143 Пустое тело функции.
```

<a id="sym-1867510"></a>

## openvdb::OPENVDB_VERSION_NAME::PointIndex::PointIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 146 · function

```
openvdb::OPENVDB_VERSION_NAME::PointIndex::PointIndex(T i)
```

AST · строки 146–146

```
146 Инициализирует — : mIndex(static_cast<IntType>(i))
146 Пустое тело функции.
```

<a id="sym-1867511"></a>

## openvdb::OPENVDB_VERSION_NAME::PointIndex::operator IntType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 148 · function

```
openvdb::OPENVDB_VERSION_NAME::PointIndex::operator IntType() const
```

Границы Ctags · строки 148–148

```
148 Возвращает mIndex
```

<a id="sym-1867512"></a>

## openvdb::OPENVDB_VERSION_NAME::PointIndex::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 152 · function

```
PointIndex openvdb::OPENVDB_VERSION_NAME::PointIndex::operator +(T x)
```

AST · строки 152–152

```
152 Возвращает PointIndex(mIndex + IntType(x))
```

<a id="sym-1867513"></a>

## openvdb::OPENVDB_VERSION_NAME::make_index_sequence_impl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 278 · function

```
auto openvdb::OPENVDB_VERSION_NAME::make_index_sequence_impl()
```

AST · строки 278–282

```
280 Если (N == 0)
280   Возвращает index_sequence<Is...>()
281 Иначе
281   Возвращает make_index_sequence_impl<N-1, N-1, Is...>()
```

<a id="sym-1867514"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 588 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 588–588

```
588 Возвращает typeid(T).name()
```

<a id="sym-1867515"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 590 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 590–590

```
590 Возвращает "<unknown>"
```

<a id="sym-1867516"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 592 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 592–592

```
592 Возвращает "bool"
```

<a id="sym-1867517"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 593 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 593–593

```
593 Возвращает "mask"
```

<a id="sym-1867518"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 594 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 594–594

```
594 Возвращает "half"
```

<a id="sym-1867519"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 595 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 595–595

```
595 Возвращает "float"
```

<a id="sym-1867520"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 596 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 596–596

```
596 Возвращает "double"
```

<a id="sym-1867521"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 597 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 597–597

```
597 Возвращает "int8"
```

<a id="sym-1867522"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 598 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 598–598

```
598 Возвращает "uint8"
```

<a id="sym-1867523"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 599 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 599–599

```
599 Возвращает "int16"
```

<a id="sym-1867524"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 600 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 600–600

```
600 Возвращает "uint16"
```

<a id="sym-1867525"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 601 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 601–601

```
601 Возвращает "int32"
```

<a id="sym-1867526"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 602 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 602–602

```
602 Возвращает "uint32"
```

<a id="sym-1867527"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 603 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 603–603

```
603 Возвращает "int64"
```

<a id="sym-1867528"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 604 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 604–604

```
604 Возвращает "vec2i"
```

<a id="sym-1867529"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 605 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 605–605

```
605 Возвращает "vec2s"
```

<a id="sym-1867530"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 606 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 606–606

```
606 Возвращает "vec2d"
```

<a id="sym-1867531"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 607 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 607–607

```
607 Возвращает "vec3u8"
```

<a id="sym-1867532"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 608 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 608–608

```
608 Возвращает "vec3u16"
```

<a id="sym-1867533"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 609 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 609–609

```
609 Возвращает "vec3i"
```

<a id="sym-1867534"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 610 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 610–610

```
610 Возвращает "vec3s"
```

<a id="sym-1867535"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 611 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 611–611

```
611 Возвращает "vec3d"
```

<a id="sym-1867536"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 612 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 612–612

```
612 Возвращает "vec4i"
```

<a id="sym-1867537"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 613 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 613–613

```
613 Возвращает "vec4s"
```

<a id="sym-1867538"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 614 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 614–614

```
614 Возвращает "vec4d"
```

<a id="sym-1867539"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 615 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 615–615

```
615 Возвращает "string"
```

<a id="sym-1867540"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 616 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 616–616

```
616 Возвращает "mat3s"
```

<a id="sym-1867541"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 617 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 617–617

```
617 Возвращает "mat3d"
```

<a id="sym-1867542"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 618 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 618–618

```
618 Возвращает "mat4s"
```

<a id="sym-1867543"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 619 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 619–619

```
619 Возвращает "mat4d"
```

<a id="sym-1867544"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 620 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 620–620

```
620 Возвращает "quats"
```

<a id="sym-1867545"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 621 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 621–621

```
621 Возвращает "quatd"
```

<a id="sym-1867546"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 622 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 622–622

```
622 Возвращает "ptidx32"
```

<a id="sym-1867547"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 623 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 623–623

```
623 Возвращает "ptidx64"
```

<a id="sym-1867548"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 624 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 624–624

```
624 Возвращает "ptdataidx32"
```

<a id="sym-1867549"></a>

## openvdb::OPENVDB_VERSION_NAME::typeNameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 625 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::typeNameAsString()
```

AST · строки 625–625

```
625 Возвращает "ptdataidx64"
```

<a id="sym-1867550"></a>

## openvdb::OPENVDB_VERSION_NAME::CombineArgs::CombineArgs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 649 · function

```
openvdb::OPENVDB_VERSION_NAME::CombineArgs::CombineArgs()
```

AST · строки 649–657

```
650 Инициализирует — : mAValPtr(nullptr) , mBValPtr(nullptr) , mResultValPtr(&mResultVal) , mAIsActive(false) , mBIsActive(false) , mResultIsActive(false)
656 Пустое тело функции.
```

<a id="sym-1867551"></a>

## openvdb::OPENVDB_VERSION_NAME::CombineArgs::CombineArgs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 660 · function

```
openvdb::OPENVDB_VERSION_NAME::CombineArgs::CombineArgs(const AValueType & a,const BValueType & b,AValueType & result,bool aOn=false,bool bOn=false)
```

AST · строки 660–669

```
662 Инициализирует — : mAValPtr(&a) , mBValPtr(&b) , mResultValPtr(&result) , mAIsActive(aOn) , mBIsActive(bOn)
668 Вызывает this->updateResultActive()
```

<a id="sym-1867552"></a>

## openvdb::OPENVDB_VERSION_NAME::CombineArgs::CombineArgs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 672 · function

```
openvdb::OPENVDB_VERSION_NAME::CombineArgs::CombineArgs(const AValueType & a,const BValueType & b,bool aOn=false,bool bOn=false)
```

AST · строки 672–680

```
673 Инициализирует — : mAValPtr(&a) , mBValPtr(&b) , mResultValPtr(&mResultVal) , mAIsActive(aOn) , mBIsActive(bOn)
679 Вызывает this->updateResultActive()
```

<a id="sym-1867553"></a>

## openvdb::OPENVDB_VERSION_NAME::CombineArgs::a

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 683 · function

```
const AValueType & openvdb::OPENVDB_VERSION_NAME::CombineArgs::a() const
```

Границы Ctags · строки 683–683

```
683 Возвращает *mAValPtr
```

<a id="sym-1867554"></a>

## openvdb::OPENVDB_VERSION_NAME::CombineArgs::b

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 685 · function

```
const BValueType & openvdb::OPENVDB_VERSION_NAME::CombineArgs::b() const
```

Границы Ctags · строки 685–685

```
685 Возвращает *mBValPtr
```

<a id="sym-1867555"></a>

## openvdb::OPENVDB_VERSION_NAME::CombineArgs::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 688 · function

```
const AValueType & openvdb::OPENVDB_VERSION_NAME::CombineArgs::result() const
```

Границы Ctags · строки 688–688

```
688 Возвращает *mResultValPtr
```

<a id="sym-1867556"></a>

## openvdb::OPENVDB_VERSION_NAME::CombineArgs::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 689 · function

```
AValueType & openvdb::OPENVDB_VERSION_NAME::CombineArgs::result()
```

Границы Ctags · строки 689–689

```
689 Возвращает *mResultValPtr
```

<a id="sym-1867557"></a>

## openvdb::OPENVDB_VERSION_NAME::CombineArgs::setResult

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 693 · function

```
CombineArgs & openvdb::OPENVDB_VERSION_NAME::CombineArgs::setResult(const AValueType & val)
```

Границы Ctags · строки 693–693

```
693 Записывает в *mResultValPtr значение val
693 Возвращает *this
```

<a id="sym-1867558"></a>

## openvdb::OPENVDB_VERSION_NAME::CombineArgs::setARef

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 696 · function

```
CombineArgs & openvdb::OPENVDB_VERSION_NAME::CombineArgs::setARef(const AValueType & a)
```

Границы Ctags · строки 696–696

```
696 Записывает в mAValPtr значение &a
696 Возвращает *this
```

<a id="sym-1867559"></a>

## openvdb::OPENVDB_VERSION_NAME::CombineArgs::setBRef

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 698 · function

```
CombineArgs & openvdb::OPENVDB_VERSION_NAME::CombineArgs::setBRef(const BValueType & b)
```

Границы Ctags · строки 698–698

```
698 Записывает в mBValPtr значение &b
698 Возвращает *this
```

<a id="sym-1867560"></a>

## openvdb::OPENVDB_VERSION_NAME::CombineArgs::setResultRef

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 700 · function

```
CombineArgs & openvdb::OPENVDB_VERSION_NAME::CombineArgs::setResultRef(AValueType & val)
```

Границы Ctags · строки 700–700

```
700 Записывает в mResultValPtr значение &val
700 Возвращает *this
```

<a id="sym-1867561"></a>

## openvdb::OPENVDB_VERSION_NAME::CombineArgs::aIsActive

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 703 · function

```
bool openvdb::OPENVDB_VERSION_NAME::CombineArgs::aIsActive() const
```

AST · строки 703–703

```
703 Возвращает mAIsActive
```

<a id="sym-1867562"></a>

## openvdb::OPENVDB_VERSION_NAME::CombineArgs::bIsActive

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 705 · function

```
bool openvdb::OPENVDB_VERSION_NAME::CombineArgs::bIsActive() const
```

AST · строки 705–705

```
705 Возвращает mBIsActive
```

<a id="sym-1867563"></a>

## openvdb::OPENVDB_VERSION_NAME::CombineArgs::resultIsActive

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 707 · function

```
bool openvdb::OPENVDB_VERSION_NAME::CombineArgs::resultIsActive() const
```

AST · строки 707–707

```
707 Возвращает mResultIsActive
```

<a id="sym-1867564"></a>

## openvdb::OPENVDB_VERSION_NAME::CombineArgs::setAIsActive

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 710 · function

```
CombineArgs & openvdb::OPENVDB_VERSION_NAME::CombineArgs::setAIsActive(bool b)
```

Границы Ctags · строки 710–710

```
710 Записывает в mAIsActive значение b
710 Вызывает updateResultActive()
710 Возвращает *this
```

<a id="sym-1867565"></a>

## openvdb::OPENVDB_VERSION_NAME::CombineArgs::setBIsActive

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 712 · function

```
CombineArgs & openvdb::OPENVDB_VERSION_NAME::CombineArgs::setBIsActive(bool b)
```

Границы Ctags · строки 712–712

```
712 Записывает в mBIsActive значение b
712 Вызывает updateResultActive()
712 Возвращает *this
```

<a id="sym-1867566"></a>

## openvdb::OPENVDB_VERSION_NAME::CombineArgs::setResultIsActive

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 714 · function

```
CombineArgs & openvdb::OPENVDB_VERSION_NAME::CombineArgs::setResultIsActive(bool b)
```

Границы Ctags · строки 714–714

```
714 Записывает в mResultIsActive значение b
714 Возвращает *this
```

<a id="sym-1867567"></a>

## openvdb::OPENVDB_VERSION_NAME::CombineArgs::updateResultActive

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 719 · function

```
void openvdb::OPENVDB_VERSION_NAME::CombineArgs::updateResultActive()
```

AST · строки 719–719

```
719 Записывает в mResultIsActive значение mAIsActive || mBIsActive
```

<a id="sym-1867568"></a>

## openvdb::OPENVDB_VERSION_NAME::SwappedCombineOp::SwappedCombineOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 736 · function

```
openvdb::OPENVDB_VERSION_NAME::SwappedCombineOp::SwappedCombineOp(CombineOp & _op)
```

AST · строки 736–736

```
736 Инициализирует — : op(_op)
736 Пустое тело функции.
```

<a id="sym-1867569"></a>

## openvdb::OPENVDB_VERSION_NAME::SwappedCombineOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 738 · function

```
void openvdb::OPENVDB_VERSION_NAME::SwappedCombineOp::operator ()(CombineArgs<ValueType> & args)
```

AST · строки 738–744

```
740 Объявляет — CombineArgs<ValueType> swappedArgs(args.b(), args.a(), args.result(), args.bIsActive(), args.aIsActive());
742 Вызывает op(swappedArgs)
743 Вызывает args.setResultIsActive(swappedArgs.resultIsActive())
```

<a id="sym-1867570"></a>

## openvdb::OPENVDB_VERSION_NAME::math::cwiseAdd

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 771 · function

```
auto openvdb::OPENVDB_VERSION_NAME::math::cwiseAdd(const Vec2H & v,const float s)
```

AST с фрагментами · строки 771–782

```
773 Объявляет — Vec2H out;
774 Объявляет — const Half* ip = v.asPointer();
775 Объявляет — Half* op = out.asPointer();
776 Цикл — for (unsigned i = 0u; i < 2u; ++i, ++op, ++ip)
777   Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN *op = *ip + s;
779   Операция — OPENVDB_NO_TYPE_CONVERSION_WARNING_END
781 Возвращает out
```

<a id="sym-1867571"></a>

## openvdb::OPENVDB_VERSION_NAME::math::cwiseAdd

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 785 · function

```
auto openvdb::OPENVDB_VERSION_NAME::math::cwiseAdd(const Vec3H & v,const float s)
```

AST с фрагментами · строки 785–796

```
787 Объявляет — Vec3H out;
788 Объявляет — const Half* ip = v.asPointer();
789 Объявляет — Half* op = out.asPointer();
790 Цикл — for (unsigned i = 0u; i < 3u; ++i, ++op, ++ip)
791   Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN *op = *ip + s;
793   Операция — OPENVDB_NO_TYPE_CONVERSION_WARNING_END
795 Возвращает out
```

<a id="sym-1867572"></a>

## openvdb::OPENVDB_VERSION_NAME::math::cwiseAdd

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/Types.h, строка 799 · function

```
auto openvdb::OPENVDB_VERSION_NAME::math::cwiseAdd(const Vec4H & v,const float s)
```

AST с фрагментами · строки 799–810

```
801 Объявляет — Vec4H out;
802 Объявляет — const Half* ip = v.asPointer();
803 Объявляет — Half* op = out.asPointer();
804 Цикл — for (unsigned i = 0u; i < 4u; ++i, ++op, ++ip)
805   Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN *op = *ip + s;
807   Операция — OPENVDB_NO_TYPE_CONVERSION_WARNING_END
809 Возвращает out
```

<a id="sym-1867573"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::Archive

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 39 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::Archive::Archive()
```

Вхождение вызова · строки 39–39

```
39 В теле другой функции вызывается Archive(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1867574"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::Archive

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 40 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::Archive::Archive(const Archive &)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1867575"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 41 · prototype

```
Archive & openvdb::OPENVDB_VERSION_NAME::io::Archive::operator =(const Archive &)
```

Явное объявление · строки 41–41

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1867576"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::~Archive

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 42 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::Archive::~Archive()
```

Реализация для этой записи пока не установлена.

<a id="sym-1867577"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 45 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::io::Archive::copy() const
```

Комментарий исходника

```
@brief Return a copy of this archive.
```

<a id="sym-1867578"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::getUniqueTag

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 49 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::io::Archive::getUniqueTag() const
```

Комментарий исходника

```
@brief Return the UUID that was most recently written (or read,
if no UUID has been written yet).
```

<a id="sym-1867579"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::isIdentical

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 51 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::io::Archive::isIdentical(const std::string & uuidStr) const
```

Комментарий исходника

```
@brief Return @c true if the given UUID matches this archive's UUID.
```

<a id="sym-1867580"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::fileVersion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 54 · function

```
uint32_t openvdb::OPENVDB_VERSION_NAME::io::Archive::fileVersion() const
```

AST · строки 54–54

```
54 Возвращает mFileVersion
```

<a id="sym-1867581"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::libraryVersion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 57 · function

```
VersionId openvdb::OPENVDB_VERSION_NAME::io::Archive::libraryVersion() const
```

AST · строки 57–57

```
57 Возвращает mLibraryVersion
```

<a id="sym-1867582"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::version

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 60 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::io::Archive::version() const
```

Комментарий исходника

```
@brief Return a string of the form "<major>.<minor>/<format>", giving the
library and file format version numbers associated with the input stream.
```

<a id="sym-1867583"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::isInstancingEnabled

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 64 · function

```
bool openvdb::OPENVDB_VERSION_NAME::io::Archive::isInstancingEnabled() const
```

AST · строки 64–64

```
64 Возвращает mEnableInstancing
```

<a id="sym-1867584"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::setInstancingEnabled

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 68 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::Archive::setInstancingEnabled(bool b)
```

Выполняет присваивание mEnableInstancing из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–68

```
68 Записывает в mEnableInstancing значение b
```

<a id="sym-1867585"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::hasBloscCompression

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 71 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::io::Archive::hasBloscCompression()
```

Комментарий исходника

```
Return @c true if the OpenVDB library includes support for the Blosc compressor.
```

<a id="sym-1867586"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::hasZLibCompression

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 74 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::io::Archive::hasZLibCompression()
```

Комментарий исходника

```
Return @c true if the OpenVDB library includes support for the ZLib compressor.
```

<a id="sym-1867587"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::compression

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 77 · function

```
uint32_t openvdb::OPENVDB_VERSION_NAME::io::Archive::compression() const
```

AST · строки 77–77

```
77 Возвращает mCompression
```

<a id="sym-1867588"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::setCompression

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 82 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::Archive::setCompression(uint32_t c)
```

Выполняет присваивание mCompression из c. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в mCompression значение c
```

<a id="sym-1867589"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::isGridStatsMetadataEnabled

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 86 · function

```
bool openvdb::OPENVDB_VERSION_NAME::io::Archive::isGridStatsMetadataEnabled() const
```

AST · строки 86–86

```
86 Возвращает mEnableGridStats
```

<a id="sym-1867590"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::setGridStatsMetadataEnabled

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 89 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::Archive::setGridStatsMetadataEnabled(bool b)
```

Выполняет присваивание mEnableGridStats из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–89

```
89 Записывает в mEnableGridStats значение b
```

<a id="sym-1867591"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 92 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::Archive::write(const GridCPtrVec &,const MetaMap &=MetaMap ()) const
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1867592"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::isDelayedLoadingEnabled

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 99 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::io::Archive::isDelayedLoadingEnabled()
```

Комментарий исходника

```
@brief Return @c true if delayed loading is enabled.
@details If enabled, delayed loading can be disabled for individual files,
but not vice-versa.
@note Define the environment variable @c OPENVDB_DISABLE_DELAYED_LOAD
to disable delayed loading unconditionally.
```

<a id="sym-1867593"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::inputHasGridOffsets

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 104 · function

```
bool openvdb::OPENVDB_VERSION_NAME::io::Archive::inputHasGridOffsets() const
```

AST · строки 104–104

```
104 Возвращает mInputHasGridOffsets
```

<a id="sym-1867594"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::setInputHasGridOffsets

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 105 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::Archive::setInputHasGridOffsets(bool b)
```

Выполняет присваивание mInputHasGridOffsets из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–105

```
105 Записывает в mInputHasGridOffsets значение b
```

<a id="sym-1867595"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::setFormatVersion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 111 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Archive::setFormatVersion(std::istream &)
```

Комментарий исходника

```
@brief Tag the given input stream with the input file format version number.

The tag can be retrieved with getFormatVersion().
@sa getFormatVersion()
```

<a id="sym-1867596"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::setLibraryVersion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 118 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Archive::setLibraryVersion(std::istream &)
```

Комментарий исходника

```
@brief Tag the given input stream with the version number of
the library with which the input stream was created.

The tag can be retrieved with getLibraryVersion().
@sa getLibraryVersion()
```

<a id="sym-1867597"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::setDataCompression

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 122 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Archive::setDataCompression(std::istream &)
```

Комментарий исходника

```
@brief Tag the given input stream with flags indicating whether
the input stream contains compressed data and how it is compressed.
```

<a id="sym-1867598"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::setGridCompression

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 126 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Archive::setGridCompression(std::ostream &,const GridBase &) const
```

Комментарий исходника

```
@brief Tag an output stream with flags specifying only those
compression options that are applicable to the given grid.
```

<a id="sym-1867599"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::readGridCompression

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 129 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Archive::readGridCompression(std::istream &)
```

Комментарий исходника

```
@brief Read in the compression flags for a grid and
tag the given input stream with those flags.
```

<a id="sym-1867600"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::readGridCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 132 · prototype

```
int32_t openvdb::OPENVDB_VERSION_NAME::io::Archive::readGridCount(std::istream &)
```

Комментарий исходника

```
Read in and return the number of grids on the input stream.
```

<a id="sym-1867601"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::readGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 135 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Archive::readGrid(GridBase::Ptr,const GridDescriptor &,std::istream &)
```

Комментарий исходника

```
Populate the given grid from the input stream.
```

<a id="sym-1867602"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::readGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 138 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Archive::readGrid(GridBase::Ptr,const GridDescriptor &,std::istream &,const BBoxd &)
```

Комментарий исходника

```
@brief Populate the given grid from the input stream, but only where it
intersects the given world-space bounding box.
```

<a id="sym-1867603"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::readGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 141 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Archive::readGrid(GridBase::Ptr,const GridDescriptor &,std::istream &,const CoordBBox &)
```

Комментарий исходника

```
@brief Populate the given grid from the input stream, but only where it
intersects the given index-space bounding box.
```

<a id="sym-1867604"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::connectInstance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 147 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Archive::connectInstance(const GridDescriptor &,const NamedGridMap &) const
```

Комментарий исходника

```
@brief If the grid represented by the given grid descriptor
is an instance, connect it with its instance parent.
```

<a id="sym-1867605"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::writeGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 152 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Archive::writeGrid(GridDescriptor &,GridBase::ConstPtr,std::ostream &,bool seekable) const
```

Комментарий исходника

```
Write the given grid descriptor and grid to an output stream
and update the GridDescriptor offsets.
@param seekable  if true, the output stream supports seek operations
```

<a id="sym-1867606"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::writeGridInstance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 157 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Archive::writeGridInstance(GridDescriptor &,GridBase::ConstPtr,std::ostream &,bool seekable) const
```

Комментарий исходника

```
Write the given grid descriptor and grid metadata to an output stream
and update the GridDescriptor offsets, but don't write the grid's tree,
since it is shared with another grid.
@param seekable  if true, the output stream supports seek operations
```

<a id="sym-1867607"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::readHeader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 162 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::io::Archive::readHeader(std::istream &)
```

Комментарий исходника

```
@brief Read the magic number, version numbers, UUID, etc. from the given input stream.
@return @c true if the input UUID differs from the previously-read UUID.
```

<a id="sym-1867608"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::writeHeader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 166 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Archive::writeHeader(std::ostream &,bool seekable) const
```

Комментарий исходника

```
@brief Write the magic number, version numbers, UUID, etc. to the given output stream.
@param seekable  if true, the output stream supports seek operations
@todo This method should not be const since it actually redefines the UUID!
```

<a id="sym-1867609"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 170 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Archive::write(std::ostream &,const GridPtrVec &,bool seekable,const MetaMap &=MetaMap ()) const
```

Комментарий исходника

```
@{
Write the given grids to an output stream.
```

<a id="sym-1867610"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Archive::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Archive.h, строка 171 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Archive::write(std::ostream &,const GridCPtrVec &,bool seekable,const MetaMap &=MetaMap ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867611"></a>

## openvdb::OPENVDB_VERSION_NAME::io::compressionToString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 61 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::io::compressionToString(uint32_t flags)
```

Комментарий исходника

```
Return a string describing the given compression flags.
```

<a id="sym-1867612"></a>

## openvdb::OPENVDB_VERSION_NAME::io::MaskCompress::eq

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 84 · function

```
bool openvdb::OPENVDB_VERSION_NAME::io::MaskCompress::eq(const ValueT & a,const ValueT & b)
```

Возвращает результат math::isExactlyEqual с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–86

```
85 Возвращает math::isExactlyEqual(a, b)
```

<a id="sym-1867613"></a>

## openvdb::OPENVDB_VERSION_NAME::io::MaskCompress::MaskCompress

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 88 · function

```
openvdb::OPENVDB_VERSION_NAME::io::MaskCompress::MaskCompress(const MaskT & valueMask,const MaskT & childMask,const ValueT * srcBuf,const ValueT & background)
```

AST · строки 88–161

```
93 Записывает в inactiveVal[0] значение inactiveVal[1] = background
94 Объявляет — int numUniqueInactiveVals = 0;
95 Цикл — for (typename MaskT::OffIterator it = valueMask.beginOff(); numUniqueInactiveVals < 3 && it; ++it)
98   Объявляет — const Index32 idx = it.pos();
101   Если (childMask.isOn(idx))
101     Переходит к следующей итерации — continue;
103   Объявляет — const ValueT& val = srcBuf[idx];
104   Объявляет — const bool unique = !( (numUniqueInactiveVals > 0 && MaskCompress::eq(val, inactiveVal[0])) || (numUniqueInactiveVals > 1 && MaskCompress::eq(val, inactiveVal[1])) );
108   Если (unique)
109     Если (numUniqueInactiveVals < 2)
109       Записывает в inactiveVal[numUniqueInactiveVals] значение val
110     Операция — ++numUniqueInactiveVals
114 Записывает в metadata значение NO_MASK_OR_INACTIVE_VALS
116 Если (numUniqueInactiveVals == 1)
117   Если (!MaskCompress::eq(inactiveVal[0], background))
118     Если (MaskCompress::eq(inactiveVal[0], math::negative(background)))
119       Записывает в metadata значение NO_MASK_AND_MINUS_BG
120     Иначе
121       Записывает в metadata значение NO_MASK_AND_ONE_INACTIVE_VAL
124 Иначе
124   Если (numUniqueInactiveVals == 2)
125     Записывает в metadata значение NO_MASK_OR_INACTIVE_VALS
126     Если (!MaskCompress::eq(inactiveVal[0], background) && !MaskCompress::eq(inactiveVal[1], background))
129       Записывает в metadata значение MASK_AND_TWO_INACTIVE_VALS
131     Иначе
131       Если (MaskCompress::eq(inactiveVal[1], background))
132         Если (MaskCompress::eq(inactiveVal[0], math::negative(background)))
136           Записывает в metadata значение MASK_AND_NO_INACTIVE_VALS
137         Иначе
141           Записывает в metadata значение MASK_AND_ONE_INACTIVE_VAL
143       Иначе
143         Если (MaskCompress::eq(inactiveVal[0], background))
144           Если (MaskCompress::eq(inactiveVal[1], math::negative(background)))
148             Записывает в metadata значение MASK_AND_NO_INACTIVE_VALS
149             Вызывает std::swap(inactiveVal[0], inactiveVal[1])
150           Иначе
154             Вызывает std::swap(inactiveVal[0], inactiveVal[1])
155             Записывает в metadata значение MASK_AND_ONE_INACTIVE_VAL
158   Иначе
158     Если (numUniqueInactiveVals > 2)
159       Записывает в metadata значение NO_MASK_AND_ALL_VALS
```

<a id="sym-1867614"></a>

## openvdb::OPENVDB_VERSION_NAME::io::RealToHalf::convert

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 177 · function

```
HalfT openvdb::OPENVDB_VERSION_NAME::io::RealToHalf::convert(const T & val)
```

AST · строки 177–177

```
177 Возвращает val
```

<a id="sym-1867615"></a>

## openvdb::OPENVDB_VERSION_NAME::io::RealToHalf::convert

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 182 · function

```
HalfT openvdb::OPENVDB_VERSION_NAME::io::RealToHalf::convert(float val)
```

Возвращает результат HalfT с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает HalfT(val)
```

<a id="sym-1867616"></a>

## openvdb::OPENVDB_VERSION_NAME::io::RealToHalf::convert

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 188 · function

```
HalfT openvdb::OPENVDB_VERSION_NAME::io::RealToHalf::convert(double val)
```

AST · строки 188–188

```
188 Возвращает HalfT(float(val))
```

<a id="sym-1867617"></a>

## openvdb::OPENVDB_VERSION_NAME::io::RealToHalf::convert

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 193 · function

```
HalfT openvdb::OPENVDB_VERSION_NAME::io::RealToHalf::convert(const Vec2s & val)
```

Возвращает результат HalfT с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает HalfT(val)
```

<a id="sym-1867618"></a>

## openvdb::OPENVDB_VERSION_NAME::io::RealToHalf::convert

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 199 · function

```
HalfT openvdb::OPENVDB_VERSION_NAME::io::RealToHalf::convert(const Vec2d & val)
```

AST · строки 199–199

```
199 Возвращает HalfT(Vec2s(val))
```

<a id="sym-1867619"></a>

## openvdb::OPENVDB_VERSION_NAME::io::RealToHalf::convert

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 204 · function

```
HalfT openvdb::OPENVDB_VERSION_NAME::io::RealToHalf::convert(const Vec3s & val)
```

Возвращает результат HalfT с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает HalfT(val)
```

<a id="sym-1867620"></a>

## openvdb::OPENVDB_VERSION_NAME::io::RealToHalf::convert

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 210 · function

```
HalfT openvdb::OPENVDB_VERSION_NAME::io::RealToHalf::convert(const Vec3d & val)
```

AST · строки 210–210

```
210 Возвращает HalfT(Vec3s(val))
```

<a id="sym-1867621"></a>

## openvdb::OPENVDB_VERSION_NAME::io::truncateRealToHalf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 217 · function

```
T openvdb::OPENVDB_VERSION_NAME::io::truncateRealToHalf(const T & val)
```

AST · строки 217–220

```
219 Возвращает T(RealToHalf<T>::convert(val))
```

<a id="sym-1867622"></a>

## openvdb::OPENVDB_VERSION_NAME::io::zipToStreamSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 226 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::io::zipToStreamSize(const char * data,size_t numBytes)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 330](symbols-1868.md#sym-1867632)

<a id="sym-1867623"></a>

## openvdb::OPENVDB_VERSION_NAME::io::zipToStream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 227 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::zipToStream(std::ostream &,const char * data,size_t numBytes)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 369](symbols-1868.md#sym-1867634)

<a id="sym-1867624"></a>

## openvdb::OPENVDB_VERSION_NAME::io::unzipFromStream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 228 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::unzipFromStream(std::istream &,char * data,size_t numBytes)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 263](symbols-1868.md#sym-1867628)

<a id="sym-1867625"></a>

## openvdb::OPENVDB_VERSION_NAME::io::bloscToStreamSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 229 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::io::bloscToStreamSize(const char * data,size_t valSize,size_t numVals)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 328](symbols-1868.md#sym-1867632)

<a id="sym-1867626"></a>

## openvdb::OPENVDB_VERSION_NAME::io::bloscToStream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 230 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::bloscToStream(std::ostream &,const char * data,size_t valSize,size_t numVals)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 367](symbols-1868.md#sym-1867634)

<a id="sym-1867627"></a>

## openvdb::OPENVDB_VERSION_NAME::io::bloscFromStream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 231 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::bloscFromStream(std::istream &,char * data,size_t numBytes)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 261](symbols-1868.md#sym-1867628)

<a id="sym-1867628"></a>

## openvdb::OPENVDB_VERSION_NAME::io::readData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 248 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::readData(std::istream & is,T * data,Index count,uint32_t compression,DelayedLoadMetadata * metadata=nullptr,size_t metadataOffset=size_t (0))
```

AST · строки 248–269

```
251 Объявляет — const bool seek = data == nullptr;
252 Если (seek)
253   Вызывает OPENVDB_ASSERT(!getStreamMetadataPtr(is) || getStreamMetadataPtr(is)->seekable())
255 Объявляет — const bool hasCompression = compression & (COMPRESS_BLOSC | COMPRESS_ZIP);
257 Если (metadata && seek && hasCompression)
258   Объявляет — size_t compressedSize = metadata->getCompressedSize(metadataOffset);
259   Вызывает is.seekg(compressedSize, std::ios_base::cur)
260 Иначе
260   Если (compression & COMPRESS_BLOSC)
261     Вызывает bloscFromStream(is, reinterpret_cast<char*>(data), sizeof(T) * count)
262   Иначе
262     Если (compression & COMPRESS_ZIP)
263       Вызывает unzipFromStream(is, reinterpret_cast<char*>(data), sizeof(T) * count)
264     Иначе
264       Если (seek)
265         Вызывает is.seekg(sizeof(T) * count, std::ios_base::cur)
266       Иначе
267         Вызывает is.read(reinterpret_cast<char*>(data), sizeof(T) * count)
```

<a id="sym-1867629"></a>

## openvdb::OPENVDB_VERSION_NAME::io::readData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 274 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::readData(std::istream & is,std::string * data,Index count,uint32_t,DelayedLoadMetadata *,size_t)
```

AST · строки 274–287

```
277 Цикл — for (Index i = 0; i < count; ++i)
278   Объявляет — size_t len = 0;
279   Операция — is >> len
283   Объявляет — std::string buffer(len+1, ' ');
284   Вызывает is.read(&buffer[0], len+1)
285   Если (data != nullptr)
285     Вызывает data[i].assign(buffer, 0, len)
```

<a id="sym-1867630"></a>

## openvdb::OPENVDB_VERSION_NAME::io::HalfReader::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 297 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::HalfReader::read(std::istream & is,T * data,Index count,uint32_t compression,DelayedLoadMetadata * metadata=nullptr,size_t metadataOffset=size_t (0))
```

Передаёт управление readData с аргументами is, data, count, compression, metadata, metadataOffset. Сам вызов записан как отдельная инструкция.

AST · строки 297–300

```
299 Вызывает readData(is, data, count, compression, metadata, metadataOffset)
```

<a id="sym-1867631"></a>

## openvdb::OPENVDB_VERSION_NAME::io::HalfReader::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 306 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::HalfReader::read(std::istream & is,T * data,Index count,uint32_t compression,DelayedLoadMetadata * metadata=nullptr,size_t metadataOffset=size_t (0))
```

AST · строки 306–319

```
308 Если (count < 1)
308   Завершает вызов без значения
309 Если (data == nullptr)
311   Вызывает readData<HalfT>(is, nullptr, count, compression, metadata, metadataOffset)
312 Иначе
313   Объявляет — std::vector<HalfT> halfData(count);
314   Вызывает readData<HalfT>(is, reinterpret_cast<HalfT*>(&halfData[0]), count, compression, metadata, metadataOffset)
317   Вызывает std::copy(halfData.begin(), halfData.end(), data)
```

<a id="sym-1867632"></a>

## openvdb::OPENVDB_VERSION_NAME::io::writeDataSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 325 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::io::writeDataSize(const T * data,Index count,uint32_t compression)
```

AST · строки 325–334

```
327 Если (compression & COMPRESS_BLOSC)
328   Возвращает bloscToStreamSize(reinterpret_cast<const char*>(data), sizeof(T), count)
329 Иначе
329   Если (compression & COMPRESS_ZIP)
330     Возвращает zipToStreamSize(reinterpret_cast<const char*>(data), sizeof(T) * count)
331   Иначе
332     Возвращает sizeof(T) * count
```

<a id="sym-1867633"></a>

## openvdb::OPENVDB_VERSION_NAME::io::writeDataSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 340 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::io::writeDataSize(const std::string * data,Index count,uint32_t)
```

AST · строки 340–349

```
343 Объявляет — size_t size(0);
344 Цикл — for (Index i = 0; i < count; ++i)
345   Объявляет — const size_t len = data[i].size();
346   Обновляет size операцией += с sizeof(size_t) + (len+1)
348 Возвращает size
```

<a id="sym-1867634"></a>

## openvdb::OPENVDB_VERSION_NAME::io::writeData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 364 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::writeData(std::ostream & os,const T * data,Index count,uint32_t compression)
```

AST · строки 364–373

```
366 Если (compression & COMPRESS_BLOSC)
367   Вызывает bloscToStream(os, reinterpret_cast<const char*>(data), sizeof(T), count)
368 Иначе
368   Если (compression & COMPRESS_ZIP)
369     Вызывает zipToStream(os, reinterpret_cast<const char*>(data), sizeof(T) * count)
370   Иначе
371     Вызывает os.write(reinterpret_cast<const char*>(data), sizeof(T) * count)
```

<a id="sym-1867635"></a>

## openvdb::OPENVDB_VERSION_NAME::io::writeData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 378 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::writeData(std::ostream & os,const std::string * data,Index count,uint32_t)
```

AST · строки 378–387

```
381 Цикл — for (Index i = 0; i < count; ++i)
382   Объявляет — const size_t len = data[i].size();
383   Операция — os << len
384   Вызывает os.write(data[i].c_str(), len+1)
```

<a id="sym-1867636"></a>

## openvdb::OPENVDB_VERSION_NAME::io::HalfWriter::writeSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 397 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::io::HalfWriter::writeSize(const T * data,Index count,uint32_t compression)
```

Возвращает результат writeDataSize с аргументами data, count, compression. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–399

```
398 Возвращает writeDataSize(data, count, compression)
```

<a id="sym-1867637"></a>

## openvdb::OPENVDB_VERSION_NAME::io::HalfWriter::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 400 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::HalfWriter::write(std::ostream & os,const T * data,Index count,uint32_t compression)
```

Передаёт управление writeData с аргументами os, data, count, compression. Сам вызов записан как отдельная инструкция.

AST · строки 400–402

```
401 Вызывает writeData(os, data, count, compression)
```

<a id="sym-1867638"></a>

## openvdb::OPENVDB_VERSION_NAME::io::HalfWriter::writeSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 408 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::io::HalfWriter::writeSize(const T * data,Index count,uint32_t compression)
```

AST · строки 408–414

```
409 Если (count < 1)
409   Возвращает size_t(0)
411 Объявляет — std::vector<HalfT> halfData(count);
412 Цикл — for (Index i = 0; i < count; ++i)
412   Записывает в halfData[i] значение RealToHalf<T>::convert(data[i])
413 Возвращает writeDataSize<HalfT>(reinterpret_cast<const HalfT*>(&halfData[0]), count, compression)
```

<a id="sym-1867639"></a>

## openvdb::OPENVDB_VERSION_NAME::io::HalfWriter::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 415 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::HalfWriter::write(std::ostream & os,const T * data,Index count,uint32_t compression)
```

AST · строки 415–421

```
416 Если (count < 1)
416   Завершает вызов без значения
418 Объявляет — std::vector<HalfT> halfData(count);
419 Цикл — for (Index i = 0; i < count; ++i)
419   Записывает в halfData[i] значение RealToHalf<T>::convert(data[i])
420 Вызывает writeData<HalfT>(os, reinterpret_cast<const HalfT*>(&halfData[0]), count, compression)
```

<a id="sym-1867640"></a>

## openvdb::OPENVDB_VERSION_NAME::io::HalfWriter::writeSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 428 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::io::HalfWriter::writeSize(const double * data,Index count,uint32_t compression)
```

AST · строки 428–435

```
430 Если (count < 1)
430   Возвращает size_t(0)
432 Объявляет — std::vector<HalfT> halfData(count);
433 Цикл — for (Index i = 0; i < count; ++i)
433   Записывает в halfData[i] значение RealToHalf<double>::convert(data[i])
434 Возвращает writeDataSize<HalfT>(reinterpret_cast<const HalfT*>(&halfData[0]), count, compression)
```

<a id="sym-1867641"></a>

## openvdb::OPENVDB_VERSION_NAME::io::HalfWriter::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 436 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::HalfWriter::write(std::ostream & os,const double * data,Index count,uint32_t compression)
```

AST · строки 436–444

```
439 Если (count < 1)
439   Завершает вызов без значения
441 Объявляет — std::vector<HalfT> halfData(count);
442 Цикл — for (Index i = 0; i < count; ++i)
442   Записывает в halfData[i] значение RealToHalf<double>::convert(data[i])
443 Вызывает writeData<HalfT>(os, reinterpret_cast<const HalfT*>(&halfData[0]), count, compression)
```

<a id="sym-1867642"></a>

## openvdb::OPENVDB_VERSION_NAME::io::readCompressedValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 466 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::readCompressedValues(std::istream & is,ValueT * destBuf,Index destCount,const MaskT & valueMask,bool fromHalf)
```

AST · строки 466–587

```
469 Вызывает checkFormatVersion(is)
472 Объявляет — auto meta = getStreamMetadataPtr(is);
473 Объявляет — const uint32_t compression = getDataCompression(is);
474 Объявляет — const bool maskCompressed = compression & COMPRESS_ACTIVE_MASK;
476 Объявляет — const bool seek = (destBuf == nullptr);
477 Вызывает OPENVDB_ASSERT(!seek || (!meta || meta->seekable()))
481 Объявляет — DelayedLoadMetadata::Ptr delayLoadMeta;
482 Объявляет — uint64_t leafIndex(0);
483 Если (seek && meta && meta->delayedLoadMeta())
484   Записывает в delayLoadMeta значение meta->gridMetadata().getMetadata<DelayedLoadMetadata>("file_delayed_load")
486   Записывает в leafIndex значение meta->leaf()
489 Объявляет — int8_t metadata = NO_MASK_AND_ALL_VALS;
493 Если (seek && !maskCompressed)
494   Вызывает is.seekg(/*bytes=*/1, std::ios_base::cur)
495 Иначе
495   Если (seek && delayLoadMeta)
496     Записывает в metadata значение delayLoadMeta->getMask(leafIndex)
497     Вызывает is.seekg(/*bytes=*/1, std::ios_base::cur)
498   Иначе
499     Вызывает is.read(reinterpret_cast<char*>(&metadata), /*bytes=*/1)
502 Объявляет — ValueT background = zeroVal<ValueT>();
503 Если (const void* bgPtr = getGridBackgroundValuePtr(is))
504   Записывает в background значение *static_cast<const ValueT*>(bgPtr)
506 Объявляет — ValueT inactiveVal1 = background;
507 Объявляет — ValueT inactiveVal0 = ((metadata == NO_MASK_OR_INACTIVE_VALS) ? background : math::negative(background));
510 Если (metadata == NO_MASK_AND_ONE_INACTIVE_VAL || metadata == MASK_AND_ONE_INACTIVE_VAL || metadata == MASK_AND_TWO_INACTIVE_VALS)
515   Если (seek)
516     Вызывает is.seekg(/*bytes=*/sizeof(ValueT), std::ios_base::cur)
517   Иначе
518     Вызывает is.read(reinterpret_cast<char*>(&inactiveVal0), /*bytes=*/sizeof(ValueT))
520   Если (metadata == MASK_AND_TWO_INACTIVE_VALS)
522     Если (seek)
523       Вызывает is.seekg(/*bytes=*/sizeof(ValueT), std::ios_base::cur)
524     Иначе
525       Вызывает is.read(reinterpret_cast<char*>(&inactiveVal1), /*bytes=*/sizeof(ValueT))
530 Объявляет — MaskT selectionMask;
531 Если (metadata == MASK_AND_NO_INACTIVE_VALS || metadata == MASK_AND_ONE_INACTIVE_VAL || metadata == MASK_AND_TWO_INACTIVE_VALS)
537   Если (seek)
538     Вызывает is.seekg(/*bytes=*/selectionMask.memUsage(), std::ios_base::cur)
539   Иначе
540     Вызывает selectionMask.load(is)
544 Объявляет — ValueT* tempBuf = destBuf;
545 Объявляет — std::unique_ptr<ValueT[]> scopedTempBuf;
547 Объявляет — Index tempCount = destCount;
549 Если (maskCompressed && metadata != NO_MASK_AND_ALL_VALS)
551   Записывает в tempCount значение valueMask.countOn()
552   Если (!seek && tempCount != destCount)
555     Вызывает scopedTempBuf.reset(new ValueT[tempCount])
556     Записывает в tempBuf значение scopedTempBuf.get()
561 Если (fromHalf)
562   Вызывает HalfReader<RealToHalf<ValueT>::isReal, ValueT>::read( is, (seek ? nullptr : tempBuf), tempCount, compression, delayLoadMeta.get(), leafIndex)
564 Иначе
565   Вызывает readData<ValueT>( is, (seek ? nullptr : tempBuf), tempCount, compression, delayLoadMeta.get(), leafIndex)
572 Если (!seek && maskCompressed && tempCount != destCount)
576   Цикл — for (Index destIdx = 0, tempIdx = 0; destIdx < MaskT::SIZE; ++destIdx)
577     Если (valueMask.isOn(destIdx))
579       Записывает в destBuf[destIdx] значение tempBuf[tempIdx]
580       Операция — ++tempIdx
581     Иначе
583       Записывает в destBuf[destIdx] значение (selectionMask.isOn(destIdx) ? inactiveVal1 : inactiveVal0)
```

<a id="sym-1867643"></a>

## openvdb::OPENVDB_VERSION_NAME::io::writeCompressedValuesSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 592 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::io::writeCompressedValuesSize(ValueT * srcBuf,Index srcCount,const MaskT & valueMask,uint8_t maskMetadata,bool toHalf,uint32_t compress)
```

AST · строки 592–629

```
595 Операция — using NonConstValueT = typename std::remove_const<ValueT>::type;
597 Объявляет — const bool maskCompress = compress & COMPRESS_ACTIVE_MASK;
599 Объявляет — Index tempCount = srcCount;
600 Объявляет — ValueT* tempBuf = srcBuf;
601 Объявляет — std::unique_ptr<NonConstValueT[]> scopedTempBuf;
603 Если (maskCompress && maskMetadata != NO_MASK_AND_ALL_VALS)
605   Записывает в tempCount значение 0
607   Объявляет — Index64 onVoxels = valueMask.countOn();
608   Если (onVoxels > Index64(0))
610     Вызывает scopedTempBuf.reset(new NonConstValueT[onVoxels])
611     Объявляет — NonConstValueT* localTempBuf = scopedTempBuf.get();
614     Цикл — for (typename MaskT::OnIterator it = valueMask.beginOn(); it; ++it, ++tempCount)
615       Записывает в localTempBuf[tempCount] значение srcBuf[it.pos()]
618     Записывает в tempBuf значение scopedTempBuf.get()
623 Если (toHalf)
624   Возвращает HalfWriter<RealToHalf<NonConstValueT>::isReal, NonConstValueT>::writeSize( tempBuf, tempCount, compress)
626 Иначе
627   Возвращает writeDataSize<NonConstValueT>(tempBuf, tempCount, compress)
```

<a id="sym-1867644"></a>

## openvdb::OPENVDB_VERSION_NAME::io::writeCompressedValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Compression.h, строка 646 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::writeCompressedValues(std::ostream & os,const ValueT * srcBuf,Index srcCount,const MaskT & valueMask,const MaskT & childMask,bool toHalf)
```

AST · строки 646–751

```
650 Объявляет — const uint32_t compress = getDataCompression(os);
651 Объявляет — const bool maskCompress = compress & COMPRESS_ACTIVE_MASK;
653 Объявляет — Index tempCount = srcCount;
654 Объявляет — ValueT* tempBuf = nullptr;
655 Объявляет — std::unique_ptr<ValueT[]> scopedTempBuf;
657 Объявляет — int8_t metadata = NO_MASK_AND_ALL_VALS;
659 Если (!maskCompress)
660   Вызывает os.write(reinterpret_cast<const char*>(&metadata), /*bytes=*/1)
661 Иначе
668   Объявляет — const ValueT zero = zeroVal<ValueT>();
669   Объявляет — ValueT background = zero;
670   Если (const void* bgPtr = getGridBackgroundValuePtr(os))
671     Записывает в background значение *static_cast<const ValueT*>(bgPtr)
674   Объявляет — MaskCompress<ValueT, MaskT> maskCompressData(valueMask, childMask, srcBuf, background);
675   Записывает в metadata значение maskCompressData.metadata
677   Вызывает os.write(reinterpret_cast<const char*>(&metadata), /*bytes=*/1)
679   Если (metadata == NO_MASK_AND_ONE_INACTIVE_VAL || metadata == MASK_AND_ONE_INACTIVE_VAL || metadata == MASK_AND_TWO_INACTIVE_VALS)
683     Если (!toHalf)
685       Вызывает os.write(reinterpret_cast<const char*>(&maskCompressData.inactiveVal[0]), sizeof(ValueT))
686       Если (metadata == MASK_AND_TWO_INACTIVE_VALS)
688         Вызывает os.write(reinterpret_cast<const char*>(&maskCompressData.inactiveVal[1]), sizeof(ValueT))
690     Иначе
692       Объявляет — ValueT truncatedVal = static_cast<ValueT>(truncateRealToHalf(maskCompressData.inactiveVal[0]));
693       Вызывает os.write(reinterpret_cast<const char*>(&truncatedVal), sizeof(ValueT))
694       Если (metadata == MASK_AND_TWO_INACTIVE_VALS)
696         Записывает в truncatedVal значение truncateRealToHalf(maskCompressData.inactiveVal[1])
697         Вызывает os.write(reinterpret_cast<const char*>(&truncatedVal), sizeof(ValueT))
702   Если (metadata == NO_MASK_AND_ALL_VALS)
707   Иначе
709     Вызывает scopedTempBuf.reset(new ValueT[srcCount])
710     Записывает в tempBuf значение scopedTempBuf.get()
712     Если (metadata == NO_MASK_OR_INACTIVE_VALS || metadata == NO_MASK_AND_MINUS_BG || metadata == NO_MASK_AND_ONE_INACTIVE_VAL)
717       Записывает в tempCount значение 0
718       Цикл — for (typename MaskT::OnIterator it = valueMask.beginOn(); it; ++it, ++tempCount)
719         Записывает в tempBuf[tempCount] значение srcBuf[it.pos()]
721     Иначе
724       Объявляет — MaskT selectionMask;
725       Записывает в tempCount значение 0
726       Цикл — for (Index srcIdx = 0; srcIdx < srcCount; ++srcIdx)
727         Если (valueMask.isOn(srcIdx))
728           Записывает в tempBuf[tempCount] значение srcBuf[srcIdx]
729           Операция — ++tempCount
730         Иначе
731           Если (MaskCompress<ValueT, MaskT>::eq(srcBuf[srcIdx], maskCompressData.inactiveVal[1]))
732             Вызывает selectionMask.setOn(srcIdx)
736       Вызывает OPENVDB_ASSERT(tempCount == valueMask.countOn())
739       Вызывает selectionMask.save(os)
745 Если (toHalf)
746   Вызывает HalfWriter<RealToHalf<ValueT>::isReal, ValueT>::write(os, bool(tempBuf) ? tempBuf : srcBuf, tempCount, compress)
748 Иначе
749   Вызывает writeData(os, bool(tempBuf) ? tempBuf : srcBuf, tempCount, compress)
```

<a id="sym-1867645"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::DelayedLoadMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 29 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::DelayedLoadMetadata()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1867646"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::DelayedLoadMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 30 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::DelayedLoadMetadata(const DelayedLoadMetadata & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867647"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::~DelayedLoadMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 31 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::~DelayedLoadMetadata()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1867648"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::typeName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 33 · prototype

```
Name openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::typeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867649"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 34 · prototype

```
Metadata::Ptr openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867650"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 35 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::copy(const Metadata &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867651"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 36 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::str() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867652"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::asBool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 37 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::asBool() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867653"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 38 · prototype

```
Index32 openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867654"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::staticTypeName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 40 · function

```
Name openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::staticTypeName()
```

AST · строки 40–40

```
40 Возвращает "__delayedload"
```

<a id="sym-1867655"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::createMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 42 · function

```
Metadata::Ptr openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::createMetadata()
```

AST · строки 42–46

```
44 Объявляет — Metadata::Ptr ret(new DelayedLoadMetadata);
45 Возвращает ret
```

<a id="sym-1867656"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::registerType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 48 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::registerType()
```

AST · строки 48–52

```
50 Вызывает Metadata::registerType(DelayedLoadMetadata::staticTypeName(), DelayedLoadMetadata::createMetadata)
```

<a id="sym-1867657"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::unregisterType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 54 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::unregisterType()
```

AST · строки 54–57

```
56 Вызывает Metadata::unregisterType(DelayedLoadMetadata::staticTypeName())
```

<a id="sym-1867658"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::isRegisteredType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 59 · function

```
bool openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::isRegisteredType()
```

AST · строки 59–62

```
61 Возвращает Metadata::isRegisteredType(DelayedLoadMetadata::staticTypeName())
```

<a id="sym-1867659"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 65 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::clear()
```

Комментарий исходника

```
@brief Delete the contents of the mask and compressed size arrays
```

<a id="sym-1867660"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 67 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::empty() const
```

Комментарий исходника

```
@brief Return @c true if both arrays are empty
```

<a id="sym-1867661"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::resizeMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 70 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::resizeMask(size_t size)
```

Комментарий исходника

```
@brief Resize the mask array
```

<a id="sym-1867662"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::resizeCompressedSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 72 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::resizeCompressedSize(size_t size)
```

Комментарий исходника

```
@brief Resize the compressed size array
```

<a id="sym-1867663"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::getMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 76 · prototype

```
MaskType openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::getMask(size_t index) const
```

Комментарий исходника

```
@brief Return the mask value for a specific index
@note throws if index is out-of-range or DelayedLoadMask not registered
```

<a id="sym-1867664"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::setMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 79 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::setMask(size_t index,const MaskType & value)
```

Комментарий исходника

```
@brief Set the mask value for a specific index
@note throws if index is out-of-range
```

<a id="sym-1867665"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::getCompressedSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 83 · prototype

```
CompressedSizeType openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::getCompressedSize(size_t index) const
```

Комментарий исходника

```
@brief Return the compressed size value for a specific index
@note throws if index is out-of-range or DelayedLoadMask not registered
```

<a id="sym-1867666"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::setCompressedSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 86 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::setCompressedSize(size_t index,const CompressedSizeType & value)
```

Комментарий исходника

```
@brief Set the compressed size value for a specific index
@note throws if index is out-of-range
```

<a id="sym-1867667"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::readValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 89 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::readValue(std::istream &,Index32 numBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867668"></a>

## openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::writeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/DelayedLoadMetadata.h, строка 90 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::DelayedLoadMetadata::writeValue(std::ostream &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867669"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::File

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 36 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::File::File(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867670"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::File

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 42 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::File::File(const File & other)
```

Комментарий исходника

```
@brief Copy constructor
@details The copy will be closed and will not reference the same
file descriptor as the original.
```

<a id="sym-1867671"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 46 · prototype

```
File & openvdb::OPENVDB_VERSION_NAME::io::File::operator =(const File & other)
```

Комментарий исходника

```
@brief Assignment
@details After assignment, this File will be closed and will not
reference the same file descriptor as the source File.
```

<a id="sym-1867672"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 51 · prototype

```
SharedPtr<Archive> openvdb::OPENVDB_VERSION_NAME::io::File::copy() const
```

Комментарий исходника

```
@brief Return a copy of this archive.
@details The copy will be closed and will not reference the same
file descriptor as the original.
```

<a id="sym-1867673"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::filename

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 55 · prototype

```
const std::string & openvdb::OPENVDB_VERSION_NAME::io::File::filename() const
```

Комментарий исходника

```
@brief Return the name of the file with which this archive is associated.
@details The file does not necessarily exist on disk yet.
```

<a id="sym-1867674"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::open

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 67 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::io::File::open(bool delayLoad=true,const MappedFile::Notifier &=MappedFile::Notifier ())
```

Комментарий исходника

```
@brief Open the file, read the file header and the file-level metadata,
and populate the grid descriptors, but do not load any grids into memory.
@details If @a delayLoad is true, map the file into memory and enable delayed loading
of grids, and if a notifier is provided, call it when the file gets unmapped.
@note Define the environment variable @c OPENVDB_DISABLE_DELAYED_LOAD to disable
delayed loading unconditionally.
@throw IoError if the file is not a valid VDB file.
@return @c true if the file's UUID has changed since it was last read.
@see setCopyMaxBytes
```

<a id="sym-1867675"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::open

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 69 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::io::File::open(bool=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867676"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::isOpen

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 73 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::io::File::isOpen() const
```

Комментарий исходника

```
Return @c true if the file has been opened for reading.
```

<a id="sym-1867677"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::close

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 76 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::File::close()
```

Комментарий исходника

```
Close the file once we are done reading from it.
```

<a id="sym-1867678"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::getSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 80 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::io::File::getSize() const
```

Комментарий исходника

```
@brief Return this file's current size on disk in bytes.
@throw IoError if the file size cannot be determined.
```

<a id="sym-1867679"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::copyMaxBytes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 85 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::io::File::copyMaxBytes() const
```

Комментарий исходника

```
@brief Return the size in bytes above which this file will not be
automatically copied during delayed loading.
```

<a id="sym-1867680"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::setCopyMaxBytes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 97 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::File::setCopyMaxBytes(Index64 bytes)
```

Комментарий исходника

```
@brief If this file is opened with delayed loading enabled, make a private copy
of the file if its size in bytes is less than the specified value.
@details Making a private copy ensures that the file can't change on disk
before it has been fully read.
@warning If the file is larger than this size, it is the user's responsibility
to ensure that it does not change on disk before it has been fully read.
Undefined behavior and/or a crash might result otherwise.
@note Copying is enabled by default, but it can be disabled for individual files
by setting the maximum size to zero bytes.  A default size limit can be specified
by setting the environment variable @c OPENVDB_DELAYED_LOAD_COPY_MAX_BYTES
to the desired number of bytes.
```

<a id="sym-1867681"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::hasGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 101 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::io::File::hasGrid(const Name &) const
```

Комментарий исходника

```
Return @c true if a grid of the given name exists in this file.
```

<a id="sym-1867682"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::getMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 104 · prototype

```
MetaMap::Ptr openvdb::OPENVDB_VERSION_NAME::io::File::getMetadata() const
```

Комментарий исходника

```
Return (in a newly created MetaMap) the file-level metadata.
```

<a id="sym-1867683"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::getGrids

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 107 · prototype

```
GridPtrVecPtr openvdb::OPENVDB_VERSION_NAME::io::File::getGrids() const
```

Комментарий исходника

```
Read the entire contents of the file and return a list of grid pointers.
```

<a id="sym-1867684"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::readAllGridMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 112 · prototype

```
GridPtrVecPtr openvdb::OPENVDB_VERSION_NAME::io::File::readAllGridMetadata()
```

Комментарий исходника

```
@brief Read just the grid metadata and transforms from the file and return a list
of pointers to grids that are empty except for their metadata and transforms.
@throw IoError if this file is not open for reading.
```

<a id="sym-1867685"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::readGridMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 118 · prototype

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::io::File::readGridMetadata(const Name &)
```

Комментарий исходника

```
@brief Read a grid's metadata and transform only.
@return A pointer to a grid that is empty except for its metadata and transform.
@throw IoError if this file is not open for reading.
@throw KeyError if no grid with the given name exists in this file.
```

<a id="sym-1867686"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::readGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 121 · prototype

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::io::File::readGrid(const Name &)
```

Комментарий исходника

```
Read an entire grid, including all of its data blocks.
```

<a id="sym-1867687"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::readGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 124 · prototype

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::io::File::readGrid(const Name &,const BBoxd &)
```

Комментарий исходника

```
@brief Read a grid, including its data blocks, but only where it
intersects the given world-space bounding box.
```

<a id="sym-1867688"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 130 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::File::write(const GridCPtrVec &,const MetaMap &=MetaMap ()) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867716)

Комментарий исходника

```
@brief Write the grids in the given container to the file whose name
was given in the constructor.
```

<a id="sym-1867689"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 135 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::File::write(const GridPtrContainerT &,const MetaMap &=MetaMap ()) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867717)

Комментарий исходника

```
@brief Write the grids in the given container to the file whose name
was given in the constructor.
```

<a id="sym-1867690"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::NameIterator::NameIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 142 · function

```
openvdb::OPENVDB_VERSION_NAME::io::File::NameIterator::NameIterator(const NameMapCIter & iter)
```

AST · строки 142–142

```
142 Инициализирует — : mIter(iter)
142 Пустое тело функции.
```

<a id="sym-1867691"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::NameIterator::NameIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 143 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::File::NameIterator::NameIterator(const NameIterator &)
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1867692"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::NameIterator::~NameIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 144 · function

```
openvdb::OPENVDB_VERSION_NAME::io::File::NameIterator::~NameIterator()
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-1867693"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::NameIterator::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 146 · function

```
NameIterator & openvdb::OPENVDB_VERSION_NAME::io::File::NameIterator::operator ++()
```

Границы Ctags · строки 146–146

```
146 Операция — mIter++
146 Возвращает *this
```

<a id="sym-1867694"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::NameIterator::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 148 · function

```
bool openvdb::OPENVDB_VERSION_NAME::io::File::NameIterator::operator ==(const NameIterator & iter) const
```

Результат определяет оператор == для левого операнда mIter и правого операнда iter.mIter.

AST · строки 148–148

```
148 Возвращает mIter == iter.mIter
```

<a id="sym-1867695"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::NameIterator::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 149 · function

```
bool openvdb::OPENVDB_VERSION_NAME::io::File::NameIterator::operator !=(const NameIterator & iter) const
```

Результат определяет оператор != для левого операнда mIter и правого операнда iter.mIter.

AST · строки 149–149

```
149 Возвращает mIter != iter.mIter
```

<a id="sym-1867696"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::NameIterator::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 151 · function

```
Name openvdb::OPENVDB_VERSION_NAME::io::File::NameIterator::operator *() const
```

Возвращает результат this->gridName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает this->gridName()
```

<a id="sym-1867697"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::NameIterator::gridName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 153 · function

```
Name openvdb::OPENVDB_VERSION_NAME::io::File::NameIterator::gridName() const
```

AST · строки 153–153

```
153 Возвращает GridDescriptor::nameAsString(mIter->second.uniqueName())
```

<a id="sym-1867698"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::beginName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 160 · prototype

```
NameIterator openvdb::OPENVDB_VERSION_NAME::io::File::beginName() const
```

Комментарий исходника

```
@return a NameIterator to iterate over all grid names in the file.
```

<a id="sym-1867699"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::endName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 163 · prototype

```
NameIterator openvdb::OPENVDB_VERSION_NAME::io::File::endName() const
```

Комментарий исходника

```
@return the ending iterator for all grid names in the file.
```

<a id="sym-1867700"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::readGridDescriptors

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 167 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::File::readGridDescriptors(std::istream &)
```

Комментарий исходника

```
Read in all grid descriptors that are stored in the given stream.
```

<a id="sym-1867701"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::findDescriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 171 · prototype

```
NameMapCIter openvdb::OPENVDB_VERSION_NAME::io::File::findDescriptor(const Name &) const
```

Комментарий исходника

```
@brief Return an iterator to the descriptor for the grid with the given name.
If the name is non-unique, return an iterator to the first matching descriptor.
```

<a id="sym-1867702"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::createGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 174 · prototype

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::io::File::createGrid(const GridDescriptor &) const
```

Комментарий исходника

```
Return a newly created, empty grid of the type specified by the given grid descriptor.
```

<a id="sym-1867703"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::readGridByName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 178 · prototype

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::io::File::readGridByName(const Name &,const BBoxd &)
```

Комментарий исходника

```
@brief Read a grid, including its data blocks, but only where it
intersects the given world-space bounding box.
```

<a id="sym-1867704"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::readGridPartial

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 181 · prototype

```
GridBase::ConstPtr openvdb::OPENVDB_VERSION_NAME::io::File::readGridPartial(const GridDescriptor &,bool readTopology) const
```

Комментарий исходника

```
Read in and return the partially-populated grid specified by the given grid descriptor.
```

<a id="sym-1867705"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::readGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 184 · prototype

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::io::File::readGrid(const GridDescriptor &) const
```

Комментарий исходника

```
Read in and return the grid specified by the given grid descriptor.
```

<a id="sym-1867706"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::readGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 187 · prototype

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::io::File::readGrid(const GridDescriptor &,const BBoxd &) const
```

Комментарий исходника

```
Read in and return the region of the grid specified by the given grid descriptor
that intersects the given world-space bounding box.
```

<a id="sym-1867707"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::readGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 190 · prototype

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::io::File::readGrid(const GridDescriptor &,const CoordBBox &) const
```

Комментарий исходника

```
Read in and return the region of the grid specified by the given grid descriptor
that intersects the given index-space bounding box.
```

<a id="sym-1867708"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::readGridPartial

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 194 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::File::readGridPartial(GridBase::Ptr,std::istream &,bool isInstance,bool readTopology) const
```

Комментарий исходника

```
@brief Partially populate the given grid by reading its metadata and transform and,
if the grid is not an instance, its tree structure, but not the tree's leaf nodes.
```

<a id="sym-1867709"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::retrieveCachedGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 199 · prototype

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::io::File::retrieveCachedGrid(const Name &) const
```

Комментарий исходника

```
@brief Retrieve a grid from @c mNamedGrids.  Return a null pointer
if @c mNamedGrids was not populated (because this file is random-access).
@throw KeyError if no grid with the given name exists in this file.
```

<a id="sym-1867710"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::writeGrids

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 201 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::File::writeGrids(const GridCPtrVec &,const MetaMap &) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 225](symbols-1868.md#sym-1867716) · [строка 235](symbols-1868.md#sym-1867717)

<a id="sym-1867711"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::fileMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 203 · prototype

```
MetaMap::Ptr openvdb::OPENVDB_VERSION_NAME::io::File::fileMetadata()
```

Реализация для этой записи пока не установлена.

<a id="sym-1867712"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::fileMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 204 · prototype

```
MetaMap::ConstPtr openvdb::OPENVDB_VERSION_NAME::io::File::fileMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867713"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::gridDescriptors

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 206 · prototype

```
const NameMap & openvdb::OPENVDB_VERSION_NAME::io::File::gridDescriptors() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867714"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::gridDescriptors

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 207 · prototype

```
NameMap & openvdb::OPENVDB_VERSION_NAME::io::File::gridDescriptors()
```

Реализация для этой записи пока не установлена.

<a id="sym-1867715"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::inputStream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 209 · prototype

```
std::istream & openvdb::OPENVDB_VERSION_NAME::io::File::inputStream() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867716"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 223 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::File::write(const GridCPtrVec & grids,const MetaMap & meta) const
```

Передаёт управление this->writeGrids с аргументами grids, meta. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает this->writeGrids(grids, meta)
```

<a id="sym-1867717"></a>

## openvdb::OPENVDB_VERSION_NAME::io::File::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/File.h, строка 231 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::File::write(const GridPtrContainerT & container,const MetaMap & meta) const
```

AST · строки 231–236

```
233 Объявляет — GridCPtrVec grids;
234 Вызывает std::copy(container.begin(), container.end(), std::back_inserter(grids))
235 Вызывает this->writeGrids(grids, meta)
```

<a id="sym-1867718"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::GridDescriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 22 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::GridDescriptor()
```

Вхождение вызова · строки 22–22

```
22 В теле другой функции вызывается GridDescriptor(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1867719"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::GridDescriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 23 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::GridDescriptor(const Name & name,const Name & gridType,bool saveFloatAsHalf=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867720"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::GridDescriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 24 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::GridDescriptor(const GridDescriptor &)
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1867721"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 25 · prototype

```
GridDescriptor & openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::operator =(const GridDescriptor &)
```

Явное объявление · строки 25–25

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1867722"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::~GridDescriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 26 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::~GridDescriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1867723"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::gridType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 28 · function

```
const Name & openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::gridType() const
```

Границы Ctags · строки 28–28

```
28 Возвращает mGridType
```

<a id="sym-1867724"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::gridName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 29 · function

```
const Name & openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::gridName() const
```

Границы Ctags · строки 29–29

```
29 Возвращает mGridName
```

<a id="sym-1867725"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::uniqueName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 30 · function

```
const Name & openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::uniqueName() const
```

Границы Ctags · строки 30–30

```
30 Возвращает mUniqueName
```

<a id="sym-1867726"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::instanceParentName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 32 · function

```
const Name & openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::instanceParentName() const
```

Границы Ctags · строки 32–32

```
32 Возвращает mInstanceParentName
```

<a id="sym-1867727"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::setInstanceParentName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 33 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::setInstanceParentName(const Name & name)
```

Выполняет присваивание mInstanceParentName из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в mInstanceParentName значение name
```

<a id="sym-1867728"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::isInstance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 34 · function

```
bool openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::isInstance() const
```

AST · строки 34–34

```
34 Возвращает !mInstanceParentName.empty()
```

<a id="sym-1867729"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::saveFloatAsHalf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 36 · function

```
bool openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::saveFloatAsHalf() const
```

AST · строки 36–36

```
36 Возвращает mSaveFloatAsHalf
```

<a id="sym-1867730"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::setGridPos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 38 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::setGridPos(int64_t pos)
```

Выполняет присваивание mGridPos из pos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в mGridPos значение pos
```

<a id="sym-1867731"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::getGridPos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 39 · function

```
int64_t openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::getGridPos() const
```

AST · строки 39–39

```
39 Возвращает mGridPos
```

<a id="sym-1867732"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::setBlockPos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 41 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::setBlockPos(int64_t pos)
```

Выполняет присваивание mBlockPos из pos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в mBlockPos значение pos
```

<a id="sym-1867733"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::getBlockPos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 42 · function

```
int64_t openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::getBlockPos() const
```

AST · строки 42–42

```
42 Возвращает mBlockPos
```

<a id="sym-1867734"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::setEndPos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 44 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::setEndPos(int64_t pos)
```

Выполняет присваивание mEndPos из pos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в mEndPos значение pos
```

<a id="sym-1867735"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::getEndPos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 45 · function

```
int64_t openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::getEndPos() const
```

AST · строки 45–45

```
45 Возвращает mEndPos
```

<a id="sym-1867736"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::seekToGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 48 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::seekToGrid(std::istream &) const
```

Комментарий исходника

```
These methods seek to the right position in the given stream.
```

<a id="sym-1867737"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::seekToBlocks

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 49 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::seekToBlocks(std::istream &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867738"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::seekToEnd

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 50 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::seekToEnd(std::istream &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867739"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::seekToGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 52 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::seekToGrid(std::ostream &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867740"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::seekToBlocks

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 53 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::seekToBlocks(std::ostream &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867741"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::seekToEnd

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 54 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::seekToEnd(std::ostream &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867742"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::writeHeader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 58 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::writeHeader(std::ostream &) const
```

Комментарий исходника

```
@brief Write out this descriptor's header information (all data except for
stream offsets).
```

<a id="sym-1867743"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::writeStreamPos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 62 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::writeStreamPos(std::ostream &) const
```

Комментарий исходника

```
@brief Since positions into the stream are known at a later time, they are
written out separately.
```

<a id="sym-1867744"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 66 · prototype

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::read(std::istream &)
```

Комментарий исходника

```
@brief Read a grid descriptor from the given stream.
@return an empty grid of the type specified by the grid descriptor.
```

<a id="sym-1867745"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::addSuffix

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 70 · prototype

```
Name openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::addSuffix(const Name &,int n)
```

Комментарий исходника

```
@brief Append the number @a n to the given name (separated by an ASCII
"record separator" character) and return the resulting name.
```

<a id="sym-1867746"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::stripSuffix

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 73 · prototype

```
Name openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::stripSuffix(const Name &)
```

Комментарий исходника

```
@brief Strip from the given name any suffix that is separated by an ASCII
"record separator" character and return the resulting name.
```

<a id="sym-1867747"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::nameAsString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 76 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::nameAsString(const Name &)
```

Комментарий исходника

```
@brief Given a name with suffix N, return "name[N]", otherwise just return "name".
Use this to produce a human-readable string from a descriptor's unique name.
```

<a id="sym-1867748"></a>

## openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::stringAsUniqueName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/GridDescriptor.h, строка 80 · prototype

```
Name openvdb::OPENVDB_VERSION_NAME::io::GridDescriptor::stringAsUniqueName(const std::string &)
```

Комментарий исходника

```
@brief Given a string of the form "name[N]", return "name" with the suffix N
separated by an ASCII "record separator" character).  Otherwise just return
the string as is.
```

<a id="sym-1867749"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Queue::Queue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Queue.h, строка 117 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::Queue::Queue(Index32 capacity=DEFAULT_CAPACITY)
```

Комментарий исходника

```
Construct a queue with the given capacity.
```

<a id="sym-1867750"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Queue::~Queue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Queue.h, строка 119 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::Queue::~Queue()
```

Комментарий исходника

```
Block until all queued tasks complete (successfully or unsuccessfully).
```

<a id="sym-1867751"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Queue::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Queue.h, строка 122 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::io::Queue::empty() const
```

Комментарий исходника

```
@brief Return @c true if the queue is empty.
```

<a id="sym-1867752"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Queue::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Queue.h, строка 124 · prototype

```
Index32 openvdb::OPENVDB_VERSION_NAME::io::Queue::size() const
```

Комментарий исходника

```
@brief Return the number of tasks currently in the queue.
```

<a id="sym-1867753"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Queue::capacity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Queue.h, строка 129 · prototype

```
Index32 openvdb::OPENVDB_VERSION_NAME::io::Queue::capacity() const
```

Комментарий исходника

```
@brief Return the maximum number of tasks allowed in the queue.
@details Once the queue has reached its maximum size, adding
a new task will block until an existing task has executed.
```

<a id="sym-1867754"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Queue::setCapacity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Queue.h, строка 131 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Queue::setCapacity(Index32)
```

Комментарий исходника

```
Set the maximum number of tasks allowed in the queue.
```

<a id="sym-1867755"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Queue::timeout

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Queue.h, строка 134 · prototype

```
Index32 openvdb::OPENVDB_VERSION_NAME::io::Queue::timeout() const
```

Комментарий исходника

```
Return the maximum number of seconds to wait to queue a task when the queue is full.
```

<a id="sym-1867756"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Queue::setTimeout

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Queue.h, строка 136 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Queue::setTimeout(Index32 seconds=DEFAULT_TIMEOUT)
```

Комментарий исходника

```
Set the maximum number of seconds to wait to queue a task when the queue is full.
```

<a id="sym-1867757"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Queue::status

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Queue.h, строка 142 · prototype

```
Status openvdb::OPENVDB_VERSION_NAME::io::Queue::status(Id) const
```

Комментарий исходника

```
@brief Return the status of the task with the given ID.
@note Querying the status of a task that has already completed
(whether successfully or not) removes the task from the status registry.
Subsequent queries of its status will return UNKNOWN.
```

<a id="sym-1867758"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Queue::addNotifier

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Queue.h, строка 154 · prototype

```
Id openvdb::OPENVDB_VERSION_NAME::io::Queue::addNotifier(Notifier)
```

Комментарий исходника

```
@brief Register a function that will be called with a task's ID
and status when that task completes, whether successfully or not.
@return an ID that can be passed to removeNotifier() to deregister the function
@details When multiple notifiers are registered, they are called
in the order in which they were registered.
@warning Notifiers are called from worker threads, so they must be thread-safe
and their lifetimes must exceed that of the queue.  They must also not call,
directly or indirectly, addNotifier(), removeNotifier() or clearNotifiers(),
as that can result in a deadlock.
```

<a id="sym-1867759"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Queue::removeNotifier

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Queue.h, строка 156 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Queue::removeNotifier(Id)
```

Комментарий исходника

```
Deregister the notifier with the given ID.
```

<a id="sym-1867760"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Queue::clearNotifiers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Queue.h, строка 158 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Queue::clearNotifiers()
```

Комментарий исходника

```
Deregister all notifiers.
```

<a id="sym-1867761"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Queue::writeGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Queue.h, строка 180 · prototype

```
Id openvdb::OPENVDB_VERSION_NAME::io::Queue::writeGrid(GridBase::ConstPtr grid,const Archive & archive,const MetaMap & fileMetadata=MetaMap ())
```

Комментарий исходника

```
@brief Queue a single grid for output to a file or stream.
@param grid  the grid to be serialized
@param archive  the io::File or io::Stream to which to output the grid
@param fileMetadata  optional file-level metadata
@return an ID with which the status of the queued task can be queried
@throw RuntimeError if the task cannot be queued within the time limit
(see setTimeout()) because the queue is full
@par Example:
@code
openvdb::FloatGrid::Ptr grid = ...;

openvdb::io::Queue queue;

// Write the grid to the file mygrid.vdb.
queue.writeGrid(grid, openvdb::io::File("mygrid.vdb"));

// Stream the grid to a binary string.
std::ostringstream ostr(std::ios_base::binary);
queue.writeGrid(grid, openvdb::io::Stream(ostr));
@endcode
```

<a id="sym-1867762"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Queue::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Queue.h, строка 209 · prototype

```
Id openvdb::OPENVDB_VERSION_NAME::io::Queue::write(const GridPtrContainer & grids,const Archive & archive,const MetaMap & fileMetadata=MetaMap ())
```

[Разбор связанной реализации](symbols-1868.md#sym-1867766)

Комментарий исходника

```
@brief Queue a container of grids for output to a file.
@param grids  any iterable container of grid pointers
(e.g., a GridPtrVec or GridPtrSet)
@param archive  the io::File or io::Stream to which to output the grids
@param fileMetadata  optional file-level metadata
@return an ID with which the status of the queued task can be queried
@throw RuntimeError if the task cannot be queued within the time limit
(see setTimeout()) because the queue is full
@par Example:
@code
openvdb::FloatGrid::Ptr floatGrid = ...;
openvdb::BoolGrid::Ptr boolGrid = ...;
openvdb::GridPtrVec grids;
grids.push_back(floatGrid);
grids.push_back(boolGrid);

openvdb::io::Queue queue;

// Write the grids to the file mygrid.vdb.
queue.write(grids, openvdb::io::File("mygrid.vdb"));

// Stream the grids to a (binary) string.
std::ostringstream ostr(std::ios_base::binary);
queue.write(grids, openvdb::io::Stream(ostr));
@endcode
```

<a id="sym-1867763"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Queue::Queue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Queue.h, строка 214 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::Queue::Queue(const Queue &)
```

Комментарий исходника

```
Disallow copying of instances of this class.
```

<a id="sym-1867764"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Queue::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Queue.h, строка 215 · prototype

```
Queue & openvdb::OPENVDB_VERSION_NAME::io::Queue::operator =(const Queue &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867765"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Queue::writeGridVec

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Queue.h, строка 217 · prototype

```
Id openvdb::OPENVDB_VERSION_NAME::io::Queue::writeGridVec(const GridCPtrVec &,const Archive &,const MetaMap &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 231](symbols-1868.md#sym-1867766) · [строка 240](symbols-1868.md#sym-1867767)

<a id="sym-1867766"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Queue::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Queue.h, строка 226 · function

```
Queue::Id openvdb::OPENVDB_VERSION_NAME::io::Queue::write(const GridPtrContainer & container,const Archive & archive,const MetaMap & metadata)
```

AST · строки 226–232

```
229 Объявляет — GridCPtrVec grids;
230 Вызывает std::copy(container.begin(), container.end(), std::back_inserter(grids))
231 Возвращает this->writeGridVec(grids, archive, metadata)
```

<a id="sym-1867767"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Queue::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Queue.h, строка 237 · function

```
Queue::Id openvdb::OPENVDB_VERSION_NAME::io::Queue::write(const GridCPtrVec & grids,const Archive & archive,const MetaMap & metadata)
```

Возвращает результат this->writeGridVec с аргументами grids, archive, metadata. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 237–241

```
240 Возвращает this->writeGridVec(grids, archive, metadata)
```

<a id="sym-1867768"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Stream::Stream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Stream.h, строка 29 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::Stream::Stream(std::istream &,bool delayLoad=true)
```

Комментарий исходника

```
@brief Read grids from an input stream.
@details If @a delayLoad is true, map the contents of the input stream
into memory and enable delayed loading of grids.
@note Define the environment variable @c OPENVDB_DISABLE_DELAYED_LOAD
to disable delayed loading unconditionally.
```

<a id="sym-1867769"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Stream::Stream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Stream.h, строка 32 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::Stream::Stream()
```

Комментарий исходника

```
Construct an archive for stream output.
```

<a id="sym-1867770"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Stream::Stream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Stream.h, строка 34 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::Stream::Stream(std::ostream &)
```

Комментарий исходника

```
Construct an archive for output to the given stream.
```

<a id="sym-1867771"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Stream::Stream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Stream.h, строка 36 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::Stream::Stream(const Stream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867772"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Stream::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Stream.h, строка 37 · prototype

```
Stream & openvdb::OPENVDB_VERSION_NAME::io::Stream::operator =(const Stream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867773"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Stream::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Stream.h, строка 42 · prototype

```
Archive::Ptr openvdb::OPENVDB_VERSION_NAME::io::Stream::copy() const
```

Комментарий исходника

```
@brief Return a copy of this archive.
```

<a id="sym-1867774"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Stream::getMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Stream.h, строка 45 · prototype

```
MetaMap::Ptr openvdb::OPENVDB_VERSION_NAME::io::Stream::getMetadata() const
```

Комментарий исходника

```
Return the file-level metadata in a newly created MetaMap.
```

<a id="sym-1867775"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Stream::getGrids

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Stream.h, строка 48 · prototype

```
GridPtrVecPtr openvdb::OPENVDB_VERSION_NAME::io::Stream::getGrids()
```

Комментарий исходника

```
Return pointers to the grids that were read from the input stream.
```

<a id="sym-1867776"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Stream::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Stream.h, строка 52 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Stream::write(const GridCPtrVec &,const MetaMap &=MetaMap ()) const
```

Комментарий исходника

```
@brief Write the grids in the given container to this archive's output stream.
@throw ValueError if this archive was constructed without specifying an output stream.
```

<a id="sym-1867777"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Stream::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Stream.h, строка 57 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Stream::write(const GridPtrContainerT &,const MetaMap &=MetaMap ()) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867780)

Комментарий исходника

```
@brief Write the grids in the given container to this archive's output stream.
@throw ValueError if this archive was constructed without specifying an output stream.
```

<a id="sym-1867778"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Stream::readGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Stream.h, строка 63 · prototype

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::io::Stream::readGrid(const GridDescriptor &,std::istream &) const
```

Комментарий исходника

```
Create a new grid of the type specified by the given descriptor,
then populate the grid from the given input stream.
@return the newly created grid.
```

<a id="sym-1867779"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Stream::writeGrids

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Stream.h, строка 65 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::Stream::writeGrids(std::ostream &,const GridCPtrVec &,const MetaMap &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867780"></a>

## openvdb::OPENVDB_VERSION_NAME::io::Stream::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/Stream.h, строка 78 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::Stream::write(const GridPtrContainerT & container,const MetaMap & metadata) const
```

AST · строки 78–83

```
80 Объявляет — GridCPtrVec grids;
81 Вызывает std::copy(container.begin(), container.end(), std::back_inserter(grids))
82 Вызывает this->write(grids, metadata)
```

<a id="sym-1867781"></a>

## openvdb::OPENVDB_VERSION_NAME::io::TempFile::TempFile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/TempFile.h, строка 31 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::TempFile::TempFile()
```

Комментарий исходника

```
@brief Create and open a unique file.
@details On UNIX systems, the file is created in the directory specified by
the environment variable @c OPENVDB_TEMP_DIR, if that variable is defined,
or else in the directory specified by @c TMPDIR, if that variable is defined.
Otherwise (and on non-UNIX systems), the file is created in the system default
temporary directory.
```

<a id="sym-1867782"></a>

## openvdb::OPENVDB_VERSION_NAME::io::TempFile::~TempFile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/TempFile.h, строка 32 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::TempFile::~TempFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-1867783"></a>

## openvdb::OPENVDB_VERSION_NAME::io::TempFile::filename

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/TempFile.h, строка 35 · prototype

```
const std::string & openvdb::OPENVDB_VERSION_NAME::io::TempFile::filename() const
```

Комментарий исходника

```
Return the path to the temporary file.
```

<a id="sym-1867784"></a>

## openvdb::OPENVDB_VERSION_NAME::io::TempFile::is_open

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/TempFile.h, строка 38 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::io::TempFile::is_open() const
```

Комментарий исходника

```
Return @c true if the file is open for writing.
```

<a id="sym-1867785"></a>

## openvdb::OPENVDB_VERSION_NAME::io::TempFile::close

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/TempFile.h, строка 41 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::TempFile::close()
```

Комментарий исходника

```
Close the file.
```

<a id="sym-1867786"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::StreamMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 36 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::StreamMetadata()
```

Вхождение вызова · строки 36–36

```
36 В теле другой функции вызывается StreamMetadata(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1867787"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::StreamMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 37 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::StreamMetadata(const StreamMetadata &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867788"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::StreamMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 38 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::StreamMetadata(std::ios_base &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867789"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::~StreamMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 39 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::~StreamMetadata()
```

Реализация для этой записи пока не установлена.

<a id="sym-1867790"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 41 · prototype

```
StreamMetadata & openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::operator =(const StreamMetadata &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867791"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::transferTo

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 45 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::transferTo(std::ios_base &) const
```

Комментарий исходника

```
@brief Transfer metadata items directly to the given stream.
@todo Deprecate direct transfer; use StreamMetadata structs everywhere.
```

<a id="sym-1867792"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::fileVersion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 47 · prototype

```
uint32_t openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::fileVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867793"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setFileVersion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 48 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setFileVersion(uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867794"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::libraryVersion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 50 · prototype

```
VersionId openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::libraryVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867795"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setLibraryVersion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 51 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setLibraryVersion(VersionId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867796"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::compression

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 53 · prototype

```
uint32_t openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::compression() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867797"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setCompression

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 54 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setCompression(uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867798"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::gridClass

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 56 · prototype

```
uint32_t openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::gridClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867799"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setGridClass

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 57 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setGridClass(uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867800"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::backgroundPtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 59 · prototype

```
const void * openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::backgroundPtr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867801"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setBackgroundPtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 60 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setBackgroundPtr(const void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867802"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::halfFloat

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 62 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::halfFloat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867803"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setHalfFloat

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 63 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setHalfFloat(bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867804"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::writeGridStats

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 65 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::writeGridStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867805"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setWriteGridStats

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 66 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setWriteGridStats(bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867806"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::seekable

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 68 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::seekable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867807"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setSeekable

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 69 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setSeekable(bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867808"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::delayedLoadMeta

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 71 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::delayedLoadMeta() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867809"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::countingPasses

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 73 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::countingPasses() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867810"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setCountingPasses

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 74 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setCountingPasses(bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867811"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::pass

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 76 · prototype

```
uint32_t openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::pass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867812"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setPass

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 77 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setPass(uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867813"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::leaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 79 · prototype

```
uint64_t openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::leaf() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867814"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 80 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::setLeaf(uint64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867815"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::gridMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 88 · prototype

```
MetaMap & openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::gridMetadata()
```

Комментарий исходника

```
@{
@brief Return a (reference to a) copy of the metadata of the grid
currently being read or written.
@details Some grid metadata might duplicate information returned by
gridClass(), backgroundPtr() and other accessors, but those values
are not guaranteed to be kept in sync.
```

<a id="sym-1867816"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::gridMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 89 · prototype

```
const MetaMap & openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::gridMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867817"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::auxData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 95 · prototype

```
AuxDataMap & openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::auxData()
```

Комментарий исходника

```
@{
@brief Return a map that can be populated with arbitrary user data.
```

<a id="sym-1867818"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::auxData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 96 · prototype

```
const AuxDataMap & openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::auxData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1867819"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::__test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 100 · prototype

```
uint32_t openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::__test() const
```

Комментарий исходника

```
@private
```

<a id="sym-1867820"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::__setTest

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 102 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::__setTest(uint32_t)
```

Комментарий исходника

```
@private
```

<a id="sym-1867821"></a>

## openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 105 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::io::StreamMetadata::str() const
```

Комментарий исходника

```
Return a string describing this stream metadata.
```

<a id="sym-1867822"></a>

## openvdb::OPENVDB_VERSION_NAME::io::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 114 · prototype

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::io::operator <<(std::ostream &,const StreamMetadata &)
```

Комментарий исходника

```
Write a description of the given metadata to an output stream.
```

<a id="sym-1867823"></a>

## openvdb::OPENVDB_VERSION_NAME::io::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 116 · prototype

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::io::operator <<(std::ostream &,const StreamMetadata::AuxDataMap &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867824"></a>

## openvdb::OPENVDB_VERSION_NAME::io::MappedFile::~MappedFile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 140 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::MappedFile::~MappedFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-1867825"></a>

## openvdb::OPENVDB_VERSION_NAME::io::MappedFile::MappedFile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 141 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::MappedFile::MappedFile(const MappedFile &)
```

Явное объявление · строки 141–141

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1867826"></a>

## openvdb::OPENVDB_VERSION_NAME::io::MappedFile::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 142 · prototype

```
MappedFile & openvdb::OPENVDB_VERSION_NAME::io::MappedFile::operator =(const MappedFile &)
```

Явное объявление · строки 142–142

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1867827"></a>

## openvdb::OPENVDB_VERSION_NAME::io::MappedFile::filename

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 145 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::io::MappedFile::filename() const
```

Комментарий исходника

```
Return the filename of the mapped file.
```

<a id="sym-1867828"></a>

## openvdb::OPENVDB_VERSION_NAME::io::MappedFile::createBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 156 · prototype

```
SharedPtr<std::streambuf> openvdb::OPENVDB_VERSION_NAME::io::MappedFile::createBuffer() const
```

Комментарий исходника

```
@brief Return a new stream buffer for the mapped file.
@details Typical usage is
@code
openvdb::io::MappedFile::Ptr mappedFile = ...;
auto buf = mappedFile->createBuffer();
std::istream istrm{buf.get()};
// Read from istrm...
@endcode
The buffer must persist as long as the stream is open.
```

<a id="sym-1867829"></a>

## openvdb::OPENVDB_VERSION_NAME::io::MappedFile::setNotifier

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 161 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::MappedFile::setNotifier(const Notifier &)
```

Комментарий исходника

```
@brief Register a function that will be called with this file's name
when the file is unmapped.
```

<a id="sym-1867830"></a>

## openvdb::OPENVDB_VERSION_NAME::io::MappedFile::clearNotifier

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 163 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::MappedFile::clearNotifier()
```

Комментарий исходника

```
Deregister the notifier.
```

<a id="sym-1867831"></a>

## openvdb::OPENVDB_VERSION_NAME::io::MappedFile::MappedFile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 169 · prototype

```
openvdb::OPENVDB_VERSION_NAME::io::MappedFile::MappedFile(const std::string & filename,bool autoDelete=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1867832"></a>

## openvdb::OPENVDB_VERSION_NAME::io::getErrorString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 181 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::io::getErrorString(int errorNum)
```

Комментарий исходника

```
Return a string (possibly empty) describing the given system error code.
```

<a id="sym-1867833"></a>

## openvdb::OPENVDB_VERSION_NAME::io::getErrorString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 185 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::io::getErrorString()
```

Комментарий исходника

```
Return a string (possibly empty) describing the most recent system error.
```

<a id="sym-1867834"></a>

## openvdb::OPENVDB_VERSION_NAME::io::getFormatVersion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 193 · prototype

```
uint32_t openvdb::OPENVDB_VERSION_NAME::io::getFormatVersion(std::ios_base &)
```

Комментарий исходника

```
@brief Return the file format version number associated with the given input stream.
@sa File::setFormatVersion()
```

<a id="sym-1867835"></a>

## openvdb::OPENVDB_VERSION_NAME::io::checkFormatVersion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 196 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::checkFormatVersion(std::ios_base &)
```

Комментарий исходника

```
@brief Throws an IoError if the file format version number is not supported.
```

<a id="sym-1867836"></a>

## openvdb::OPENVDB_VERSION_NAME::io::getLibraryVersion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 200 · prototype

```
VersionId openvdb::OPENVDB_VERSION_NAME::io::getLibraryVersion(std::ios_base &)
```

Комментарий исходника

```
@brief Return the (major, minor) library version number associated with the given input stream.
@sa File::setLibraryVersion()
```

<a id="sym-1867837"></a>

## openvdb::OPENVDB_VERSION_NAME::io::getVersion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 204 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::io::getVersion(std::ios_base &)
```

Комментарий исходника

```
@brief Return a string of the form "<major>.<minor>/<format>", giving the library
and file format version numbers associated with the given input stream.
```

<a id="sym-1867838"></a>

## openvdb::OPENVDB_VERSION_NAME::io::setCurrentVersion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 207 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::setCurrentVersion(std::istream &)
```

Комментарий исходника

```
Associate the current file format and library version numbers with the given input stream.
```

<a id="sym-1867839"></a>

## openvdb::OPENVDB_VERSION_NAME::io::setVersion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 212 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::setVersion(std::ios_base &,const VersionId & libraryVersion,uint32_t fileVersion)
```

Комментарий исходника

```
@brief Associate specific file format and library version numbers with the given stream.
@details This is typically called immediately after reading a header that contains
the version numbers.  Data read subsequently can then be interpreted appropriately.
```

<a id="sym-1867840"></a>

## openvdb::OPENVDB_VERSION_NAME::io::getDataCompression

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 217 · prototype

```
uint32_t openvdb::OPENVDB_VERSION_NAME::io::getDataCompression(std::ios_base &)
```

Комментарий исходника

```
@brief Return a bitwise OR of compression option flags (COMPRESS_ZIP,
COMPRESS_ACTIVE_MASK, etc.) specifying whether and how input data is compressed
or output data should be compressed.
```

<a id="sym-1867841"></a>

## openvdb::OPENVDB_VERSION_NAME::io::setDataCompression

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 221 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::setDataCompression(std::ios_base &,uint32_t compressionFlags)
```

Комментарий исходника

```
@brief Associate with the given stream a bitwise OR of compression option flags
(COMPRESS_ZIP, COMPRESS_ACTIVE_MASK, etc.) specifying whether and how input data
is compressed or output data should be compressed.
```

<a id="sym-1867842"></a>

## openvdb::OPENVDB_VERSION_NAME::io::getGridClass

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 225 · prototype

```
uint32_t openvdb::OPENVDB_VERSION_NAME::io::getGridClass(std::ios_base &)
```

Комментарий исходника

```
@brief Return the class (GRID_LEVEL_SET, GRID_UNKNOWN, etc.) of the grid
currently being read from or written to the given stream.
```

<a id="sym-1867843"></a>

## openvdb::OPENVDB_VERSION_NAME::io::setGridClass

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 228 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::setGridClass(std::ios_base &,uint32_t)
```

Комментарий исходника

```
@brief Associate with the given stream the class (GRID_LEVEL_SET, GRID_UNKNOWN, etc.)
of the grid currently being read or written.
```

<a id="sym-1867844"></a>

## openvdb::OPENVDB_VERSION_NAME::io::getHalfFloat

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 232 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::io::getHalfFloat(std::ios_base &)
```

Комментарий исходника

```
@brief Return true if floating-point values should be quantized to 16 bits when writing
to the given stream or promoted back from 16-bit to full precision when reading from it.
```

<a id="sym-1867845"></a>

## openvdb::OPENVDB_VERSION_NAME::io::setHalfFloat

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 235 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::setHalfFloat(std::ios_base &,bool)
```

Комментарий исходника

```
@brief Specify whether floating-point values should be quantized to 16 bits when writing
to the given stream or promoted back from 16-bit to full precision when reading from it.
```

<a id="sym-1867846"></a>

## openvdb::OPENVDB_VERSION_NAME::io::getGridBackgroundValuePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 239 · prototype

```
const void * openvdb::OPENVDB_VERSION_NAME::io::getGridBackgroundValuePtr(std::ios_base &)
```

Комментарий исходника

```
@brief Return a pointer to the background value of the grid
currently being read from or written to the given stream.
```

<a id="sym-1867847"></a>

## openvdb::OPENVDB_VERSION_NAME::io::setGridBackgroundValuePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 243 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::setGridBackgroundValuePtr(std::ios_base &,const void * background)
```

Комментарий исходника

```
@brief Specify (a pointer to) the background value of the grid
currently being read from or written to the given stream.
@note The pointer must remain valid until the entire grid has been read or written.
```

<a id="sym-1867848"></a>

## openvdb::OPENVDB_VERSION_NAME::io::getWriteGridStatsMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 247 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::io::getWriteGridStatsMetadata(std::ios_base &)
```

Комментарий исходника

```
@brief Return @c true if grid statistics (active voxel count and bounding box, etc.)
should be computed and stored as grid metadata when writing to the given stream.
```

<a id="sym-1867849"></a>

## openvdb::OPENVDB_VERSION_NAME::io::setWriteGridStatsMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 250 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::setWriteGridStatsMetadata(std::ios_base &,bool writeGridStats)
```

Комментарий исходника

```
@brief Specify whether to compute grid statistics (active voxel count and bounding box, etc.)
and store them as grid metadata when writing to the given stream.
```

<a id="sym-1867850"></a>

## openvdb::OPENVDB_VERSION_NAME::io::getMappedFilePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 255 · prototype

```
SharedPtr<MappedFile> openvdb::OPENVDB_VERSION_NAME::io::getMappedFilePtr(std::ios_base &)
```

Комментарий исходника

```
@brief Return a shared pointer to the memory-mapped file with which the given stream
is associated, or a null pointer if the stream is not associated with a memory-mapped file.
```

<a id="sym-1867851"></a>

## openvdb::OPENVDB_VERSION_NAME::io::setMappedFilePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 259 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::setMappedFilePtr(std::ios_base &,SharedPtr<MappedFile> &)
```

Комментарий исходника

```
@brief Associate the given stream with (a shared pointer to) a memory-mapped file.
@note The shared pointer object (not just the io::MappedFile object to which it points)
must remain valid until the file is closed.
```

<a id="sym-1867852"></a>

## openvdb::OPENVDB_VERSION_NAME::io::getStreamMetadataPtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 264 · prototype

```
SharedPtr<StreamMetadata> openvdb::OPENVDB_VERSION_NAME::io::getStreamMetadataPtr(std::ios_base &)
```

Комментарий исходника

```
@brief Return a shared pointer to an object that stores metadata (file format,
compression scheme, etc.) for use when reading from or writing to the given stream.
```

<a id="sym-1867853"></a>

## openvdb::OPENVDB_VERSION_NAME::io::setStreamMetadataPtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 272 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::io::setStreamMetadataPtr(std::ios_base &,SharedPtr<StreamMetadata> &,bool transfer=true)
```

Комментарий исходника

```
@brief Associate the given stream with (a shared pointer to) an object that stores
metadata (file format, compression scheme, etc.) for use when reading from
or writing to the stream.
@details If @a transfer is true, copy metadata from the object directly to the stream
(for backward compatibility with older versions of the library).
@note The shared pointer object (not just the io::StreamMetadata object to which it points)
must remain valid until the file is closed.
```

<a id="sym-1867854"></a>

## openvdb::OPENVDB_VERSION_NAME::io::clearStreamMetadataPtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/io/io.h, строка 276 · prototype

```
SharedPtr<StreamMetadata> openvdb::OPENVDB_VERSION_NAME::io::clearStreamMetadataPtr(std::ios_base &)
```

Комментарий исходника

```
@brief Dissociate the given stream from its metadata object (if it has one)
and return a shared pointer to the object.
```

<a id="sym-1867855"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 32 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867891)

Комментарий исходника

```
@brief The default constructor creates an invalid bounding box.
```

<a id="sym-1867856"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 35 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox(const Vec3T & xyzMin,const Vec3T & xyzMax)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867892)

Комментарий исходника

```
@brief Construct a bounding box that exactly encloses the given
minimum and maximum points.
```

<a id="sym-1867857"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 40 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox(const Vec3T & xyzMin,const Vec3T & xyzMax,bool sorted)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867893)

Комментарий исходника

```
@brief Construct a bounding box that exactly encloses the given
minimum and maximum points.
@details If @a sorted is false, sort the points by their
@e x, @e y and @e z components.
```

<a id="sym-1867858"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 44 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox(const Vec3T & xyzMin,const ElementType & length)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867894)

Комментарий исходника

```
@brief Contruct a cubical bounding box from a minimum coordinate
and an edge length.
@note Inclusive for integral <b>ElementType</b>s
```

<a id="sym-1867859"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 52 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox(const ElementType * xyz,bool sorted=true)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867895)

Комментарий исходника

```
@brief Construct a bounding box that exactly encloses two points,
whose coordinates are given by an array of six values,
<i>x<sub>1</sub></i>, <i>y<sub>1</sub></i>, <i>z<sub>1</sub></i>,
<i>x<sub>2</sub></i>, <i>y<sub>2</sub></i> and <i>z<sub>2</sub></i>.
@details If @a sorted is false, sort the points by their
@e x, @e y and @e z components.
```

<a id="sym-1867860"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 54 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox(const BBox &)
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1867861"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 55 · prototype

```
BBox & openvdb::OPENVDB_VERSION_NAME::math::BBox::operator =(const BBox &)
```

Явное объявление · строки 55–55

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1867862"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::sort

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 59 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::BBox::sort()
```

[Разбор связанной реализации](symbols-1868.md#sym-1867898)

Комментарий исходника

```
@brief Sort the mininum and maximum points of this bounding box
by their @e x, @e y and @e z components.
```

<a id="sym-1867863"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 62 · function

```
const Vec3T & openvdb::OPENVDB_VERSION_NAME::math::BBox::min() const
```

Границы Ctags · строки 62–62

```
62 Возвращает mMin
```

<a id="sym-1867864"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 64 · function

```
const Vec3T & openvdb::OPENVDB_VERSION_NAME::math::BBox::max() const
```

Границы Ctags · строки 64–64

```
64 Возвращает mMax
```

<a id="sym-1867865"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 66 · function

```
Vec3T & openvdb::OPENVDB_VERSION_NAME::math::BBox::min()
```

Границы Ctags · строки 66–66

```
66 Возвращает mMin
```

<a id="sym-1867866"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 68 · function

```
Vec3T & openvdb::OPENVDB_VERSION_NAME::math::BBox::max()
```

Границы Ctags · строки 68–68

```
68 Возвращает mMax
```

<a id="sym-1867867"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 71 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::BBox::operator ==(const BBox & rhs) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867897)

Комментарий исходника

```
@brief Return @c true if this bounding box is identical to the given bounding box.
```

<a id="sym-1867868"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 73 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::BBox::operator !=(const BBox & rhs) const
```

AST · строки 73–73

```
73 Возвращает !(*this == rhs)
```

<a id="sym-1867869"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 76 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::BBox::empty() const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867896)

Комментарий исходника

```
@brief Return @c true if this bounding box is empty, i.e., it has no (positive) volume.
```

<a id="sym-1867870"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::hasVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 78 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::BBox::hasVolume() const
```

AST · строки 78–78

```
78 Возвращает !this->empty()
```

<a id="sym-1867871"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 80 · function

```
openvdb::OPENVDB_VERSION_NAME::math::BBox::operator bool() const
```

Границы Ctags · строки 80–80

```
80 Возвращает !this->empty()
```

<a id="sym-1867872"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::isSorted

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 86 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::BBox::isSorted() const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867899)

Комментарий исходника

```
@brief Return @c true if all components of the minimum point are less than
or equal to the corresponding components of the maximum point.
@details This is equivalent to testing whether this bounding box has nonnegative volume.
@note For floating-point <b>ElementType</b>s a tolerance is used for this test.
```

<a id="sym-1867873"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::getCenter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 89 · prototype

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::BBox::getCenter() const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867900)

Комментарий исходника

```
@brief Return the center point of this bounding box.
```

<a id="sym-1867874"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::extents

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 93 · prototype

```
Vec3T openvdb::OPENVDB_VERSION_NAME::math::BBox::extents() const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867901)

Комментарий исходника

```
@brief Return the extents of this bounding box, i.e., the length along each axis.
@note Inclusive for integral <b>ElementType</b>s
```

<a id="sym-1867875"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::maxExtent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 95 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::math::BBox::maxExtent() const
```

Возвращает результат MaxIndex с аргументами mMax - mMin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает MaxIndex(mMax - mMin)
```

<a id="sym-1867876"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::minExtent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 97 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::math::BBox::minExtent() const
```

Возвращает результат MinIndex с аргументами mMax - mMin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает MinIndex(mMax - mMin)
```

<a id="sym-1867877"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::volume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 100 · function

```
ElementType openvdb::OPENVDB_VERSION_NAME::math::BBox::volume() const
```

AST · строки 100–100

```
100 Объявляет — Vec3T e = this->extents();
100 Возвращает e[0] * e[1] * e[2]
```

<a id="sym-1867878"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::isInside

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 103 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::BBox::isInside(const Vec3T & xyz) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867902)

Комментарий исходника

```
@brief Return @c true if the given point is inside this bounding box.
```

<a id="sym-1867879"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::isInside

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 105 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::BBox::isInside(const BBox &) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867903)

Комментарий исходника

```
@brief Return @c true if the given bounding box is inside this bounding box.
```

<a id="sym-1867880"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::hasOverlap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 107 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::BBox::hasOverlap(const BBox &) const
```

[Разбор связанной реализации](symbols-1868.md#sym-1867904)

Комментарий исходника

```
@brief Return @c true if the given bounding box overlaps with this bounding box.
```

<a id="sym-1867881"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::intersects

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 109 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::BBox::intersects(const BBox & other) const
```

Возвращает результат hasOverlap с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает hasOverlap(other)
```

<a id="sym-1867882"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::expand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 112 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::BBox::expand(ElementType padding)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867905)

Комментарий исходника

```
@brief Pad this bounding box.
```

<a id="sym-1867883"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::expand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 114 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::BBox::expand(const Vec3T & xyz)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867906)

Комментарий исходника

```
@brief Expand this bounding box to enclose the given point.
```

<a id="sym-1867884"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::expand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 116 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::BBox::expand(const BBox &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867907)

Комментарий исходника

```
@brief Union this bounding box with the given bounding box.
```

<a id="sym-1867885"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::expand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 120 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::BBox::expand(const Vec3T & xyzMin,const ElementType & length)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867908)

Комментарий исходника

```
@brief Union this bounding box with the cubical bounding box with
minimum point @a xyzMin and the given edge length.
@note Inclusive for integral <b>ElementType</b>s
```

<a id="sym-1867886"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::translate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 124 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::BBox::translate(const Vec3T & t)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867909)

Комментарий исходника

```
@brief Translate this bounding box by
(<i>t<sub>x</sub></i>, <i>t<sub>y</sub></i>, <i>t<sub>z</sub></i>).
```

<a id="sym-1867887"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::applyMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 128 · prototype

```
BBox openvdb::OPENVDB_VERSION_NAME::math::BBox::applyMap(const MapType & map) const
```

Комментарий исходника

```
@brief Apply a map to this bounding box.
```

<a id="sym-1867888"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::applyInverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 131 · prototype

```
BBox openvdb::OPENVDB_VERSION_NAME::math::BBox::applyInverseMap(const MapType & map) const
```

Комментарий исходника

```
@brief Apply the inverse of a map to this bounding box
```

<a id="sym-1867889"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 134 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::BBox::read(std::istream & is)
```

AST · строки 134–134

```
134 Вызывает mMin.read(is)
134 Вызывает mMax.read(is)
```

<a id="sym-1867890"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 136 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::BBox::write(std::ostream & os) const
```

AST · строки 136–136

```
136 Вызывает mMin.write(os)
136 Вызывает mMax.write(os)
```

<a id="sym-1867891"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 148 · function

```
openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox()
```

AST · строки 148–152

```
148 Инициализирует — : mMin( std::numeric_limits<ElementType>::max()), mMax(-std::numeric_limits<ElementType>::max())
151 Пустое тело функции.
```

<a id="sym-1867892"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 156 · function

```
openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox(const Vec3T & xyzMin,const Vec3T & xyzMax)
```

AST · строки 156–159

```
156 Инициализирует — : mMin(xyzMin), mMax(xyzMax)
158 Пустое тело функции.
```

<a id="sym-1867893"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 163 · function

```
openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox(const Vec3T & xyzMin,const Vec3T & xyzMax,bool sorted)
```

AST · строки 163–167

```
163 Инициализирует — : mMin(xyzMin), mMax(xyzMax)
166 Если (!sorted)
166   Вызывает this->sort()
```

<a id="sym-1867894"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 171 · function

```
openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox(const Vec3T & xyzMin,const ElementType & length)
```

AST · строки 171–179

```
171 Инициализирует — : mMin(xyzMin), mMax(xyzMin)
175 Объявляет — const ElementType size = std::is_integral<ElementType>::value ? length-1 : length;
176 Обновляет mMax[0] операцией += с size
177 Обновляет mMax[1] операцией += с size
178 Обновляет mMax[2] операцией += с size
```

<a id="sym-1867895"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 183 · function

```
openvdb::OPENVDB_VERSION_NAME::math::BBox::BBox(const ElementType * xyz,bool sorted)
```

AST · строки 183–188

```
183 Инициализирует — : mMin(xyz[0], xyz[1], xyz[2]), mMax(xyz[3], xyz[4], xyz[5])
187 Если (!sorted)
187   Вызывает this->sort()
```

<a id="sym-1867896"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 196 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::BBox::empty() const
```

AST · строки 196–203

```
198 Если (std::is_integral<ElementType>::value)
200   Возвращает (mMin[0] > mMax[0] || mMin[1] > mMax[1] || mMin[2] > mMax[2])
202 Возвращает mMin[0] >= mMax[0] || mMin[1] >= mMax[1] || mMin[2] >= mMax[2]
```

<a id="sym-1867897"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 208 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::BBox::operator ==(const BBox & rhs) const
```

AST · строки 208–215

```
210 Если (std::is_integral<ElementType>::value)
211   Возвращает mMin == rhs.min() && mMax == rhs.max()
212 Иначе
213   Возвращает math::isApproxEqual(mMin, rhs.min()) && math::isApproxEqual(mMax, rhs.max())
```

<a id="sym-1867898"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::sort

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 220 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::BBox::sort()
```

AST · строки 220–227

```
222 Объявляет — Vec3T tMin(mMin), tMax(mMax);
223 Цикл — for (int i = 0; i < 3; ++i)
224   Записывает в mMin[i] значение std::min(tMin[i], tMax[i])
225   Записывает в mMax[i] значение std::max(tMin[i], tMax[i])
```

<a id="sym-1867899"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::isSorted

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 232 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::BBox::isSorted() const
```

AST · строки 232–240

```
234 Если (std::is_integral<ElementType>::value)
235   Возвращает (mMin[0] <= mMax[0] && mMin[1] <= mMax[1] && mMin[2] <= mMax[2])
236 Иначе
237   Объявляет — ElementType t = math::Tolerance<ElementType>::value();
238   Возвращает (mMin[0] < (mMax[0] + t) && mMin[1] < (mMax[1] + t) && mMin[2] < (mMax[2] + t))
```

<a id="sym-1867900"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::getCenter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 245 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::BBox::getCenter() const
```

AST · строки 245–248

```
247 Возвращает (Vec3d(mMin.asPointer()) + Vec3d(mMax.asPointer())) * 0.5
```

<a id="sym-1867901"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::extents

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 253 · function

```
Vec3T openvdb::OPENVDB_VERSION_NAME::math::BBox::extents() const
```

AST · строки 253–260

```
255 Если (std::is_integral<ElementType>::value)
256   Возвращает (mMax - mMin) + Vec3T(1, 1, 1)
257 Иначе
258   Возвращает (mMax - mMin)
```

<a id="sym-1867902"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::isInside

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 267 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::BBox::isInside(const Vec3T & xyz) const
```

AST · строки 267–279

```
269 Если (std::is_integral<ElementType>::value)
270   Возвращает xyz[0] >= mMin[0] && xyz[0] <= mMax[0] && xyz[1] >= mMin[1] && xyz[1] <= mMax[1] && xyz[2] >= mMin[2] && xyz[2] <= mMax[2]
273 Иначе
274   Объявляет — ElementType t = math::Tolerance<ElementType>::value();
275   Возвращает xyz[0] > (mMin[0]-t) && xyz[0] < (mMax[0]+t) && xyz[1] > (mMin[1]-t) && xyz[1] < (mMax[1]+t) && xyz[2] > (mMin[2]-t) && xyz[2] < (mMax[2]+t)
```

<a id="sym-1867903"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::isInside

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 284 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::BBox::isInside(const BBox & b) const
```

AST · строки 284–296

```
286 Если (std::is_integral<ElementType>::value)
287   Возвращает b.min()[0] >= mMin[0] && b.max()[0] <= mMax[0] && b.min()[1] >= mMin[1] && b.max()[1] <= mMax[1] && b.min()[2] >= mMin[2] && b.max()[2] <= mMax[2]
290 Иначе
291   Объявляет — ElementType t = math::Tolerance<ElementType>::value();
292   Возвращает (b.min()[0]-t) > mMin[0] && (b.max()[0]+t) < mMax[0] && (b.min()[1]-t) > mMin[1] && (b.max()[1]+t) < mMax[1] && (b.min()[2]-t) > mMin[2] && (b.max()[2]+t) < mMax[2]
```

<a id="sym-1867904"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::hasOverlap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 301 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::BBox::hasOverlap(const BBox & b) const
```

AST · строки 301–313

```
303 Если (std::is_integral<ElementType>::value)
304   Возвращает mMax[0] >= b.min()[0] && mMin[0] <= b.max()[0] && mMax[1] >= b.min()[1] && mMin[1] <= b.max()[1] && mMax[2] >= b.min()[2] && mMin[2] <= b.max()[2]
307 Иначе
308   Объявляет — ElementType t = math::Tolerance<ElementType>::value();
309   Возвращает mMax[0] > (b.min()[0]-t) && mMin[0] < (b.max()[0]+t) && mMax[1] > (b.min()[1]-t) && mMin[1] < (b.max()[1]+t) && mMax[2] > (b.min()[2]-t) && mMin[2] < (b.max()[2]+t)
```

<a id="sym-1867905"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::expand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 321 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::BBox::expand(ElementType dx)
```

AST · строки 321–328

```
323 Записывает в dx значение std::abs(dx)
324 Цикл — for (int i = 0; i < 3; ++i)
325   Обновляет mMin[i] операцией -= с dx
326   Обновляет mMax[i] операцией += с dx
```

<a id="sym-1867906"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::expand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 333 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::BBox::expand(const Vec3T & xyz)
```

AST · строки 333–339

```
335 Цикл — for (int i = 0; i < 3; ++i)
336   Записывает в mMin[i] значение std::min(mMin[i], xyz[i])
337   Записывает в mMax[i] значение std::max(mMax[i], xyz[i])
```

<a id="sym-1867907"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::expand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 344 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::BBox::expand(const BBox & b)
```

AST · строки 344–350

```
346 Цикл — for (int i = 0; i < 3; ++i)
347   Записывает в mMin[i] значение std::min(mMin[i], b.min()[i])
348   Записывает в mMax[i] значение std::max(mMax[i], b.max()[i])
```

<a id="sym-1867908"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::expand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 354 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::BBox::expand(const Vec3T & xyzMin,const ElementType & length)
```

AST · строки 354–361

```
356 Объявляет — const ElementType size = std::is_integral<ElementType>::value ? length-1 : length;
357 Цикл — for (int i = 0; i < 3; ++i)
358   Записывает в mMin[i] значение std::min(mMin[i], xyzMin[i])
359   Записывает в mMax[i] значение std::max(mMax[i], xyzMin[i] + size)
```

<a id="sym-1867909"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::translate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 366 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::BBox::translate(const Vec3T & dx)
```

AST · строки 366–370

```
368 Обновляет mMin операцией += с dx
369 Обновляет mMax операцией += с dx
```

<a id="sym-1867910"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::applyMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 375 · function

```
BBox<Vec3T> openvdb::OPENVDB_VERSION_NAME::math::BBox::applyMap(const MapType & map) const
```

AST · строки 375–388

```
377 Операция — using Vec3R = Vec3<double>;
378 Объявляет — BBox<Vec3T> bbox;
379 Вызывает bbox.expand(map.applyMap(Vec3R(mMin[0], mMin[1], mMin[2])))
380 Вызывает bbox.expand(map.applyMap(Vec3R(mMin[0], mMin[1], mMax[2])))
381 Вызывает bbox.expand(map.applyMap(Vec3R(mMin[0], mMax[1], mMin[2])))
382 Вызывает bbox.expand(map.applyMap(Vec3R(mMax[0], mMin[1], mMin[2])))
383 Вызывает bbox.expand(map.applyMap(Vec3R(mMax[0], mMax[1], mMin[2])))
384 Вызывает bbox.expand(map.applyMap(Vec3R(mMax[0], mMin[1], mMax[2])))
385 Вызывает bbox.expand(map.applyMap(Vec3R(mMin[0], mMax[1], mMax[2])))
386 Вызывает bbox.expand(map.applyMap(Vec3R(mMax[0], mMax[1], mMax[2])))
387 Возвращает bbox
```

<a id="sym-1867911"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BBox::applyInverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 393 · function

```
BBox<Vec3T> openvdb::OPENVDB_VERSION_NAME::math::BBox::applyInverseMap(const MapType & map) const
```

AST · строки 393–406

```
395 Операция — using Vec3R = Vec3<double>;
396 Объявляет — BBox<Vec3T> bbox;
397 Вызывает bbox.expand(map.applyInverseMap(Vec3R(mMin[0], mMin[1], mMin[2])))
398 Вызывает bbox.expand(map.applyInverseMap(Vec3R(mMin[0], mMin[1], mMax[2])))
399 Вызывает bbox.expand(map.applyInverseMap(Vec3R(mMin[0], mMax[1], mMin[2])))
400 Вызывает bbox.expand(map.applyInverseMap(Vec3R(mMax[0], mMin[1], mMin[2])))
401 Вызывает bbox.expand(map.applyInverseMap(Vec3R(mMax[0], mMax[1], mMin[2])))
402 Вызывает bbox.expand(map.applyInverseMap(Vec3R(mMax[0], mMin[1], mMax[2])))
403 Вызывает bbox.expand(map.applyInverseMap(Vec3R(mMin[0], mMax[1], mMax[2])))
404 Вызывает bbox.expand(map.applyInverseMap(Vec3R(mMax[0], mMax[1], mMax[2])))
405 Возвращает bbox
```

<a id="sym-1867912"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/BBox.h, строка 413 · function

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::math::operator <<(std::ostream & os,const BBox<Vec3T> & b)
```

AST · строки 413–417

```
415 Операция — os << b.min() << " -> " << b.max()
416 Возвращает os
```

<a id="sym-1867913"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::terminationDefaults

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 57 · function

```
State openvdb::OPENVDB_VERSION_NAME::math::pcg::terminationDefaults()
```

AST · строки 57–65

```
59 Объявляет — State s;
60 Записывает в s.success значение false
61 Записывает в s.iterations значение 50
62 Записывает в s.relativeError значение 1.0e-6
63 Записывает в s.absoluteError значение std::numeric_limits<ValueType>::epsilon() * 100.0
64 Возвращает s
```

<a id="sym-1867914"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::solve

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 92 · prototype

```
State openvdb::OPENVDB_VERSION_NAME::math::pcg::solve(const PositiveDefMatrix & A,const Vector<typename PositiveDefMatrix::ValueType> & b,Vector<typename PositiveDefMatrix::ValueType> & x,Preconditioner<typename PositiveDefMatrix::ValueType> & preconditioner,const State & termination=terminationDefaults<typename PositiveDefMatrix::ValueType> ())
```

[Разбор связанной реализации](symbols-1869.md#sym-1868082)

<a id="sym-1867915"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::solve

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 124 · prototype

```
State openvdb::OPENVDB_VERSION_NAME::math::pcg::solve(const PositiveDefMatrix & A,const Vector<typename PositiveDefMatrix::ValueType> & b,Vector<typename PositiveDefMatrix::ValueType> & x,Preconditioner<typename PositiveDefMatrix::ValueType> & preconditioner,Interrupter & interrupter,const State & termination=terminationDefaults<typename PositiveDefMatrix::ValueType> ())
```

[Разбор связанной реализации](symbols-1869.md#sym-1868083)

<a id="sym-1867916"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::Vector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 145 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::Vector()
```

AST · строки 145–145

```
145 Инициализирует — : mData(nullptr), mSize(0)
145 Пустое тело функции.
```

<a id="sym-1867917"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::Vector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 147 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::Vector(SizeType n)
```

AST · строки 147–147

```
147 Инициализирует — : mData(new T[n]), mSize(n)
147 Пустое тело функции.
```

<a id="sym-1867918"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::Vector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 149 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::Vector(SizeType n,const ValueType & val)
```

AST · строки 149–149

```
149 Инициализирует — : mData(new T[n]), mSize(n)
149 Вызывает this->fill(val)
```

<a id="sym-1867919"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::~Vector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 151 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::~Vector()
```

AST · строки 151–151

```
151 Записывает в mSize значение 0
151 Операция — delete[] mData
151 Записывает в mData значение nullptr
```

<a id="sym-1867920"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::Vector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 154 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::Vector(const Vector &)
```

[Разбор связанной реализации](symbols-1868.md#sym-1867999)

Комментарий исходника

```
Deep copy the given vector.
```

<a id="sym-1867921"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 156 · prototype

```
Vector & openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::operator =(const Vector &)
```

Комментарий исходника

```
Deep copy the given vector.
```

<a id="sym-1867922"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 159 · function

```
SizeType openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::size() const
```

AST · строки 159–159

```
159 Возвращает mSize
```

<a id="sym-1867923"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 161 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::empty() const
```

AST · строки 161–161

```
161 Возвращает (mSize == 0)
```

<a id="sym-1867924"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::resize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 165 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::resize(SizeType n)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868001)

Комментарий исходника

```
@brief Reset this vector to have @a n elements, with uninitialized values.
@warning All of this vector's existing values will be lost.
```

<a id="sym-1867925"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::swap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 168 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::swap(Vector & other)
```

AST · строки 168–168

```
168 Вызывает std::swap(mData, other.mData)
168 Вызывает std::swap(mSize, other.mSize)
```

<a id="sym-1867926"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 171 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::fill(const ValueType & value)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868002)

Комментарий исходника

```
Set all elements of this vector to @a value.
```

<a id="sym-1867927"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::scale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 175 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::scale(const Scalar & s)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868005)

Комментарий исходника

```
@{
@brief Multiply each element of this vector by @a s.
```

<a id="sym-1867928"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::operator *=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 176 · function

```
Vector & openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::operator *=(const Scalar & s)
```

Границы Ctags · строки 176–176

```
176 Вызывает this->scale(s)
176 Возвращает *this
```

<a id="sym-1867929"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::dot

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 180 · prototype

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::dot(const Vector &) const
```

Комментарий исходника

```
Return the dot product of this vector with the given vector, which must be the same size.
```

<a id="sym-1867930"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::infNorm

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 183 · prototype

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::infNorm() const
```

Комментарий исходника

```
Return the infinity norm of this vector.
```

<a id="sym-1867931"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::l2Norm

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 185 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::l2Norm() const
```

AST · строки 185–185

```
185 Возвращает Sqrt(this->dot(*this))
```

<a id="sym-1867932"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::isFinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 188 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::isFinite() const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868015)

Комментарий исходника

```
Return @c true if every element of this vector has a finite value.
```

<a id="sym-1867933"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::eq

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 193 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::eq(const Vector<OtherValueType> & other,ValueType eps=Tolerance<ValueType>::value ()) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868019)

Комментарий исходника

```
@brief Return @c true if this vector is equivalent to the given vector
to within the specified tolerance.
```

<a id="sym-1867934"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 197 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::str() const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868021)

Комментарий исходника

```
Return a string representation of this vector.
```

<a id="sym-1867935"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::at

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 201 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::at(SizeType i)
```

Возвращает результат индексирования mData значением i. Проверка допустимости индекса внутри оператора [] зависит от типа mData.

Границы Ctags · строки 201–201

```
201 Возвращает mData[i]
```

<a id="sym-1867936"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::at

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 202 · function

```
const T & openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::at(SizeType i) const
```

Возвращает результат индексирования mData значением i. Проверка допустимости индекса внутри оператора [] зависит от типа mData.

Границы Ctags · строки 202–202

```
202 Возвращает mData[i]
```

<a id="sym-1867937"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 203 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::operator [](SizeType i)
```

Возвращает результат this->at с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 203–203

```
203 Возвращает this->at(i)
```

<a id="sym-1867938"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 204 · function

```
const T & openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::operator [](SizeType i) const
```

Возвращает результат this->at с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 204–204

```
204 Возвращает this->at(i)
```

<a id="sym-1867939"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::data

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 209 · function

```
T * openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::data()
```

AST · строки 209–209

```
209 Возвращает mData
```

<a id="sym-1867940"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::data

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 210 · function

```
const T * openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::data() const
```

AST · строки 210–210

```
210 Возвращает mData
```

<a id="sym-1867941"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::constData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 211 · function

```
const T * openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::constData() const
```

AST · строки 211–211

```
211 Возвращает mData
```

<a id="sym-1867942"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::SparseStencilMatrix

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 251 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::SparseStencilMatrix(SizeType n)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868022)

Комментарий исходника

```
Construct an @a n x @a n matrix with at most @a STENCIL_SIZE nonzero elements per row.
```

<a id="sym-1867943"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::SparseStencilMatrix

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 254 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::SparseStencilMatrix(const SparseStencilMatrix &)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868025)

Комментарий исходника

```
Deep copy the given matrix.
```

<a id="sym-1867944"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::numRows

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 258 · function

```
SizeType openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::numRows() const
```

AST · строки 258–258

```
258 Возвращает mNumRows
```

<a id="sym-1867945"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 259 · function

```
SizeType openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::size() const
```

AST · строки 259–259

```
259 Возвращает mNumRows
```

<a id="sym-1867946"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 265 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::setValue(SizeType row,SizeType col,const ValueType &)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868026)

Комментарий исходника

```
@brief Set the value at the given coordinates.
@warning It is not safe to set values in the same row simultaneously
from multiple threads.
```

<a id="sym-1867947"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 271 · prototype

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::getValue(SizeType row,SizeType col) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868027)

Комментарий исходника

```
@{
@brief Return the value at the given coordinates.
@warning It is not safe to get values from a row while another thread
is setting values in that row.
```

<a id="sym-1867948"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 272 · prototype

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::operator ()(SizeType row,SizeType col) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868028)

<a id="sym-1867949"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::getConstRow

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 276 · prototype

```
ConstRow openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::getConstRow(SizeType row) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868046)

Комментарий исходника

```
Return a read-only view onto the given row of this matrix.
```

<a id="sym-1867950"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::getRowEditor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 279 · prototype

```
RowEditor openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::getRowEditor(SizeType row)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868045)

Комментарий исходника

```
Return a read/write view onto the given row of this matrix.
```

<a id="sym-1867951"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::scale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 283 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::scale(const Scalar & s)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868031)

Комментарий исходника

```
@{
@brief Multiply all elements in the matrix by @a s;
```

<a id="sym-1867952"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::operator *=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 285 · function

```
SparseStencilMatrix & openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::operator *=(const Scalar & s)
```

Границы Ctags · строки 285–285

```
285 Вызывает this->scale(s)
285 Возвращает *this
```

<a id="sym-1867953"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::vectorMultiply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 292 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::vectorMultiply(const Vector<VecValueType> & inVec,Vector<VecValueType> & resultVec) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868034)

Комментарий исходника

```
@brief Multiply this matrix by @a inVec and return the result in @a resultVec.
@throw ArithmeticError if either @a inVec or @a resultVec is not of size @e N,
where @e N x @e N is the size of this matrix.
```

<a id="sym-1867954"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::vectorMultiply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 299 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::vectorMultiply(const VecValueType * inVec,VecValueType * resultVec) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868035)

Комментарий исходника

```
@brief Multiply this matrix by the vector represented by the array @a inVec
and return the result in @a resultVec.
@warning Both @a inVec and @a resultVec must have at least @e N elements,
where @e N x @e N is the size of this matrix.
```

<a id="sym-1867955"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::eq

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 304 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::eq(const SparseStencilMatrix<OtherValueType,STENCIL_SIZE> & other,ValueType eps=Tolerance<ValueType>::value ()) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868038)

Комментарий исходника

```
@brief Return @c true if this matrix is equivalent to the given matrix
to within the specified tolerance.
```

<a id="sym-1867956"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::isFinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 308 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::isFinite() const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868042)

Комментарий исходника

```
Return @c true if every element of this matrix has a finite value.
```

<a id="sym-1867957"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 311 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::str() const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868044)

Комментарий исходника

```
Return a string representation of this matrix.
```

<a id="sym-1867958"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowData::RowData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 315 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowData::RowData(ValueType * v,SizeType * c,SizeType & s)
```

AST · строки 315–315

```
315 Инициализирует — : mVals(v), mCols(c), mSize(s)
315 Пустое тело функции.
```

<a id="sym-1867959"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstRowData::ConstRowData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 320 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstRowData::ConstRowData(const ValueType * v,const SizeType * c,const SizeType & s)
```

AST · строки 320–321

```
320 Инициализирует — : mVals(v), mCols(c), mSize(s)
321 Пустое тело функции.
```

<a id="sym-1867960"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::capacity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 332 · function

```
SizeType openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::capacity()
```

AST · строки 332–332

```
332 Возвращает STENCIL_SIZE
```

<a id="sym-1867961"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::RowBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 334 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::RowBase(const DataType & data)
```

AST · строки 334–334

```
334 Инициализирует — : mData(data)
334 Пустое тело функции.
```

<a id="sym-1867962"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 336 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::empty() const
```

AST · строки 336–336

```
336 Возвращает (mData.mSize == 0)
```

<a id="sym-1867963"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 337 · function

```
const SizeType & openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::size() const
```

Границы Ctags · строки 337–337

```
337 Возвращает mData.mSize
```

<a id="sym-1867964"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 339 · prototype

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::getValue(SizeType columnIdx,bool & active) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868048)

<a id="sym-1867965"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 340 · prototype

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::getValue(SizeType columnIdx) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868049)

<a id="sym-1867966"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::cbegin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 343 · prototype

```
ConstValueIter openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::cbegin() const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868050)

Комментарий исходника

```
Return an iterator over the stored values in this row.
```

<a id="sym-1867967"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::eq

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 348 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::eq(const RowBase<OtherDataType> & other,ValueType eps=Tolerance<ValueType>::value ()) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868051)

Комментарий исходника

```
@brief Return @c true if this row is equivalent to the given row
to within the specified tolerance.
```

<a id="sym-1867968"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::dot

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 355 · prototype

```
VecValueType openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::dot(const VecValueType * inVec,SizeType vecSize) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868052)

Комментарий исходника

```
@brief Return the dot product of this row with the first
@a vecSize elements of @a inVec.
@warning @a inVec must have at least @a vecSize elements.
```

<a id="sym-1867969"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::dot

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 359 · prototype

```
VecValueType openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::dot(const Vector<VecValueType> & inVec) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868053)

Комментарий исходника

```
Return the dot product of this row with the given vector.
```

<a id="sym-1867970"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 362 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::str() const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868054)

Комментарий исходника

```
Return a string representation of this row.
```

<a id="sym-1867971"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::value

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 367 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::value(SizeType i) const
```

Возвращает результат индексирования mData.mVals значением i. Проверка допустимости индекса внутри оператора [] зависит от типа mData.mVals.

Границы Ctags · строки 367–367

```
367 Возвращает mData.mVals[i]
```

<a id="sym-1867972"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::column

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 368 · function

```
SizeType openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::column(SizeType i) const
```

Возвращает результат индексирования mData.mCols значением i. Проверка допустимости индекса внутри оператора [] зависит от типа mData.mCols.

AST · строки 368–368

```
368 Возвращает mData.mCols[i]
```

<a id="sym-1867973"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::find

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 374 · prototype

```
SizeType openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::find(SizeType columnIdx) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868047)

Комментарий исходника

```
@brief Return the array index of the first column index that is
equal to <i>or greater than</i> the given column index.
@note If @a columnIdx is larger than any existing column index,
the return value will point beyond the end of the array.
```

<a id="sym-1867974"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstValueIter::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 386 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstValueIter::operator *() const
```

Границы Ctags · строки 386–390

```
388 Если (mData.mSize == 0)
388   Возвращает SparseStencilMatrix::sZeroValue
389 Возвращает mData.mVals[mCursor]
```

<a id="sym-1867975"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstValueIter::column

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 392 · function

```
SizeType openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstValueIter::column() const
```

Возвращает результат индексирования mData.mCols значением mCursor. Проверка допустимости индекса внутри оператора [] зависит от типа mData.mCols.

AST · строки 392–392

```
392 Возвращает mData.mCols[mCursor]
```

<a id="sym-1867976"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstValueIter::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 394 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstValueIter::increment()
```

AST · строки 394–394

```
394 Операция — mCursor++
```

<a id="sym-1867977"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstValueIter::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 395 · function

```
ConstValueIter & openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstValueIter::operator ++()
```

Границы Ctags · строки 395–395

```
395 Вызывает increment()
395 Возвращает *this
```

<a id="sym-1867978"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstValueIter::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 396 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstValueIter::operator bool() const
```

Границы Ctags · строки 396–396

```
396 Возвращает (mCursor < mData.mSize)
```

<a id="sym-1867979"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstValueIter::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 398 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstValueIter::reset()
```

Выполняет присваивание mCursor из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 398–398

```
398 Записывает в mCursor значение 0
```

<a id="sym-1867980"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstValueIter::ConstValueIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 402 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstValueIter::ConstValueIter(const RowData & d)
```

AST · строки 402–402

```
402 Инициализирует — : mData(d.mVals, d.mCols, d.mSize), mCursor(0)
402 Пустое тело функции.
```

<a id="sym-1867981"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstValueIter::ConstValueIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 403 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstValueIter::ConstValueIter(const ConstRowData & d)
```

AST · строки 403–403

```
403 Инициализирует — : mData(d), mCursor(0)
403 Пустое тело функции.
```

<a id="sym-1867982"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstRow::ConstRow

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 414 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstRow::ConstRow(const ValueType * valueHead,const SizeType * columnHead,const SizeType & rowSize)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868055)

<a id="sym-1867983"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowEditor::RowEditor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 422 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowEditor::RowEditor(ValueType * valueHead,SizeType * columnHead,SizeType & rowSize,SizeType colSize)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868056)

<a id="sym-1867984"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowEditor::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 425 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowEditor::clear()
```

[Разбор связанной реализации](symbols-1869.md#sym-1868057)

Комментарий исходника

```
Set the number of entries in this row to zero.
```

<a id="sym-1867985"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowEditor::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 429 · prototype

```
SizeType openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowEditor::setValue(SizeType column,const ValueType & value)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868058)

Комментарий исходника

```
@brief Set the value of the entry in the specified column.
@return the current number of entries stored in this row.
```

<a id="sym-1867986"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowEditor::scale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 433 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowEditor::scale(const Scalar &)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868059)

Комментарий исходника

```
@{
@brief Scale all of the entries in this row.
```

<a id="sym-1867987"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowEditor::operator *=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 435 · function

```
RowEditor & openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowEditor::operator *=(const Scalar & s)
```

Границы Ctags · строки 435–435

```
435 Вызывает this->scale(s)
435 Возвращает *this
```

<a id="sym-1867988"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Preconditioner::Preconditioner

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 470 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::Preconditioner::Preconditioner(const SparseStencilMatrix<T,STENCIL_SIZE> &)
```

AST · строки 470–470

```
470 Пустое тело функции.
```

<a id="sym-1867989"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Preconditioner::~Preconditioner

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 471 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::Preconditioner::~Preconditioner()
```

Явное объявление · строки 471–471

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1867990"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Preconditioner::isValid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 473 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::pcg::Preconditioner::isValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 473–473

```
473 Возвращает true
```

<a id="sym-1867991"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Preconditioner::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 479 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::Preconditioner::apply(const Vector<T> & r,Vector<T> & z)
```

Явное объявление · строки 479–479

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1867992"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::internal::CopyOp::CopyOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 492 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::internal::CopyOp::CopyOp(const T * from_,T * to_)
```

AST · строки 492–492

```
492 Инициализирует — : from(from_), to(to_)
492 Пустое тело функции.
```

<a id="sym-1867993"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::internal::CopyOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 494 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::internal::CopyOp::operator ()(const SizeRange & range) const
```

AST · строки 494–496

```
495 Цикл — for (SizeType n = range.begin(), N = range.end(); n < N; ++n)
495   Записывает в to[n] значение from[n]
```

<a id="sym-1867994"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::internal::FillOp::FillOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 507 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::internal::FillOp::FillOp(T * data_,const T & val_)
```

AST · строки 507–507

```
507 Инициализирует — : data(data_), val(val_)
507 Пустое тело функции.
```

<a id="sym-1867995"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::internal::FillOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 509 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::internal::FillOp::operator ()(const SizeRange & range) const
```

AST · строки 509–511

```
510 Цикл — for (SizeType n = range.begin(), N = range.end(); n < N; ++n)
510   Записывает в data[n] значение val
```

<a id="sym-1867996"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::internal::LinearOp::LinearOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 522 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::internal::LinearOp::LinearOp(const T & a_,const T * x_,const T * y_,T * out_)
```

AST · строки 522–522

```
522 Инициализирует — : a(a_), x(x_), y(y_), out(out_)
522 Пустое тело функции.
```

<a id="sym-1867997"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::internal::LinearOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 524 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::internal::LinearOp::operator ()(const SizeRange & range) const
```

AST · строки 524–532

```
525 Если (isExactlyEqual(a, T(1)))
526   Цикл — for (SizeType n = range.begin(), N = range.end(); n < N; ++n)
526     Записывает в out[n] значение x[n] + y[n]
527 Иначе
527   Если (isExactlyEqual(a, T(-1)))
528     Цикл — for (SizeType n = range.begin(), N = range.end(); n < N; ++n)
528       Записывает в out[n] значение -x[n] + y[n]
529   Иначе
530     Цикл — for (SizeType n = range.begin(), N = range.end(); n < N; ++n)
530       Записывает в out[n] значение a * x[n] + y[n]
```

<a id="sym-1867998"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 545 · function

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::math::pcg::operator <<(std::ostream & os,const State & state)
```

AST · строки 545–551

```
547 Операция — os << (state.success ? "succeeded with " : "") << "rel. err. " << state.relativeError << ", abs. err. " << state.absoluteError << " after " << state.iterations << " iteration" << (state.iterations == 1 ? "" : "s")
550 Возвращает os
```

<a id="sym-1867999"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::Vector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 559 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::Vector(const Vector & other)
```

AST · строки 559–563

```
559 Инициализирует — : mData(new T[other.mSize]), mSize(other.mSize)
561 Вызывает tbb::parallel_for(SizeRange(0, mSize), internal::CopyOp<T>(/*from=*/other.mData, /*to=*/mData))
```

<a id="sym-1868000"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 568 · function

```
Vector<T> & openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::operator =(const Vector<T> & other)
```

Границы Ctags · строки 568–583

```
572 Если (mSize != other.mSize)
573   Записывает в mSize значение other.mSize
574   Операция — delete[] mData
575   Записывает в mData значение new T[mSize]
579 Вызывает tbb::parallel_for(SizeRange(0, mSize), internal::CopyOp<T>(/*from=*/other.mData, /*to=*/mData))
582 Возвращает *this
```

