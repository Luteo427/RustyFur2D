# Записи 1875001–1876000

[По модулям](README.md) · [Предыдущий том](symbols-1875.md) · [Следующий том](symbols-1877.md)

<a id="sym-1875001"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::operator ->

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 119 · function

```
LeafType * openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::operator ->() const
```

AST с фрагментами · строки 119–119

```
119 Возвращает &(this->operator*())
```

<a id="sym-1875002"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::buffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 122 · function

```
BufferType & openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::buffer(size_t bufferIdx)
```

Возвращает результат mRange.mLeafManager.getBuffer с аргументами mPos, bufferIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 122–125

```
124 Возвращает mRange.mLeafManager.getBuffer(mPos, bufferIdx)
```

<a id="sym-1875003"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::pos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 127 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::pos() const
```

AST · строки 127–127

```
127 Возвращает mPos
```

<a id="sym-1875004"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::isValid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 129 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::isValid() const
```

AST · строки 129–129

```
129 Возвращает mPos>=mRange.mBegin && mPos<=mRange.mEnd
```

<a id="sym-1875005"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 131 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::test() const
```

Результат определяет оператор < для левого операнда mPos и правого операнда mRange.mEnd.

AST · строки 131–131

```
131 Возвращает mPos < mRange.mEnd
```

<a id="sym-1875006"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 133 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::operator bool() const
```

Возвращает результат this->test без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 133–133

```
133 Возвращает this->test()
```

<a id="sym-1875007"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 135 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::empty() const
```

AST · строки 135–135

```
135 Возвращает !this->test()
```

<a id="sym-1875008"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 136 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::operator !=(const Iterator & other) const
```

AST · строки 136–139

```
138 Возвращает (mPos != other.mPos) || (&mRange != &other.mRange)
```

<a id="sym-1875009"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 140 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::operator ==(const Iterator & other) const
```

AST · строки 140–140

```
140 Возвращает !(*this != other)
```

<a id="sym-1875010"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::leafRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 141 · function

```
const LeafRange & openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::leafRange() const
```

Границы Ctags · строки 141–141

```
141 Возвращает mRange
```

<a id="sym-1875011"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::LeafRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 148 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::LeafRange(size_t begin,size_t end,const LeafManager & leafManager,size_t grainSize=1)
```

AST · строки 148–154

```
149 Инициализирует — : mEnd(end) , mBegin(begin) , mGrainSize(grainSize) , mLeafManager(leafManager)
153 Пустое тело функции.
```

<a id="sym-1875012"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 156 · function

```
Iterator openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::begin() const
```

Возвращает результат Iterator с аргументами *this, mBegin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает Iterator(*this, mBegin)
```

<a id="sym-1875013"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::end

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 158 · function

```
Iterator openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::end() const
```

Возвращает результат Iterator с аргументами *this, mEnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает Iterator(*this, mEnd)
```

<a id="sym-1875014"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 160 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::size() const
```

AST · строки 160–160

```
160 Возвращает mEnd - mBegin
```

<a id="sym-1875015"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::grainsize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 162 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::grainsize() const
```

AST · строки 162–162

```
162 Возвращает mGrainSize
```

<a id="sym-1875016"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::leafManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 164 · function

```
const LeafManager & openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::leafManager() const
```

Границы Ctags · строки 164–164

```
164 Возвращает mLeafManager
```

<a id="sym-1875017"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 166 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::empty() const
```

AST · строки 166–166

```
166 Возвращает !(mBegin < mEnd)
```

<a id="sym-1875018"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::is_divisible

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 168 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::is_divisible() const
```

AST · строки 168–168

```
168 Возвращает mGrainSize < this->size()
```

<a id="sym-1875019"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::LeafRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 170 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::LeafRange(LeafRange & r,tbb::split)
```

AST · строки 170–176

```
171 Инициализирует — : mEnd(r.mEnd) , mBegin(doSplit(r)) , mGrainSize(r.mGrainSize) , mLeafManager(r.mLeafManager)
175 Пустое тело функции.
```

<a id="sym-1875020"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::doSplit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 182 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::doSplit(LeafRange & r)
```

AST · строки 182–188

```
184 Вызывает OPENVDB_ASSERT(r.is_divisible())
185 Объявляет — size_t middle = r.mBegin + (r.mEnd - r.mBegin) / 2u;
186 Записывает в r.mEnd значение middle
187 Возвращает middle
```

<a id="sym-1875021"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 193 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafManager(TreeType & tree,size_t auxBuffersPerLeaf=0,bool serial=false)
```

AST · строки 193–200

```
194 Инициализирует — : mTree(&tree) , mLeafCount(0) , mAuxBufferCount(0) , mAuxBuffersPerLeaf(auxBuffersPerLeaf)
199 Вызывает this->rebuild(serial)
```

<a id="sym-1875022"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 205 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafManager(TreeType & tree,LeafType ** begin,LeafType ** end,size_t auxBuffersPerLeaf=0,bool serial=false)
```

AST · строки 205–218

```
207 Инициализирует — : mTree(&tree) , mLeafCount(end-begin) , mAuxBufferCount(0) , mAuxBuffersPerLeaf(auxBuffersPerLeaf) , mLeafPtrs(new LeafType*[mLeafCount]) , mLeafs(mLeafPtrs.get())
214 Объявляет — size_t n = mLeafCount;
215 Объявляет — LeafType **target = mLeafs, **source = begin;
216 Цикл с условием — while (n--)
216   Записывает в *target++ значение *source++
217 Если (auxBuffersPerLeaf)
217   Вызывает this->initAuxBuffers(serial)
```

<a id="sym-1875023"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 223 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafManager(const LeafManager & other)
```

AST · строки 223–232

```
224 Инициализирует — : mTree(other.mTree) , mLeafCount(other.mLeafCount) , mAuxBufferCount(other.mAuxBufferCount) , mAuxBuffersPerLeaf(other.mAuxBuffersPerLeaf) , mLeafs(other.mLeafs) , mAuxBuffers(other.mAuxBuffers) , mTask(other.mTask)
231 Пустое тело функции.
```

<a id="sym-1875024"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::rebuild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 239 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::rebuild(bool serial=false)
```

AST · строки 239–243

```
241 Вызывает this->initLeafArray(serial)
242 Вызывает this->initAuxBuffers(serial)
```

<a id="sym-1875025"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::rebuild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 246 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::rebuild(size_t auxBuffersPerLeaf,bool serial=false)
```

AST · строки 246–250

```
248 Записывает в mAuxBuffersPerLeaf значение auxBuffersPerLeaf
249 Вызывает this->rebuild(serial)
```

<a id="sym-1875026"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::rebuild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 251 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::rebuild(TreeType & tree,bool serial=false)
```

AST · строки 251–255

```
253 Записывает в mTree значение &tree
254 Вызывает this->rebuild(serial)
```

<a id="sym-1875027"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::rebuild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 256 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::rebuild(TreeType & tree,size_t auxBuffersPerLeaf,bool serial=false)
```

AST · строки 256–261

```
258 Записывает в mTree значение &tree
259 Записывает в mAuxBuffersPerLeaf значение auxBuffersPerLeaf
260 Вызывает this->rebuild(serial)
```

<a id="sym-1875028"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::rebuildAuxBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 267 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::rebuildAuxBuffers(size_t auxBuffersPerLeaf,bool serial=false)
```

AST · строки 267–271

```
269 Записывает в mAuxBuffersPerLeaf значение auxBuffersPerLeaf
270 Вызывает this->initAuxBuffers(serial)
```

<a id="sym-1875029"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::removeAuxBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 273 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::removeAuxBuffers()
```

Передаёт управление this->rebuildAuxBuffers с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 273–273

```
273 Вызывает this->rebuildAuxBuffers(0)
```

<a id="sym-1875030"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::rebuildLeafArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 276 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::rebuildLeafArray(bool serial=false)
```

AST · строки 276–280

```
278 Вызывает this->removeAuxBuffers()
279 Вызывает this->initLeafArray(serial)
```

<a id="sym-1875031"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::auxBufferCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 283 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::auxBufferCount() const
```

AST · строки 283–283

```
283 Возвращает mAuxBufferCount
```

<a id="sym-1875032"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::auxBuffersPerLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 285 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::auxBuffersPerLeaf() const
```

AST · строки 285–285

```
285 Возвращает mAuxBuffersPerLeaf
```

<a id="sym-1875033"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::leafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 288 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::leafCount() const
```

AST · строки 288–288

```
288 Возвращает mLeafCount
```

<a id="sym-1875034"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::activeLeafVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 292 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::activeLeafVoxelCount() const
```

AST · строки 292–300

```
294 Возвращает tbb::parallel_reduce(this->leafRange(), Index64(0), [] (const LeafRange& range, Index64 sum) -> Index64 { for (const auto& leaf: range) { sum += leaf.onVoxelCount(); } return sum; }, [] (Index64 n, Index64 m) -> Index64 { return n + m; })
```

<a id="sym-1875035"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::activeLeafVoxelCount::__anon922b1fba0102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 295 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::activeLeafVoxelCount::__anon922b1fba0102(const LeafRange& range, Index64 sum)
```

Лямбда AST · строки 295–298

```
295 Захват лямбды — []
296 Перебор — for (const auto& leaf: range)
296   Обновляет sum операцией += с leaf.onVoxelCount()
297 Возвращает sum
```

<a id="sym-1875036"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::activeLeafVoxelCount::__anon922b1fba0202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 299 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::activeLeafVoxelCount::__anon922b1fba0202(Index64 n, Index64 m)
```

Лямбда AST · строки 299–299

```
299 Захват лямбды — []
299 Возвращает n + m
```

<a id="sym-1875037"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 303 · function

```
const TreeType & openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::tree() const
```

Границы Ctags · строки 303–303

```
303 Возвращает *mTree
```

<a id="sym-1875038"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 306 · function

```
TreeType & openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::tree()
```

Границы Ctags · строки 306–306

```
306 Возвращает *mTree
```

<a id="sym-1875039"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::root

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 309 · function

```
const RootNodeType & openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::root() const
```

Возвращает результат mTree->root без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 309–309

```
309 Возвращает mTree->root()
```

<a id="sym-1875040"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::root

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 312 · function

```
RootNodeType & openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::root()
```

Возвращает результат mTree->root без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 312–312

```
312 Возвращает mTree->root()
```

<a id="sym-1875041"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::isConstTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 315 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::isConstTree() const
```

AST · строки 315–315

```
315 Возвращает this->IsConstTree
```

<a id="sym-1875042"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::leaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 319 · function

```
LeafType & openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::leaf(size_t leafIdx) const
```

Границы Ctags · строки 319–319

```
319 Вызывает OPENVDB_ASSERT(leafIdx<mLeafCount)
319 Возвращает *mLeafs[leafIdx]
```

<a id="sym-1875043"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::getBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 331 · function

```
BufferType & openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::getBuffer(size_t leafIdx,size_t bufferIdx) const
```

Границы Ctags · строки 331–337

```
333 Вызывает OPENVDB_ASSERT(leafIdx < mLeafCount)
334 Вызывает OPENVDB_ASSERT(bufferIdx == 0 || bufferIdx - 1 < mAuxBuffersPerLeaf)
335 Возвращает bufferIdx == 0 ? mLeafs[leafIdx]->buffer() : mAuxBuffers[leafIdx * mAuxBuffersPerLeaf + bufferIdx - 1]
```

<a id="sym-1875044"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::getRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 343 · function

```
RangeType openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::getRange(size_t grainsize=1) const
```

Возвращает результат RangeType с аргументами 0, mLeafCount, grainsize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–343

```
343 Возвращает RangeType(0, mLeafCount, grainsize)
```

<a id="sym-1875045"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::leafRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 346 · function

```
LeafRange openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::leafRange(size_t grainsize=1) const
```

Возвращает результат LeafRange с аргументами 0, mLeafCount, *this, grainsize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–349

```
348 Возвращает LeafRange(0, mLeafCount, *this, grainsize)
```

<a id="sym-1875046"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::swapLeafBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 360 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::swapLeafBuffer(size_t bufferIdx,bool serial=false)
```

AST · строки 360–367

```
362 Операция — namespace ph = std::placeholders;
363 Если (bufferIdx == 0 || bufferIdx > mAuxBuffersPerLeaf || this->isConstTree())
363   Возвращает false
364 Записывает в mTask значение std::bind(&LeafManager::doSwapLeafBuffer, ph::_1, ph::_2, bufferIdx - 1)
365 Вызывает this->cook(serial ? 0 : 512)
366 Возвращает true
```

<a id="sym-1875047"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::swapBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 372 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::swapBuffer(size_t bufferIdx1,size_t bufferIdx2,bool serial=false)
```

AST · строки 372–386

```
374 Операция — namespace ph = std::placeholders;
375 Объявляет — const size_t b1 = std::min(bufferIdx1, bufferIdx2);
376 Объявляет — const size_t b2 = std::max(bufferIdx1, bufferIdx2);
377 Если (b1 == b2 || b2 > mAuxBuffersPerLeaf)
377   Возвращает false
378 Если (b1 == 0)
379   Если (this->isConstTree())
379     Возвращает false
380   Записывает в mTask значение std::bind(&LeafManager::doSwapLeafBuffer, ph::_1, ph::_2, b2-1)
381 Иначе
382   Записывает в mTask значение std::bind(&LeafManager::doSwapAuxBuffer, ph::_1, ph::_2, b1-1, b2-1)
384 Вызывает this->cook(serial ? 0 : 512)
385 Возвращает true
```

<a id="sym-1875048"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::syncAuxBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 396 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::syncAuxBuffer(size_t bufferIdx,bool serial=false)
```

AST · строки 396–403

```
398 Операция — namespace ph = std::placeholders;
399 Если (bufferIdx == 0 || bufferIdx > mAuxBuffersPerLeaf)
399   Возвращает false
400 Записывает в mTask значение std::bind(&LeafManager::doSyncAuxBuffer, ph::_1, ph::_2, bufferIdx - 1)
401 Вызывает this->cook(serial ? 0 : 64)
402 Возвращает true
```

<a id="sym-1875049"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::syncAllBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 408 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::syncAllBuffers(bool serial=false)
```

AST · строки 408–419

```
410 Операция — namespace ph = std::placeholders;
411 Выбор ветви — switch (mAuxBuffersPerLeaf)
412   Ветка 0
412     Возвращает false
413   Ветка 1
413     Записывает в mTask значение std::bind(&LeafManager::doSyncAllBuffers1, ph::_1, ph::_2)
413     Выходит из ближайшего цикла или switch — break;
414   Ветка 2
414     Записывает в mTask значение std::bind(&LeafManager::doSyncAllBuffers2, ph::_1, ph::_2)
414     Выходит из ближайшего цикла или switch — break;
415   Ветка default
415     Записывает в mTask значение std::bind(&LeafManager::doSyncAllBuffersN, ph::_1, ph::_2)
415     Выходит из ближайшего цикла или switch — break;
417 Вызывает this->cook(serial ? 0 : 64)
418 Возвращает true
```

<a id="sym-1875050"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 484 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::foreach(const LeafOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 484–488

```
486 Объявляет — LeafTransformer<LeafOp> transform(op);
487 Вызывает transform.run(this->leafRange(grainSize), threaded)
```

<a id="sym-1875051"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::reduce

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 533 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::reduce(LeafOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 533–537

```
535 Объявляет — LeafReducer<LeafOp> transform(op);
536 Вызывает transform.run(this->leafRange(grainSize), threaded)
```

<a id="sym-1875052"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::getPrefixSum

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 550 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::getPrefixSum(size_t * & offsets,size_t & size,size_t grainSize=1) const
```

AST · строки 550–567

```
552 Если (offsets == nullptr || size < mLeafCount)
553   Операция — delete [] offsets
554   Записывает в offsets значение new size_t[mLeafCount]
555   Записывает в size значение mLeafCount
557 Объявляет — size_t prefix = 0;
558 Если ( grainSize > 0 )
559   Объявляет — PrefixSum tmp(this->leafRange( grainSize ), offsets, prefix);
560 Иначе
561   Цикл — for (size_t i=0; i<mLeafCount; ++i)
562     Записывает в offsets[i] значение prefix
563     Обновляет prefix операцией += с mLeafs[i]->onVoxelCount()
566 Возвращает prefix
```

<a id="sym-1875053"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 573 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::operator ()(const RangeType & r) const
```

AST · строки 573–577

```
575 Если (mTask)
575   Вызывает mTask(const_cast<LeafManager*>(this), r)
576 Иначе
576   Вызывает OPENVDB_THROW(ValueError, "task is undefined")
```

<a id="sym-1875054"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::initLeafArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 581 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::initLeafArray(bool serial=false)
```

AST с фрагментами · строки 581–669

```
585 Операция — using NodeChainT = typename NodeChain<RootNodeType, RootNodeType::LEVEL>::Type;
586 Операция — using NonConstLeafParentT = typename NodeChainT::template Get</*Level=*/1>;
587 Операция — using LeafParentT = typename CopyConstness<TreeType, NonConstLeafParentT>::Type;
589 Объявляет — std::deque<LeafParentT*> leafParents;
590 Если (std::is_same<NonConstLeafParentT, RootNodeType>::value)
591   Вызывает leafParents.emplace_back(&mTree->root())
593 Иначе
594   Вызывает mTree->getNodes(leafParents)
599 Объявляет — std::vector<Index64> leafCounts;
600 Если (serial)
601   Вызывает leafCounts.reserve(leafParents.size())
602   Перебор — for (LeafParentT* leafParent : leafParents)
603     Вызывает leafCounts.push_back(leafParent->childCount())
605 Иначе
606   Вызывает leafCounts.resize(leafParents.size())
607   Вызывает tbb::parallel_for( // with typical node sizes and SSE enabled, there are only a handful // of instructions executed per-operation with a default grainsize // of 1, so increase to 64 to reduce parallel scheduling overhead tbb::blocked_range<size_t>(0, leafParents.size(), /*grainsize=*/64), [&](tbb::blocked_range<size_t>& range) { for (size_t i = range.begin(); i < range.end(); i++) { leafCounts[i] = leafParents[i]->childCount(); } } )
623 Цикл — for (size_t i = 1; i < leafCounts.size(); i++)
624   Обновляет leafCounts[i] операцией += с leafCounts[i-1]
627 Объявляет — const size_t leafCount = leafCounts.empty() ? 0 : leafCounts.back();
631 Если (leafCount != mLeafCount)
632   Если (leafCount > 0)
633     Вызывает mLeafPtrs.reset(new LeafType*[leafCount])
634     Записывает в mLeafs значение mLeafPtrs.get()
635   Иначе
636     Вызывает mLeafPtrs.reset()
637     Записывает в mLeafs значение nullptr
639   Записывает в mLeafCount значение leafCount
642 Если (mLeafCount == 0)
642   Завершает вызов без значения
646 Если (serial)
647   Объявляет — LeafType** leafPtr = mLeafs;
648   Перебор — for (LeafParentT* leafParent : leafParents)
649     Цикл — for (auto iter = leafParent->beginChildOn(); iter; ++iter)
650       Записывает в *leafPtr++ значение &iter.getValue()
653 Иначе
654   Вызывает tbb::parallel_for( tbb::blocked_range<size_t>(0, leafParents.size()), [&](tbb::blocked_range<size_t>& range) { size_t i = range.begin(); LeafType** leafPtr = mLeafs; if (i > 0) leafPtr += leafCounts[i-1]; for ( ; i < range.end(); i++) { for (auto iter = leafParents[i]->beginChildOn(); iter; ++iter) { *leafPtr++ = &iter.getValue(); } } } )
```

<a id="sym-1875055"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::initLeafArray::__anon922b1fba0302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 613 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::initLeafArray::__anon922b1fba0302(tbb::blocked_range<size_t>& range)
```

Лямбда AST · строки 613–617

```
612 Захват лямбды — [&]
614 Цикл — for (size_t i = range.begin(); i < range.end(); i++)
615   Записывает в leafCounts[i] значение leafParents[i]->childCount()
```

<a id="sym-1875056"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::initLeafArray::__anon922b1fba0402

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 657 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::initLeafArray::__anon922b1fba0402(tbb::blocked_range<size_t>& range)
```

Лямбда AST · строки 657–666

```
656 Захват лямбды — [&]
658 Объявляет — size_t i = range.begin();
659 Объявляет — LeafType** leafPtr = mLeafs;
660 Если (i > 0)
660   Обновляет leafPtr операцией += с leafCounts[i-1]
661 Цикл — for ( ; i < range.end(); i++)
662   Цикл — for (auto iter = leafParents[i]->beginChildOn(); iter; ++iter)
663     Записывает в *leafPtr++ значение &iter.getValue()
```

<a id="sym-1875057"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::initAuxBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 671 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::initAuxBuffers(bool serial)
```

AST · строки 671–685

```
673 Объявляет — const size_t auxBufferCount = mLeafCount * mAuxBuffersPerLeaf;
674 Если (auxBufferCount != mAuxBufferCount)
675   Если (auxBufferCount > 0)
676     Вызывает mAuxBufferPtrs.reset(new NonConstBufferType[auxBufferCount])
677     Записывает в mAuxBuffers значение mAuxBufferPtrs.get()
678   Иначе
679     Вызывает mAuxBufferPtrs.reset()
680     Записывает в mAuxBuffers значение nullptr
682   Записывает в mAuxBufferCount значение auxBufferCount
684 Вызывает this->syncAllBuffers(serial)
```

<a id="sym-1875058"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::cook

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 687 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::cook(size_t grainsize)
```

AST · строки 687–694

```
689 Если (grainsize>0)
690   Вызывает tbb::parallel_for(this->getRange(grainsize), *this)
691 Иначе
692   Вызывает (*this)(this->getRange())
```

<a id="sym-1875059"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::doSwapLeafBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 696 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::doSwapLeafBuffer(const RangeType & r,size_t auxBufferIdx)
```

AST · строки 696–700

```
698 Вызывает LeafManagerImpl<LeafManager>::doSwapLeafBuffer( r, auxBufferIdx, mLeafs, mAuxBuffers, mAuxBuffersPerLeaf)
```

<a id="sym-1875060"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::doSwapAuxBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 702 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::doSwapAuxBuffer(const RangeType & r,size_t auxBufferIdx1,size_t auxBufferIdx2)
```

AST · строки 702–707

```
704 Цикл — for (size_t N = mAuxBuffersPerLeaf, n = N*r.begin(), m = N*r.end(); n != m; n+=N)
705   Вызывает mAuxBuffers[n + auxBufferIdx1].swap(mAuxBuffers[n + auxBufferIdx2])
```

<a id="sym-1875061"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::doSyncAuxBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 709 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::doSyncAuxBuffer(const RangeType & r,size_t auxBufferIdx)
```

AST · строки 709–714

```
711 Цикл — for (size_t n = r.begin(), m = r.end(), N = mAuxBuffersPerLeaf; n != m; ++n)
712   Записывает в mAuxBuffers[n*N + auxBufferIdx] значение mLeafs[n]->buffer()
```

<a id="sym-1875062"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::doSyncAllBuffers1

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 716 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::doSyncAllBuffers1(const RangeType & r)
```

AST · строки 716–721

```
718 Цикл — for (size_t n = r.begin(), m = r.end(); n != m; ++n)
719   Записывает в mAuxBuffers[n] значение mLeafs[n]->buffer()
```

<a id="sym-1875063"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::doSyncAllBuffers2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 723 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::doSyncAllBuffers2(const RangeType & r)
```

AST · строки 723–730

```
725 Цикл — for (size_t n = r.begin(), m = r.end(); n != m; ++n)
726   Объявляет — const BufferType& leafBuffer = mLeafs[n]->buffer();
727   Записывает в mAuxBuffers[2*n ] значение leafBuffer
728   Записывает в mAuxBuffers[2*n+1] значение leafBuffer
```

<a id="sym-1875064"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::doSyncAllBuffersN

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 732 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::doSyncAllBuffersN(const RangeType & r)
```

AST · строки 732–738

```
734 Цикл — for (size_t n = r.begin(), m = r.end(), N = mAuxBuffersPerLeaf; n != m; ++n)
735   Объявляет — const BufferType& leafBuffer = mLeafs[n]->buffer();
736   Цикл — for (size_t i=n*N, j=i+N; i!=j; ++i)
736     Записывает в mAuxBuffers[i] значение leafBuffer
```

<a id="sym-1875065"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafTransformer::LeafTransformer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 745 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafTransformer::LeafTransformer(const LeafOp & leafOp)
```

AST · строки 745–747

```
745 Инициализирует — : mLeafOp(leafOp)
746 Пустое тело функции.
```

<a id="sym-1875066"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafTransformer::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 748 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafTransformer::run(const LeafRange & range,bool threaded) const
```

AST · строки 748–751

```
750 Операция — threaded ? tbb::parallel_for(range, *this) : (*this)(range)
```

<a id="sym-1875067"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafTransformer::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 752 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafTransformer::operator ()(const LeafRange & range) const
```

AST · строки 752–755

```
754 Цикл — for (typename LeafRange::Iterator it = range.begin(); it; ++it)
754   Вызывает mLeafOp(*it, it.pos())
```

<a id="sym-1875068"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafReducer::LeafReducer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 764 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafReducer::LeafReducer(LeafOp & leafOp)
```

AST · строки 764–766

```
764 Инициализирует — : mLeafOp(&leafOp)
765 Пустое тело функции.
```

<a id="sym-1875069"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafReducer::LeafReducer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 767 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafReducer::LeafReducer(const LeafReducer & other,tbb::split)
```

AST · строки 767–771

```
768 Инициализирует — : mLeafOpPtr(std::make_unique<LeafOp>(*(other.mLeafOp), tbb::split())) , mLeafOp(mLeafOpPtr.get())
770 Пустое тело функции.
```

<a id="sym-1875070"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafReducer::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 772 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafReducer::run(const LeafRange & range,bool threaded)
```

AST · строки 772–775

```
774 Операция — threaded ? tbb::parallel_reduce(range, *this) : (*this)(range)
```

<a id="sym-1875071"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafReducer::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 776 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafReducer::operator ()(const LeafRange & range)
```

AST · строки 776–780

```
778 Объявляет — LeafOp &op = *mLeafOp;
779 Цикл — for (typename LeafRange::Iterator it = range.begin(); it; ++it)
779   Вызывает op(*it, it.pos())
```

<a id="sym-1875072"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafReducer::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 781 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafReducer::join(const LeafReducer & other)
```

AST · строки 781–781

```
781 Вызывает mLeafOp->join(*(other.mLeafOp))
```

<a id="sym-1875073"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::PrefixSum::PrefixSum

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 789 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::PrefixSum::PrefixSum(const LeafRange & r,size_t * offsets,size_t & prefix)
```

AST · строки 789–798

```
790 Инициализирует — : mOffsets(offsets)
792 Вызывает tbb::parallel_for( r, *this)
793 Цикл — for (size_t i=0, leafCount = r.size(); i<leafCount; ++i)
794   Объявляет — size_t tmp = offsets[i];
795   Записывает в offsets[i] значение prefix
796   Обновляет prefix операцией += с tmp
```

<a id="sym-1875074"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::PrefixSum::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 799 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::PrefixSum::operator ()(const LeafRange & r) const
```

AST · строки 799–803

```
800 Цикл — for (typename LeafRange::Iterator i = r.begin(); i; ++i)
801   Записывает в mOffsets[i.pos()] значение i->onVoxelCount()
```

<a id="sym-1875075"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManagerImpl::doSwapLeafBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 828 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManagerImpl::doSwapLeafBuffer(const RangeT &,size_t,LeafT **,BufT *,size_t)
```

AST · строки 828–832

```
830 Пустое тело функции.
```

<a id="sym-1875076"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 71 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875297) · [вариант 2](symbols-1876.md#sym-1875573) · [вариант 3](symbols-1876.md#sym-1875849)

Комментарий исходника

```
Default constructor
```

<a id="sym-1875077"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 77 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const Coord & coords,const ValueType & value=zeroVal<ValueType> (),bool active=false)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875298)

Комментарий исходника

```
@brief Constructor
@param coords  the grid index coordinates of a voxel
@param value   a value with which to fill the buffer
@param active  the active state to which to initialize all voxels
```

<a id="sym-1875078"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 86 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(PartialCreate,const Coord & coords,const ValueType & value=zeroVal<ValueType> (),bool active=false)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875299)

Комментарий исходника

```
@brief "Partial creation" constructor used during file input
@param coords  the grid index coordinates of a voxel
@param value   a value with which to fill the buffer
@param active  the active state to which to initialize all voxels
@details This constructor does not allocate memory for voxel values.
```

<a id="sym-1875079"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 92 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875300) · [вариант 2](symbols-1876.md#sym-1875576) · [вариант 3](symbols-1876.md#sym-1875852)

Комментарий исходника

```
Deep copy constructor
```

<a id="sym-1875080"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 95 · prototype

```
LeafNode & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator =(const LeafNode &)
```

Явное объявление · строки 95–95

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1875081"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 99 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode<OtherValueType,Log2Dim> & other)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875301)

Комментарий исходника

```
Value conversion copy constructor
```

<a id="sym-1875082"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 103 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode<OtherValueType,Log2Dim> & other,const ValueType & offValue,const ValueType & onValue,TopologyCopy)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875304)

Комментарий исходника

```
Topology copy constructor
```

<a id="sym-1875083"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 108 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode<OtherValueType,Log2Dim> & other,const ValueType & background,TopologyCopy)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875303)

Комментарий исходника

```
Topology copy constructor
```

<a id="sym-1875084"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::~LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 112 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::~LeafNode()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875305) · [вариант 2](symbols-1876.md#sym-1875582) · [вариант 3](symbols-1876.md#sym-1875857)

Комментарий исходника

```
Destructor.
```

<a id="sym-1875085"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::log2dim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 118 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::log2dim()
```

AST · строки 118–118

```
118 Возвращает Log2Dim
```

<a id="sym-1875086"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::dim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 120 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::dim()
```

AST · строки 120–120

```
120 Возвращает DIM
```

<a id="sym-1875087"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 122 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::size()
```

AST · строки 122–122

```
122 Возвращает SIZE
```

<a id="sym-1875088"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::numValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 124 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::numValues()
```

AST · строки 124–124

```
124 Возвращает SIZE
```

<a id="sym-1875089"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 126 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getLevel()
```

AST · строки 126–126

```
126 Возвращает LEVEL
```

<a id="sym-1875090"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getNodeLog2Dims

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 128 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getNodeLog2Dims(std::vector<Index> & dims)
```

Передаёт управление dims.push_back с аргументами Log2Dim. Сам вызов записан как отдельная инструкция.

AST · строки 128–128

```
128 Вызывает dims.push_back(Log2Dim)
```

<a id="sym-1875091"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getChildDim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 130 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getChildDim()
```

AST · строки 130–130

```
130 Возвращает 1
```

<a id="sym-1875092"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::leafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 132 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::leafCount()
```

AST · строки 132–132

```
132 Возвращает 1
```

<a id="sym-1875093"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 134 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::nodeCount(std::vector<Index64> &) const
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-1875094"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 136 · function

```
OPENVDB_DEPRECATED_MESSAGE ("Use input type std::vector<Index64> for nodeCount.")void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::nodeCount(std::vector<Index32> &) const
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-1875095"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::nonLeafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 138 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::nonLeafCount()
```

AST · строки 138–138

```
138 Возвращает 0
```

<a id="sym-1875096"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::childCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 140 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::childCount()
```

AST · строки 140–140

```
140 Возвращает 0
```

<a id="sym-1875097"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::onVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 143 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::onVoxelCount() const
```

Возвращает результат mValueMask.countOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает mValueMask.countOn()
```

<a id="sym-1875098"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 145 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offVoxelCount() const
```

Возвращает результат mValueMask.countOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает mValueMask.countOff()
```

<a id="sym-1875099"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::onLeafVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 146 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::onLeafVoxelCount() const
```

Возвращает результат onVoxelCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает onVoxelCount()
```

<a id="sym-1875100"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offLeafVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 147 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offLeafVoxelCount() const
```

Возвращает результат offVoxelCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает offVoxelCount()
```

<a id="sym-1875101"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::onTileCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 148 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::onTileCount()
```

AST · строки 148–148

```
148 Возвращает 0
```

<a id="sym-1875102"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offTileCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 149 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offTileCount()
```

AST · строки 149–149

```
149 Возвращает 0
```

<a id="sym-1875103"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isEmpty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 151 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isEmpty() const
```

Возвращает результат mValueMask.isOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает mValueMask.isOff()
```

<a id="sym-1875104"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 153 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isDense() const
```

Возвращает результат mValueMask.isOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает mValueMask.isOn()
```

<a id="sym-1875105"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isAllocated

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 155 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isAllocated() const
```

AST · строки 155–155

```
155 Возвращает !mBuffer.isOutOfCore() && !mBuffer.empty()
```

<a id="sym-1875106"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::allocate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 157 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::allocate()
```

Возвращает результат mBuffer.allocate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает mBuffer.allocate()
```

<a id="sym-1875107"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 160 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsage() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875332) · [вариант 2](symbols-1876.md#sym-1875583) · [вариант 3](symbols-1876.md#sym-1875858)

Комментарий исходника

```
Return the memory in bytes occupied by this node.
```

<a id="sym-1875108"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsageIfLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 161 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsageIfLoaded() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875333) · [вариант 2](symbols-1876.md#sym-1875584) · [вариант 3](symbols-1876.md#sym-1875859)

<a id="sym-1875109"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::evalActiveBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 166 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::evalActiveBoundingBox(CoordBBox & bbox,bool visitVoxels=true) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875334) · [вариант 2](symbols-1876.md#sym-1875585) · [вариант 3](symbols-1876.md#sym-1875860)

Комментарий исходника

```
Expand the given bounding box so that it includes this leaf node's active voxels.
If visitVoxels is false this LeafNode will be approximated as dense, i.e. with all
voxels active. Else the individual active voxels are visited to produce a tight bbox.
```

<a id="sym-1875110"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getNodeBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 170 · function

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getNodeBoundingBox() const
```

Возвращает результат CoordBBox::createCube с аргументами mOrigin, DIM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает CoordBBox::createCube(mOrigin, DIM)
```

<a id="sym-1875111"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setOrigin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 173 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setOrigin(const Coord & origin)
```

Выполняет присваивание mOrigin из origin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–173

```
173 Записывает в mOrigin значение origin
```

<a id="sym-1875112"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::origin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 176 · function

```
const Coord & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::origin() const
```

Границы Ctags · строки 176–176

```
176 Возвращает mOrigin
```

<a id="sym-1875113"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getOrigin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 177 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getOrigin(Coord & origin) const
```

Выполняет присваивание origin из mOrigin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–177

```
177 Записывает в origin значение mOrigin
```

<a id="sym-1875114"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getOrigin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 178 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getOrigin(Int32 & x,Int32 & y,Int32 & z) const
```

Передаёт управление mOrigin.asXYZ с аргументами x, y, z. Сам вызов записан как отдельная инструкция.

AST · строки 178–178

```
178 Вызывает mOrigin.asXYZ(x, y, z)
```

<a id="sym-1875115"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::coordToOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 182 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::coordToOffset(const Coord & xyz)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875307) · [вариант 2](symbols-1876.md#sym-1875588) · [вариант 3](symbols-1876.md#sym-1875863)

Комментарий исходника

```
Return the linear table offset of the given global or local coordinates.
```

<a id="sym-1875116"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToLocalCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 185 · prototype

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToLocalCoord(Index n)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875308) · [вариант 2](symbols-1876.md#sym-1875589) · [вариант 3](symbols-1876.md#sym-1875864)

Комментарий исходника

```
@brief Return the local coordinates for a linear table offset,
where offset 0 has coordinates (0, 0, 0).
```

<a id="sym-1875117"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToGlobalCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 187 · prototype

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToGlobalCoord(Index n) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875309) · [вариант 2](symbols-1876.md#sym-1875590) · [вариант 3](symbols-1876.md#sym-1875865)

Комментарий исходника

```
Return the global coordinates for a linear table offset.
```

<a id="sym-1875118"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::transientData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 190 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::transientData() const
```

AST · строки 190–190

```
190 Возвращает mTransientData
```

<a id="sym-1875119"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setTransientData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 192 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setTransientData(Index32 transientData)
```

Выполняет присваивание mTransientData из transientData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 192–192

```
192 Записывает в mTransientData значение transientData
```

<a id="sym-1875120"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 195 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::str() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875306) · [вариант 2](symbols-1876.md#sym-1875587) · [вариант 3](symbols-1876.md#sym-1875862)

Комментарий исходника

```
Return a string representation of this node.
```

<a id="sym-1875121"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::hasSameTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 200 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::hasSameTopology(const LeafNode<OtherType,OtherLog2Dim> * other) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875335) · [вариант 2](symbols-1876.md#sym-1875586) · [вариант 3](symbols-1876.md#sym-1875861)

Комментарий исходника

```
@brief Return @c true if the given node (which may have a different @c ValueType
than this node) has the same active value topology as this node.
```

<a id="sym-1875122"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 203 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator ==(const LeafNode & other) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875331) · [вариант 2](symbols-1876.md#sym-1875596) · [вариант 3](symbols-1876.md#sym-1875871)

Комментарий исходника

```
Check for buffer, state and origin equivalence.
```

<a id="sym-1875123"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 204 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator !=(const LeafNode & other) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 204–204

```
204 Возвращает !(other == *this)
```

<a id="sym-1875124"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::ValueIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 226 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::ValueIter()
```

AST · строки 226–226

```
226 Пустое тело функции.
```

<a id="sym-1875125"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::__anon139347450102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 232 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::__anon139347450102()
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — [&]
232 Вызывает OPENVDB_ASSERT(parent)
232 Возвращает parent->buffer().data()
```

<a id="sym-1875126"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::ValueIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 227 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::ValueIter(const MaskIterT & iter,NodeT * parent)
```

AST · строки 227–232

```
228 Инициализирует — : BaseT(iter, parent) // Unlike other value iterators, cache the buffer data as part of // the iterators members to avoid the cost of going through the // leaf buffer atomic/checking API , mData([&]() { OPENVDB_ASSERT(parent); return parent->buffer().data(); }())
232 Пустое тело функции.
```

<a id="sym-1875127"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::getItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 234 · function

```
ValueT & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::getItem(Index pos) const
```

Возвращает результат индексирования mData значением pos. Проверка допустимости индекса внутри оператора [] зависит от типа mData.

Границы Ctags · строки 234–234

```
234 Возвращает mData[pos]
```

<a id="sym-1875128"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 235 · function

```
ValueT & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::getValue() const
```

Границы Ctags · строки 235–235

```
235 Возвращает this->getItem(this->pos())
```

<a id="sym-1875129"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::setItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 238 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::setItem(Index pos,const ValueT & value) const
```

AST · строки 238–249

```
240 Если (std::is_const_v<NodeT>)
241   Операция — static_assert(!std::is_const_v<NodeT>, "ValueIter::setItem cannot be called on const iterators");
244 Иначе
245   Вызывает OPENVDB_ASSERT(pos < SIZE)
246   Вызывает OPENVDB_ASSUME(pos < SIZE)
247   Записывает в mData[pos] значение value
```

<a id="sym-1875130"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 251 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::setValue(const ValueT & value) const
```

AST · строки 251–251

```
251 Вызывает this->setItem(this->pos(), value)
```

<a id="sym-1875131"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::modifyItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 255 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::modifyItem(Index n,const ModifyOp & op) const
```

AST · строки 255–267

```
257 Если (std::is_const_v<NodeT>)
258   Операция — static_assert(!std::is_const_v<NodeT>, "ValueIter::modifyItem cannot be called on const iterators");
261 Иначе
262   Вызывает OPENVDB_ASSERT(n < SIZE)
263   Вызывает OPENVDB_ASSUME(n < SIZE)
264   Вызывает op(mData[n])
265   Вызывает this->parent().setValueOn(n)
```

<a id="sym-1875132"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 270 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::modifyValue(const ModifyOp & op) const
```

AST · строки 270–273

```
272 Вызывает this->modifyItem(this->pos(), op)
```

<a id="sym-1875133"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ChildIter::ChildIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 283 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ChildIter::ChildIter()
```

AST · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-1875134"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ChildIter::ChildIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 284 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ChildIter::ChildIter(const MaskIterT & iter,NodeT * parent)
```

AST · строки 284–285

```
284 Инициализирует — : SparseIteratorBase< MaskIterT, ChildIter<MaskIterT, NodeT, TagT>, NodeT, ValueType>(iter, parent)
285 Пустое тело функции.
```

<a id="sym-1875135"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::DenseIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 295 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::DenseIter()
```

AST · строки 295–295

```
295 Пустое тело функции.
```

<a id="sym-1875136"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::DenseIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 296 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::DenseIter(const MaskDenseIterator & iter,NodeT * parent)
```

AST · строки 296–296

```
296 Инициализирует — : BaseT(iter, parent)
296 Пустое тело функции.
```

<a id="sym-1875137"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::getItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 298 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::getItem(Index pos,void * & child,NonConstValueT & value) const
```

AST · строки 298–303

```
300 Записывает в value значение this->parent().getValue(pos)
301 Записывает в child значение nullptr
302 Возвращает false
```

<a id="sym-1875138"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::unsetItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 309 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::unsetItem(Index pos,const ValueT & value) const
```

AST · строки 309–312

```
311 Вызывает this->parent().setValueOnly(pos, value)
```

<a id="sym-1875139"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 329 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginValueOn() const
```

AST · строки 329–329

```
329 Возвращает ValueOnCIter(mValueMask.beginOn(), this)
```

<a id="sym-1875140"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 330 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOn() const
```

AST · строки 330–330

```
330 Возвращает ValueOnCIter(mValueMask.beginOn(), this)
```

<a id="sym-1875141"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 331 · function

```
ValueOnIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOn()
```

AST · строки 331–331

```
331 Возвращает ValueOnIter(mValueMask.beginOn(), this)
```

<a id="sym-1875142"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 332 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginValueOff() const
```

AST · строки 332–332

```
332 Возвращает ValueOffCIter(mValueMask.beginOff(), this)
```

<a id="sym-1875143"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 333 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOff() const
```

AST · строки 333–333

```
333 Возвращает ValueOffCIter(mValueMask.beginOff(), this)
```

<a id="sym-1875144"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 334 · function

```
ValueOffIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOff()
```

AST · строки 334–334

```
334 Возвращает ValueOffIter(mValueMask.beginOff(), this)
```

<a id="sym-1875145"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 335 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginValueAll() const
```

AST · строки 335–335

```
335 Возвращает ValueAllCIter(mValueMask.beginDense(), this)
```

<a id="sym-1875146"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 336 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueAll() const
```

AST · строки 336–336

```
336 Возвращает ValueAllCIter(mValueMask.beginDense(), this)
```

<a id="sym-1875147"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 337 · function

```
ValueAllIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueAll()
```

AST · строки 337–337

```
337 Возвращает ValueAllIter(mValueMask.beginDense(), this)
```

<a id="sym-1875148"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 339 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendValueOn() const
```

AST · строки 339–339

```
339 Возвращает ValueOnCIter(mValueMask.endOn(), this)
```

<a id="sym-1875149"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 340 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOn() const
```

AST · строки 340–340

```
340 Возвращает ValueOnCIter(mValueMask.endOn(), this)
```

<a id="sym-1875150"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 341 · function

```
ValueOnIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOn()
```

AST · строки 341–341

```
341 Возвращает ValueOnIter(mValueMask.endOn(), this)
```

<a id="sym-1875151"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 342 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendValueOff() const
```

AST · строки 342–342

```
342 Возвращает ValueOffCIter(mValueMask.endOff(), this)
```

<a id="sym-1875152"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 343 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOff() const
```

AST · строки 343–343

```
343 Возвращает ValueOffCIter(mValueMask.endOff(), this)
```

<a id="sym-1875153"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 344 · function

```
ValueOffIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOff()
```

AST · строки 344–344

```
344 Возвращает ValueOffIter(mValueMask.endOff(), this)
```

<a id="sym-1875154"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 345 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendValueAll() const
```

AST · строки 345–345

```
345 Возвращает ValueAllCIter(mValueMask.endDense(), this)
```

<a id="sym-1875155"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 346 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueAll() const
```

AST · строки 346–346

```
346 Возвращает ValueAllCIter(mValueMask.endDense(), this)
```

<a id="sym-1875156"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 347 · function

```
ValueAllIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueAll()
```

AST · строки 347–347

```
347 Возвращает ValueAllIter(mValueMask.endDense(), this)
```

<a id="sym-1875157"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 351 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginChildOn() const
```

AST · строки 351–351

```
351 Возвращает ChildOnCIter(mValueMask.endOn(), this)
```

<a id="sym-1875158"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 352 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOn() const
```

AST · строки 352–352

```
352 Возвращает ChildOnCIter(mValueMask.endOn(), this)
```

<a id="sym-1875159"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 353 · function

```
ChildOnIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOn()
```

AST · строки 353–353

```
353 Возвращает ChildOnIter(mValueMask.endOn(), this)
```

<a id="sym-1875160"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 354 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginChildOff() const
```

AST · строки 354–354

```
354 Возвращает ChildOffCIter(mValueMask.endOff(), this)
```

<a id="sym-1875161"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 355 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOff() const
```

AST · строки 355–355

```
355 Возвращает ChildOffCIter(mValueMask.endOff(), this)
```

<a id="sym-1875162"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 356 · function

```
ChildOffIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOff()
```

AST · строки 356–356

```
356 Возвращает ChildOffIter(mValueMask.endOff(), this)
```

<a id="sym-1875163"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 357 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginChildAll() const
```

AST · строки 357–357

```
357 Возвращает ChildAllCIter(mValueMask.beginDense(), this)
```

<a id="sym-1875164"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 358 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildAll() const
```

AST · строки 358–358

```
358 Возвращает ChildAllCIter(mValueMask.beginDense(), this)
```

<a id="sym-1875165"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 359 · function

```
ChildAllIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildAll()
```

AST · строки 359–359

```
359 Возвращает ChildAllIter(mValueMask.beginDense(), this)
```

<a id="sym-1875166"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 361 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendChildOn() const
```

AST · строки 361–361

```
361 Возвращает ChildOnCIter(mValueMask.endOn(), this)
```

<a id="sym-1875167"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 362 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOn() const
```

AST · строки 362–362

```
362 Возвращает ChildOnCIter(mValueMask.endOn(), this)
```

<a id="sym-1875168"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 363 · function

```
ChildOnIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOn()
```

AST · строки 363–363

```
363 Возвращает ChildOnIter(mValueMask.endOn(), this)
```

<a id="sym-1875169"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 364 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendChildOff() const
```

AST · строки 364–364

```
364 Возвращает ChildOffCIter(mValueMask.endOff(), this)
```

<a id="sym-1875170"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 365 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOff() const
```

AST · строки 365–365

```
365 Возвращает ChildOffCIter(mValueMask.endOff(), this)
```

<a id="sym-1875171"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 366 · function

```
ChildOffIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOff()
```

AST · строки 366–366

```
366 Возвращает ChildOffIter(mValueMask.endOff(), this)
```

<a id="sym-1875172"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 367 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendChildAll() const
```

AST · строки 367–367

```
367 Возвращает ChildAllCIter(mValueMask.endDense(), this)
```

<a id="sym-1875173"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 368 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildAll() const
```

AST · строки 368–368

```
368 Возвращает ChildAllCIter(mValueMask.endDense(), this)
```

<a id="sym-1875174"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 369 · function

```
ChildAllIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildAll()
```

AST · строки 369–369

```
369 Возвращает ChildAllIter(mValueMask.endDense(), this)
```

<a id="sym-1875175"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::swap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 376 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::swap(Buffer & other)
```

Передаёт управление mBuffer.swap с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 376–376

```
376 Вызывает mBuffer.swap(other)
```

<a id="sym-1875176"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::buffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 377 · function

```
const Buffer & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::buffer() const
```

Границы Ctags · строки 377–377

```
377 Возвращает mBuffer
```

<a id="sym-1875177"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::buffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 378 · function

```
Buffer & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::buffer()
```

Границы Ctags · строки 378–378

```
378 Возвращает mBuffer
```

<a id="sym-1875178"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 386 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readTopology(std::istream & is,bool fromHalf=false)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875325) · [вариант 2](symbols-1876.md#sym-1875591) · [вариант 3](symbols-1876.md#sym-1875866)

Комментарий исходника

```

I/O methods

@brief Read in just the topology.
@param is        the stream from which to read
@param fromHalf  if true, floating-point input values are assumed to be 16-bit
```

<a id="sym-1875179"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 390 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeTopology(std::ostream & os,bool toHalf=false) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875326) · [вариант 2](symbols-1876.md#sym-1875592) · [вариант 3](symbols-1876.md#sym-1875867)

Комментарий исходника

```
@brief Write out just the topology.
@param os      the stream to which to write
@param toHalf  if true, output floating-point values as 16-bit half floats
```

<a id="sym-1875180"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 395 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers(std::istream & is,bool fromHalf=false)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875328) · [вариант 2](symbols-1876.md#sym-1875594) · [вариант 3](symbols-1876.md#sym-1875869)

Комментарий исходника

```
@brief Read buffers from a stream.
@param is        the stream from which to read
@param fromHalf  if true, floating-point input values are assumed to be 16-bit
```

<a id="sym-1875181"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 400 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers(std::istream & is,const CoordBBox & bbox,bool fromHalf=false)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875329) · [вариант 2](symbols-1876.md#sym-1875593) · [вариант 3](symbols-1876.md#sym-1875868)

Комментарий исходника

```
@brief Read buffers that intersect the given bounding box.
@param is        the stream from which to read
@param bbox      an index-space bounding box
@param fromHalf  if true, floating-point input values are assumed to be 16-bit
```

<a id="sym-1875182"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 404 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeBuffers(std::ostream & os,bool toHalf=false) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875330) · [вариант 2](symbols-1876.md#sym-1875595) · [вариант 3](symbols-1876.md#sym-1875870)

Комментарий исходника

```
@brief Write buffers to a stream.
@param os      the stream to which to write
@param toHalf  if true, output floating-point values as 16-bit half floats
```

<a id="sym-1875183"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::streamingSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 406 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::streamingSize(bool toHalf=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1875184"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 412 · prototype

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue(const Coord & xyz) const
```

Комментарий исходника

```

Accessor methods

Return the value of the voxel at the given coordinates.
```

<a id="sym-1875185"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 414 · prototype

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue(Index offset) const
```

Комментарий исходника

```
Return the value of the voxel at the given linear offset.
```

<a id="sym-1875186"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 419 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue(const Coord & xyz,ValueType & val) const
```

[Разбор связанной реализации](symbols-1876.md#sym-1875312)

Комментарий исходника

```
@brief Return @c true if the voxel at the given coordinates is active.
@param xyz       the coordinates of the voxel to be probed
@param[out] val  the value of the voxel at the given coordinates
```

<a id="sym-1875187"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 423 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue(Index offset,ValueType & val) const
```

[Разбор связанной реализации](symbols-1876.md#sym-1875313)

Комментарий исходника

```
@brief Return @c true if the voxel at the given offset is active.
@param offset    the linear offset of the voxel to be probed
@param[out] val  the value of the voxel at the given coordinates
```

<a id="sym-1875188"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 426 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueLevel(const Coord &)
```

AST · строки 426–426

```
426 Возвращает LEVEL
```

<a id="sym-1875189"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 429 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveState(const Coord & xyz,bool on)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875316) · [вариант 2](symbols-1876.md#sym-1875612) · [вариант 3](symbols-1876.md#sym-1875887)

Комментарий исходника

```
Set the active state of the voxel at the given coordinates but don't change its value.
```

<a id="sym-1875190"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 431 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveState(Index offset,bool on)
```

AST · строки 431–431

```
431 Вызывает OPENVDB_ASSERT(offset<SIZE)
431 Вызывает mValueMask.set(offset, on)
```

<a id="sym-1875191"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 434 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnly(const Coord & xyz,const ValueType & val)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875317)

Комментарий исходника

```
Set the value of the voxel at the given coordinates but don't change its active state.
```

<a id="sym-1875192"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 436 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnly(Index offset,const ValueType & val)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875318)

Комментарий исходника

```
Set the value of the voxel at the given offset but don't change its active state.
```

<a id="sym-1875193"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 439 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff(const Coord & xyz)
```

AST · строки 439–439

```
439 Вызывает mValueMask.setOff(LeafNode::coordToOffset(xyz))
```

<a id="sym-1875194"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 441 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff(Index offset)
```

AST · строки 441–441

```
441 Вызывает OPENVDB_ASSERT(offset < SIZE)
441 Вызывает mValueMask.setOff(offset)
```

<a id="sym-1875195"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 444 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff(const Coord & xyz,const ValueType & val)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875314)

Комментарий исходника

```
Set the value of the voxel at the given coordinates and mark the voxel as inactive.
```

<a id="sym-1875196"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 446 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff(Index offset,const ValueType & val)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875315)

Комментарий исходника

```
Set the value of the voxel at the given offset and mark the voxel as inactive.
```

<a id="sym-1875197"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 449 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn(const Coord & xyz)
```

AST · строки 449–449

```
449 Вызывает mValueMask.setOn(LeafNode::coordToOffset(xyz))
```

<a id="sym-1875198"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 451 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn(Index offset)
```

AST · строки 451–451

```
451 Вызывает OPENVDB_ASSERT(offset < SIZE)
451 Вызывает mValueMask.setOn(offset)
```

<a id="sym-1875199"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 453 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn(const Coord & xyz,const ValueType & val)
```

AST · строки 453–455

```
454 Вызывает this->setValueOn(LeafNode::coordToOffset(xyz), val)
```

<a id="sym-1875200"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 457 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValue(const Coord & xyz,const ValueType & val)
```

Передаёт управление this->setValueOn с аргументами xyz, val. Сам вызов записан как отдельная инструкция.

AST · строки 457–457

```
457 Вызывает this->setValueOn(xyz, val)
```

<a id="sym-1875201"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 459 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn(Index offset,const ValueType & val)
```

AST · строки 459–462

```
460 Вызывает mBuffer.setValue(offset, val)
461 Вызывает mValueMask.setOn(offset)
```

<a id="sym-1875202"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 467 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValue(Index offset,const ModifyOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 467–476

```
469 Вызывает mBuffer.loadValues()
470 Если (!mBuffer.empty())
472   Объявляет — ValueType& val = const_cast<ValueType&>(mBuffer[offset]);
473   Вызывает op(val)
474   Вызывает mValueMask.setOn(offset)
```

<a id="sym-1875203"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 481 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValue(const Coord & xyz,const ModifyOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 481–484

```
483 Вызывает this->modifyValue(this->coordToOffset(xyz), op)
```

<a id="sym-1875204"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 488 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndActiveState(const Coord & xyz,const ModifyOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 488–499

```
490 Вызывает mBuffer.loadValues()
491 Если (!mBuffer.empty())
492   Объявляет — const Index offset = this->coordToOffset(xyz);
493   Объявляет — bool state = mValueMask.isOn(offset);
495   Объявляет — ValueType& val = const_cast<ValueType&>(mBuffer[offset]);
496   Вызывает op(val, state)
497   Вызывает mValueMask.set(offset, state)
```

<a id="sym-1875205"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValuesOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 502 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValuesOn()
```

Передаёт управление mValueMask.setOn без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 502–502

```
502 Вызывает mValueMask.setOn()
```

<a id="sym-1875206"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValuesOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 504 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValuesOff()
```

Передаёт управление mValueMask.setOff без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 504–504

```
504 Вызывает mValueMask.setOff()
```

<a id="sym-1875207"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 507 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOn(const Coord & xyz) const
```

AST · строки 507–507

```
507 Возвращает this->isValueOn(LeafNode::coordToOffset(xyz))
```

<a id="sym-1875208"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 509 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOn(Index offset) const
```

AST · строки 509–509

```
509 Вызывает OPENVDB_ASSERT(offset < SIZE)
509 Возвращает mValueMask.isOn(offset)
```

<a id="sym-1875209"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 511 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOff(const Coord & xyz) const
```

AST · строки 511–511

```
511 Возвращает this->isValueOff(LeafNode::coordToOffset(xyz))
```

<a id="sym-1875210"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 513 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOff(Index offset) const
```

AST · строки 513–513

```
513 Вызывает OPENVDB_ASSERT(offset < SIZE)
513 Возвращает mValueMask.isOff(offset)
```

<a id="sym-1875211"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::hasActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 516 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::hasActiveTiles()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 516–516

```
516 Возвращает false
```

<a id="sym-1875212"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 519 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::clip(const CoordBBox &,const ValueType & background)
```

Комментарий исходника

```
Set all voxels that lie outside the given axis-aligned box to the background.
```

<a id="sym-1875213"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 522 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill(const CoordBBox & bbox,const ValueType &,bool active=true)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875320)

Комментарий исходника

```
Set all voxels within an axis-aligned box to the specified value and active state.
```

<a id="sym-1875214"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::denseFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 524 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::denseFill(const CoordBBox & bbox,const ValueType & value,bool active=true)
```

Передаёт управление this->fill с аргументами bbox, value, active. Сам вызов записан как отдельная инструкция.

AST · строки 524–527

```
526 Вызывает this->fill(bbox, value, active)
```

<a id="sym-1875215"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 530 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill(const ValueType & value)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875321)

Комментарий исходника

```
Set all voxels to the specified value but don't change their active states.
```

<a id="sym-1875216"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 532 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill(const ValueType & value,bool active)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875322)

Комментарий исходника

```
Set all voxels to the specified value and active state.
```

<a id="sym-1875217"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyToDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 546 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyToDense(const CoordBBox & bbox,DenseT & dense) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875323) · [вариант 2](symbols-1876.md#sym-1875628) · [вариант 3](symbols-1876.md#sym-1875901)

Комментарий исходника

```
@brief Copy into a dense grid the values of the voxels that lie within
a given bounding box.

@param bbox   inclusive bounding box of the voxels to be copied into the dense grid
@param dense  dense grid with a stride in @e z of one (see tools::Dense
in tools/Dense.h for the required API)

@note @a bbox is assumed to be identical to or contained in the coordinate domains
of both the dense grid and this node, i.e., no bounds checking is performed.
@note Consider using tools::CopyToDense in tools/Dense.h
instead of calling this method directly.
```

<a id="sym-1875218"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyFromDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 565 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyFromDense(const CoordBBox & bbox,const DenseT & dense,const ValueType & background,const ValueType & tolerance)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875324)

Комментарий исходника

```
@brief Copy from a dense grid into this node the values of the voxels
that lie within a given bounding box.
@details Only values that are different (by more than the given tolerance)
from the background value will be active.  Other values are inactive
and truncated to the background value.

@param bbox        inclusive bounding box of the voxels to be copied into this node
@param dense       dense grid with a stride in @e z of one (see tools::Dense
in tools/Dense.h for the required API)
@param background  background value of the tree that this node belongs to
@param tolerance   tolerance within which a value equals the background value

@note @a bbox is assumed to be identical to or contained in the coordinate domains
of both the dense grid and this node, i.e., no bounds checking is performed.
@note Consider using tools::CopyFromDense in tools/Dense.h
instead of calling this method directly.
```

<a id="sym-1875219"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 571 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueAndCache(const Coord & xyz,AccessorT &) const
```

Возвращает результат this->getValue с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 571–574

```
573 Возвращает this->getValue(xyz)
```

<a id="sym-1875220"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOnAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 579 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOnAndCache(const Coord & xyz,AccessorT &) const
```

Возвращает результат this->isValueOn с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–579

```
579 Возвращает this->isValueOn(xyz)
```

<a id="sym-1875221"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 584 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueAndCache(const Coord & xyz,const ValueType & val,AccessorT &)
```

Передаёт управление this->setValueOn с аргументами xyz, val. Сам вызов записан как отдельная инструкция.

AST · строки 584–587

```
586 Вызывает this->setValueOn(xyz, val)
```

<a id="sym-1875222"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnlyAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 593 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnlyAndCache(const Coord & xyz,const ValueType & val,AccessorT &)
```

Передаёт управление this->setValueOnly с аргументами xyz, val. Сам вызов записан как отдельная инструкция.

AST · строки 593–596

```
595 Вызывает this->setValueOnly(xyz, val)
```

<a id="sym-1875223"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 602 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndCache(const Coord & xyz,const ModifyOp & op,AccessorT &)
```

Передаёт управление this->modifyValue с аргументами xyz, op. Сам вызов записан как отдельная инструкция.

AST · строки 602–605

```
604 Вызывает this->modifyValue(xyz, op)
```

<a id="sym-1875224"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndActiveStateAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 610 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndActiveStateAndCache(const Coord & xyz,const ModifyOp & op,AccessorT &)
```

Передаёт управление this->modifyValueAndActiveState с аргументами xyz, op. Сам вызов записан как отдельная инструкция.

AST · строки 610–613

```
612 Вызывает this->modifyValueAndActiveState(xyz, op)
```

<a id="sym-1875225"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOffAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 618 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOffAndCache(const Coord & xyz,const ValueType & value,AccessorT &)
```

Передаёт управление this->setValueOff с аргументами xyz, value. Сам вызов записан как отдельная инструкция.

AST · строки 618–621

```
620 Вызывает this->setValueOff(xyz, value)
```

<a id="sym-1875226"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveStateAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 627 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveStateAndCache(const Coord & xyz,bool on,AccessorT &)
```

Передаёт управление this->setActiveState с аргументами xyz, on. Сам вызов записан как отдельная инструкция.

AST · строки 627–630

```
629 Вызывает this->setActiveState(xyz, on)
```

<a id="sym-1875227"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 636 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValueAndCache(const Coord & xyz,ValueType & val,AccessorT &) const
```

Возвращает результат this->probeValue с аргументами xyz, val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 636–639

```
638 Возвращает this->probeValue(xyz, val)
```

<a id="sym-1875228"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 645 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue(const Coord & xyz,bool & state,int & level,AccessorT &) const
```

Границы Ctags · строки 645–651

```
647 Объявляет — const Index offset = this->coordToOffset(xyz);
648 Записывает в state значение mValueMask.isOn(offset)
649 Записывает в level значение LEVEL
650 Возвращает mBuffer[offset]
```

<a id="sym-1875229"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueLevelAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 656 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueLevelAndCache(const Coord &,AccessorT &)
```

AST · строки 656–656

```
656 Возвращает LEVEL
```

<a id="sym-1875230"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getFirstValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 661 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getFirstValue() const
```

Возвращает результат индексирования mBuffer значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа mBuffer.

Границы Ctags · строки 661–661

```
661 Возвращает mBuffer[0]
```

<a id="sym-1875231"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getLastValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 663 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getLastValue() const
```

Границы Ctags · строки 663–663

```
663 Возвращает mBuffer[SIZE - 1]
```

<a id="sym-1875232"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::resetBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 667 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::resetBackground(const ValueType & oldBackground,const ValueType & newBackground)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875344)

Комментарий исходника

```
@brief Replace inactive occurrences of @a oldBackground with @a newBackground,
and inactive occurrences of @a -oldBackground with @a -newBackground.
```

<a id="sym-1875233"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::negate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 669 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::negate()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875351) · [вариант 2](symbols-1876.md#sym-1875475) · [вариант 3](symbols-1876.md#sym-1875751)

<a id="sym-1875234"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::voxelizeActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 673 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::voxelizeActiveTiles(bool=true)
```

AST · строки 673–673

```
673 Пустое тело функции.
```

<a id="sym-1875235"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 675 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge(const LeafNode &)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875345)

<a id="sym-1875236"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 676 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge(const ValueType & tileValue,bool tileActive)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875347)

<a id="sym-1875237"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 678 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge(const LeafNode & other,const ValueType &,const ValueType &)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875346)

<a id="sym-1875238"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyUnion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 687 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyUnion(const LeafNode<OtherType,Log2Dim> & other,const bool preserveTiles=false)
```

Комментарий исходника

```
@brief Union this node's set of active values with the active values
of the other node, whose @c ValueType may be different. So a
resulting voxel will be active if either of the original voxels
were active.

@note This operation modifies only active states, not values.
```

<a id="sym-1875239"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyIntersection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 701 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyIntersection(const LeafNode<OtherType,Log2Dim> & other,const ValueType &)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875349)

Комментарий исходника

```
@brief Intersect this node's set of active values with the active values
of the other node, whose @c ValueType may be different. So a
resulting voxel will be active only if both of the original voxels
were active.

@details The last dummy argument is required to match the signature
for InternalNode::topologyIntersection.

@note This operation modifies only active states, not
values. Also note that this operation can result in all voxels
being inactive so consider subsequently calling prune.
```

<a id="sym-1875240"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyDifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 715 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyDifference(const LeafNode<OtherType,Log2Dim> & other,const ValueType &)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875350)

Комментарий исходника

```
@brief Difference this node's set of active values with the active values
of the other node, whose @c ValueType may be different. So a
resulting voxel will be active only if the original voxel is
active in this LeafNode and inactive in the other LeafNode.

@details The last dummy argument is required to match the signature
for InternalNode::topologyDifference.

@note This operation modifies only active states, not values.
Also, because it can deactivate all of this node's voxels,
consider subsequently calling prune.
```

<a id="sym-1875241"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 718 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine(const LeafNode & other,CombineOp & op)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875352) · [вариант 2](symbols-1876.md#sym-1875631) · [вариант 3](symbols-1876.md#sym-1875904)

<a id="sym-1875242"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 720 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine(const ValueType & value,bool valueIsActive,CombineOp & op)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875353)

<a id="sym-1875243"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 723 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2(const LeafNode & other,const OtherType &,bool valueIsActive,CombineOp &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875354) · [вариант 2](symbols-1876.md#sym-1875633) · [вариант 3](symbols-1876.md#sym-1875906)

<a id="sym-1875244"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 725 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2(const ValueType &,const OtherNodeT & other,bool valueIsActive,CombineOp &)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875355)

<a id="sym-1875245"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 727 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2(const LeafNode & b0,const OtherNodeT & b1,CombineOp &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875356) · [вариант 2](symbols-1876.md#sym-1875635) · [вариант 3](symbols-1876.md#sym-1875908)

<a id="sym-1875246"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::prune

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 731 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::prune(const ValueType &=zeroVal<ValueType> ())
```

AST · строки 731–731

```
731 Пустое тело функции.
```

<a id="sym-1875247"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 732 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addLeaf(LeafNode *)
```

AST · строки 732–732

```
732 Пустое тело функции.
```

<a id="sym-1875248"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 734 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addLeafAndCache(LeafNode *,AccessorT &)
```

AST · строки 734–734

```
734 Пустое тело функции.
```

<a id="sym-1875249"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::stealNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 736 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::stealNode(const Coord &,const ValueType &,bool)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 736–736

```
736 Возвращает nullptr
```

<a id="sym-1875250"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 738 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeNode(const Coord &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 738–738

```
738 Возвращает nullptr
```

<a id="sym-1875251"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 740 · function

```
const NodeT * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstNode(const Coord &) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 740–740

```
740 Возвращает nullptr
```

<a id="sym-1875252"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 741 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getNodes(ArrayT &) const
```

AST · строки 741–741

```
741 Пустое тело функции.
```

<a id="sym-1875253"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::stealNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 742 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::stealNodes(ArrayT &,const ValueType &,bool)
```

AST · строки 742–742

```
742 Пустое тело функции.
```

<a id="sym-1875254"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 745 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile(Index level,const Coord &,const ValueType &,bool)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875341)

<a id="sym-1875255"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 746 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile(Index offset,const ValueType &,bool)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875342)

<a id="sym-1875256"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTileAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 748 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTileAndCache(Index,const Coord &,const ValueType &,bool,AccessorT &)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875343)

<a id="sym-1875257"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::touchLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 752 · function

```
LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::touchLeaf(const Coord &)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 752–752

```
752 Возвращает this
```

<a id="sym-1875258"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::touchLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 754 · function

```
LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::touchLeafAndCache(const Coord &,AccessorT &)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 754–754

```
754 Возвращает this
```

<a id="sym-1875259"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeNodeAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 756 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeNodeAndCache(const Coord &,AccessorT &)
```

AST с фрагментами · строки 756–762

```
758 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN if (!(std::is_same<NodeT, LeafNode>::value))
759 Возвращает nullptr
760 Возвращает reinterpret_cast<NodeT*>(this)
761 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1875260"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 763 · function

```
LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeaf(const Coord &)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 763–763

```
763 Возвращает this
```

<a id="sym-1875261"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 765 · function

```
LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeafAndCache(const Coord &,AccessorT &)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 765–765

```
765 Возвращает this
```

<a id="sym-1875262"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 769 · function

```
const LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstLeaf(const Coord &) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 769–769

```
769 Возвращает this
```

<a id="sym-1875263"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 771 · function

```
const LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstLeafAndCache(const Coord &,AccessorT &) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 771–771

```
771 Возвращает this
```

<a id="sym-1875264"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 773 · function

```
const LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeafAndCache(const Coord &,AccessorT &) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 773–773

```
773 Возвращает this
```

<a id="sym-1875265"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 774 · function

```
const LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeaf(const Coord &) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 774–774

```
774 Возвращает this
```

<a id="sym-1875266"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstNodeAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 776 · function

```
const NodeT * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstNodeAndCache(const Coord &,AccessorT &) const
```

AST с фрагментами · строки 776–782

```
778 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN if (!(std::is_same<NodeT, LeafNode>::value))
779 Возвращает nullptr
780 Возвращает reinterpret_cast<const NodeT*>(this)
781 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1875267"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isConstant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 794 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isConstant(ValueType & firstValue,bool & state,const ValueType & tolerance=zeroVal<ValueType> ()) const
```

[Разбор связанной реализации](symbols-1876.md#sym-1875336)

Комментарий исходника

```
Return @c true if all of this node's values have the same active state
and are in the range this->getFirstValue() +/- @a tolerance.


@param firstValue  Is updated with the first value of this leaf node.
@param state       Is updated with the state of all values IF method
returns @c true. Else the value is undefined!
@param tolerance   The tolerance used to determine if values are
approximately equal to the for value.
```

<a id="sym-1875268"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isConstant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 808 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isConstant(ValueType & minValue,ValueType & maxValue,bool & state,const ValueType & tolerance=zeroVal<ValueType> ()) const
```

[Разбор связанной реализации](symbols-1876.md#sym-1875337)

Комментарий исходника

```
Return @c true if all of this node's values have the same active state
and the range (@a maxValue - @a minValue) < @a tolerance.

@param minValue  Is updated with the minimum of all values IF method
returns @c true. Else the value is undefined!
@param maxValue  Is updated with the maximum of all values IF method
returns @c true. Else the value is undefined!
@param state     Is updated with the state of all values IF method
returns @c true. Else the value is undefined!
@param tolerance The tolerance used to determine if values are
approximately constant.
```

<a id="sym-1875269"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 826 · prototype

```
ValueType openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianAll(ValueType * tmp=nullptr) const
```

Комментарий исходника

```
@brief Computes the median value of all the active AND inactive voxels in this node.
@return The median value of all values in this node.

@param tmp Optional temporary storage that can hold at least NUM_VALUES values
Use of this temporary storage can improve performance
when this method is called multiple times.

@note If tmp = this->buffer().data() then the median
value is computed very efficiently (in place) but
the voxel values in this node are re-shuffled!

@warning If tmp != nullptr then it is the responsibility of
the client code that it points to enough memory to
hold NUM_VALUES elements of type ValueType.
```

<a id="sym-1875270"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 842 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOn(ValueType & value,ValueType * tmp=nullptr) const
```

Комментарий исходника

```
@brief Computes the median value of all the active voxels in this node.
@return The number of active voxels.

@param value If the return value is non zero @a value is updated
with the median value.

@param tmp Optional temporary storage that can hold at least
as many values as there are active voxels in this node.
Use of this temporary storage can improve performance
when this method is called multiple times.

@warning If tmp != nullptr then it is the responsibility of
the client code that it points to enough memory to
hold the number of active voxels of type ValueType.
```

<a id="sym-1875271"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 858 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOff(ValueType & value,ValueType * tmp=nullptr) const
```

Комментарий исходника

```
@brief Computes the median value of all the inactive voxels in this node.
@return The number of inactive voxels.

@param value If the return value is non zero @a value is updated
with the median value.

@param tmp Optional temporary storage that can hold at least
as many values as there are inactive voxels in this node.
Use of this temporary storage can improve performance
when this method is called multiple times.

@warning If tmp != nullptr then it is the responsibility of
the client code that it points to enough memory to
hold the number of inactive voxels of type ValueType.
```

<a id="sym-1875272"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isInactive

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 861 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isInactive() const
```

Возвращает результат mValueMask.isOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 861–861

```
861 Возвращает mValueMask.isOff()
```

<a id="sym-1875273"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 870 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueUnsafe(Index offset) const
```

Возвращает результат this->getValue с аргументами offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 870–870

```
870 Возвращает this->getValue(offset)
```

<a id="sym-1875274"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 872 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueUnsafe(Index offset,ValueType & value) const
```

Возвращает результат this->probeValue с аргументами offset, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 872–872

```
872 Возвращает this->probeValue(offset, value)
```

<a id="sym-1875275"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveStateUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 874 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveStateUnsafe(Index offset,bool on)
```

Передаёт управление this->setActiveState с аргументами offset, on. Сам вызов записан как отдельная инструкция.

AST · строки 874–874

```
874 Вызывает this->setActiveState(offset, on)
```

<a id="sym-1875276"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnlyUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 876 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnlyUnsafe(Index offset,const ValueType & value)
```

Возвращает результат this->setValueOnly с аргументами offset, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 876–876

```
876 Возвращает this->setValueOnly(offset, value)
```

<a id="sym-1875277"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 878 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnUnsafe(Index offset)
```

Передаёт управление this->setValueOn с аргументами offset. Сам вызов записан как отдельная инструкция.

AST · строки 878–878

```
878 Вызывает this->setValueOn(offset)
```

<a id="sym-1875278"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 880 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnUnsafe(Index offset,const ValueType & value)
```

Передаёт управление this->setValueOn с аргументами offset, value. Сам вызов записан как отдельная инструкция.

AST · строки 880–880

```
880 Вызывает this->setValueOn(offset, value)
```

<a id="sym-1875279"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOffUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 882 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOffUnsafe(Index offset)
```

Передаёт управление this->setValueOff с аргументами offset. Сам вызов записан как отдельная инструкция.

AST · строки 882–882

```
882 Вызывает this->setValueOff(offset)
```

<a id="sym-1875280"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOffUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 884 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOffUnsafe(Index offset,const ValueType & value)
```

Передаёт управление this->setValueOff с аргументами offset, value. Сам вызов записан как отдельная инструкция.

AST · строки 884–884

```
884 Вызывает this->setValueOff(offset, value)
```

<a id="sym-1875281"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 909 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOn(Index n) const
```

Возвращает результат mValueMask.isOn с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 909–909

```
909 Возвращает mValueMask.isOn(n)
```

<a id="sym-1875282"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 910 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOn() const
```

Возвращает результат mValueMask.isOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 910–910

```
910 Возвращает mValueMask.isOn()
```

<a id="sym-1875283"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 911 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOff(Index n) const
```

Возвращает результат mValueMask.isOff с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 911–911

```
911 Возвращает mValueMask.isOff(n)
```

<a id="sym-1875284"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 912 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOff() const
```

Возвращает результат mValueMask.isOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 912–912

```
912 Возвращает mValueMask.isOff()
```

<a id="sym-1875285"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 913 · function

```
const NodeMaskType & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueMask() const
```

Границы Ctags · строки 913–913

```
913 Возвращает mValueMask
```

<a id="sym-1875286"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 914 · function

```
NodeMaskType & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueMask()
```

Границы Ctags · строки 914–914

```
914 Возвращает mValueMask
```

<a id="sym-1875287"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::valueMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 915 · function

```
const NodeMaskType & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::valueMask() const
```

Границы Ctags · строки 915–915

```
915 Возвращает mValueMask
```

<a id="sym-1875288"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 916 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMask(const NodeMaskType & mask)
```

Выполняет присваивание mValueMask из mask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 916–916

```
916 Записывает в mValueMask значение mask
```

<a id="sym-1875289"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isChildMaskOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 917 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isChildMaskOn(Index) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 917–917

```
917 Возвращает false
```

<a id="sym-1875290"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isChildMaskOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 918 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isChildMaskOff(Index) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 918–918

```
918 Возвращает true
```

<a id="sym-1875291"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isChildMaskOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 919 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isChildMaskOff() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 919–919

```
919 Возвращает true
```

<a id="sym-1875292"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 921 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMask(Index n,bool on)
```

Передаёт управление mValueMask.set с аргументами n, on. Сам вызов записан как отдельная инструкция.

AST · строки 921–921

```
921 Вызывает mValueMask.set(n, on)
```

<a id="sym-1875293"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMaskOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 922 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMaskOn(Index n)
```

Передаёт управление mValueMask.setOn с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 922–922

```
922 Вызывает mValueMask.setOn(n)
```

<a id="sym-1875294"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMaskOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 923 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMaskOff(Index n)
```

Передаёт управление mValueMask.setOff с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 923–923

```
923 Вызывает mValueMask.setOff(n)
```

<a id="sym-1875295"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::skipCompressedValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 925 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::skipCompressedValues(bool seekable,std::istream &,bool fromHalf)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875327)

<a id="sym-1875296"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::evalNodeOrigin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 928 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::evalNodeOrigin(Coord & xyz)
```

AST · строки 928–928

```
928 Обновляет xyz операцией &= с ~(DIM - 1)
```

<a id="sym-1875297"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 961 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 961–965

```
961 Инициализирует — : mValueMask(),//default is off! mOrigin(0, 0, 0)
964 Пустое тело функции.
```

<a id="sym-1875298"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 970 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const Coord & xyz,const ValueType & val,bool active)
```

AST · строки 970–975

```
970 Инициализирует — : mBuffer(val), mValueMask(active), mOrigin(xyz & (~(DIM - 1)))
974 Пустое тело функции.
```

<a id="sym-1875299"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 980 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(PartialCreate,const Coord & xyz,const ValueType & val,bool active)
```

AST · строки 980–985

```
980 Инициализирует — : mBuffer(PartialCreate(), val), mValueMask(active), mOrigin(xyz & (~(DIM - 1)))
984 Пустое тело функции.
```

<a id="sym-1875300"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 990 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode & other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 990–996

```
991 Инициализирует — : mBuffer(other.mBuffer) , mValueMask(other.valueMask()) , mOrigin(other.mOrigin) , mTransientData(other.mTransientData)
995 Пустое тело функции.
```

<a id="sym-1875301"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1003 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode<OtherValueType,Log2Dim> & other)
```

AST · строки 1003–1016

```
1004 Инициализирует — : mValueMask(other.valueMask()) , mOrigin(other.mOrigin) , mTransientData(other.mTransientData)
1008 Операция — struct Local { /// @todo Consider using a value conversion functor passed as an argument instead. static inline ValueType convertValue(const OtherValueType& val) { return ValueType(val); } }
1013 Цикл — for (Index i = 0; i < SIZE; ++i)
1014   Записывает в mBuffer[i] значение Local::convertValue(other.mBuffer[i])
```

<a id="sym-1875302"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode::Local::convertValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1010 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode::Local::convertValue(const OtherValueType & val)
```

Возвращает результат ValueType с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1010–1010

```
1010 Возвращает ValueType(val)
```

<a id="sym-1875303"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1022 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode<OtherValueType,Log2Dim> & other,const ValueType & background,TopologyCopy)
```

AST · строки 1022–1029

```
1024 Инициализирует — : mBuffer(background) , mValueMask(other.valueMask()) , mOrigin(other.mOrigin) , mTransientData(other.mTransientData)
1028 Пустое тело функции.
```

<a id="sym-1875304"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1035 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode<OtherValueType,Log2Dim> & other,const ValueType & offValue,const ValueType & onValue,TopologyCopy)
```

AST · строки 1035–1044

```
1037 Инициализирует — : mValueMask(other.valueMask()) , mOrigin(other.mOrigin) , mTransientData(other.mTransientData)
1041 Цикл — for (Index i = 0; i < SIZE; ++i)
1042   Записывает в mBuffer[i] значение (mValueMask.isOn(i) ? onValue : offValue)
```

<a id="sym-1875305"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::~LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1049 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::~LeafNode()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 1049–1051

```
1050 Пустое тело функции.
```

<a id="sym-1875306"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1056 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::str() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 1056–1061

```
1058 Объявляет — std::ostringstream ostr;
1059 Операция — ostr << "LeafNode @" << mOrigin << ": " << mBuffer
1060 Возвращает ostr.str()
```

<a id="sym-1875307"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::coordToOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1069 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::coordToOffset(const Coord & xyz)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 1069–1075

```
1071 Вызывает OPENVDB_ASSERT((xyz[0] & (DIM-1u)) < DIM && (xyz[1] & (DIM-1u)) < DIM && (xyz[2] & (DIM-1u)) < DIM)
1072 Возвращает ((xyz[0] & (DIM-1u)) << 2*Log2Dim) + ((xyz[1] & (DIM-1u)) << Log2Dim) + (xyz[2] & (DIM-1u))
```

<a id="sym-1875308"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToLocalCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1079 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToLocalCoord(Index n)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 1079–1088

```
1081 Вызывает OPENVDB_ASSERT(n<(1<< 3*Log2Dim))
1082 Объявляет — Coord xyz;
1083 Вызывает xyz.setX(n >> 2*Log2Dim)
1084 Обновляет n операцией &= с ((1<<2*Log2Dim)-1)
1085 Вызывает xyz.setY(n >> Log2Dim)
1086 Вызывает xyz.setZ(n & ((1<<Log2Dim)-1))
1087 Возвращает xyz
```

<a id="sym-1875309"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToGlobalCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1093 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToGlobalCoord(Index n) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 1093–1096

```
1095 Возвращает (this->offsetToLocalCoord(n) + this->origin())
```

<a id="sym-1875310"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1104 · function

```
const ValueT & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue(const Coord & xyz) const
```

AST · строки 1104–1107

```
1106 Возвращает this->getValue(LeafNode::coordToOffset(xyz))
```

<a id="sym-1875311"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1111 · function

```
const ValueT & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue(Index offset) const
```

AST · строки 1111–1115

```
1113 Вызывает OPENVDB_ASSERT(offset < SIZE)
1114 Возвращает mBuffer[offset]
```

<a id="sym-1875312"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1120 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue(const Coord & xyz,ValueType & val) const
```

AST · строки 1120–1123

```
1122 Возвращает this->probeValue(LeafNode::coordToOffset(xyz), val)
```

<a id="sym-1875313"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1127 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue(Index offset,ValueType & val) const
```

AST · строки 1127–1132

```
1129 Вызывает OPENVDB_ASSERT(offset < SIZE)
1130 Записывает в val значение mBuffer[offset]
1131 Возвращает mValueMask.isOn(offset)
```

<a id="sym-1875314"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1137 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff(const Coord & xyz,const ValueType & val)
```

AST · строки 1137–1140

```
1139 Вызывает this->setValueOff(LeafNode::coordToOffset(xyz), val)
```

<a id="sym-1875315"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1144 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff(Index offset,const ValueType & val)
```

AST · строки 1144–1149

```
1146 Вызывает OPENVDB_ASSERT(offset < SIZE)
1147 Вызывает mBuffer.setValue(offset, val)
1148 Вызывает mValueMask.setOff(offset)
```

<a id="sym-1875316"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1154 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveState(const Coord & xyz,bool on)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 1154–1157

```
1156 Вызывает mValueMask.set(this->coordToOffset(xyz), on)
```

<a id="sym-1875317"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1162 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnly(const Coord & xyz,const ValueType & val)
```

AST · строки 1162–1165

```
1164 Вызывает this->setValueOnly(LeafNode::coordToOffset(xyz), val)
```

<a id="sym-1875318"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1169 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnly(Index offset,const ValueType & val)
```

AST · строки 1169–1172

```
1171 Вызывает OPENVDB_ASSERT(offset<SIZE)
1171 Вызывает mBuffer.setValue(offset, val)
```

<a id="sym-1875319"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1180 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::clip(const CoordBBox & clipBBox,const T & background)
```

AST · строки 1180–1212

```
1182 Объявляет — CoordBBox nodeBBox = this->getNodeBoundingBox();
1183 Если (!clipBBox.hasOverlap(nodeBBox))
1185   Вызывает this->fill(background, /*active=*/false)
1186 Иначе
1186   Если (clipBBox.isInside(nodeBBox))
1188     Завершает вызов без значения
1195 Объявляет — NodeMaskType mask;
1196 Вызывает nodeBBox.intersect(clipBBox)
1197 Объявляет — Coord xyz;
1198 Объявляет — int &x = xyz.x(), &y = xyz.y(), &z = xyz.z();
1199 Цикл — for (x = nodeBBox.min().x(); x <= nodeBBox.max().x(); ++x)
1200   Цикл — for (y = nodeBBox.min().y(); y <= nodeBBox.max().y(); ++y)
1201     Цикл — for (z = nodeBBox.min().z(); z <= nodeBBox.max().z(); ++z)
1202       Вызывает mask.setOn(static_cast<Index32>(this->coordToOffset(xyz)))
1209 Цикл — for (MaskOffIterator maskIter = mask.beginOff(); maskIter; ++maskIter)
1210   Вызывает this->setValueOff(maskIter.pos(), background)
```

<a id="sym-1875320"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1220 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill(const CoordBBox & bbox,const ValueType & value,bool active)
```

AST · строки 1220–1239

```
1222 Если (!this->allocate())
1222   Завершает вызов без значения
1224 Объявляет — auto clippedBBox = this->getNodeBoundingBox();
1225 Вызывает clippedBBox.intersect(bbox)
1226 Если (!clippedBBox)
1226   Завершает вызов без значения
1228 Цикл — for (Int32 x = clippedBBox.min().x(); x <= clippedBBox.max().x(); ++x)
1229   Объявляет — const Index offsetX = (x & (DIM-1u)) << 2*Log2Dim;
1230   Цикл — for (Int32 y = clippedBBox.min().y(); y <= clippedBBox.max().y(); ++y)
1231     Объявляет — const Index offsetXY = offsetX + ((y & (DIM-1u)) << Log2Dim);
1232     Цикл — for (Int32 z = clippedBBox.min().z(); z <= clippedBBox.max().z(); ++z)
1233       Объявляет — const Index offset = offsetXY + (z & (DIM-1u));
1234       Записывает в mBuffer[offset] значение value
1235       Вызывает mValueMask.set(offset, active)
```

<a id="sym-1875321"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1243 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill(const ValueType & value)
```

Передаёт управление mBuffer.fill с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1243–1246

```
1245 Вызывает mBuffer.fill(value)
```

<a id="sym-1875322"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1250 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill(const ValueType & value,bool active)
```

AST · строки 1250–1254

```
1252 Вызывает mBuffer.fill(value)
1253 Вызывает mValueMask.set(active)
```

<a id="sym-1875323"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyToDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1263 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyToDense(const CoordBBox & bbox,DenseT & dense) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 1263–1284

```
1265 Вызывает mBuffer.loadValues()
1267 Операция — using DenseValueType = typename DenseT::ValueType;
1269 Объявляет — const size_t xStride = dense.xStride(), yStride = dense.yStride(), zStride = dense.zStride();
1270 Объявляет — const Coord& min = dense.bbox().min();
1271 Объявляет — DenseValueType* t0 = dense.data() + zStride * (bbox.min()[2] - min[2]);
1272 Объявляет — const T* s0 = &mBuffer[bbox.min()[2] & (DIM-1u)];
1273 Цикл — for (Int32 x = bbox.min()[0], ex = bbox.max()[0] + 1; x < ex; ++x)
1274   Объявляет — DenseValueType* t1 = t0 + xStride * (x - min[0]);
1275   Объявляет — const T* s1 = s0 + ((x & (DIM-1u)) << 2*Log2Dim);
1276   Цикл — for (Int32 y = bbox.min()[1], ey = bbox.max()[1] + 1; y < ey; ++y)
1277     Объявляет — DenseValueType* t2 = t1 + yStride * (y - min[1]);
1278     Объявляет — const T* s2 = s1 + ((y & (DIM-1u)) << Log2Dim);
1279     Цикл — for (Int32 z = bbox.min()[2], ez = bbox.max()[2] + 1; z < ez; ++z, t2 += zStride)
1280       Записывает в *t2 значение DenseValueType(*s2++)
```

<a id="sym-1875324"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyFromDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1290 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyFromDense(const CoordBBox & bbox,const DenseT & dense,const ValueType & background,const ValueType & tolerance)
```

AST · строки 1290–1319

```
1293 Если (!this->allocate())
1293   Завершает вызов без значения
1295 Операция — using DenseValueType = typename DenseT::ValueType;
1297 Объявляет — const size_t xStride = dense.xStride(), yStride = dense.yStride(), zStride = dense.zStride();
1298 Объявляет — const Coord& min = dense.bbox().min();
1300 Объявляет — const DenseValueType* s0 = dense.data() + zStride * (bbox.min()[2] - min[2]);
1301 Объявляет — const Int32 n0 = bbox.min()[2] & (DIM-1u);
1302 Цикл — for (Int32 x = bbox.min()[0], ex = bbox.max()[0]+1; x < ex; ++x)
1303   Объявляет — const DenseValueType* s1 = s0 + xStride * (x - min[0]);
1304   Объявляет — const Int32 n1 = n0 + ((x & (DIM-1u)) << 2*LOG2DIM);
1305   Цикл — for (Int32 y = bbox.min()[1], ey = bbox.max()[1]+1; y < ey; ++y)
1306     Объявляет — const DenseValueType* s2 = s1 + yStride * (y - min[1]);
1307     Объявляет — Int32 n2 = n1 + ((y & (DIM-1u)) << LOG2DIM);
1308     Цикл — for (Int32 z = bbox.min()[2], ez = bbox.max()[2]+1; z < ez; ++z, ++n2, s2 += zStride)
1309       Если (math::isApproxEqual(background, ValueType(*s2), tolerance))
1310         Вызывает mValueMask.setOff(n2)
1311         Записывает в mBuffer[n2] значение background
1312       Иначе
1313         Вызывает mValueMask.setOn(n2)
1314         Записывает в mBuffer[n2] значение ValueType(*s2)
```

<a id="sym-1875325"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1327 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readTopology(std::istream & is,bool)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

Передаёт управление mValueMask.load с аргументами is. Сам вызов записан как отдельная инструкция.

AST · строки 1327–1330

```
1329 Вызывает mValueMask.load(is)
```

<a id="sym-1875326"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1335 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeTopology(std::ostream & os,bool) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

Передаёт управление mValueMask.save с аргументами os. Сам вызов записан как отдельная инструкция.

AST · строки 1335–1338

```
1337 Вызывает mValueMask.save(os)
```

<a id="sym-1875327"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::skipCompressedValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1347 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::skipCompressedValues(bool seekable,std::istream & is,bool fromHalf)
```

AST · строки 1347–1358

```
1349 Если (seekable)
1351   Вызывает io::readCompressedValues<ValueType, NodeMaskType>( is, nullptr, SIZE, mValueMask, fromHalf)
1353 Иначе
1355   Объявляет — Buffer temp;
1356   Вызывает io::readCompressedValues(is, temp.mData, SIZE, mValueMask, fromHalf)
```

<a id="sym-1875328"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1363 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers(std::istream & is,bool fromHalf)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 1363–1366

```
1365 Вызывает this->readBuffers(is, CoordBBox::inf(), fromHalf)
```

<a id="sym-1875329"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1371 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers(std::istream & is,const CoordBBox & clipBBox,bool fromHalf)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST с фрагментами · строки 1371–1446

```
1373 Вызывает io::checkFormatVersion(is)
1375 Объявляет — SharedPtr<io::StreamMetadata> meta = io::getStreamMetadataPtr(is);
1376 Объявляет — const bool seekable = meta && meta->seekable();
1378 Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
1379   Объявляет — std::streamoff maskpos = is.tellg();
1382 Если (seekable)
1384   Вызывает mValueMask.seek(is)
1385 Иначе
1387   Вызывает mValueMask.load(is)
1390 Объявляет — int8_t numBuffers = 1;
1392 Объявляет — CoordBBox nodeBBox = this->getNodeBoundingBox();
1393 Если (!clipBBox.hasOverlap(nodeBBox))
1395   Вызывает skipCompressedValues(seekable, is, fromHalf)
1396   Вызывает mValueMask.setOff()
1397   Вызывает mBuffer.setOutOfCore(false)
1398 Иначе
1399   Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
1404     Объявляет — io::MappedFile::Ptr mappedFile = io::getMappedFilePtr(is);
1405     Объявляет — const bool delayLoad = ((mappedFile.get() != nullptr) && clipBBox.isInside(nodeBBox));
1407     Если (delayLoad)
1410       Вызывает mBuffer.enableOutOfCore(meta, is.tellg(), mappedFile, maskpos)
1412       Вызывает skipCompressedValues(seekable, is, fromHalf)
1413     Иначе
1414       Операция — #endif
1415       Вызывает mBuffer.allocate()
1416       Вызывает io::readCompressedValues(is, mBuffer.mData, SIZE, mValueMask, fromHalf)
1417       Вызывает mBuffer.setOutOfCore(false)
1420       Объявляет — T background = zeroVal<T>();
1421       Если (const void* bgPtr = io::getGridBackgroundValuePtr(is))
1422         Записывает в background значение *static_cast<const T*>(bgPtr)
1424       Вызывает this->clip(clipBBox, background)
1425       Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
1426         Фрагмент с неоднозначным синтаксисом — }
1430     Если (numBuffers > 1)
1433       Объявляет — const bool zipped = io::getDataCompression(is) & io::COMPRESS_ZIP;
1434       Объявляет — Buffer temp;
1435       Цикл — for (int i = 1; i < numBuffers; ++i)
1436         Если (fromHalf)
1437           Вызывает io::HalfReader<io::RealToHalf<T>::isReal, T>::read(is, temp.mData, SIZE, zipped)
1438         Иначе
1439           Вызывает io::readData<T>(is, temp.mData, SIZE, zipped)
1445     Если (meta)
1445       Вызывает meta->setLeaf(meta->leaf() + 1)
```

<a id="sym-1875330"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1451 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeBuffers(std::ostream & os,bool toHalf) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 1451–1460

```
1454 Вызывает mValueMask.save(os)
1456 Вызывает mBuffer.loadValues()
1458 Вызывает io::writeCompressedValues(os, mBuffer.mData, SIZE, mValueMask, /*childMask=*/NodeMaskType(), toHalf)
```

<a id="sym-1875331"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1468 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator ==(const LeafNode & other) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 1468–1473

```
1470 Возвращает mOrigin == other.mOrigin && mValueMask == other.valueMask() && mBuffer == other.mBuffer
```

<a id="sym-1875332"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1478 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsage() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 1478–1483

```
1482 Возвращает sizeof(*this) + mBuffer.memUsage() - sizeof(mBuffer)
```

<a id="sym-1875333"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsageIfLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1488 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsageIfLoaded() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 1488–1493

```
1492 Возвращает sizeof(*this) + mBuffer.memUsageIfLoaded() - sizeof(mBuffer)
```

<a id="sym-1875334"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::evalActiveBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1498 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::evalActiveBoundingBox(CoordBBox & bbox,bool visitVoxels) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 1498–1510

```
1500 Объявляет — CoordBBox this_bbox = this->getNodeBoundingBox();
1501 Если (bbox.isInside(this_bbox))
1501   Завершает вызов без значения
1502 Если (ValueOnCIter iter = this->cbeginValueOn())
1503   Если (visitVoxels)
1504     Вызывает this_bbox.reset()
1505     Цикл — for(; iter; ++iter)
1505       Вызывает this_bbox.expand(this->offsetToLocalCoord(iter.pos()))
1506     Вызывает this_bbox.translate(this->origin())
1508   Вызывает bbox.expand(this_bbox)
```

<a id="sym-1875335"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::hasSameTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1516 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::hasSameTopology(const LeafNode<OtherType,OtherLog2Dim> * other) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 1516–1520

```
1518 Вызывает OPENVDB_ASSERT(other)
1519 Возвращает (Log2Dim == OtherLog2Dim && mValueMask == other->getValueMask())
```

<a id="sym-1875336"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isConstant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1524 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isConstant(ValueType & firstValue,bool & state,const ValueType & tolerance) const
```

AST · строки 1524–1534

```
1528 Если (!mValueMask.isConstant(state))
1528   Возвращает false
1529 Записывает в firstValue значение mBuffer[0]
1530 Цикл — for (Index i = 1; i < SIZE; ++i)
1531   Если ( !math::isApproxEqual(mBuffer[i], firstValue, tolerance) )
1531     Возвращает false
1533 Возвращает true
```

<a id="sym-1875337"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isConstant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1538 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isConstant(ValueType & minValue,ValueType & maxValue,bool & state,const ValueType & tolerance) const
```

AST · строки 1538–1556

```
1543 Если (!mValueMask.isConstant(state))
1543   Возвращает false
1544 Записывает в minValue значение maxValue = mBuffer[0]
1545 Цикл — for (Index i = 1; i < SIZE; ++i)
1546   Объявляет — const T& v = mBuffer[i];
1547   Если (v < minValue)
1548     Если ((maxValue - v) > tolerance)
1548       Возвращает false
1549     Записывает в minValue значение v
1550   Иначе
1550     Если (v > maxValue)
1551       Если ((v - minValue) > tolerance)
1551         Возвращает false
1552       Записывает в maxValue значение v
1555 Возвращает true
```

<a id="sym-1875338"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1560 · function

```
T openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianAll(T * tmp) const
```

AST · строки 1560–1574

```
1562 Объявляет — std::unique_ptr<T[]> data(nullptr);
1563 Если (tmp == nullptr)
1564   Вызывает data.reset(new T[NUM_VALUES])
1565   Записывает в tmp значение data.get()
1567 Если (tmp != mBuffer.data())
1568   Объявляет — const T* src = mBuffer.data();
1569   Цикл — for (T* dst = tmp; dst-tmp < NUM_VALUES;)
1569     Записывает в *dst++ значение *src++
1571 Объявляет — static const size_t midpoint = (NUM_VALUES - 1) >> 1;
1572 Вызывает std::nth_element(tmp, tmp + midpoint, tmp + NUM_VALUES)
1573 Возвращает tmp[midpoint]
```

<a id="sym-1875339"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1578 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOn(T & value,T * tmp) const
```

AST · строки 1578–1598

```
1580 Объявляет — const Index count = mValueMask.countOn();
1581 Если (count == NUM_VALUES)
1582   Записывает в value значение this->medianAll(tmp)
1583   Возвращает NUM_VALUES
1584 Иначе
1584   Если (count == 0)
1585     Возвращает 0
1587 Объявляет — std::unique_ptr<T[]> data(nullptr);
1588 Если (tmp == nullptr)
1589   Вызывает data.reset(new T[count])
1590   Записывает в tmp значение data.get()
1592 Цикл — for (auto iter=this->cbeginValueOn(); iter; ++iter)
1592   Записывает в *tmp++ значение *iter
1593 Объявляет — T *begin = tmp - count;
1594 Объявляет — const size_t midpoint = (count - 1) >> 1;
1595 Вызывает std::nth_element(begin, begin + midpoint, tmp)
1596 Записывает в value значение begin[midpoint]
1597 Возвращает count
```

<a id="sym-1875340"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1602 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOff(T & value,T * tmp) const
```

AST · строки 1602–1622

```
1604 Объявляет — const Index count = mValueMask.countOff();
1605 Если (count == NUM_VALUES)
1606   Записывает в value значение this->medianAll(tmp)
1607   Возвращает NUM_VALUES
1608 Иначе
1608   Если (count == 0)
1609     Возвращает 0
1611 Объявляет — std::unique_ptr<T[]> data(nullptr);
1612 Если (tmp == nullptr)
1613   Вызывает data.reset(new T[count])
1614   Записывает в tmp значение data.get()
1616 Цикл — for (auto iter=this->cbeginValueOff(); iter; ++iter)
1616   Записывает в *tmp++ значение *iter
1617 Объявляет — T *begin = tmp - count;
1618 Объявляет — const size_t midpoint = (count - 1) >> 1;
1619 Вызывает std::nth_element(begin, begin + midpoint, tmp)
1620 Записывает в value значение begin[midpoint]
1621 Возвращает count
```

<a id="sym-1875341"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1629 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile(Index,const Coord & xyz,const ValueType & val,bool active)
```

AST · строки 1629–1632

```
1631 Вызывает this->addTile(this->coordToOffset(xyz), val, active)
```

<a id="sym-1875342"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1636 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile(Index offset,const ValueType & val,bool active)
```

AST · строки 1636–1641

```
1638 Вызывает OPENVDB_ASSERT(offset < SIZE)
1639 Вызывает setValueOnly(offset, val)
1640 Вызывает setActiveState(offset, active)
```

<a id="sym-1875343"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTileAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1646 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTileAndCache(Index level,const Coord & xyz,const ValueType & val,bool active,AccessorT &)
```

Передаёт управление this->addTile с аргументами level, xyz, val, active. Сам вызов записан как отдельная инструкция.

AST · строки 1646–1650

```
1649 Вызывает this->addTile(level, xyz, val, active)
```

<a id="sym-1875344"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::resetBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1658 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::resetBackground(const ValueType & oldBackground,const ValueType & newBackground)
```

AST · строки 1658–1674

```
1661 Если (!this->allocate())
1661   Завершает вызов без значения
1662 Если (math::isExactlyEqual(oldBackground, newBackground))
1662   Завершает вызов без значения
1664 Объявляет — typename NodeMaskType::OffIterator iter;
1666 Цикл — for (iter = this->mValueMask.beginOff(); iter; ++iter)
1667   Объявляет — ValueType &inactiveValue = mBuffer[iter.pos()];
1668   Если (math::isApproxEqual(inactiveValue, oldBackground))
1669     Записывает в inactiveValue значение newBackground
1670   Иначе
1670     Если (math::isApproxEqual(inactiveValue, math::negative(oldBackground)))
1671       Записывает в inactiveValue значение math::negative(newBackground)
```

<a id="sym-1875345"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1680 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge(const LeafNode & other)
```

AST с фрагментами · строки 1680–1695

```
1682 Если (!this->allocate())
1682   Завершает вызов без значения
1684 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN if (Policy == MERGE_NODES) return;
1686 Объявляет — typename NodeMaskType::OnIterator iter = other.valueMask().beginOn();
1687 Цикл — for (; iter; ++iter)
1688   Объявляет — const Index n = iter.pos();
1689   Если (mValueMask.isOff(n))
1690     Записывает в mBuffer[n] значение other.mBuffer[n]
1691     Вызывает mValueMask.setOn(n)
1694 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1875346"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1700 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge(const LeafNode & other,const ValueType &,const ValueType &)
```

AST · строки 1700–1704

```
1703 Вызывает this->template merge<Policy>(other)
```

<a id="sym-1875347"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1709 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge(const ValueType & tileValue,bool tileActive)
```

AST с фрагментами · строки 1709–1723

```
1711 Если (!this->allocate())
1711   Завершает вызов без значения
1713 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN if (Policy != MERGE_ACTIVE_STATES_AND_NODES) return;
1715 Если (!tileActive)
1715   Завершает вызов без значения
1717 Цикл — for (typename NodeMaskType::OffIterator iter = mValueMask.beginOff(); iter; ++iter)
1718   Объявляет — const Index n = iter.pos();
1719   Записывает в mBuffer[n] значение tileValue
1720   Вызывает mValueMask.setOn(n)
1722 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1875348"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyUnion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1729 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyUnion(const LeafNode<OtherType,Log2Dim> & other,bool)
```

AST · строки 1729–1732

```
1731 Обновляет mValueMask операцией |= с other.valueMask()
```

<a id="sym-1875349"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyIntersection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1737 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyIntersection(const LeafNode<OtherType,Log2Dim> & other,const ValueType &)
```

AST · строки 1737–1741

```
1740 Обновляет mValueMask операцией &= с other.valueMask()
```

<a id="sym-1875350"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyDifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1746 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyDifference(const LeafNode<OtherType,Log2Dim> & other,const ValueType &)
```

AST · строки 1746–1750

```
1749 Обновляет mValueMask операцией &= с !other.valueMask()
```

<a id="sym-1875351"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::negate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1754 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::negate()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 1754–1761

```
1756 Если (!this->allocate())
1756   Завершает вызов без значения
1758 Цикл — for (Index i = 0; i < SIZE; ++i)
1759   Записывает в mBuffer[i] значение -mBuffer[i]
```

<a id="sym-1875352"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1770 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine(const LeafNode & other,CombineOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 1770–1783

```
1772 Если (!this->allocate())
1772   Завершает вызов без значения
1774 Объявляет — CombineArgs<T> args;
1775 Цикл — for (Index i = 0; i < SIZE; ++i)
1776   Вызывает op(args.setARef(mBuffer[i]) .setAIsActive(mValueMask.isOn(i)) .setBRef(other.mBuffer[i]) .setBIsActive(other.valueMask().isOn(i)) .setResultRef(mBuffer[i]))
1781   Вызывает mValueMask.set(i, args.resultIsActive())
```

<a id="sym-1875353"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1789 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine(const ValueType & value,bool valueIsActive,CombineOp & op)
```

AST · строки 1789–1801

```
1791 Если (!this->allocate())
1791   Завершает вызов без значения
1793 Объявляет — CombineArgs<T> args;
1794 Вызывает args.setBRef(value).setBIsActive(valueIsActive)
1795 Цикл — for (Index i = 0; i < SIZE; ++i)
1796   Вызывает op(args.setARef(mBuffer[i]) .setAIsActive(mValueMask.isOn(i)) .setResultRef(mBuffer[i]))
1799   Вызывает mValueMask.set(i, args.resultIsActive())
```

<a id="sym-1875354"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1810 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2(const LeafNode & other,const OtherType & value,bool valueIsActive,CombineOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 1810–1823

```
1813 Если (!this->allocate())
1813   Завершает вызов без значения
1815 Объявляет — CombineArgs<T, OtherType> args;
1816 Вызывает args.setBRef(value).setBIsActive(valueIsActive)
1817 Цикл — for (Index i = 0; i < SIZE; ++i)
1818   Вызывает op(args.setARef(other.mBuffer[i]) .setAIsActive(other.valueMask().isOn(i)) .setResultRef(mBuffer[i]))
1821   Вызывает mValueMask.set(i, args.resultIsActive())
```

<a id="sym-1875355"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1829 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2(const ValueType & value,const OtherNodeT & other,bool valueIsActive,CombineOp & op)
```

AST · строки 1829–1842

```
1832 Если (!this->allocate())
1832   Завершает вызов без значения
1834 Объявляет — CombineArgs<T, typename OtherNodeT::ValueType> args;
1835 Вызывает args.setARef(value).setAIsActive(valueIsActive)
1836 Цикл — for (Index i = 0; i < SIZE; ++i)
1837   Вызывает op(args.setBRef(other.mBuffer[i]) .setBIsActive(other.valueMask().isOn(i)) .setResultRef(mBuffer[i]))
1840   Вызывает mValueMask.set(i, args.resultIsActive())
```

<a id="sym-1875356"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1848 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2(const LeafNode & b0,const OtherNodeT & b1,CombineOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFNODE_HAS_BEEN_INCLUDED
```

AST · строки 1848–1862

```
1850 Если (!this->allocate())
1850   Завершает вызов без значения
1852 Объявляет — CombineArgs<T, typename OtherNodeT::ValueType> args;
1853 Цикл — for (Index i = 0; i < SIZE; ++i)
1854   Вызывает mValueMask.set(i, b0.valueMask().isOn(i) || b1.valueMask().isOn(i))
1855   Вызывает op(args.setARef(b0.mBuffer[i]) .setAIsActive(b0.valueMask().isOn(i)) .setBRef(b1.mBuffer[i]) .setBIsActive(b1.valueMask().isOn(i)) .setResultRef(mBuffer[i]))
1860   Вызывает mValueMask.set(i, args.resultIsActive())
```

<a id="sym-1875357"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNode.h, строка 1870 · function

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::tree::operator <<(std::ostream & os,const typename LeafNode<T,Log2Dim>::Buffer & buf)
```

AST · строки 1870–1874

```
1872 Цикл — for (Index32 i = 0, N = buf.size(); i < N; ++i)
1872   Операция — os << buf.mData[i] << ", "
1873 Возвращает os
```

<a id="sym-1875358"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 62 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875297) · [вариант 2](symbols-1876.md#sym-1875573) · [вариант 3](symbols-1876.md#sym-1875849)

Комментарий исходника

```
Default constructor
```

<a id="sym-1875359"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 68 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const Coord & xyz,bool value=false,bool active=false)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875574) · [вариант 2](symbols-1876.md#sym-1875850)

Комментарий исходника

```
Constructor
@param xyz     the coordinates of a voxel that lies within the node
@param value   the initial value for all of this node's voxels
@param active  the active state to which to initialize all voxels
```

<a id="sym-1875360"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 71 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(PartialCreate,const Coord & xyz,bool value=false,bool active=false)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875575) · [вариант 2](symbols-1876.md#sym-1875851)

Комментарий исходника

```
"Partial creation" constructor used during file input
```

<a id="sym-1875361"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 74 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875300) · [вариант 2](symbols-1876.md#sym-1875576) · [вариант 3](symbols-1876.md#sym-1875852)

Комментарий исходника

```
Deep copy constructor
```

<a id="sym-1875362"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 77 · prototype

```
LeafNode & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator =(const LeafNode &)
```

Явное объявление · строки 77–77

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1875363"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 81 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode<OtherValueType,Log2Dim> & other)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875301)

Комментарий исходника

```
Value conversion copy constructor
```

<a id="sym-1875364"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 88 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const Coord & xyz,const NodeMaskType & mask,const Buffer & buff,const Index32 trans=0)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875580)

Комментарий исходника

```
@brief Construct a LeafNodeBool with its individual components
@param xyz  Leaf origin
@param mask  The ValueMask to copy
@param buff  The LeafBuffer to copy (also constructable from a ValueMask)
@param trans Transient data (ignored until ABI 9)
```

<a id="sym-1875365"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 96 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode<ValueType,Log2Dim> & other,bool offValue,bool onValue,TopologyCopy)
```

Комментарий исходника

```
@{
@brief Topology copy constructors
```

<a id="sym-1875366"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 98 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode<ValueType,Log2Dim> & other,bool background,TopologyCopy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1875367"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::~LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 102 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::~LeafNode()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875305) · [вариант 2](symbols-1876.md#sym-1875582) · [вариант 3](symbols-1876.md#sym-1875857)

Комментарий исходника

```
Destructor
```

<a id="sym-1875368"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::log2dim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 108 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::log2dim()
```

AST · строки 108–108

```
108 Возвращает Log2Dim
```

<a id="sym-1875369"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::dim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 110 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::dim()
```

AST · строки 110–110

```
110 Возвращает DIM
```

<a id="sym-1875370"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 111 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::size()
```

AST · строки 111–111

```
111 Возвращает SIZE
```

<a id="sym-1875371"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::numValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 112 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::numValues()
```

AST · строки 112–112

```
112 Возвращает SIZE
```

<a id="sym-1875372"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 113 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getLevel()
```

AST · строки 113–113

```
113 Возвращает LEVEL
```

<a id="sym-1875373"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getNodeLog2Dims

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 114 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getNodeLog2Dims(std::vector<Index> & dims)
```

Передаёт управление dims.push_back с аргументами Log2Dim. Сам вызов записан как отдельная инструкция.

AST · строки 114–114

```
114 Вызывает dims.push_back(Log2Dim)
```

<a id="sym-1875374"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getChildDim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 115 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getChildDim()
```

AST · строки 115–115

```
115 Возвращает 1
```

<a id="sym-1875375"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::leafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 117 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::leafCount()
```

AST · строки 117–117

```
117 Возвращает 1
```

<a id="sym-1875376"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 119 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::nodeCount(std::vector<Index64> &) const
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-1875377"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 121 · function

```
OPENVDB_DEPRECATED_MESSAGE ("Use input type std::vector<Index64> for nodeCount.")void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::nodeCount(std::vector<Index32> &) const
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-1875378"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::nonLeafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 122 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::nonLeafCount()
```

AST · строки 122–122

```
122 Возвращает 0
```

<a id="sym-1875379"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::onVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 125 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::onVoxelCount() const
```

Возвращает результат mValueMask.countOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает mValueMask.countOn()
```

<a id="sym-1875380"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 127 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offVoxelCount() const
```

Возвращает результат mValueMask.countOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает mValueMask.countOff()
```

<a id="sym-1875381"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::onLeafVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 128 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::onLeafVoxelCount() const
```

Возвращает результат onVoxelCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает onVoxelCount()
```

<a id="sym-1875382"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offLeafVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 129 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offLeafVoxelCount() const
```

Возвращает результат offVoxelCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает offVoxelCount()
```

<a id="sym-1875383"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::onTileCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 130 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::onTileCount()
```

AST · строки 130–130

```
130 Возвращает 0
```

<a id="sym-1875384"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offTileCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 131 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offTileCount()
```

AST · строки 131–131

```
131 Возвращает 0
```

<a id="sym-1875385"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isEmpty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 134 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isEmpty() const
```

Возвращает результат mValueMask.isOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает mValueMask.isOff()
```

<a id="sym-1875386"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 136 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isDense() const
```

Возвращает результат mValueMask.isOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает mValueMask.isOn()
```

<a id="sym-1875387"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isAllocated

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 140 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isAllocated() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 140–140

```
140 Возвращает true
```

<a id="sym-1875388"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::allocate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 144 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::allocate()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 144–144

```
144 Возвращает true
```

<a id="sym-1875389"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 147 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsage() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875332) · [вариант 2](symbols-1876.md#sym-1875583) · [вариант 3](symbols-1876.md#sym-1875858)

Комментарий исходника

```
Return the memory in bytes occupied by this node.
```

<a id="sym-1875390"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsageIfLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 148 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsageIfLoaded() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875333) · [вариант 2](symbols-1876.md#sym-1875584) · [вариант 3](symbols-1876.md#sym-1875859)

<a id="sym-1875391"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::evalActiveBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 153 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::evalActiveBoundingBox(CoordBBox & bbox,bool visitVoxels=true) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875334) · [вариант 2](symbols-1876.md#sym-1875585) · [вариант 3](symbols-1876.md#sym-1875860)

Комментарий исходника

```
Expand the given bounding box so that it includes this leaf node's active voxels.
If visitVoxels is false this LeafNode will be approximated as dense, i.e. with all
voxels active. Else the individual active voxels are visited to produce a tight bbox.
```

<a id="sym-1875392"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getNodeBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 157 · function

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getNodeBoundingBox() const
```

Возвращает результат CoordBBox::createCube с аргументами mOrigin, DIM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает CoordBBox::createCube(mOrigin, DIM)
```

<a id="sym-1875393"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setOrigin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 160 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setOrigin(const Coord & origin)
```

Выполняет присваивание mOrigin из origin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–160

```
160 Записывает в mOrigin значение origin
```

<a id="sym-1875394"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::origin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 163 · function

```
const Coord & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::origin() const
```

Границы Ctags · строки 163–163

```
163 Возвращает mOrigin
```

<a id="sym-1875395"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getOrigin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 164 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getOrigin(Coord & origin) const
```

Выполняет присваивание origin из mOrigin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–164

```
164 Записывает в origin значение mOrigin
```

<a id="sym-1875396"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getOrigin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 165 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getOrigin(Int32 & x,Int32 & y,Int32 & z) const
```

Передаёт управление mOrigin.asXYZ с аргументами x, y, z. Сам вызов записан как отдельная инструкция.

AST · строки 165–165

```
165 Вызывает mOrigin.asXYZ(x, y, z)
```

<a id="sym-1875397"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::coordToOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 169 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::coordToOffset(const Coord & xyz)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875307) · [вариант 2](symbols-1876.md#sym-1875588) · [вариант 3](symbols-1876.md#sym-1875863)

Комментарий исходника

```
Return the linear table offset of the given global or local coordinates.
```

<a id="sym-1875398"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToLocalCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 172 · prototype

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToLocalCoord(Index n)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875308) · [вариант 2](symbols-1876.md#sym-1875589) · [вариант 3](symbols-1876.md#sym-1875864)

Комментарий исходника

```
@brief Return the local coordinates for a linear table offset,
where offset 0 has coordinates (0, 0, 0).
```

<a id="sym-1875399"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToGlobalCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 174 · prototype

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToGlobalCoord(Index n) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875309) · [вариант 2](symbols-1876.md#sym-1875590) · [вариант 3](symbols-1876.md#sym-1875865)

Комментарий исходника

```
Return the global coordinates for a linear table offset.
```

<a id="sym-1875400"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::transientData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 177 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::transientData() const
```

AST · строки 177–177

```
177 Возвращает mTransientData
```

<a id="sym-1875401"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setTransientData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 179 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setTransientData(Index32 transientData)
```

Выполняет присваивание mTransientData из transientData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–179

```
179 Записывает в mTransientData значение transientData
```

<a id="sym-1875402"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 182 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::str() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875306) · [вариант 2](symbols-1876.md#sym-1875587) · [вариант 3](symbols-1876.md#sym-1875862)

Комментарий исходника

```
Return a string representation of this node.
```

<a id="sym-1875403"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::hasSameTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 187 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::hasSameTopology(const LeafNode<OtherType,OtherLog2Dim> * other) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875335) · [вариант 2](symbols-1876.md#sym-1875586) · [вариант 3](symbols-1876.md#sym-1875861)

Комментарий исходника

```
@brief Return @c true if the given node (which may have a different @c ValueType
than this node) has the same active value topology as this node.
```

<a id="sym-1875404"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 190 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator ==(const LeafNode &) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875331) · [вариант 2](symbols-1876.md#sym-1875596) · [вариант 3](symbols-1876.md#sym-1875871)

Комментарий исходника

```
Check for buffer equivalence by value.
```

<a id="sym-1875405"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 191 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator !=(const LeafNode &) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875123) · [вариант 2](symbols-1876.md#sym-1875597) · [вариант 3](symbols-1876.md#sym-1875872)

<a id="sym-1875406"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::swap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 198 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::swap(Buffer & other)
```

Передаёт управление mBuffer.swap с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 198–198

```
198 Вызывает mBuffer.swap(other)
```

<a id="sym-1875407"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::buffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 199 · function

```
const Buffer & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::buffer() const
```

Границы Ctags · строки 199–199

```
199 Возвращает mBuffer
```

<a id="sym-1875408"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::buffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 200 · function

```
Buffer & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::buffer()
```

Границы Ctags · строки 200–200

```
200 Возвращает mBuffer
```

<a id="sym-1875409"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 206 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readTopology(std::istream &,bool fromHalf=false)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875325) · [вариант 2](symbols-1876.md#sym-1875591) · [вариант 3](symbols-1876.md#sym-1875866)

Комментарий исходника

```

I/O methods

Read in just the topology.
```

<a id="sym-1875410"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 208 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeTopology(std::ostream &,bool toHalf=false) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875326) · [вариант 2](symbols-1876.md#sym-1875592) · [вариант 3](symbols-1876.md#sym-1875867)

Комментарий исходника

```
Write out just the topology.
```

<a id="sym-1875411"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 211 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers(std::istream &,bool fromHalf=false)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875328) · [вариант 2](symbols-1876.md#sym-1875594) · [вариант 3](symbols-1876.md#sym-1875869)

Комментарий исходника

```
Read in the topology and the origin.
```

<a id="sym-1875412"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 212 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers(std::istream & is,const CoordBBox &,bool fromHalf=false)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875329) · [вариант 2](symbols-1876.md#sym-1875593) · [вариант 3](symbols-1876.md#sym-1875868)

<a id="sym-1875413"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 214 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeBuffers(std::ostream &,bool toHalf=false) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875330) · [вариант 2](symbols-1876.md#sym-1875595) · [вариант 3](symbols-1876.md#sym-1875870)

Комментарий исходника

```
Write out the topology and the origin.
```

<a id="sym-1875414"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 220 · prototype

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue(const Coord & xyz) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875605) · [вариант 2](symbols-1876.md#sym-1875880)

Комментарий исходника

```

Accessor methods

Return the value of the voxel at the given coordinates.
```

<a id="sym-1875415"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 222 · prototype

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue(Index offset) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875606) · [вариант 2](symbols-1876.md#sym-1875881)

Комментарий исходника

```
Return the value of the voxel at the given offset.
```

<a id="sym-1875416"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 227 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue(const Coord & xyz,bool & val) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875607) · [вариант 2](symbols-1876.md#sym-1875882)

Комментарий исходника

```
@brief Return @c true if the voxel at the given coordinates is active.
@param xyz       the coordinates of the voxel to be probed
@param[out] val  the value of the voxel at the given coordinates
```

<a id="sym-1875417"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 231 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue(Index offset,bool & val) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875608) · [вариант 2](symbols-1876.md#sym-1875883)

Комментарий исходника

```
@brief Return @c true if the voxel at the given offset is active.
@param offset    the linear offset of the voxel to be probed
@param[out] val  the value of the voxel at the given coordinates
```

<a id="sym-1875418"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 234 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueLevel(const Coord &)
```

AST · строки 234–234

```
234 Возвращает LEVEL
```

<a id="sym-1875419"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 237 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveState(const Coord & xyz,bool on)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875316) · [вариант 2](symbols-1876.md#sym-1875612) · [вариант 3](symbols-1876.md#sym-1875887)

Комментарий исходника

```
Set the active state of the voxel at the given coordinates but don't change its value.
```

<a id="sym-1875420"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 239 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveState(Index offset,bool on)
```

AST · строки 239–239

```
239 Вызывает OPENVDB_ASSERT(offset<SIZE)
239 Вызывает mValueMask.set(offset, on)
```

<a id="sym-1875421"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 242 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnly(const Coord & xyz,bool val)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875611) · [вариант 2](symbols-1876.md#sym-1875886)

Комментарий исходника

```
Set the value of the voxel at the given coordinates but don't change its active state.
```

<a id="sym-1875422"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 244 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnly(Index offset,bool val)
```

AST · строки 244–244

```
244 Вызывает OPENVDB_ASSERT(offset<SIZE)
244 Вызывает mBuffer.setValue(offset,val)
```

<a id="sym-1875423"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 247 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff(const Coord & xyz)
```

AST · строки 247–247

```
247 Вызывает mValueMask.setOff(this->coordToOffset(xyz))
```

<a id="sym-1875424"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 249 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff(Index offset)
```

AST · строки 249–249

```
249 Вызывает OPENVDB_ASSERT(offset < SIZE)
249 Вызывает mValueMask.setOff(offset)
```

<a id="sym-1875425"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 252 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff(const Coord & xyz,bool val)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875613) · [вариант 2](symbols-1876.md#sym-1875888)

Комментарий исходника

```
Set the value of the voxel at the given coordinates and mark the voxel as inactive.
```

<a id="sym-1875426"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 254 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff(Index offset,bool val)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875614) · [вариант 2](symbols-1876.md#sym-1875889)

Комментарий исходника

```
Set the value of the voxel at the given offset and mark the voxel as inactive.
```

<a id="sym-1875427"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 257 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn(const Coord & xyz)
```

AST · строки 257–257

```
257 Вызывает mValueMask.setOn(this->coordToOffset(xyz))
```

<a id="sym-1875428"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 259 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn(Index offset)
```

AST · строки 259–259

```
259 Вызывает OPENVDB_ASSERT(offset < SIZE)
259 Вызывает mValueMask.setOn(offset)
```

<a id="sym-1875429"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 262 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn(const Coord & xyz,bool val)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875609) · [вариант 2](symbols-1876.md#sym-1875884)

Комментарий исходника

```
Set the value of the voxel at the given coordinates and mark the voxel as active.
```

<a id="sym-1875430"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 264 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValue(const Coord & xyz,bool val)
```

Передаёт управление this->setValueOn с аргументами xyz, val. Сам вызов записан как отдельная инструкция.

AST · строки 264–264

```
264 Вызывает this->setValueOn(xyz, val)
```

<a id="sym-1875431"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 266 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn(Index offset,bool val)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875610) · [вариант 2](symbols-1876.md#sym-1875885)

Комментарий исходника

```
Set the value of the voxel at the given offset and mark the voxel as active.
```

<a id="sym-1875432"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 271 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValue(Index offset,const ModifyOp & op)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875202) · [вариант 2](symbols-1876.md#sym-1875615) · [вариант 3](symbols-1876.md#sym-1875890)

Комментарий исходника

```
@brief Apply a functor to the value of the voxel at the given offset
and mark the voxel as active.
```

<a id="sym-1875433"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 275 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValue(const Coord & xyz,const ModifyOp & op)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875203) · [вариант 2](symbols-1876.md#sym-1875616) · [вариант 3](symbols-1876.md#sym-1875891)

Комментарий исходника

```
@brief Apply a functor to the value of the voxel at the given coordinates
and mark the voxel as active.
```

<a id="sym-1875434"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 279 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndActiveState(const Coord & xyz,const ModifyOp & op)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875204) · [вариант 2](symbols-1876.md#sym-1875617) · [вариант 3](symbols-1876.md#sym-1875892)

Комментарий исходника

```
Apply a functor to the voxel at the given coordinates.
```

<a id="sym-1875435"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValuesOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 282 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValuesOn()
```

Передаёт управление mValueMask.setOn без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 282–282

```
282 Вызывает mValueMask.setOn()
```

<a id="sym-1875436"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValuesOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 284 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValuesOff()
```

Передаёт управление mValueMask.setOff без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 284–284

```
284 Вызывает mValueMask.setOff()
```

<a id="sym-1875437"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 287 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOn(const Coord & xyz) const
```

AST · строки 287–287

```
287 Возвращает this->isValueOn(this->coordToOffset(xyz))
```

<a id="sym-1875438"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 289 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOn(Index offset) const
```

AST · строки 289–289

```
289 Вызывает OPENVDB_ASSERT(offset < SIZE)
289 Возвращает mValueMask.isOn(offset)
```

<a id="sym-1875439"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 291 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOff(const Coord & xyz) const
```

AST · строки 291–291

```
291 Возвращает this->isValueOff(this->coordToOffset(xyz))
```

<a id="sym-1875440"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 293 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOff(Index offset) const
```

AST · строки 293–293

```
293 Вызывает OPENVDB_ASSERT(offset < SIZE)
293 Возвращает mValueMask.isOff(offset)
```

<a id="sym-1875441"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::hasActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 296 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::hasActiveTiles()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 296–296

```
296 Возвращает false
```

<a id="sym-1875442"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 299 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::clip(const CoordBBox &,bool background)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875624) · [вариант 2](symbols-1876.md#sym-1875898)

Комментарий исходника

```
Set all voxels that lie outside the given axis-aligned box to the background.
```

<a id="sym-1875443"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 302 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill(const CoordBBox & bbox,bool value,bool active=true)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875625) · [вариант 2](symbols-1876.md#sym-1875899)

Комментарий исходника

```
Set all voxels within an axis-aligned box to the specified value and active state.
```

<a id="sym-1875444"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::denseFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 304 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::denseFill(const CoordBBox & bbox,bool val,bool on=true)
```

Передаёт управление this->fill с аргументами bbox, val, on. Сам вызов записан как отдельная инструкция.

AST · строки 304–304

```
304 Вызывает this->fill(bbox, val, on)
```

<a id="sym-1875445"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 307 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill(const bool & value)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875626)

Комментарий исходника

```
Set all voxels to the specified value but don't change their active states.
```

<a id="sym-1875446"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 309 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill(const bool & value,bool active)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875627)

Комментарий исходника

```
Set all voxels to the specified value and active state.
```

<a id="sym-1875447"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyToDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 323 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyToDense(const CoordBBox & bbox,DenseT & dense) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875323) · [вариант 2](symbols-1876.md#sym-1875628) · [вариант 3](symbols-1876.md#sym-1875901)

Комментарий исходника

```
@brief Copy into a dense grid the values of the voxels that lie within
a given bounding box.

@param bbox   inclusive bounding box of the voxels to be copied into the dense grid
@param dense  dense grid with a stride in @e z of one (see tools::Dense
in tools/Dense.h for the required API)

@note @a bbox is assumed to be identical to or contained in the coordinate domains
of both the dense grid and this node, i.e., no bounds checking is performed.
@note Consider using tools::CopyToDense in tools/Dense.h
instead of calling this method directly.
```

<a id="sym-1875448"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyFromDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 342 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyFromDense(const CoordBBox & bbox,const DenseT & dense,bool background,bool tolerance)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875629) · [вариант 2](symbols-1876.md#sym-1875902)

Комментарий исходника

```
@brief Copy from a dense grid into this node the values of the voxels
that lie within a given bounding box.
@details Only values that are different (by more than the given tolerance)
from the background value will be active.  Other values are inactive
and truncated to the background value.

@param bbox        inclusive bounding box of the voxels to be copied into this node
@param dense       dense grid with a stride in @e z of one (see tools::Dense
in tools/Dense.h for the required API)
@param background  background value of the tree that this node belongs to
@param tolerance   tolerance within which a value equals the background value

@note @a bbox is assumed to be identical to or contained in the coordinate domains
of both the dense grid and this node, i.e., no bounds checking is performed.
@note Consider using tools::CopyFromDense in tools/Dense.h
instead of calling this method directly.
```

<a id="sym-1875449"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 347 · function

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueAndCache(const Coord & xyz,AccessorT &) const
```

Возвращает результат this->getValue с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 347–347

```
347 Возвращает this->getValue(xyz)
```

<a id="sym-1875450"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOnAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 352 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOnAndCache(const Coord & xyz,AccessorT &) const
```

Возвращает результат this->isValueOn с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–352

```
352 Возвращает this->isValueOn(xyz)
```

<a id="sym-1875451"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 357 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueAndCache(const Coord & xyz,bool val,AccessorT &)
```

Передаёт управление this->setValueOn с аргументами xyz, val. Сам вызов записан как отдельная инструкция.

AST · строки 357–357

```
357 Вызывает this->setValueOn(xyz, val)
```

<a id="sym-1875452"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnlyAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 363 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnlyAndCache(const Coord & xyz,bool val,AccessorT &)
```

Передаёт управление this->setValueOnly с аргументами xyz,val. Сам вызов записан как отдельная инструкция.

AST · строки 363–363

```
363 Вызывает this->setValueOnly(xyz,val)
```

<a id="sym-1875453"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOffAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 368 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOffAndCache(const Coord & xyz,bool value,AccessorT &)
```

Передаёт управление this->setValueOff с аргументами xyz, value. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает this->setValueOff(xyz, value)
```

<a id="sym-1875454"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 377 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndCache(const Coord & xyz,const ModifyOp & op,AccessorT &)
```

Передаёт управление this->modifyValue с аргументами xyz, op. Сам вызов записан как отдельная инструкция.

AST · строки 377–380

```
379 Вызывает this->modifyValue(xyz, op)
```

<a id="sym-1875455"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndActiveStateAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 385 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndActiveStateAndCache(const Coord & xyz,const ModifyOp & op,AccessorT &)
```

Передаёт управление this->modifyValueAndActiveState с аргументами xyz, op. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает this->modifyValueAndActiveState(xyz, op)
```

<a id="sym-1875456"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveStateAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 394 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveStateAndCache(const Coord & xyz,bool on,AccessorT &)
```

Передаёт управление this->setActiveState с аргументами xyz, on. Сам вызов записан как отдельная инструкция.

AST · строки 394–397

```
396 Вызывает this->setActiveState(xyz, on)
```

<a id="sym-1875457"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 403 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValueAndCache(const Coord & xyz,bool & val,AccessorT &) const
```

Возвращает результат this->probeValue с аргументами xyz, val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает this->probeValue(xyz, val)
```

<a id="sym-1875458"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueLevelAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 411 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueLevelAndCache(const Coord &,AccessorT &)
```

AST · строки 411–411

```
411 Возвращает LEVEL
```

<a id="sym-1875459"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getFirstValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 416 · function

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getFirstValue() const
```

Границы Ctags · строки 416–416

```
416 Если (mValueMask.isOn(0))
416   Возвращает Buffer::sOn
416 Иначе
416   Возвращает Buffer::sOff
```

<a id="sym-1875460"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getLastValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 420 · function

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getLastValue() const
```

Границы Ctags · строки 420–420

```
420 Если (mValueMask.isOn(SIZE-1))
420   Возвращает Buffer::sOn
420 Иначе
420   Возвращает Buffer::sOff
```

<a id="sym-1875461"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isConstant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 425 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isConstant(bool & constValue,bool & state,bool tolerance=0) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875598) · [вариант 2](symbols-1876.md#sym-1875873)

Комментарий исходника

```
Return @c true if all of this node's voxels have the same active state
and are equal to within the given tolerance, and return the value in
@a constValue and the active state in @a state.
```

<a id="sym-1875462"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 432 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianAll() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875599) · [вариант 2](symbols-1876.md#sym-1875874)

Комментарий исходника

```
@brief Computes the median value of all the active and inactive voxels in this node.
@return The median value.

@details The median for boolean values is defined as the mode
of the values, i.e. the value that occurs most often.
```

<a id="sym-1875463"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 440 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOn(ValueType & value) const
```

Комментарий исходника

```
@brief Computes the median value of all the active voxels in this node.
@return The number of active voxels.
@param value Updated with the median value of all the active voxels.

@details The median for boolean values is defined as the mode
of the values, i.e. the value that occurs most often.
```

<a id="sym-1875464"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 448 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOff(ValueType & value) const
```

Комментарий исходника

```
@brief Computes the median value of all the inactive voxels in this node.
@return The number of inactive voxels.
@param value Updated with the median value of all the inactive voxels.

@details The median for boolean values is defined as the mode
of the values, i.e. the value that occurs most often.
```

<a id="sym-1875465"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isInactive

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 451 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isInactive() const
```

Возвращает результат mValueMask.isOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–451

```
451 Возвращает mValueMask.isOff()
```

<a id="sym-1875466"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 460 · function

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueUnsafe(Index offset) const
```

Возвращает результат this->getValue с аргументами offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 460–460

```
460 Возвращает this->getValue(offset)
```

<a id="sym-1875467"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 462 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueUnsafe(Index offset,bool & value) const
```

Возвращает результат this->probeValue с аргументами offset, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–462

```
462 Возвращает this->probeValue(offset, value)
```

<a id="sym-1875468"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveStateUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 464 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveStateUnsafe(Index offset,bool on)
```

Передаёт управление this->setActiveState с аргументами offset, on. Сам вызов записан как отдельная инструкция.

AST · строки 464–464

```
464 Вызывает this->setActiveState(offset, on)
```

<a id="sym-1875469"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnlyUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 466 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnlyUnsafe(Index offset,const bool & value)
```

Возвращает результат this->setValueOnly с аргументами offset, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–466

```
466 Возвращает this->setValueOnly(offset, value)
```

<a id="sym-1875470"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 468 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnUnsafe(Index offset)
```

Передаёт управление this->setValueOn с аргументами offset. Сам вызов записан как отдельная инструкция.

AST · строки 468–468

```
468 Вызывает this->setValueOn(offset)
```

<a id="sym-1875471"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 470 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnUnsafe(Index offset,const bool & value)
```

Передаёт управление this->setValueOn с аргументами offset, value. Сам вызов записан как отдельная инструкция.

AST · строки 470–470

```
470 Вызывает this->setValueOn(offset, value)
```

<a id="sym-1875472"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOffUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 472 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOffUnsafe(Index offset)
```

Передаёт управление this->setValueOff с аргументами offset. Сам вызов записан как отдельная инструкция.

AST · строки 472–472

```
472 Вызывает this->setValueOff(offset)
```

<a id="sym-1875473"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOffUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 474 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOffUnsafe(Index offset,const bool & value)
```

Передаёт управление this->setValueOff с аргументами offset, value. Сам вызов записан как отдельная инструкция.

AST · строки 474–474

```
474 Вызывает this->setValueOff(offset, value)
```

<a id="sym-1875474"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::resetBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 476 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::resetBackground(bool oldBackground,bool newBackground)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875618)

<a id="sym-1875475"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::negate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 478 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::negate()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

Передаёт управление mBuffer.mData.toggle без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 478–478

```
478 Вызывает mBuffer.mData.toggle()
```

<a id="sym-1875476"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 481 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge(const LeafNode & other,bool bg=false,bool otherBG=false)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875619) · [вариант 2](symbols-1876.md#sym-1875893)

<a id="sym-1875477"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 482 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge(bool tileValue,bool tileActive)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875620)

<a id="sym-1875478"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::voxelizeActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 486 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::voxelizeActiveTiles(bool=true)
```

AST · строки 486–486

```
486 Пустое тело функции.
```

<a id="sym-1875479"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyUnion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 495 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyUnion(const LeafNode<OtherType,Log2Dim> & other,const bool preserveTiles=false)
```

Комментарий исходника

```
@brief Union this node's set of active values with the active values
of the other node, whose @c ValueType may be different. So a
resulting voxel will be active if either of the original voxels
were active.

@note This operation modifies only active states, not values.
```

<a id="sym-1875480"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyIntersection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 509 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyIntersection(const LeafNode<OtherType,Log2Dim> & other,const bool &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875622) · [вариант 2](symbols-1876.md#sym-1875896)

Комментарий исходника

```
@brief Intersect this node's set of active values with the active values
of the other node, whose @c ValueType may be different. So a
resulting voxel will be active only if both of the original voxels
were active.

@details The last dummy argument is required to match the signature
for InternalNode::topologyIntersection.

@note This operation modifies only active states, not
values. Also note that this operation can result in all voxels
being inactive so consider subsequently calling prune.
```

<a id="sym-1875481"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyDifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 523 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyDifference(const LeafNode<OtherType,Log2Dim> & other,const bool &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875623) · [вариант 2](symbols-1876.md#sym-1875897)

Комментарий исходника

```
@brief Difference this node's set of active values with the active values
of the other node, whose @c ValueType may be different. So a
resulting voxel will be active only if the original voxel is
active in this LeafNode and inactive in the other LeafNode.

@details The last dummy argument is required to match the signature
for InternalNode::topologyDifference.

@note This operation modifies only active states, not values.
Also, because it can deactivate all of this node's voxels,
consider subsequently calling prune.
```

<a id="sym-1875482"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 526 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine(const LeafNode & other,CombineOp & op)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875352) · [вариант 2](symbols-1876.md#sym-1875631) · [вариант 3](symbols-1876.md#sym-1875904)

<a id="sym-1875483"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 528 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine(bool,bool valueIsActive,CombineOp & op)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875632) · [вариант 2](symbols-1876.md#sym-1875905)

<a id="sym-1875484"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 531 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2(const LeafNode & other,const OtherType &,bool valueIsActive,CombineOp &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875354) · [вариант 2](symbols-1876.md#sym-1875633) · [вариант 3](symbols-1876.md#sym-1875906)

<a id="sym-1875485"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 533 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2(bool,const OtherNodeT & other,bool valueIsActive,CombineOp &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875634) · [вариант 2](symbols-1876.md#sym-1875907)

<a id="sym-1875486"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 535 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2(const LeafNode & b0,const OtherNodeT & b1,CombineOp &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875356) · [вариант 2](symbols-1876.md#sym-1875635) · [вариант 3](symbols-1876.md#sym-1875908)

<a id="sym-1875487"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::prune

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 539 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::prune(const ValueType &=zeroVal<ValueType> ())
```

AST · строки 539–539

```
539 Пустое тело функции.
```

<a id="sym-1875488"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 540 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addLeaf(LeafNode *)
```

AST · строки 540–540

```
540 Пустое тело функции.
```

<a id="sym-1875489"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 542 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addLeafAndCache(LeafNode *,AccessorT &)
```

AST · строки 542–542

```
542 Пустое тело функции.
```

<a id="sym-1875490"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::stealNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 544 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::stealNode(const Coord &,const ValueType &,bool)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 544–544

```
544 Возвращает nullptr
```

<a id="sym-1875491"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 546 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeNode(const Coord &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 546–546

```
546 Возвращает nullptr
```

<a id="sym-1875492"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 548 · function

```
const NodeT * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstNode(const Coord &) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 548–548

```
548 Возвращает nullptr
```

<a id="sym-1875493"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 549 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getNodes(ArrayT &) const
```

AST · строки 549–549

```
549 Пустое тело функции.
```

<a id="sym-1875494"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::stealNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 550 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::stealNodes(ArrayT &,const ValueType &,bool)
```

AST · строки 550–550

```
550 Пустое тело функции.
```

<a id="sym-1875495"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 553 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile(Index level,const Coord &,bool val,bool active)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875602) · [вариант 2](symbols-1876.md#sym-1875877)

Употребления имени в той же области · [строка 1649](symbols-1876.md#sym-1875343) · [строка 1141](symbols-1876.md#sym-1875604) · [строка 1115](symbols-1876.md#sym-1875879)

<a id="sym-1875496"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 554 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile(Index offset,bool val,bool active)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875603) · [вариант 2](symbols-1876.md#sym-1875878)

Употребления имени в той же области · [строка 1649](symbols-1876.md#sym-1875343) · [строка 1141](symbols-1876.md#sym-1875604) · [строка 1115](symbols-1876.md#sym-1875879)

<a id="sym-1875497"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTileAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 556 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTileAndCache(Index level,const Coord &,bool val,bool active,AccessorT &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875604) · [вариант 2](symbols-1876.md#sym-1875879)

<a id="sym-1875498"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::touchLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 560 · function

```
LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::touchLeaf(const Coord &)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 560–560

```
560 Возвращает this
```

<a id="sym-1875499"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::touchLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 562 · function

```
LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::touchLeafAndCache(const Coord &,AccessorT &)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 562–562

```
562 Возвращает this
```

<a id="sym-1875500"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 563 · function

```
LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeaf(const Coord &)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 563–563

```
563 Возвращает this
```

<a id="sym-1875501"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 565 · function

```
LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeafAndCache(const Coord &,AccessorT &)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 565–565

```
565 Возвращает this
```

<a id="sym-1875502"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeNodeAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 567 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeNodeAndCache(const Coord &,AccessorT &)
```

AST с фрагментами · строки 567–573

```
569 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN if (!(std::is_same<NodeT, LeafNode>::value))
570 Возвращает nullptr
571 Возвращает reinterpret_cast<NodeT*>(this)
572 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1875503"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 577 · function

```
const LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeaf(const Coord &) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 577–577

```
577 Возвращает this
```

<a id="sym-1875504"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 579 · function

```
const LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeafAndCache(const Coord &,AccessorT &) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 579–579

```
579 Возвращает this
```

<a id="sym-1875505"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 580 · function

```
const LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstLeaf(const Coord &) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 580–580

```
580 Возвращает this
```

<a id="sym-1875506"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 582 · function

```
const LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstLeafAndCache(const Coord &,AccessorT &) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 582–582

```
582 Возвращает this
```

<a id="sym-1875507"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstNodeAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 584 · function

```
const NodeT * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstNodeAndCache(const Coord &,AccessorT &) const
```

AST с фрагментами · строки 584–590

```
586 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN if (!(std::is_same<NodeT, LeafNode>::value))
587 Возвращает nullptr
588 Возвращает reinterpret_cast<const NodeT*>(this)
589 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1875508"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::ValueIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 609 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::ValueIter()
```

AST · строки 609–609

```
609 Пустое тело функции.
```

<a id="sym-1875509"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::ValueIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 610 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::ValueIter(const MaskIterT & iter,NodeT * parent)
```

AST · строки 610–610

```
610 Инициализирует — : BaseT(iter, parent)
610 Пустое тело функции.
```

<a id="sym-1875510"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::getItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 612 · function

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::getItem(Index pos) const
```

Границы Ctags · строки 612–612

```
612 Возвращает this->parent().getValue(pos)
```

<a id="sym-1875511"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 613 · function

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::getValue() const
```

Границы Ctags · строки 613–613

```
613 Возвращает this->getItem(this->pos())
```

<a id="sym-1875512"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::setItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 616 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::setItem(Index pos,bool value) const
```

AST · строки 616–616

```
616 Вызывает this->parent().setValueOnly(pos, value)
```

<a id="sym-1875513"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 618 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::setValue(bool value) const
```

AST · строки 618–618

```
618 Вызывает this->setItem(this->pos(), value)
```

<a id="sym-1875514"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::modifyItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 622 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::modifyItem(Index n,const ModifyOp & op) const
```

AST · строки 622–622

```
622 Вызывает this->parent().modifyValue(n, op)
```

<a id="sym-1875515"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 625 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::modifyValue(const ModifyOp & op) const
```

AST · строки 625–625

```
625 Вызывает this->modifyItem(this->pos(), op)
```

<a id="sym-1875516"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ChildIter::ChildIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 633 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ChildIter::ChildIter()
```

AST · строки 633–633

```
633 Пустое тело функции.
```

<a id="sym-1875517"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ChildIter::ChildIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 634 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ChildIter::ChildIter(const MaskIterT & iter,NodeT * parent)
```

AST · строки 634–635

```
634 Инициализирует — : SparseIteratorBase< MaskIterT, ChildIter<MaskIterT, NodeT>, NodeT, bool>(iter, parent)
635 Пустое тело функции.
```

<a id="sym-1875518"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::DenseIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 645 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::DenseIter()
```

AST · строки 645–645

```
645 Пустое тело функции.
```

<a id="sym-1875519"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::DenseIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 646 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::DenseIter(const MaskDenseIter & iter,NodeT * parent)
```

AST · строки 646–646

```
646 Инициализирует — : BaseT(iter, parent)
646 Пустое тело функции.
```

<a id="sym-1875520"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::getItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 648 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::getItem(Index pos,void * & child,NonConstValueT & value) const
```

AST · строки 648–653

```
650 Записывает в value значение this->parent().getValue(pos)
651 Записывает в child значение nullptr
652 Возвращает false
```

<a id="sym-1875521"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::unsetItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 659 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::unsetItem(Index pos,const ValueT & val) const
```

AST · строки 659–659

```
659 Вызывает this->parent().setValueOnly(pos, val)
```

<a id="sym-1875522"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 676 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginValueOn() const
```

AST · строки 676–676

```
676 Возвращает ValueOnCIter(mValueMask.beginOn(), this)
```

<a id="sym-1875523"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 677 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOn() const
```

AST · строки 677–677

```
677 Возвращает ValueOnCIter(mValueMask.beginOn(), this)
```

<a id="sym-1875524"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 678 · function

```
ValueOnIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOn()
```

AST · строки 678–678

```
678 Возвращает ValueOnIter(mValueMask.beginOn(), this)
```

<a id="sym-1875525"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 679 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginValueOff() const
```

AST · строки 679–679

```
679 Возвращает ValueOffCIter(mValueMask.beginOff(), this)
```

<a id="sym-1875526"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 680 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOff() const
```

AST · строки 680–680

```
680 Возвращает ValueOffCIter(mValueMask.beginOff(), this)
```

<a id="sym-1875527"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 681 · function

```
ValueOffIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOff()
```

AST · строки 681–681

```
681 Возвращает ValueOffIter(mValueMask.beginOff(), this)
```

<a id="sym-1875528"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 682 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginValueAll() const
```

AST · строки 682–682

```
682 Возвращает ValueAllCIter(mValueMask.beginDense(), this)
```

<a id="sym-1875529"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 683 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueAll() const
```

AST · строки 683–683

```
683 Возвращает ValueAllCIter(mValueMask.beginDense(), this)
```

<a id="sym-1875530"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 684 · function

```
ValueAllIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueAll()
```

AST · строки 684–684

```
684 Возвращает ValueAllIter(mValueMask.beginDense(), this)
```

<a id="sym-1875531"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 686 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendValueOn() const
```

AST · строки 686–686

```
686 Возвращает ValueOnCIter(mValueMask.endOn(), this)
```

<a id="sym-1875532"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 687 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOn() const
```

AST · строки 687–687

```
687 Возвращает ValueOnCIter(mValueMask.endOn(), this)
```

<a id="sym-1875533"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 688 · function

```
ValueOnIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOn()
```

AST · строки 688–688

```
688 Возвращает ValueOnIter(mValueMask.endOn(), this)
```

<a id="sym-1875534"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 689 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendValueOff() const
```

AST · строки 689–689

```
689 Возвращает ValueOffCIter(mValueMask.endOff(), this)
```

<a id="sym-1875535"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 690 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOff() const
```

AST · строки 690–690

```
690 Возвращает ValueOffCIter(mValueMask.endOff(), this)
```

<a id="sym-1875536"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 691 · function

```
ValueOffIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOff()
```

AST · строки 691–691

```
691 Возвращает ValueOffIter(mValueMask.endOff(), this)
```

<a id="sym-1875537"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 692 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendValueAll() const
```

AST · строки 692–692

```
692 Возвращает ValueAllCIter(mValueMask.endDense(), this)
```

<a id="sym-1875538"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 693 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueAll() const
```

AST · строки 693–693

```
693 Возвращает ValueAllCIter(mValueMask.endDense(), this)
```

<a id="sym-1875539"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 694 · function

```
ValueAllIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueAll()
```

AST · строки 694–694

```
694 Возвращает ValueAllIter(mValueMask.endDense(), this)
```

<a id="sym-1875540"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 698 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginChildOn() const
```

AST · строки 698–698

```
698 Возвращает ChildOnCIter(mValueMask.endOn(), this)
```

<a id="sym-1875541"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 699 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOn() const
```

AST · строки 699–699

```
699 Возвращает ChildOnCIter(mValueMask.endOn(), this)
```

<a id="sym-1875542"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 700 · function

```
ChildOnIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOn()
```

AST · строки 700–700

```
700 Возвращает ChildOnIter(mValueMask.endOn(), this)
```

<a id="sym-1875543"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 701 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginChildOff() const
```

AST · строки 701–701

```
701 Возвращает ChildOffCIter(mValueMask.endOff(), this)
```

<a id="sym-1875544"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 702 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOff() const
```

AST · строки 702–702

```
702 Возвращает ChildOffCIter(mValueMask.endOff(), this)
```

<a id="sym-1875545"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 703 · function

```
ChildOffIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOff()
```

AST · строки 703–703

```
703 Возвращает ChildOffIter(mValueMask.endOff(), this)
```

<a id="sym-1875546"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 704 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginChildAll() const
```

AST · строки 704–704

```
704 Возвращает ChildAllCIter(mValueMask.beginDense(), this)
```

<a id="sym-1875547"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 705 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildAll() const
```

AST · строки 705–705

```
705 Возвращает ChildAllCIter(mValueMask.beginDense(), this)
```

<a id="sym-1875548"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 706 · function

```
ChildAllIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildAll()
```

AST · строки 706–706

```
706 Возвращает ChildAllIter(mValueMask.beginDense(), this)
```

<a id="sym-1875549"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 708 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendChildOn() const
```

AST · строки 708–708

```
708 Возвращает ChildOnCIter(mValueMask.endOn(), this)
```

<a id="sym-1875550"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 709 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOn() const
```

AST · строки 709–709

```
709 Возвращает ChildOnCIter(mValueMask.endOn(), this)
```

<a id="sym-1875551"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 710 · function

```
ChildOnIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOn()
```

AST · строки 710–710

```
710 Возвращает ChildOnIter(mValueMask.endOn(), this)
```

<a id="sym-1875552"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 711 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendChildOff() const
```

AST · строки 711–711

```
711 Возвращает ChildOffCIter(mValueMask.endOff(), this)
```

<a id="sym-1875553"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 712 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOff() const
```

AST · строки 712–712

```
712 Возвращает ChildOffCIter(mValueMask.endOff(), this)
```

<a id="sym-1875554"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 713 · function

```
ChildOffIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOff()
```

AST · строки 713–713

```
713 Возвращает ChildOffIter(mValueMask.endOff(), this)
```

<a id="sym-1875555"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 714 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendChildAll() const
```

AST · строки 714–714

```
714 Возвращает ChildAllCIter(mValueMask.endDense(), this)
```

<a id="sym-1875556"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 715 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildAll() const
```

AST · строки 715–715

```
715 Возвращает ChildAllCIter(mValueMask.endDense(), this)
```

<a id="sym-1875557"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 716 · function

```
ChildAllIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildAll()
```

AST · строки 716–716

```
716 Возвращает ChildAllIter(mValueMask.endDense(), this)
```

<a id="sym-1875558"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 721 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOn(Index n) const
```

Возвращает результат mValueMask.isOn с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 721–721

```
721 Возвращает mValueMask.isOn(n)
```

<a id="sym-1875559"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 722 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOn() const
```

Возвращает результат mValueMask.isOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 722–722

```
722 Возвращает mValueMask.isOn()
```

<a id="sym-1875560"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 723 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOff(Index n) const
```

Возвращает результат mValueMask.isOff с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–723

```
723 Возвращает mValueMask.isOff(n)
```

<a id="sym-1875561"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 724 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOff() const
```

Возвращает результат mValueMask.isOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–724

```
724 Возвращает mValueMask.isOff()
```

<a id="sym-1875562"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 725 · function

```
const NodeMaskType & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueMask() const
```

Границы Ctags · строки 725–725

```
725 Возвращает mValueMask
```

<a id="sym-1875563"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::valueMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 726 · function

```
const NodeMaskType & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::valueMask() const
```

Границы Ctags · строки 726–726

```
726 Возвращает mValueMask
```

<a id="sym-1875564"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 727 · function

```
NodeMaskType & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueMask()
```

Границы Ctags · строки 727–727

```
727 Возвращает mValueMask
```

<a id="sym-1875565"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 728 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMask(const NodeMaskType & mask)
```

Выполняет присваивание mValueMask из mask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 728–728

```
728 Записывает в mValueMask значение mask
```

<a id="sym-1875566"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isChildMaskOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 729 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isChildMaskOn(Index) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 729–729

```
729 Возвращает false
```

<a id="sym-1875567"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isChildMaskOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 730 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isChildMaskOff(Index) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 730–730

```
730 Возвращает true
```

<a id="sym-1875568"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isChildMaskOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 731 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isChildMaskOff() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 731–731

```
731 Возвращает true
```

<a id="sym-1875569"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 733 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMask(Index n,bool on)
```

Передаёт управление mValueMask.set с аргументами n, on. Сам вызов записан как отдельная инструкция.

AST · строки 733–733

```
733 Вызывает mValueMask.set(n, on)
```

<a id="sym-1875570"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMaskOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 734 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMaskOn(Index n)
```

Передаёт управление mValueMask.setOn с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 734–734

```
734 Вызывает mValueMask.setOn(n)
```

<a id="sym-1875571"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMaskOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 735 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMaskOff(Index n)
```

Передаёт управление mValueMask.setOff с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 735–735

```
735 Вызывает mValueMask.setOff(n)
```

<a id="sym-1875572"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::evalNodeOrigin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 738 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::evalNodeOrigin(Coord & xyz)
```

AST · строки 738–738

```
738 Обновляет xyz операцией &= с ~(DIM - 1)
```

<a id="sym-1875573"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 777 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 777–780

```
778 Инициализирует — : mOrigin(0, 0, 0)
779 Пустое тело функции.
```

<a id="sym-1875574"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 785 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const Coord & xyz,bool value,bool active)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 785–790

```
786 Инициализирует — : mValueMask(active) , mBuffer(value) , mOrigin(xyz & (~(DIM - 1)))
789 Пустое тело функции.
```

<a id="sym-1875575"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 795 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(PartialCreate,const Coord & xyz,bool value,bool active)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 795–803

```
796 Инициализирует — : mValueMask(active) , mBuffer(value) , mOrigin(xyz & (~(DIM - 1)))
799 Пустое тело функции.
```

<a id="sym-1875576"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 808 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode & other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 808–814

```
809 Инициализирует — : mValueMask(other.valueMask()) , mBuffer(other.mBuffer) , mOrigin(other.mOrigin) , mTransientData(other.mTransientData)
813 Пустое тело функции.
```

<a id="sym-1875577"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 821 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode<ValueT,Log2Dim> & other)
```

AST · строки 821–834

```
822 Инициализирует — : mValueMask(other.valueMask()) , mOrigin(other.origin()) , mTransientData(other.mTransientData)
826 Операция — struct Local { /// @todo Consider using a value conversion functor passed as an argument instead. static inline bool convertValue(const ValueT& val) { return bool(val); } }
831 Цикл — for (Index i = 0; i < SIZE; ++i)
832   Вызывает mBuffer.setValue(i, Local::convertValue(other.mBuffer[i]))
```

<a id="sym-1875578"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode::Local::convertValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 828 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode::Local::convertValue(const ValueT & val)
```

Возвращает результат bool с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 828–828

```
828 Возвращает bool(val)
```

<a id="sym-1875579"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 840 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode<ValueT,Log2Dim> & other,bool background,TopologyCopy)
```

AST · строки 840–847

```
842 Инициализирует — : mValueMask(other.valueMask()) , mBuffer(background) , mOrigin(other.origin()) , mTransientData(other.mTransientData)
846 Пустое тело функции.
```

<a id="sym-1875580"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 852 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const Coord & xyz,const NodeMaskType & mask,const Buffer & buff,const Index32 trans)
```

AST · строки 852–861

```
856 Инициализирует — : mValueMask(mask) , mBuffer(buff) , mOrigin(xyz & (~(DIM - 1))) , mTransientData(trans)
860 Пустое тело функции.
```

<a id="sym-1875581"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 866 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode<ValueT,Log2Dim> & other,bool offValue,bool onValue,TopologyCopy)
```

AST · строки 866–878

```
868 Инициализирует — : mValueMask(other.valueMask()) , mBuffer(offValue) , mOrigin(other.origin()) , mTransientData(other.mTransientData)
873 Цикл — for (Index i = 0; i < SIZE; ++i)
874   Если (mValueMask.isOn(i))
875     Вызывает mBuffer.setValue(i, onValue)
```

<a id="sym-1875582"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::~LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 883 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::~LeafNode()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 883–885

```
884 Пустое тело функции.
```

<a id="sym-1875583"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 893 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsage() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

Возвращает результат sizeof с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–897

```
896 Возвращает sizeof(*this)
```

<a id="sym-1875584"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsageIfLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 902 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsageIfLoaded() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

Возвращает результат sizeof с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 902–906

```
905 Возвращает sizeof(*this)
```

<a id="sym-1875585"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::evalActiveBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 911 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::evalActiveBoundingBox(CoordBBox & bbox,bool visitVoxels) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 911–923

```
913 Объявляет — CoordBBox this_bbox = this->getNodeBoundingBox();
914 Если (bbox.isInside(this_bbox))
914   Завершает вызов без значения
915 Если (ValueOnCIter iter = this->cbeginValueOn())
916   Если (visitVoxels)
917     Вызывает this_bbox.reset()
918     Цикл — for(; iter; ++iter)
918       Вызывает this_bbox.expand(this->offsetToLocalCoord(iter.pos()))
919     Вызывает this_bbox.translate(this->origin())
921   Вызывает bbox.expand(this_bbox)
```

<a id="sym-1875586"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::hasSameTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 929 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::hasSameTopology(const LeafNode<OtherType,OtherLog2Dim> * other) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 929–933

```
931 Вызывает OPENVDB_ASSERT(other)
932 Возвращает (Log2Dim == OtherLog2Dim && mValueMask == other->getValueMask())
```

<a id="sym-1875587"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 938 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::str() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 938–944

```
940 Объявляет — std::ostringstream ostr;
941 Операция — ostr << "LeafNode @" << mOrigin << ": "
942 Цикл — for (Index32 n = 0; n < SIZE; ++n)
942   Операция — ostr << (mValueMask.isOn(n) ? '#' : '.')
943 Возвращает ostr.str()
```

<a id="sym-1875588"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::coordToOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 952 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::coordToOffset(const Coord & xyz)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 952–958

```
954 Вызывает OPENVDB_ASSERT((xyz[0] & (DIM-1u)) < DIM && (xyz[1] & (DIM-1u)) < DIM && (xyz[2] & (DIM-1u)) < DIM)
955 Возвращает ((xyz[0] & (DIM-1u)) << 2*Log2Dim) + ((xyz[1] & (DIM-1u)) << Log2Dim) + (xyz[2] & (DIM-1u))
```

<a id="sym-1875589"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToLocalCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 963 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToLocalCoord(Index n)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 963–972

```
965 Вызывает OPENVDB_ASSERT(n < (1 << 3*Log2Dim))
966 Объявляет — Coord xyz;
967 Вызывает xyz.setX(n >> 2*Log2Dim)
968 Обновляет n операцией &= с ((1 << 2*Log2Dim) - 1)
969 Вызывает xyz.setY(n >> Log2Dim)
970 Вызывает xyz.setZ(n & ((1 << Log2Dim) - 1))
971 Возвращает xyz
```

<a id="sym-1875590"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToGlobalCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 977 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToGlobalCoord(Index n) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 977–980

```
979 Возвращает (this->offsetToLocalCoord(n) + this->origin())
```

<a id="sym-1875591"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 988 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readTopology(std::istream & is,bool)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

Передаёт управление mValueMask.load с аргументами is. Сам вызов записан как отдельная инструкция.

AST · строки 988–991

```
990 Вызывает mValueMask.load(is)
```

<a id="sym-1875592"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 996 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeTopology(std::ostream & os,bool) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

Передаёт управление mValueMask.save с аргументами os. Сам вызов записан как отдельная инструкция.

AST · строки 996–999

```
998 Вызывает mValueMask.save(os)
```

<a id="sym-1875593"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1004 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers(std::istream & is,const CoordBBox & clipBBox,bool fromHalf)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1004–1017

```
1009 Вызывает this->readBuffers(is, fromHalf)
1012 Объявляет — bool background = false;
1013 Если (const void* bgPtr = io::getGridBackgroundValuePtr(is))
1014   Записывает в background значение *static_cast<const bool*>(bgPtr)
1016 Вызывает this->clip(clipBBox, background)
```

<a id="sym-1875594"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1022 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers(std::istream & is,bool)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1022–1033

```
1024 Вызывает io::checkFormatVersion(is)
1027 Вызывает mValueMask.load(is)
1029 Вызывает is.read(reinterpret_cast<char*>(&mOrigin), sizeof(Coord::ValueType) * 3)
1032 Вызывает mBuffer.mData.load(is)
```

<a id="sym-1875595"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1038 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeBuffers(std::ostream & os,bool) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1038–1046

```
1041 Вызывает mValueMask.save(os)
1043 Вызывает os.write(reinterpret_cast<const char*>(&mOrigin), sizeof(Coord::ValueType) * 3)
1045 Вызывает mBuffer.mData.save(os)
```

<a id="sym-1875596"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1054 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator ==(const LeafNode & other) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1054–1059

```
1056 Возвращает mOrigin == other.mOrigin && mValueMask == other.valueMask() && mBuffer == other.mBuffer
```

<a id="sym-1875597"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1064 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator !=(const LeafNode & other) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST с фрагментами · строки 1064–1067

```
1066 Возвращает !(this->operator==(other))
```

<a id="sym-1875598"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isConstant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1075 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isConstant(bool & constValue,bool & state,bool tolerance) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1075–1084

```
1077 Если (!mValueMask.isConstant(state))
1077   Возвращает false
1080 Если (!tolerance && !(mBuffer.mData.isOn() || mBuffer.mData.isOff()))
1080   Возвращает false
1082 Записывает в constValue значение mBuffer.mData.isOn()
1083 Возвращает true
```

<a id="sym-1875599"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1090 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianAll() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1090–1094

```
1092 Объявляет — const Index countTrue = mBuffer.mData.countOn();
1093 Возвращает countTrue > (NUM_VALUES >> 1)
```

<a id="sym-1875600"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1098 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOn(bool & state) const
```

AST · строки 1098–1104

```
1100 Объявляет — const NodeMaskType tmp = mBuffer.mData & mValueMask;
1101 Объявляет — const Index countTrueOn = tmp.countOn(), countOn = mValueMask.countOn();
1102 Записывает в state значение countTrueOn > (NUM_VALUES >> 1)
1103 Возвращает countOn
```

<a id="sym-1875601"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1108 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOff(bool & state) const
```

AST · строки 1108–1114

```
1110 Объявляет — const NodeMaskType tmp = mBuffer.mData & (!mValueMask);
1111 Объявляет — const Index countTrueOff = tmp.countOn(), countOff = mValueMask.countOff();
1112 Записывает в state значение countTrueOff > (NUM_VALUES >> 1)
1113 Возвращает countOff
```

<a id="sym-1875602"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1121 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile(Index,const Coord & xyz,bool val,bool active)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1121–1124

```
1123 Вызывает this->addTile(this->coordToOffset(xyz), val, active)
```

<a id="sym-1875603"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1128 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile(Index offset,bool val,bool active)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1128–1133

```
1130 Вызывает OPENVDB_ASSERT(offset < SIZE)
1131 Вызывает this->setValueOnly(offset, val)
1132 Вызывает this->setActiveState(offset, active)
```

<a id="sym-1875604"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTileAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1138 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTileAndCache(Index level,const Coord & xyz,bool val,bool active,AccessorT &)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

Передаёт управление this->addTile с аргументами level, xyz, val, active. Сам вызов записан как отдельная инструкция.

AST · строки 1138–1142

```
1141 Вызывает this->addTile(level, xyz, val, active)
```

<a id="sym-1875605"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1150 · function

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue(const Coord & xyz) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1150–1154

```
1153 Если (mBuffer.mData.isOn(this->coordToOffset(xyz)))
1153   Возвращает Buffer::sOn
1153 Иначе
1153   Возвращает Buffer::sOff
```

<a id="sym-1875606"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1159 · function

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue(Index offset) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1159–1164

```
1161 Вызывает OPENVDB_ASSERT(offset < SIZE)
1163 Если (mBuffer.mData.isOn(offset))
1163   Возвращает Buffer::sOn
1163 Иначе
1163   Возвращает Buffer::sOff
```

<a id="sym-1875607"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1169 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue(const Coord & xyz,bool & val) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1169–1172

```
1171 Возвращает this->probeValue(this->coordToOffset(xyz), val)
```

<a id="sym-1875608"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1176 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue(Index offset,bool & val) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1176–1181

```
1178 Вызывает OPENVDB_ASSERT(offset < SIZE)
1179 Записывает в val значение mBuffer.mData.isOn(offset)
1180 Возвращает mValueMask.isOn(offset)
```

<a id="sym-1875609"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1185 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn(const Coord & xyz,bool val)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1185–1188

```
1187 Вызывает this->setValueOn(this->coordToOffset(xyz), val)
```

<a id="sym-1875610"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1193 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn(Index offset,bool val)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1193–1198

```
1195 Вызывает OPENVDB_ASSERT(offset < SIZE)
1196 Вызывает mValueMask.setOn(offset)
1197 Вызывает mBuffer.mData.set(offset, val)
```

<a id="sym-1875611"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1203 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnly(const Coord & xyz,bool val)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1203–1206

```
1205 Вызывает this->setValueOnly(this->coordToOffset(xyz), val)
```

<a id="sym-1875612"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1211 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveState(const Coord & xyz,bool on)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1211–1214

```
1213 Вызывает mValueMask.set(this->coordToOffset(xyz), on)
```

<a id="sym-1875613"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1219 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff(const Coord & xyz,bool val)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1219–1222

```
1221 Вызывает this->setValueOff(this->coordToOffset(xyz), val)
```

<a id="sym-1875614"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1227 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff(Index offset,bool val)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1227–1232

```
1229 Вызывает OPENVDB_ASSERT(offset < SIZE)
1230 Вызывает mValueMask.setOff(offset)
1231 Вызывает mBuffer.mData.set(offset, val)
```

<a id="sym-1875615"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1238 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValue(Index offset,const ModifyOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1238–1244

```
1240 Объявляет — bool val = mBuffer.mData.isOn(offset);
1241 Вызывает op(val)
1242 Вызывает mBuffer.mData.set(offset, val)
1243 Вызывает mValueMask.setOn(offset)
```

<a id="sym-1875616"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1250 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValue(const Coord & xyz,const ModifyOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1250–1253

```
1252 Вызывает this->modifyValue(this->coordToOffset(xyz), op)
```

<a id="sym-1875617"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1259 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndActiveState(const Coord & xyz,const ModifyOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1259–1266

```
1261 Объявляет — const Index offset = this->coordToOffset(xyz);
1262 Объявляет — bool val = mBuffer.mData.isOn(offset), state = mValueMask.isOn(offset);
1263 Вызывает op(val, state)
1264 Вызывает mBuffer.mData.set(offset, val)
1265 Вызывает mValueMask.set(offset, state)
```

<a id="sym-1875618"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::resetBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1274 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::resetBackground(bool oldBackground,bool newBackground)
```

AST · строки 1274–1282

```
1276 Если (newBackground != oldBackground)
1278   Объявляет — NodeMaskType bgMask = !(mBuffer.mData | mValueMask);
1280   Записывает в mBuffer.mData значение (mBuffer.mData & mValueMask) | bgMask
```

<a id="sym-1875619"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1291 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge(const LeafNode & other,bool,bool)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST с фрагментами · строки 1291–1303

```
1293 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN if (Policy == MERGE_NODES) return;
1295 Цикл — for (typename NodeMaskType::OnIterator iter = other.valueMask().beginOn(); iter; ++iter)
1296   Объявляет — const Index n = iter.pos();
1297   Если (mValueMask.isOff(n))
1298     Вызывает mBuffer.mData.set(n, other.mBuffer.mData.isOn(n))
1299     Вызывает mValueMask.setOn(n)
1302 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1875620"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1308 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge(bool tileValue,bool tileActive)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST с фрагментами · строки 1308–1318

```
1310 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN if (Policy != MERGE_ACTIVE_STATES_AND_NODES) return;
1312 Если (!tileActive)
1312   Завершает вызов без значения
1314 Если (tileValue)
1314   Обновляет mBuffer.mData операцией |= с !mValueMask
1315 Иначе
1315   Обновляет mBuffer.mData операцией &= с mValueMask
1316 Вызывает mValueMask.setOn()
1317 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1875621"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyUnion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1327 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyUnion(const LeafNode<OtherType,Log2Dim> & other,bool)
```

AST · строки 1327–1330

```
1329 Обновляет mValueMask операцией |= с other.valueMask()
```

<a id="sym-1875622"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyIntersection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1336 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyIntersection(const LeafNode<OtherType,Log2Dim> & other,const bool &)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1336–1340

```
1339 Обновляет mValueMask операцией &= с other.valueMask()
```

<a id="sym-1875623"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyDifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1346 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyDifference(const LeafNode<OtherType,Log2Dim> & other,const bool &)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1346–1350

```
1349 Обновляет mValueMask операцией &= с !other.valueMask()
```

<a id="sym-1875624"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1358 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::clip(const CoordBBox & clipBBox,bool background)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1358–1390

```
1360 Объявляет — CoordBBox nodeBBox = this->getNodeBoundingBox();
1361 Если (!clipBBox.hasOverlap(nodeBBox))
1363   Вызывает this->fill(nodeBBox, background, /*active=*/false)
1364 Иначе
1364   Если (clipBBox.isInside(nodeBBox))
1366     Завершает вызов без значения
1373 Объявляет — NodeMaskType mask;
1374 Вызывает nodeBBox.intersect(clipBBox)
1375 Объявляет — Coord xyz;
1376 Объявляет — int &x = xyz.x(), &y = xyz.y(), &z = xyz.z();
1377 Цикл — for (x = nodeBBox.min().x(); x <= nodeBBox.max().x(); ++x)
1378   Цикл — for (y = nodeBBox.min().y(); y <= nodeBBox.max().y(); ++y)
1379     Цикл — for (z = nodeBBox.min().z(); z <= nodeBBox.max().z(); ++z)
1380       Вызывает mask.setOn(static_cast<Index32>(this->coordToOffset(xyz)))
1387 Цикл — for (MaskOffIter maskIter = mask.beginOff(); maskIter; ++maskIter)
1388   Вызывает this->setValueOff(maskIter.pos(), background)
```

<a id="sym-1875625"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1398 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill(const CoordBBox & bbox,bool value,bool active)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1398–1415

```
1400 Объявляет — auto clippedBBox = this->getNodeBoundingBox();
1401 Вызывает clippedBBox.intersect(bbox)
1402 Если (!clippedBBox)
1402   Завершает вызов без значения
1404 Цикл — for (Int32 x = clippedBBox.min().x(); x <= clippedBBox.max().x(); ++x)
1405   Объявляет — const Index offsetX = (x & (DIM-1u))<<2*Log2Dim;
1406   Цикл — for (Int32 y = clippedBBox.min().y(); y <= clippedBBox.max().y(); ++y)
1407     Объявляет — const Index offsetXY = offsetX + ((y & (DIM-1u))<< Log2Dim);
1408     Цикл — for (Int32 z = clippedBBox.min().z(); z <= clippedBBox.max().z(); ++z)
1409       Объявляет — const Index offset = offsetXY + (z & (DIM-1u));
1410       Вызывает mValueMask.set(offset, active)
1411       Вызывает mBuffer.mData.set(offset, value)
```

<a id="sym-1875626"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1419 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill(const bool & value)
```

Передаёт управление mBuffer.fill с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1419–1422

```
1421 Вызывает mBuffer.fill(value)
```

<a id="sym-1875627"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1426 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill(const bool & value,bool active)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1426–1430

```
1428 Вызывает mBuffer.fill(value)
1429 Вызывает mValueMask.set(active)
```

<a id="sym-1875628"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyToDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1439 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyToDense(const CoordBBox & bbox,DenseT & dense) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1439–1458

```
1441 Операция — using DenseValueType = typename DenseT::ValueType;
1443 Объявляет — const size_t xStride = dense.xStride(), yStride = dense.yStride(), zStride = dense.zStride();
1444 Объявляет — const Coord& min = dense.bbox().min();
1445 Объявляет — DenseValueType* t0 = dense.data() + zStride * (bbox.min()[2] - min[2]);
1446 Объявляет — const Int32 n0 = bbox.min()[2] & (DIM-1u);
1447 Цикл — for (Int32 x = bbox.min()[0], ex = bbox.max()[0] + 1; x < ex; ++x)
1448   Объявляет — DenseValueType* t1 = t0 + xStride * (x - min[0]);
1449   Объявляет — const Int32 n1 = n0 + ((x & (DIM-1u)) << 2*LOG2DIM);
1450   Цикл — for (Int32 y = bbox.min()[1], ey = bbox.max()[1] + 1; y < ey; ++y)
1451     Объявляет — DenseValueType* t2 = t1 + yStride * (y - min[1]);
1452     Объявляет — Int32 n2 = n1 + ((y & (DIM-1u)) << LOG2DIM);
1453     Цикл — for (Int32 z = bbox.min()[2], ez = bbox.max()[2] + 1; z < ez; ++z, t2 += zStride)
1454       Записывает в *t2 значение DenseValueType(mBuffer.mData.isOn(n2++))
```

<a id="sym-1875629"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyFromDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1464 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyFromDense(const CoordBBox & bbox,const DenseT & dense,bool background,bool tolerance)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1464–1494

```
1467 Операция — using DenseValueType = typename DenseT::ValueType;
1468 Операция — struct Local { inline static bool toBool(const DenseValueType& v) { return !math::isZero(v); } }
1472 Объявляет — const size_t xStride = dense.xStride(), yStride = dense.yStride(), zStride = dense.zStride();
1473 Объявляет — const Coord& min = dense.bbox().min();
1474 Объявляет — const DenseValueType* s0 = dense.data() + zStride * (bbox.min()[2] - min[2]);
1475 Объявляет — const Int32 n0 = bbox.min()[2] & (DIM-1u);
1476 Цикл — for (Int32 x = bbox.min()[0], ex = bbox.max()[0] + 1; x < ex; ++x)
1477   Объявляет — const DenseValueType* s1 = s0 + xStride * (x - min[0]);
1478   Объявляет — const Int32 n1 = n0 + ((x & (DIM-1u)) << 2*LOG2DIM);
1479   Цикл — for (Int32 y = bbox.min()[1], ey = bbox.max()[1] + 1; y < ey; ++y)
1480     Объявляет — const DenseValueType* s2 = s1 + yStride * (y - min[1]);
1481     Объявляет — Int32 n2 = n1 + ((y & (DIM-1u)) << LOG2DIM);
1482     Цикл — for (Int32 z = bbox.min()[2], ez = bbox.max()[2]+1; z < ez; ++z, ++n2, s2 += zStride)
1484       Если (tolerance || (background == Local::toBool(*s2)))
1485         Вызывает mValueMask.setOff(n2)
1486         Вызывает mBuffer.mData.set(n2, background)
1487       Иначе
1488         Вызывает mValueMask.setOn(n2)
1489         Вызывает mBuffer.mData.set(n2, Local::toBool(*s2))
```

<a id="sym-1875630"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyFromDense::Local::toBool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1469 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyFromDense::Local::toBool(const DenseValueType & v)
```

AST · строки 1469–1469

```
1469 Возвращает !math::isZero(v)
```

<a id="sym-1875631"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1503 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine(const LeafNode & other,CombineOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1503–1516

```
1505 Объявляет — CombineArgs<bool> args;
1506 Цикл — for (Index i = 0; i < SIZE; ++i)
1507   Объявляет — bool result = false, aVal = mBuffer.mData.isOn(i), bVal = other.mBuffer.mData.isOn(i);
1508   Вызывает op(args.setARef(aVal) .setAIsActive(mValueMask.isOn(i)) .setBRef(bVal) .setBIsActive(other.valueMask().isOn(i)) .setResultRef(result))
1513   Вызывает mValueMask.set(i, args.resultIsActive())
1514   Вызывает mBuffer.mData.set(i, result)
```

<a id="sym-1875632"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1522 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine(bool value,bool valueIsActive,CombineOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1522–1534

```
1524 Объявляет — CombineArgs<bool> args;
1525 Вызывает args.setBRef(value).setBIsActive(valueIsActive)
1526 Цикл — for (Index i = 0; i < SIZE; ++i)
1527   Объявляет — bool result = false, aVal = mBuffer.mData.isOn(i);
1528   Вызывает op(args.setARef(aVal) .setAIsActive(mValueMask.isOn(i)) .setResultRef(result))
1531   Вызывает mValueMask.set(i, args.resultIsActive())
1532   Вызывает mBuffer.mData.set(i, result)
```

<a id="sym-1875633"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1543 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2(const LeafNode & other,const OtherType & value,bool valueIsActive,CombineOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1543–1556

```
1546 Объявляет — CombineArgs<bool, OtherType> args;
1547 Вызывает args.setBRef(value).setBIsActive(valueIsActive)
1548 Цикл — for (Index i = 0; i < SIZE; ++i)
1549   Объявляет — bool result = false, aVal = other.mBuffer.mData.isOn(i);
1550   Вызывает op(args.setARef(aVal) .setAIsActive(other.valueMask().isOn(i)) .setResultRef(result))
1553   Вызывает mValueMask.set(i, args.resultIsActive())
1554   Вызывает mBuffer.mData.set(i, result)
```

<a id="sym-1875634"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1562 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2(bool value,const OtherNodeT & other,bool valueIsActive,CombineOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1562–1575

```
1565 Объявляет — CombineArgs<bool, typename OtherNodeT::ValueType> args;
1566 Вызывает args.setARef(value).setAIsActive(valueIsActive)
1567 Цикл — for (Index i = 0; i < SIZE; ++i)
1568   Объявляет — bool result = false, bVal = other.mBuffer.mData.isOn(i);
1569   Вызывает op(args.setBRef(bVal) .setBIsActive(other.valueMask().isOn(i)) .setResultRef(result))
1572   Вызывает mValueMask.set(i, args.resultIsActive())
1573   Вызывает mBuffer.mData.set(i, result)
```

<a id="sym-1875635"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeBool.h, строка 1581 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2(const LeafNode & b0,const OtherNodeT & b1,CombineOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_BOOL_HAS_BEEN_INCLUDED
```

AST · строки 1581–1597

```
1583 Объявляет — CombineArgs<bool, typename OtherNodeT::ValueType> args;
1584 Цикл — for (Index i = 0; i < SIZE; ++i)
1586   Вызывает mValueMask.set(i, b0.valueMask().isOn(i) || b1.valueMask().isOn(i))
1588   Объявляет — bool result = false, b0Val = b0.mBuffer.mData.isOn(i), b1Val = b1.mBuffer.mData.isOn(i);
1589   Вызывает op(args.setARef(b0Val) .setAIsActive(b0.valueMask().isOn(i)) .setBRef(b1Val) .setBIsActive(b1.valueMask().isOn(i)) .setResultRef(result))
1594   Вызывает mValueMask.set(i, args.resultIsActive())
1595   Вызывает mBuffer.mData.set(i, result)
```

<a id="sym-1875636"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 63 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875297) · [вариант 2](symbols-1876.md#sym-1875573) · [вариант 3](symbols-1876.md#sym-1875849)

Комментарий исходника

```
Default constructor
```

<a id="sym-1875637"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 69 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const Coord & xyz,bool value=false,bool dummy=false)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875574) · [вариант 2](symbols-1876.md#sym-1875850)

Комментарий исходника

```
Constructor
@param xyz     the coordinates of a voxel that lies within the node
@param value   the initial value = state for all of this node's voxels
@param dummy   dummy value
```

<a id="sym-1875638"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 72 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(PartialCreate,const Coord & xyz,bool value=false,bool dummy=false)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875575) · [вариант 2](symbols-1876.md#sym-1875851)

Комментарий исходника

```
"Partial creation" constructor used during file input
```

<a id="sym-1875639"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 75 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875300) · [вариант 2](symbols-1876.md#sym-1875576) · [вариант 3](symbols-1876.md#sym-1875852)

Комментарий исходника

```
Deep copy constructor
```

<a id="sym-1875640"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 79 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode<OtherValueType,Log2Dim> & other)
```

[Разбор связанной реализации](symbols-1876.md#sym-1875301)

Комментарий исходника

```
Value conversion copy constructor
```

<a id="sym-1875641"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 83 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode<ValueType,Log2Dim> & other,TopologyCopy)
```

Комментарий исходника

```
Topology copy constructor
```

<a id="sym-1875642"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 89 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode<ValueType,Log2Dim> & other,bool offValue,bool onValue,TopologyCopy)
```

Комментарий исходника

```
@{
@brief Topology copy constructor
@note This variant exists mainly to enable template instantiation.
```

<a id="sym-1875643"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 91 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode<ValueType,Log2Dim> & other,bool background,TopologyCopy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1875644"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::~LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 95 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::~LeafNode()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875305) · [вариант 2](symbols-1876.md#sym-1875582) · [вариант 3](symbols-1876.md#sym-1875857)

Комментарий исходника

```
Destructor
```

<a id="sym-1875645"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::log2dim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 101 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::log2dim()
```

AST · строки 101–101

```
101 Возвращает Log2Dim
```

<a id="sym-1875646"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::dim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 103 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::dim()
```

AST · строки 103–103

```
103 Возвращает DIM
```

<a id="sym-1875647"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 105 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::size()
```

AST · строки 105–105

```
105 Возвращает SIZE
```

<a id="sym-1875648"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::numValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 107 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::numValues()
```

AST · строки 107–107

```
107 Возвращает SIZE
```

<a id="sym-1875649"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 109 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getLevel()
```

AST · строки 109–109

```
109 Возвращает LEVEL
```

<a id="sym-1875650"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getNodeLog2Dims

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 111 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getNodeLog2Dims(std::vector<Index> & dims)
```

Передаёт управление dims.push_back с аргументами Log2Dim. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает dims.push_back(Log2Dim)
```

<a id="sym-1875651"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getChildDim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 113 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getChildDim()
```

AST · строки 113–113

```
113 Возвращает 1
```

<a id="sym-1875652"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::leafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 115 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::leafCount()
```

AST · строки 115–115

```
115 Возвращает 1
```

<a id="sym-1875653"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 117 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::nodeCount(std::vector<Index64> &) const
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-1875654"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 119 · function

```
OPENVDB_DEPRECATED_MESSAGE ("Use input type std::vector<Index64> for nodeCount.")void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::nodeCount(std::vector<Index32> &) const
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-1875655"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::nonLeafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 121 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::nonLeafCount()
```

AST · строки 121–121

```
121 Возвращает 0
```

<a id="sym-1875656"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::onVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 124 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::onVoxelCount() const
```

Возвращает результат mBuffer.mData.countOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает mBuffer.mData.countOn()
```

<a id="sym-1875657"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 126 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offVoxelCount() const
```

Возвращает результат mBuffer.mData.countOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает mBuffer.mData.countOff()
```

<a id="sym-1875658"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::onLeafVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 127 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::onLeafVoxelCount() const
```

Возвращает результат this->onVoxelCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает this->onVoxelCount()
```

<a id="sym-1875659"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offLeafVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 128 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offLeafVoxelCount() const
```

Возвращает результат this->offVoxelCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает this->offVoxelCount()
```

<a id="sym-1875660"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::onTileCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 129 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::onTileCount()
```

AST · строки 129–129

```
129 Возвращает 0
```

<a id="sym-1875661"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offTileCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 130 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offTileCount()
```

AST · строки 130–130

```
130 Возвращает 0
```

<a id="sym-1875662"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isEmpty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 133 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isEmpty() const
```

Возвращает результат mBuffer.mData.isOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает mBuffer.mData.isOff()
```

<a id="sym-1875663"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 135 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isDense() const
```

Возвращает результат mBuffer.mData.isOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает mBuffer.mData.isOn()
```

<a id="sym-1875664"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isAllocated

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 139 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isAllocated() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 139–139

```
139 Возвращает true
```

<a id="sym-1875665"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::allocate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 143 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::allocate()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 143–143

```
143 Возвращает true
```

<a id="sym-1875666"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 146 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsage() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875332) · [вариант 2](symbols-1876.md#sym-1875583) · [вариант 3](symbols-1876.md#sym-1875858)

Комментарий исходника

```
Return the memory in bytes occupied by this node.
```

<a id="sym-1875667"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsageIfLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 147 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsageIfLoaded() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875333) · [вариант 2](symbols-1876.md#sym-1875584) · [вариант 3](symbols-1876.md#sym-1875859)

<a id="sym-1875668"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::evalActiveBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 152 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::evalActiveBoundingBox(CoordBBox & bbox,bool visitVoxels=true) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875334) · [вариант 2](symbols-1876.md#sym-1875585) · [вариант 3](symbols-1876.md#sym-1875860)

Комментарий исходника

```
Expand the given bounding box so that it includes this leaf node's active voxels.
If visitVoxels is false this LeafNode will be approximated as dense, i.e. with all
voxels active. Else the individual active voxels are visited to produce a tight bbox.
```

<a id="sym-1875669"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getNodeBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 156 · function

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getNodeBoundingBox() const
```

Возвращает результат CoordBBox::createCube с аргументами mOrigin, DIM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает CoordBBox::createCube(mOrigin, DIM)
```

<a id="sym-1875670"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setOrigin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 159 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setOrigin(const Coord & origin)
```

Выполняет присваивание mOrigin из origin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–159

```
159 Записывает в mOrigin значение origin
```

<a id="sym-1875671"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::origin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 162 · function

```
const Coord & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::origin() const
```

Границы Ctags · строки 162–162

```
162 Возвращает mOrigin
```

<a id="sym-1875672"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getOrigin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 163 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getOrigin(Coord & origin) const
```

Выполняет присваивание origin из mOrigin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–163

```
163 Записывает в origin значение mOrigin
```

<a id="sym-1875673"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getOrigin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 164 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getOrigin(Int32 & x,Int32 & y,Int32 & z) const
```

Передаёт управление mOrigin.asXYZ с аргументами x, y, z. Сам вызов записан как отдельная инструкция.

AST · строки 164–164

```
164 Вызывает mOrigin.asXYZ(x, y, z)
```

<a id="sym-1875674"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::coordToOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 168 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::coordToOffset(const Coord & xyz)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875307) · [вариант 2](symbols-1876.md#sym-1875588) · [вариант 3](symbols-1876.md#sym-1875863)

Комментарий исходника

```
Return the linear table offset of the given global or local coordinates.
```

<a id="sym-1875675"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToLocalCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 171 · prototype

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToLocalCoord(Index n)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875308) · [вариант 2](symbols-1876.md#sym-1875589) · [вариант 3](symbols-1876.md#sym-1875864)

Комментарий исходника

```
@brief Return the local coordinates for a linear table offset,
where offset 0 has coordinates (0, 0, 0).
```

<a id="sym-1875676"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToGlobalCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 173 · prototype

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToGlobalCoord(Index n) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875309) · [вариант 2](symbols-1876.md#sym-1875590) · [вариант 3](symbols-1876.md#sym-1875865)

Комментарий исходника

```
Return the global coordinates for a linear table offset.
```

<a id="sym-1875677"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::transientData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 176 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::transientData() const
```

AST · строки 176–176

```
176 Возвращает mTransientData
```

<a id="sym-1875678"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setTransientData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 178 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setTransientData(Index32 transientData)
```

Выполняет присваивание mTransientData из transientData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–178

```
178 Записывает в mTransientData значение transientData
```

<a id="sym-1875679"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 181 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::str() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875306) · [вариант 2](symbols-1876.md#sym-1875587) · [вариант 3](symbols-1876.md#sym-1875862)

Комментарий исходника

```
Return a string representation of this node.
```

<a id="sym-1875680"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::hasSameTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 186 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::hasSameTopology(const LeafNode<OtherType,OtherLog2Dim> * other) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875335) · [вариант 2](symbols-1876.md#sym-1875586) · [вариант 3](symbols-1876.md#sym-1875861)

Комментарий исходника

```
@brief Return @c true if the given node (which may have a different @c ValueType
than this node) has the same active value topology as this node.
```

<a id="sym-1875681"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 189 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator ==(const LeafNode &) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875331) · [вариант 2](symbols-1876.md#sym-1875596) · [вариант 3](symbols-1876.md#sym-1875871)

Комментарий исходника

```
Check for buffer equivalence by value.
```

<a id="sym-1875682"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 190 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator !=(const LeafNode &) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875123) · [вариант 2](symbols-1876.md#sym-1875597) · [вариант 3](symbols-1876.md#sym-1875872)

<a id="sym-1875683"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::swap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 197 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::swap(Buffer & other)
```

Передаёт управление mBuffer.swap с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 197–197

```
197 Вызывает mBuffer.swap(other)
```

<a id="sym-1875684"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::buffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 198 · function

```
const Buffer & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::buffer() const
```

Границы Ctags · строки 198–198

```
198 Возвращает mBuffer
```

<a id="sym-1875685"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::buffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 199 · function

```
Buffer & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::buffer()
```

Границы Ctags · строки 199–199

```
199 Возвращает mBuffer
```

<a id="sym-1875686"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 205 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readTopology(std::istream &,bool fromHalf=false)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875325) · [вариант 2](symbols-1876.md#sym-1875591) · [вариант 3](symbols-1876.md#sym-1875866)

Комментарий исходника

```

I/O methods

Read in just the topology.
```

<a id="sym-1875687"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 207 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeTopology(std::ostream &,bool toHalf=false) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875326) · [вариант 2](symbols-1876.md#sym-1875592) · [вариант 3](symbols-1876.md#sym-1875867)

Комментарий исходника

```
Write out just the topology.
```

<a id="sym-1875688"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 210 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers(std::istream &,bool fromHalf=false)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875328) · [вариант 2](symbols-1876.md#sym-1875594) · [вариант 3](symbols-1876.md#sym-1875869)

Комментарий исходника

```
Read in the topology and the origin.
```

<a id="sym-1875689"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 211 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers(std::istream & is,const CoordBBox &,bool fromHalf=false)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875329) · [вариант 2](symbols-1876.md#sym-1875593) · [вариант 3](symbols-1876.md#sym-1875868)

<a id="sym-1875690"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 213 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeBuffers(std::ostream &,bool toHalf=false) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875330) · [вариант 2](symbols-1876.md#sym-1875595) · [вариант 3](symbols-1876.md#sym-1875870)

Комментарий исходника

```
Write out the topology and the origin.
```

<a id="sym-1875691"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 219 · prototype

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue(const Coord & xyz) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875605) · [вариант 2](symbols-1876.md#sym-1875880)

Комментарий исходника

```

Accessor methods

Return the value of the voxel at the given coordinates.
```

<a id="sym-1875692"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 221 · prototype

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue(Index offset) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875606) · [вариант 2](symbols-1876.md#sym-1875881)

Комментарий исходника

```
Return the value of the voxel at the given offset.
```

<a id="sym-1875693"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 226 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue(const Coord & xyz,bool & val) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875607) · [вариант 2](symbols-1876.md#sym-1875882)

Комментарий исходника

```
@brief Return @c true if the voxel at the given coordinates is active.
@param xyz       the coordinates of the voxel to be probed
@param[out] val  the value of the voxel at the given coordinates
```

<a id="sym-1875694"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 230 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue(Index offset,bool & val) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875608) · [вариант 2](symbols-1876.md#sym-1875883)

Комментарий исходника

```
@brief Return @c true if the voxel at the given offset is active.
@param offset    the linear offset of the voxel to be probed
@param[out] val  the value of the voxel at the given coordinates
```

<a id="sym-1875695"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 233 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueLevel(const Coord &)
```

AST · строки 233–233

```
233 Возвращает LEVEL
```

<a id="sym-1875696"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 236 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveState(const Coord & xyz,bool on)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875316) · [вариант 2](symbols-1876.md#sym-1875612) · [вариант 3](symbols-1876.md#sym-1875887)

Комментарий исходника

```
Set the active state of the voxel at the given coordinates but don't change its value.
```

<a id="sym-1875697"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 238 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveState(Index offset,bool on)
```

AST · строки 238–238

```
238 Вызывает OPENVDB_ASSERT(offset<SIZE)
238 Вызывает mBuffer.mData.set(offset, on)
```

<a id="sym-1875698"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 241 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnly(const Coord & xyz,bool val)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875611) · [вариант 2](symbols-1876.md#sym-1875886)

Комментарий исходника

```
Set the value of the voxel at the given coordinates but don't change its active state.
```

<a id="sym-1875699"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 243 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnly(Index offset,bool val)
```

AST · строки 243–243

```
243 Вызывает OPENVDB_ASSERT(offset<SIZE)
243 Вызывает mBuffer.setValue(offset,val)
```

<a id="sym-1875700"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 246 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff(const Coord & xyz)
```

AST · строки 246–246

```
246 Вызывает mBuffer.mData.setOff(this->coordToOffset(xyz))
```

<a id="sym-1875701"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 248 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff(Index offset)
```

AST · строки 248–248

```
248 Вызывает OPENVDB_ASSERT(offset < SIZE)
248 Вызывает mBuffer.mData.setOff(offset)
```

<a id="sym-1875702"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 251 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff(const Coord & xyz,bool val)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875613) · [вариант 2](symbols-1876.md#sym-1875888)

Комментарий исходника

```
Set the value of the voxel at the given coordinates and mark the voxel as inactive.
```

<a id="sym-1875703"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 253 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff(Index offset,bool val)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875614) · [вариант 2](symbols-1876.md#sym-1875889)

Комментарий исходника

```
Set the value of the voxel at the given offset and mark the voxel as inactive.
```

<a id="sym-1875704"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 256 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn(const Coord & xyz)
```

AST · строки 256–256

```
256 Вызывает mBuffer.mData.setOn(this->coordToOffset(xyz))
```

<a id="sym-1875705"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 258 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn(Index offset)
```

AST · строки 258–258

```
258 Вызывает OPENVDB_ASSERT(offset < SIZE)
258 Вызывает mBuffer.mData.setOn(offset)
```

<a id="sym-1875706"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 261 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn(const Coord & xyz,bool val)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875609) · [вариант 2](symbols-1876.md#sym-1875884)

Комментарий исходника

```
Set the value of the voxel at the given coordinates and mark the voxel as active.
```

<a id="sym-1875707"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 263 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValue(const Coord & xyz,bool val)
```

Передаёт управление this->setValueOn с аргументами xyz, val. Сам вызов записан как отдельная инструкция.

AST · строки 263–263

```
263 Вызывает this->setValueOn(xyz, val)
```

<a id="sym-1875708"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 265 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn(Index offset,bool val)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875610) · [вариант 2](symbols-1876.md#sym-1875885)

Комментарий исходника

```
Set the value of the voxel at the given offset and mark the voxel as active.
```

<a id="sym-1875709"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 270 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValue(Index offset,const ModifyOp & op)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875202) · [вариант 2](symbols-1876.md#sym-1875615) · [вариант 3](symbols-1876.md#sym-1875890)

Комментарий исходника

```
@brief Apply a functor to the value of the voxel at the given offset
and mark the voxel as active.
```

<a id="sym-1875710"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 274 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValue(const Coord & xyz,const ModifyOp & op)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875203) · [вариант 2](symbols-1876.md#sym-1875616) · [вариант 3](symbols-1876.md#sym-1875891)

Комментарий исходника

```
@brief Apply a functor to the value of the voxel at the given coordinates
and mark the voxel as active.
```

<a id="sym-1875711"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 278 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndActiveState(const Coord & xyz,const ModifyOp & op)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875204) · [вариант 2](symbols-1876.md#sym-1875617) · [вариант 3](symbols-1876.md#sym-1875892)

Комментарий исходника

```
Apply a functor to the voxel at the given coordinates.
```

<a id="sym-1875712"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValuesOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 281 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValuesOn()
```

Передаёт управление mBuffer.mData.setOn без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 281–281

```
281 Вызывает mBuffer.mData.setOn()
```

<a id="sym-1875713"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValuesOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 283 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValuesOff()
```

Передаёт управление mBuffer.mData.setOff без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 283–283

```
283 Вызывает mBuffer.mData.setOff()
```

<a id="sym-1875714"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 286 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOn(const Coord & xyz) const
```

AST · строки 286–286

```
286 Возвращает this->isValueOn(this->coordToOffset(xyz))
```

<a id="sym-1875715"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 288 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOn(Index offset) const
```

AST · строки 288–288

```
288 Вызывает OPENVDB_ASSERT(offset < SIZE)
288 Возвращает mBuffer.mData.isOn(offset)
```

<a id="sym-1875716"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 290 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOff(const Coord & xyz) const
```

AST · строки 290–290

```
290 Возвращает this->isValueOff(this->coordToOffset(xyz))
```

<a id="sym-1875717"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 292 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOff(Index offset) const
```

AST · строки 292–292

```
292 Вызывает OPENVDB_ASSERT(offset < SIZE)
292 Возвращает mBuffer.mData.isOff(offset)
```

<a id="sym-1875718"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::hasActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 295 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::hasActiveTiles()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 295–295

```
295 Возвращает false
```

<a id="sym-1875719"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 298 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::clip(const CoordBBox &,bool background)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875624) · [вариант 2](symbols-1876.md#sym-1875898)

Комментарий исходника

```
Set all voxels that lie outside the given axis-aligned box to the background.
```

<a id="sym-1875720"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 301 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill(const CoordBBox & bbox,bool value,bool=false)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875625) · [вариант 2](symbols-1876.md#sym-1875899)

Комментарий исходника

```
Set all voxels within an axis-aligned box to the specified value.
```

<a id="sym-1875721"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::denseFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 303 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::denseFill(const CoordBBox & bbox,bool value,bool=false)
```

Передаёт управление this->fill с аргументами bbox, value. Сам вызов записан как отдельная инструкция.

AST · строки 303–303

```
303 Вызывает this->fill(bbox, value)
```

<a id="sym-1875722"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 306 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill(const bool & value,bool dummy=false)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875627) · [вариант 2](symbols-1876.md#sym-1875900)

Комментарий исходника

```
Set the state of all voxels to the specified active state.
```

<a id="sym-1875723"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyToDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 320 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyToDense(const CoordBBox & bbox,DenseT & dense) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875323) · [вариант 2](symbols-1876.md#sym-1875628) · [вариант 3](symbols-1876.md#sym-1875901)

Комментарий исходника

```
@brief Copy into a dense grid the values of the voxels that lie within
a given bounding box.

@param bbox   inclusive bounding box of the voxels to be copied into the dense grid
@param dense  dense grid with a stride in @e z of one (see tools::Dense
in tools/Dense.h for the required API)

@note @a bbox is assumed to be identical to or contained in the coordinate domains
of both the dense grid and this node, i.e., no bounds checking is performed.
@note Consider using tools::CopyToDense in tools/Dense.h
instead of calling this method directly.
```

<a id="sym-1875724"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyFromDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 339 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyFromDense(const CoordBBox & bbox,const DenseT & dense,bool background,bool tolerance)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875629) · [вариант 2](symbols-1876.md#sym-1875902)

Комментарий исходника

```
@brief Copy from a dense grid into this node the values of the voxels
that lie within a given bounding box.
@details Only values that are different (by more than the given tolerance)
from the background value will be active.  Other values are inactive
and truncated to the background value.

@param bbox        inclusive bounding box of the voxels to be copied into this node
@param dense       dense grid with a stride in @e z of one (see tools::Dense
in tools/Dense.h for the required API)
@param background  background value of the tree that this node belongs to
@param tolerance   tolerance within which a value equals the background value

@note @a bbox is assumed to be identical to or contained in the coordinate domains
of both the dense grid and this node, i.e., no bounds checking is performed.
@note Consider using tools::CopyFromDense in tools/Dense.h
instead of calling this method directly.
```

<a id="sym-1875725"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 344 · function

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueAndCache(const Coord & xyz,AccessorT &) const
```

Возвращает результат this->getValue с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 344–344

```
344 Возвращает this->getValue(xyz)
```

<a id="sym-1875726"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOnAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 349 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueOnAndCache(const Coord & xyz,AccessorT &) const
```

Возвращает результат this->isValueOn с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–349

```
349 Возвращает this->isValueOn(xyz)
```

<a id="sym-1875727"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 354 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueAndCache(const Coord & xyz,bool val,AccessorT &)
```

Передаёт управление this->setValueOn с аргументами xyz, val. Сам вызов записан как отдельная инструкция.

AST · строки 354–354

```
354 Вызывает this->setValueOn(xyz, val)
```

<a id="sym-1875728"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnlyAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 360 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnlyAndCache(const Coord & xyz,bool val,AccessorT &)
```

Передаёт управление this->setValueOnly с аргументами xyz,val. Сам вызов записан как отдельная инструкция.

AST · строки 360–360

```
360 Вызывает this->setValueOnly(xyz,val)
```

<a id="sym-1875729"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOffAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 365 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOffAndCache(const Coord & xyz,bool value,AccessorT &)
```

Передаёт управление this->setValueOff с аргументами xyz, value. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает this->setValueOff(xyz, value)
```

<a id="sym-1875730"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 374 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndCache(const Coord & xyz,const ModifyOp & op,AccessorT &)
```

Передаёт управление this->modifyValue с аргументами xyz, op. Сам вызов записан как отдельная инструкция.

AST · строки 374–377

```
376 Вызывает this->modifyValue(xyz, op)
```

<a id="sym-1875731"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndActiveStateAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 382 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndActiveStateAndCache(const Coord & xyz,const ModifyOp & op,AccessorT &)
```

Передаёт управление this->modifyValueAndActiveState с аргументами xyz, op. Сам вызов записан как отдельная инструкция.

AST · строки 382–385

```
384 Вызывает this->modifyValueAndActiveState(xyz, op)
```

<a id="sym-1875732"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveStateAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 391 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveStateAndCache(const Coord & xyz,bool on,AccessorT &)
```

Передаёт управление this->setActiveState с аргументами xyz, on. Сам вызов записан как отдельная инструкция.

AST · строки 391–394

```
393 Вызывает this->setActiveState(xyz, on)
```

<a id="sym-1875733"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 400 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValueAndCache(const Coord & xyz,bool & val,AccessorT &) const
```

Возвращает результат this->probeValue с аргументами xyz, val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–403

```
402 Возвращает this->probeValue(xyz, val)
```

<a id="sym-1875734"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueLevelAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 408 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueLevelAndCache(const Coord &,AccessorT &)
```

AST · строки 408–408

```
408 Возвращает LEVEL
```

<a id="sym-1875735"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getFirstValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 413 · function

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getFirstValue() const
```

Границы Ctags · строки 413–413

```
413 Если (mBuffer.mData.isOn(0))
413   Возвращает Buffer::sOn
413 Иначе
413   Возвращает Buffer::sOff
```

<a id="sym-1875736"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getLastValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 417 · function

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getLastValue() const
```

Границы Ctags · строки 417–417

```
417 Если (mBuffer.mData.isOn(SIZE-1))
417   Возвращает Buffer::sOn
417 Иначе
417   Возвращает Buffer::sOff
```

<a id="sym-1875737"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isConstant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 422 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isConstant(bool & constValue,bool & state,bool tolerance=0) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875598) · [вариант 2](symbols-1876.md#sym-1875873)

Комментарий исходника

```
Return @c true if all of this node's voxels have the same active state
and are equal to within the given tolerance, and return the value in
@a constValue and the active state in @a state.
```

<a id="sym-1875738"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 429 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianAll() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875599) · [вариант 2](symbols-1876.md#sym-1875874)

Комментарий исходника

```
@brief Computes the median value of all the active and inactive voxels in this node.
@return The median value.

@details The median for boolean values is defined as the mode
of the values, i.e. the value that occurs most often.
```

<a id="sym-1875739"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 438 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOn(ValueType & value) const
```

Комментарий исходника

```
@brief Computes the median value of all the active voxels in this node.
@return The number of active voxels.

@param value Updated with the median value of all the active voxels.

@note Since the value and state are shared for this
specialization of the LeafNode the @a value will always be true!
```

<a id="sym-1875740"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 448 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOff(ValueType & value) const
```

Комментарий исходника

```
@brief Computes the median value of all the inactive voxels in this node.
@return The number of inactive voxels.

@param value Updated with the median value of all the inactive
voxels.

@note Since the value and state are shared for this
specialization of the LeafNode the @a value will always be false!
```

<a id="sym-1875741"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isInactive

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 451 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isInactive() const
```

Возвращает результат mBuffer.mData.isOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–451

```
451 Возвращает mBuffer.mData.isOff()
```

<a id="sym-1875742"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 460 · function

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueUnsafe(Index offset) const
```

Возвращает результат this->getValue с аргументами offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 460–460

```
460 Возвращает this->getValue(offset)
```

<a id="sym-1875743"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 462 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueUnsafe(Index offset,bool & value) const
```

Возвращает результат this->probeValue с аргументами offset, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–462

```
462 Возвращает this->probeValue(offset, value)
```

<a id="sym-1875744"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveStateUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 464 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveStateUnsafe(Index offset,bool on)
```

Передаёт управление this->setActiveState с аргументами offset, on. Сам вызов записан как отдельная инструкция.

AST · строки 464–464

```
464 Вызывает this->setActiveState(offset, on)
```

<a id="sym-1875745"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnlyUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 466 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnlyUnsafe(Index offset,const bool & value)
```

Возвращает результат this->setValueOnly с аргументами offset, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–466

```
466 Возвращает this->setValueOnly(offset, value)
```

<a id="sym-1875746"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 468 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnUnsafe(Index offset)
```

Передаёт управление this->setValueOn с аргументами offset. Сам вызов записан как отдельная инструкция.

AST · строки 468–468

```
468 Вызывает this->setValueOn(offset)
```

<a id="sym-1875747"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 470 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnUnsafe(Index offset,const bool & value)
```

Передаёт управление this->setValueOn с аргументами offset, value. Сам вызов записан как отдельная инструкция.

AST · строки 470–470

```
470 Вызывает this->setValueOn(offset, value)
```

<a id="sym-1875748"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOffUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 472 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOffUnsafe(Index offset)
```

Передаёт управление this->setValueOff с аргументами offset. Сам вызов записан как отдельная инструкция.

AST · строки 472–472

```
472 Вызывает this->setValueOff(offset)
```

<a id="sym-1875749"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOffUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 474 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOffUnsafe(Index offset,const bool & value)
```

Передаёт управление this->setValueOff с аргументами offset, value. Сам вызов записан как отдельная инструкция.

AST · строки 474–474

```
474 Вызывает this->setValueOff(offset, value)
```

<a id="sym-1875750"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::resetBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 478 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::resetBackground(bool,bool)
```

AST · строки 478–478

```
478 Пустое тело функции.
```

<a id="sym-1875751"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::negate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 481 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::negate()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

Передаёт управление mBuffer.mData.toggle без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 481–481

```
481 Вызывает mBuffer.mData.toggle()
```

<a id="sym-1875752"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 484 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge(const LeafNode & other,bool bg=false,bool otherBG=false)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875619) · [вариант 2](symbols-1876.md#sym-1875893)

<a id="sym-1875753"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 485 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge(bool tileValue,bool tileActive=false)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875620) · [вариант 2](symbols-1876.md#sym-1875894)

<a id="sym-1875754"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::voxelizeActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 489 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::voxelizeActiveTiles(bool=true)
```

AST · строки 489–489

```
489 Пустое тело функции.
```

<a id="sym-1875755"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyUnion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 498 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyUnion(const LeafNode<OtherType,Log2Dim> & other,const bool preserveTiles=false)
```

Комментарий исходника

```
@brief Union this node's set of active values with the active values
of the other node, whose @c ValueType may be different. So a
resulting voxel will be active if either of the original voxels
were active.

@note This operation modifies only active states, not values.
```

<a id="sym-1875756"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyIntersection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 512 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyIntersection(const LeafNode<OtherType,Log2Dim> & other,const bool &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875622) · [вариант 2](symbols-1876.md#sym-1875896)

Комментарий исходника

```
@brief Intersect this node's set of active values with the active values
of the other node, whose @c ValueType may be different. So a
resulting voxel will be active only if both of the original voxels
were active.

@details The last dummy argument is required to match the signature
for InternalNode::topologyIntersection.

@note This operation modifies only active states, not
values. Also note that this operation can result in all voxels
being inactive so consider subsequently calling prune.
```

<a id="sym-1875757"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyDifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 526 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyDifference(const LeafNode<OtherType,Log2Dim> & other,const bool &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875623) · [вариант 2](symbols-1876.md#sym-1875897)

Комментарий исходника

```
@brief Difference this node's set of active values with the active values
of the other node, whose @c ValueType may be different. So a
resulting voxel will be active only if the original voxel is
active in this LeafNode and inactive in the other LeafNode.

@details The last dummy argument is required to match the signature
for InternalNode::topologyDifference.

@note This operation modifies only active states, not values.
Also, because it can deactivate all of this node's voxels,
consider subsequently calling prune.
```

<a id="sym-1875758"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 529 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine(const LeafNode & other,CombineOp & op)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875352) · [вариант 2](symbols-1876.md#sym-1875631) · [вариант 3](symbols-1876.md#sym-1875904)

<a id="sym-1875759"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 531 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine(bool,bool valueIsActive,CombineOp & op)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875632) · [вариант 2](symbols-1876.md#sym-1875905)

<a id="sym-1875760"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 534 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2(const LeafNode & other,const OtherType &,bool valueIsActive,CombineOp &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875354) · [вариант 2](symbols-1876.md#sym-1875633) · [вариант 3](symbols-1876.md#sym-1875906)

<a id="sym-1875761"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 536 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2(bool,const OtherNodeT & other,bool valueIsActive,CombineOp &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875634) · [вариант 2](symbols-1876.md#sym-1875907)

<a id="sym-1875762"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 538 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2(const LeafNode & b0,const OtherNodeT & b1,CombineOp &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875356) · [вариант 2](symbols-1876.md#sym-1875635) · [вариант 3](symbols-1876.md#sym-1875908)

<a id="sym-1875763"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::prune

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 542 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::prune(const ValueType &=zeroVal<ValueType> ())
```

AST · строки 542–542

```
542 Пустое тело функции.
```

<a id="sym-1875764"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 543 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addLeaf(LeafNode *)
```

AST · строки 543–543

```
543 Пустое тело функции.
```

<a id="sym-1875765"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 545 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addLeafAndCache(LeafNode *,AccessorT &)
```

AST · строки 545–545

```
545 Пустое тело функции.
```

<a id="sym-1875766"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::stealNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 547 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::stealNode(const Coord &,const ValueType &,bool)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 547–547

```
547 Возвращает nullptr
```

<a id="sym-1875767"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 549 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeNode(const Coord &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 549–549

```
549 Возвращает nullptr
```

<a id="sym-1875768"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 551 · function

```
const NodeT * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstNode(const Coord &) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 551–551

```
551 Возвращает nullptr
```

<a id="sym-1875769"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 552 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getNodes(ArrayT &) const
```

AST · строки 552–552

```
552 Пустое тело функции.
```

<a id="sym-1875770"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::stealNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 553 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::stealNodes(ArrayT &,const ValueType &,bool)
```

AST · строки 553–553

```
553 Пустое тело функции.
```

<a id="sym-1875771"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 556 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile(Index level,const Coord &,bool val,bool active)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875602) · [вариант 2](symbols-1876.md#sym-1875877)

Употребления имени в той же области · [строка 1649](symbols-1876.md#sym-1875343) · [строка 1141](symbols-1876.md#sym-1875604) · [строка 1115](symbols-1876.md#sym-1875879)

<a id="sym-1875772"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 557 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile(Index offset,bool val,bool active)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875603) · [вариант 2](symbols-1876.md#sym-1875878)

Употребления имени в той же области · [строка 1649](symbols-1876.md#sym-1875343) · [строка 1141](symbols-1876.md#sym-1875604) · [строка 1115](symbols-1876.md#sym-1875879)

<a id="sym-1875773"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTileAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 559 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTileAndCache(Index level,const Coord &,bool val,bool active,AccessorT &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1876.md#sym-1875604) · [вариант 2](symbols-1876.md#sym-1875879)

<a id="sym-1875774"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::touchLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 563 · function

```
LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::touchLeaf(const Coord &)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 563–563

```
563 Возвращает this
```

<a id="sym-1875775"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::touchLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 565 · function

```
LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::touchLeafAndCache(const Coord &,AccessorT &)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 565–565

```
565 Возвращает this
```

<a id="sym-1875776"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 566 · function

```
LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeaf(const Coord &)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 566–566

```
566 Возвращает this
```

<a id="sym-1875777"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 568 · function

```
LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeafAndCache(const Coord &,AccessorT &)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 568–568

```
568 Возвращает this
```

<a id="sym-1875778"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeNodeAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 570 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeNodeAndCache(const Coord &,AccessorT &)
```

AST с фрагментами · строки 570–576

```
572 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN if (!(std::is_same<NodeT, LeafNode>::value))
573 Возвращает nullptr
574 Возвращает reinterpret_cast<NodeT*>(this)
575 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1875779"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 580 · function

```
const LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeaf(const Coord &) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 580–580

```
580 Возвращает this
```

<a id="sym-1875780"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 582 · function

```
const LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeLeafAndCache(const Coord &,AccessorT &) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 582–582

```
582 Возвращает this
```

<a id="sym-1875781"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 583 · function

```
const LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstLeaf(const Coord &) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 583–583

```
583 Возвращает this
```

<a id="sym-1875782"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 585 · function

```
const LeafNode * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstLeafAndCache(const Coord &,AccessorT &) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 585–585

```
585 Возвращает this
```

<a id="sym-1875783"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstNodeAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 587 · function

```
const NodeT * openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeConstNodeAndCache(const Coord &,AccessorT &) const
```

AST с фрагментами · строки 587–593

```
589 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN if (!(std::is_same<NodeT, LeafNode>::value))
590 Возвращает nullptr
591 Возвращает reinterpret_cast<const NodeT*>(this)
592 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1875784"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::ValueIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 612 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::ValueIter()
```

AST · строки 612–612

```
612 Пустое тело функции.
```

<a id="sym-1875785"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::ValueIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 613 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::ValueIter(const MaskIterT & iter,NodeT * parent)
```

AST · строки 613–613

```
613 Инициализирует — : BaseT(iter, parent)
613 Пустое тело функции.
```

<a id="sym-1875786"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::getItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 615 · function

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::getItem(Index pos) const
```

Границы Ctags · строки 615–615

```
615 Возвращает this->parent().getValue(pos)
```

<a id="sym-1875787"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 616 · function

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::getValue() const
```

Границы Ctags · строки 616–616

```
616 Возвращает this->getItem(this->pos())
```

<a id="sym-1875788"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::setItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 619 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::setItem(Index pos,bool value) const
```

AST · строки 619–619

```
619 Вызывает this->parent().setValueOnly(pos, value)
```

<a id="sym-1875789"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 621 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::setValue(bool value) const
```

AST · строки 621–621

```
621 Вызывает this->setItem(this->pos(), value)
```

<a id="sym-1875790"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::modifyItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 625 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::modifyItem(Index n,const ModifyOp & op) const
```

AST · строки 625–625

```
625 Вызывает this->parent().modifyValue(n, op)
```

<a id="sym-1875791"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 628 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ValueIter::modifyValue(const ModifyOp & op) const
```

AST · строки 628–628

```
628 Вызывает this->modifyItem(this->pos(), op)
```

<a id="sym-1875792"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ChildIter::ChildIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 636 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ChildIter::ChildIter()
```

AST · строки 636–636

```
636 Пустое тело функции.
```

<a id="sym-1875793"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ChildIter::ChildIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 637 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::ChildIter::ChildIter(const MaskIterT & iter,NodeT * parent)
```

AST · строки 637–638

```
637 Инициализирует — : SparseIteratorBase< MaskIterT, ChildIter<MaskIterT, NodeT>, NodeT, bool>(iter, parent)
638 Пустое тело функции.
```

<a id="sym-1875794"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::DenseIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 648 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::DenseIter()
```

AST · строки 648–648

```
648 Пустое тело функции.
```

<a id="sym-1875795"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::DenseIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 649 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::DenseIter(const MaskDenseIter & iter,NodeT * parent)
```

AST · строки 649–649

```
649 Инициализирует — : BaseT(iter, parent)
649 Пустое тело функции.
```

<a id="sym-1875796"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::getItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 651 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::getItem(Index pos,void * & child,NonConstValueT & value) const
```

AST · строки 651–656

```
653 Записывает в value значение this->parent().getValue(pos)
654 Записывает в child значение nullptr
655 Возвращает false
```

<a id="sym-1875797"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::unsetItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 662 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::DenseIter::unsetItem(Index pos,const ValueT & val) const
```

AST · строки 662–662

```
662 Вызывает this->parent().setValueOnly(pos, val)
```

<a id="sym-1875798"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 679 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginValueOn() const
```

AST · строки 679–679

```
679 Возвращает ValueOnCIter(mBuffer.mData.beginOn(), this)
```

<a id="sym-1875799"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 680 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOn() const
```

AST · строки 680–680

```
680 Возвращает ValueOnCIter(mBuffer.mData.beginOn(), this)
```

<a id="sym-1875800"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 681 · function

```
ValueOnIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOn()
```

AST · строки 681–681

```
681 Возвращает ValueOnIter(mBuffer.mData.beginOn(), this)
```

<a id="sym-1875801"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 682 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginValueOff() const
```

AST · строки 682–682

```
682 Возвращает ValueOffCIter(mBuffer.mData.beginOff(), this)
```

<a id="sym-1875802"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 683 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOff() const
```

AST · строки 683–683

```
683 Возвращает ValueOffCIter(mBuffer.mData.beginOff(), this)
```

<a id="sym-1875803"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 684 · function

```
ValueOffIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueOff()
```

AST · строки 684–684

```
684 Возвращает ValueOffIter(mBuffer.mData.beginOff(), this)
```

<a id="sym-1875804"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 685 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginValueAll() const
```

AST · строки 685–685

```
685 Возвращает ValueAllCIter(mBuffer.mData.beginDense(), this)
```

<a id="sym-1875805"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 686 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueAll() const
```

AST · строки 686–686

```
686 Возвращает ValueAllCIter(mBuffer.mData.beginDense(), this)
```

<a id="sym-1875806"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 687 · function

```
ValueAllIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginValueAll()
```

AST · строки 687–687

```
687 Возвращает ValueAllIter(mBuffer.mData.beginDense(), this)
```

<a id="sym-1875807"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 689 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendValueOn() const
```

AST · строки 689–689

```
689 Возвращает ValueOnCIter(mBuffer.mData.endOn(), this)
```

<a id="sym-1875808"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 690 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOn() const
```

AST · строки 690–690

```
690 Возвращает ValueOnCIter(mBuffer.mData.endOn(), this)
```

<a id="sym-1875809"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 691 · function

```
ValueOnIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOn()
```

AST · строки 691–691

```
691 Возвращает ValueOnIter(mBuffer.mData.endOn(), this)
```

<a id="sym-1875810"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 692 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendValueOff() const
```

AST · строки 692–692

```
692 Возвращает ValueOffCIter(mBuffer.mData.endOff(), this)
```

<a id="sym-1875811"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 693 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOff() const
```

AST · строки 693–693

```
693 Возвращает ValueOffCIter(mBuffer.mData.endOff(), this)
```

<a id="sym-1875812"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 694 · function

```
ValueOffIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueOff()
```

AST · строки 694–694

```
694 Возвращает ValueOffIter(mBuffer.mData.endOff(), this)
```

<a id="sym-1875813"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 695 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendValueAll() const
```

AST · строки 695–695

```
695 Возвращает ValueAllCIter(mBuffer.mData.endDense(), this)
```

<a id="sym-1875814"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 696 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueAll() const
```

AST · строки 696–696

```
696 Возвращает ValueAllCIter(mBuffer.mData.endDense(), this)
```

<a id="sym-1875815"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 697 · function

```
ValueAllIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endValueAll()
```

AST · строки 697–697

```
697 Возвращает ValueAllIter(mBuffer.mData.endDense(), this)
```

<a id="sym-1875816"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 701 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginChildOn() const
```

AST · строки 701–701

```
701 Возвращает ChildOnCIter(mBuffer.mData.endOn(), this)
```

<a id="sym-1875817"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 702 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOn() const
```

AST · строки 702–702

```
702 Возвращает ChildOnCIter(mBuffer.mData.endOn(), this)
```

<a id="sym-1875818"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 703 · function

```
ChildOnIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOn()
```

AST · строки 703–703

```
703 Возвращает ChildOnIter(mBuffer.mData.endOn(), this)
```

<a id="sym-1875819"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 704 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginChildOff() const
```

AST · строки 704–704

```
704 Возвращает ChildOffCIter(mBuffer.mData.endOff(), this)
```

<a id="sym-1875820"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 705 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOff() const
```

AST · строки 705–705

```
705 Возвращает ChildOffCIter(mBuffer.mData.endOff(), this)
```

<a id="sym-1875821"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 706 · function

```
ChildOffIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildOff()
```

AST · строки 706–706

```
706 Возвращает ChildOffIter(mBuffer.mData.endOff(), this)
```

<a id="sym-1875822"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 707 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cbeginChildAll() const
```

AST · строки 707–707

```
707 Возвращает ChildAllCIter(mBuffer.mData.beginDense(), this)
```

<a id="sym-1875823"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 708 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildAll() const
```

AST · строки 708–708

```
708 Возвращает ChildAllCIter(mBuffer.mData.beginDense(), this)
```

<a id="sym-1875824"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 709 · function

```
ChildAllIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::beginChildAll()
```

AST · строки 709–709

```
709 Возвращает ChildAllIter(mBuffer.mData.beginDense(), this)
```

<a id="sym-1875825"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 711 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendChildOn() const
```

AST · строки 711–711

```
711 Возвращает ChildOnCIter(mBuffer.mData.endOn(), this)
```

<a id="sym-1875826"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 712 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOn() const
```

AST · строки 712–712

```
712 Возвращает ChildOnCIter(mBuffer.mData.endOn(), this)
```

<a id="sym-1875827"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 713 · function

```
ChildOnIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOn()
```

AST · строки 713–713

```
713 Возвращает ChildOnIter(mBuffer.mData.endOn(), this)
```

<a id="sym-1875828"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 714 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendChildOff() const
```

AST · строки 714–714

```
714 Возвращает ChildOffCIter(mBuffer.mData.endOff(), this)
```

<a id="sym-1875829"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 715 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOff() const
```

AST · строки 715–715

```
715 Возвращает ChildOffCIter(mBuffer.mData.endOff(), this)
```

<a id="sym-1875830"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 716 · function

```
ChildOffIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildOff()
```

AST · строки 716–716

```
716 Возвращает ChildOffIter(mBuffer.mData.endOff(), this)
```

<a id="sym-1875831"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 717 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::cendChildAll() const
```

AST · строки 717–717

```
717 Возвращает ChildAllCIter(mBuffer.mData.endDense(), this)
```

<a id="sym-1875832"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 718 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildAll() const
```

AST · строки 718–718

```
718 Возвращает ChildAllCIter(mBuffer.mData.endDense(), this)
```

<a id="sym-1875833"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 719 · function

```
ChildAllIter openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::endChildAll()
```

AST · строки 719–719

```
719 Возвращает ChildAllIter(mBuffer.mData.endDense(), this)
```

<a id="sym-1875834"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 724 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOn(Index n) const
```

Возвращает результат mBuffer.mData.isOn с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–724

```
724 Возвращает mBuffer.mData.isOn(n)
```

<a id="sym-1875835"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 725 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOn() const
```

Возвращает результат mBuffer.mData.isOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 725–725

```
725 Возвращает mBuffer.mData.isOn()
```

<a id="sym-1875836"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 726 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOff(Index n) const
```

Возвращает результат mBuffer.mData.isOff с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 726–726

```
726 Возвращает mBuffer.mData.isOff(n)
```

<a id="sym-1875837"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 727 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isValueMaskOff() const
```

Возвращает результат mBuffer.mData.isOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 727–727

```
727 Возвращает mBuffer.mData.isOff()
```

<a id="sym-1875838"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 728 · function

```
const NodeMaskType & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueMask() const
```

Границы Ctags · строки 728–728

```
728 Возвращает mBuffer.mData
```

<a id="sym-1875839"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::valueMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 729 · function

```
const NodeMaskType & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::valueMask() const
```

Границы Ctags · строки 729–729

```
729 Возвращает mBuffer.mData
```

<a id="sym-1875840"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 730 · function

```
NodeMaskType & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValueMask()
```

Границы Ctags · строки 730–730

```
730 Возвращает mBuffer.mData
```

<a id="sym-1875841"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 731 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMask(const NodeMaskType & mask)
```

Выполняет присваивание mBuffer.mData из mask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 731–731

```
731 Записывает в mBuffer.mData значение mask
```

<a id="sym-1875842"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isChildMaskOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 732 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isChildMaskOn(Index) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 732–732

```
732 Возвращает false
```

<a id="sym-1875843"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isChildMaskOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 733 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isChildMaskOff(Index) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 733–733

```
733 Возвращает true
```

<a id="sym-1875844"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isChildMaskOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 734 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isChildMaskOff() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 734–734

```
734 Возвращает true
```

<a id="sym-1875845"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 736 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMask(Index n,bool on)
```

Передаёт управление mBuffer.mData.set с аргументами n, on. Сам вызов записан как отдельная инструкция.

AST · строки 736–736

```
736 Вызывает mBuffer.mData.set(n, on)
```

<a id="sym-1875846"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMaskOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 737 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMaskOn(Index n)
```

Передаёт управление mBuffer.mData.setOn с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 737–737

```
737 Вызывает mBuffer.mData.setOn(n)
```

<a id="sym-1875847"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMaskOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 738 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueMaskOff(Index n)
```

Передаёт управление mBuffer.mData.setOff с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 738–738

```
738 Вызывает mBuffer.mData.setOff(n)
```

<a id="sym-1875848"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::evalNodeOrigin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 741 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::evalNodeOrigin(Coord & xyz)
```

AST · строки 741–741

```
741 Обновляет xyz операцией &= с ~(DIM - 1)
```

<a id="sym-1875849"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 780 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 780–783

```
781 Инициализирует — : mOrigin(0, 0, 0)
782 Пустое тело функции.
```

<a id="sym-1875850"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 787 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const Coord & xyz,bool value,bool active)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 787–791

```
788 Инициализирует — : mBuffer(value || active) , mOrigin(xyz & (~(DIM - 1)))
790 Пустое тело функции.
```

<a id="sym-1875851"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 796 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(PartialCreate,const Coord & xyz,bool value,bool active)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 796–800

```
797 Инициализирует — : mBuffer(value || active) , mOrigin(xyz & (~(DIM - 1)))
799 Пустое тело функции.
```

<a id="sym-1875852"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 805 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode & other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 805–810

```
806 Инициализирует — : mBuffer(other.mBuffer) , mOrigin(other.mOrigin) , mTransientData(other.mTransientData)
809 Пустое тело функции.
```

<a id="sym-1875853"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 817 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode<ValueT,Log2Dim> & other)
```

AST · строки 817–822

```
818 Инициализирует — : mBuffer(other.valueMask()) , mOrigin(other.origin()) , mTransientData(other.mTransientData)
821 Пустое тело функции.
```

<a id="sym-1875854"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 828 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode<ValueT,Log2Dim> & other,bool,TopologyCopy)
```

AST · строки 828–834

```
830 Инициализирует — : mBuffer(other.valueMask())// value = active state , mOrigin(other.origin()) , mTransientData(other.mTransientData)
833 Пустое тело функции.
```

<a id="sym-1875855"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 840 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode<ValueT,Log2Dim> & other,TopologyCopy)
```

AST · строки 840–845

```
841 Инициализирует — : mBuffer(other.valueMask())// value = active state , mOrigin(other.origin()) , mTransientData(other.mTransientData)
844 Пустое тело функции.
```

<a id="sym-1875856"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 851 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::LeafNode(const LeafNode<ValueT,Log2Dim> & other,bool offValue,bool onValue,TopologyCopy)
```

AST · строки 851–864

```
853 Инициализирует — : mBuffer(other.valueMask()) , mOrigin(other.origin()) , mTransientData(other.mTransientData)
857 Если (offValue==true)
858   Если (onValue==false)
859     Вызывает mBuffer.mData.toggle()
860   Иначе
861     Вызывает mBuffer.mData.setOn()
```

<a id="sym-1875857"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::~LeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 869 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::~LeafNode()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 869–871

```
870 Пустое тело функции.
```

<a id="sym-1875858"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 879 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsage() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

Возвращает результат sizeof с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 879–883

```
882 Возвращает sizeof(*this)
```

<a id="sym-1875859"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsageIfLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 888 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::memUsageIfLoaded() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

Возвращает результат sizeof с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 888–892

```
891 Возвращает sizeof(*this)
```

<a id="sym-1875860"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::evalActiveBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 897 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::evalActiveBoundingBox(CoordBBox & bbox,bool visitVoxels) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 897–909

```
899 Объявляет — CoordBBox this_bbox = this->getNodeBoundingBox();
900 Если (bbox.isInside(this_bbox))
900   Завершает вызов без значения
901 Если (ValueOnCIter iter = this->cbeginValueOn())
902   Если (visitVoxels)
903     Вызывает this_bbox.reset()
904     Цикл — for(; iter; ++iter)
904       Вызывает this_bbox.expand(this->offsetToLocalCoord(iter.pos()))
905     Вызывает this_bbox.translate(this->origin())
907   Вызывает bbox.expand(this_bbox)
```

<a id="sym-1875861"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::hasSameTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 915 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::hasSameTopology(const LeafNode<OtherType,OtherLog2Dim> * other) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 915–919

```
917 Вызывает OPENVDB_ASSERT(other)
918 Возвращает (Log2Dim == OtherLog2Dim && mBuffer.mData == other->getValueMask())
```

<a id="sym-1875862"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 924 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::str() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 924–930

```
926 Объявляет — std::ostringstream ostr;
927 Операция — ostr << "LeafNode @" << mOrigin << ": "
928 Цикл — for (Index32 n = 0; n < SIZE; ++n)
928   Операция — ostr << (mBuffer.mData.isOn(n) ? '#' : '.')
929 Возвращает ostr.str()
```

<a id="sym-1875863"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::coordToOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 938 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::coordToOffset(const Coord & xyz)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 938–944

```
940 Вызывает OPENVDB_ASSERT((xyz[0] & (DIM-1u)) < DIM && (xyz[1] & (DIM-1u)) < DIM && (xyz[2] & (DIM-1u)) < DIM)
941 Возвращает ((xyz[0] & (DIM-1u)) << 2*Log2Dim) + ((xyz[1] & (DIM-1u)) << Log2Dim) + (xyz[2] & (DIM-1u))
```

<a id="sym-1875864"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToLocalCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 949 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToLocalCoord(Index n)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 949–958

```
951 Вызывает OPENVDB_ASSERT(n < (1 << 3*Log2Dim))
952 Объявляет — Coord xyz;
953 Вызывает xyz.setX(n >> 2*Log2Dim)
954 Обновляет n операцией &= с ((1 << 2*Log2Dim) - 1)
955 Вызывает xyz.setY(n >> Log2Dim)
956 Вызывает xyz.setZ(n & ((1 << Log2Dim) - 1))
957 Возвращает xyz
```

<a id="sym-1875865"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToGlobalCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 963 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::offsetToGlobalCoord(Index n) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 963–966

```
965 Возвращает (this->offsetToLocalCoord(n) + this->origin())
```

<a id="sym-1875866"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 974 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readTopology(std::istream & is,bool)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

Передаёт управление mBuffer.mData.load с аргументами is. Сам вызов записан как отдельная инструкция.

AST · строки 974–977

```
976 Вызывает mBuffer.mData.load(is)
```

<a id="sym-1875867"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 982 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeTopology(std::ostream & os,bool) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

Передаёт управление mBuffer.mData.save с аргументами os. Сам вызов записан как отдельная инструкция.

AST · строки 982–985

```
984 Вызывает mBuffer.mData.save(os)
```

<a id="sym-1875868"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 990 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers(std::istream & is,const CoordBBox & clipBBox,bool fromHalf)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 990–1003

```
995 Вызывает this->readBuffers(is, fromHalf)
998 Объявляет — bool background = false;
999 Если (const void* bgPtr = io::getGridBackgroundValuePtr(is))
1000   Записывает в background значение *static_cast<const bool*>(bgPtr)
1002 Вызывает this->clip(clipBBox, background)
```

<a id="sym-1875869"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1008 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::readBuffers(std::istream & is,bool)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1008–1014

```
1011 Вызывает mBuffer.mData.load(is)
1013 Вызывает is.read(reinterpret_cast<char*>(&mOrigin), sizeof(Coord::ValueType) * 3)
```

<a id="sym-1875870"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1019 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::writeBuffers(std::ostream & os,bool) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1019–1025

```
1022 Вызывает mBuffer.mData.save(os)
1024 Вызывает os.write(reinterpret_cast<const char*>(&mOrigin), sizeof(Coord::ValueType) * 3)
```

<a id="sym-1875871"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1033 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator ==(const LeafNode & other) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1033–1036

```
1035 Возвращает mOrigin == other.mOrigin && mBuffer == other.mBuffer
```

<a id="sym-1875872"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1041 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::operator !=(const LeafNode & other) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST с фрагментами · строки 1041–1044

```
1043 Возвращает !(this->operator==(other))
```

<a id="sym-1875873"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isConstant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1052 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::isConstant(bool & constValue,bool & state,bool) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1052–1058

```
1054 Если (!mBuffer.mData.isConstant(state))
1054   Возвращает false
1056 Записывает в constValue значение state
1057 Возвращает true
```

<a id="sym-1875874"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1065 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianAll() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1065–1069

```
1067 Объявляет — const Index countTrue = mBuffer.mData.countOn();
1068 Возвращает countTrue > (NUM_VALUES >> 1)
```

<a id="sym-1875875"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1073 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOn(bool & state) const
```

AST · строки 1073–1078

```
1075 Объявляет — const Index countTrueOn = mBuffer.mData.countOn();
1076 Записывает в state значение true
1077 Возвращает countTrueOn
```

<a id="sym-1875876"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1082 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::medianOff(bool & state) const
```

AST · строки 1082–1087

```
1084 Объявляет — const Index countFalseOff = mBuffer.mData.countOff();
1085 Записывает в state значение false
1086 Возвращает countFalseOff
```

<a id="sym-1875877"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1095 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile(Index,const Coord & xyz,bool val,bool active)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1095–1098

```
1097 Вызывает this->addTile(this->coordToOffset(xyz), val, active)
```

<a id="sym-1875878"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1102 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTile(Index offset,bool val,bool active)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1102–1107

```
1104 Вызывает OPENVDB_ASSERT(offset < SIZE)
1105 Вызывает this->setValueOnly(offset, val)
1106 Вызывает this->setActiveState(offset, active)
```

<a id="sym-1875879"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTileAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1112 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::addTileAndCache(Index level,const Coord & xyz,bool val,bool active,AccessorT &)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

Передаёт управление this->addTile с аргументами level, xyz, val, active. Сам вызов записан как отдельная инструкция.

AST · строки 1112–1116

```
1115 Вызывает this->addTile(level, xyz, val, active)
```

<a id="sym-1875880"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1124 · function

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue(const Coord & xyz) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1124–1128

```
1127 Если (mBuffer.mData.isOn(this->coordToOffset(xyz)))
1127   Возвращает Buffer::sOn
1127 Иначе
1127   Возвращает Buffer::sOff
```

<a id="sym-1875881"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1133 · function

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::getValue(Index offset) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1133–1138

```
1135 Вызывает OPENVDB_ASSERT(offset < SIZE)
1137 Если (mBuffer.mData.isOn(offset))
1137   Возвращает Buffer::sOn
1137 Иначе
1137   Возвращает Buffer::sOff
```

<a id="sym-1875882"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1143 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue(const Coord & xyz,bool & val) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1143–1146

```
1145 Возвращает this->probeValue(this->coordToOffset(xyz), val)
```

<a id="sym-1875883"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1151 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::probeValue(Index offset,bool & val) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1151–1155

```
1153 Записывает в val значение mBuffer.mData.isOn(offset)
1154 Возвращает val
```

<a id="sym-1875884"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1160 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn(const Coord & xyz,bool val)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1160–1163

```
1162 Вызывает this->setValueOn(this->coordToOffset(xyz), val)
```

<a id="sym-1875885"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1168 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOn(Index offset,bool val)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1168–1172

```
1170 Вызывает OPENVDB_ASSERT(offset < SIZE)
1171 Вызывает mBuffer.mData.set(offset, val)
```

<a id="sym-1875886"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1177 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOnly(const Coord & xyz,bool val)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1177–1180

```
1179 Вызывает this->setValueOnly(this->coordToOffset(xyz), val)
```

<a id="sym-1875887"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1185 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setActiveState(const Coord & xyz,bool on)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1185–1188

```
1187 Вызывает mBuffer.mData.set(this->coordToOffset(xyz), on)
```

<a id="sym-1875888"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1193 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff(const Coord & xyz,bool val)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1193–1196

```
1195 Вызывает this->setValueOff(this->coordToOffset(xyz), val)
```

<a id="sym-1875889"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1201 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::setValueOff(Index offset,bool val)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1201–1205

```
1203 Вызывает OPENVDB_ASSERT(offset < SIZE)
1204 Вызывает mBuffer.mData.set(offset, val)
```

<a id="sym-1875890"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1211 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValue(Index offset,const ModifyOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1211–1216

```
1213 Объявляет — bool val = mBuffer.mData.isOn(offset);
1214 Вызывает op(val)
1215 Вызывает mBuffer.mData.set(offset, val)
```

<a id="sym-1875891"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1222 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValue(const Coord & xyz,const ModifyOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1222–1225

```
1224 Вызывает this->modifyValue(this->coordToOffset(xyz), op)
```

<a id="sym-1875892"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1231 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::modifyValueAndActiveState(const Coord & xyz,const ModifyOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1231–1237

```
1233 Объявляет — const Index offset = this->coordToOffset(xyz);
1234 Объявляет — bool val = mBuffer.mData.isOn(offset), state = val;
1235 Вызывает op(val, state)
1236 Вызывает mBuffer.mData.set(offset, val)
```

<a id="sym-1875893"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1246 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge(const LeafNode & other,bool,bool)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST с фрагментами · строки 1246–1252

```
1248 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN if (Policy == MERGE_NODES) return;
1250 Обновляет mBuffer.mData операцией |= с other.mBuffer.mData
1251 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1875894"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1257 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::merge(bool tileValue,bool)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST с фрагментами · строки 1257–1263

```
1259 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN if (Policy != MERGE_ACTIVE_STATES_AND_NODES) return;
1261 Если (tileValue)
1261   Вызывает mBuffer.mData.setOn()
1262 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1875895"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyUnion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1272 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyUnion(const LeafNode<OtherType,Log2Dim> & other,bool)
```

AST · строки 1272–1275

```
1274 Обновляет mBuffer.mData операцией |= с other.valueMask()
```

<a id="sym-1875896"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyIntersection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1281 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyIntersection(const LeafNode<OtherType,Log2Dim> & other,const bool &)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1281–1285

```
1284 Обновляет mBuffer.mData операцией &= с other.valueMask()
```

<a id="sym-1875897"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyDifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1291 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::topologyDifference(const LeafNode<OtherType,Log2Dim> & other,const bool &)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1291–1295

```
1294 Обновляет mBuffer.mData операцией &= с !other.valueMask()
```

<a id="sym-1875898"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1303 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::clip(const CoordBBox & clipBBox,bool background)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1303–1335

```
1305 Объявляет — CoordBBox nodeBBox = this->getNodeBoundingBox();
1306 Если (!clipBBox.hasOverlap(nodeBBox))
1308   Вызывает this->fill(nodeBBox, background, /*active=*/false)
1309 Иначе
1309   Если (clipBBox.isInside(nodeBBox))
1311     Завершает вызов без значения
1318 Объявляет — NodeMaskType mask;
1319 Вызывает nodeBBox.intersect(clipBBox)
1320 Объявляет — Coord xyz;
1321 Объявляет — int &x = xyz.x(), &y = xyz.y(), &z = xyz.z();
1322 Цикл — for (x = nodeBBox.min().x(); x <= nodeBBox.max().x(); ++x)
1323   Цикл — for (y = nodeBBox.min().y(); y <= nodeBBox.max().y(); ++y)
1324     Цикл — for (z = nodeBBox.min().z(); z <= nodeBBox.max().z(); ++z)
1325       Вызывает mask.setOn(static_cast<Index32>(this->coordToOffset(xyz)))
1332 Цикл — for (MaskOffIter maskIter = mask.beginOff(); maskIter; ++maskIter)
1333   Вызывает this->setValueOff(maskIter.pos(), background)
```

<a id="sym-1875899"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1343 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill(const CoordBBox & bbox,bool value,bool)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1343–1359

```
1345 Объявляет — auto clippedBBox = this->getNodeBoundingBox();
1346 Вызывает clippedBBox.intersect(bbox)
1347 Если (!clippedBBox)
1347   Завершает вызов без значения
1349 Цикл — for (Int32 x = clippedBBox.min().x(); x <= clippedBBox.max().x(); ++x)
1350   Объявляет — const Index offsetX = (x & (DIM-1u))<<2*Log2Dim;
1351   Цикл — for (Int32 y = clippedBBox.min().y(); y <= clippedBBox.max().y(); ++y)
1352     Объявляет — const Index offsetXY = offsetX + ((y & (DIM-1u))<< Log2Dim);
1353     Цикл — for (Int32 z = clippedBBox.min().z(); z <= clippedBBox.max().z(); ++z)
1354       Объявляет — const Index offset = offsetXY + (z & (DIM-1u));
1355       Вызывает mBuffer.mData.set(offset, value)
```

<a id="sym-1875900"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1363 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::fill(const bool & value,bool)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

Передаёт управление mBuffer.fill с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1363–1366

```
1365 Вызывает mBuffer.fill(value)
```

<a id="sym-1875901"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyToDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1375 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyToDense(const CoordBBox & bbox,DenseT & dense) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1375–1394

```
1377 Операция — using DenseValueType = typename DenseT::ValueType;
1379 Объявляет — const size_t xStride = dense.xStride(), yStride = dense.yStride(), zStride = dense.zStride();
1380 Объявляет — const Coord& min = dense.bbox().min();
1381 Объявляет — DenseValueType* t0 = dense.data() + zStride * (bbox.min()[2] - min[2]);
1382 Объявляет — const Int32 n0 = bbox.min()[2] & (DIM-1u);
1383 Цикл — for (Int32 x = bbox.min()[0], ex = bbox.max()[0] + 1; x < ex; ++x)
1384   Объявляет — DenseValueType* t1 = t0 + xStride * (x - min[0]);
1385   Объявляет — const Int32 n1 = n0 + ((x & (DIM-1u)) << 2*LOG2DIM);
1386   Цикл — for (Int32 y = bbox.min()[1], ey = bbox.max()[1] + 1; y < ey; ++y)
1387     Объявляет — DenseValueType* t2 = t1 + yStride * (y - min[1]);
1388     Объявляет — Int32 n2 = n1 + ((y & (DIM-1u)) << LOG2DIM);
1389     Цикл — for (Int32 z = bbox.min()[2], ez = bbox.max()[2] + 1; z < ez; ++z, t2 += zStride)
1390       Записывает в *t2 значение DenseValueType(mBuffer.mData.isOn(n2++))
```

<a id="sym-1875902"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyFromDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1400 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyFromDense(const CoordBBox & bbox,const DenseT & dense,bool background,bool tolerance)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1400–1428

```
1403 Операция — using DenseValueType = typename DenseT::ValueType;
1404 Операция — struct Local { inline static bool toBool(const DenseValueType& v) { return !math::isZero(v); } }
1408 Объявляет — const size_t xStride = dense.xStride(), yStride = dense.yStride(), zStride = dense.zStride();
1409 Объявляет — const Coord& min = dense.bbox().min();
1410 Объявляет — const DenseValueType* s0 = dense.data() + zStride * (bbox.min()[2] - min[2]);
1411 Объявляет — const Int32 n0 = bbox.min()[2] & (DIM-1u);
1412 Цикл — for (Int32 x = bbox.min()[0], ex = bbox.max()[0] + 1; x < ex; ++x)
1413   Объявляет — const DenseValueType* s1 = s0 + xStride * (x - min[0]);
1414   Объявляет — const Int32 n1 = n0 + ((x & (DIM-1u)) << 2*LOG2DIM);
1415   Цикл — for (Int32 y = bbox.min()[1], ey = bbox.max()[1] + 1; y < ey; ++y)
1416     Объявляет — const DenseValueType* s2 = s1 + yStride * (y - min[1]);
1417     Объявляет — Int32 n2 = n1 + ((y & (DIM-1u)) << LOG2DIM);
1418     Цикл — for (Int32 z = bbox.min()[2], ez = bbox.max()[2]+1; z < ez; ++z, ++n2, s2 += zStride)
1420       Если (tolerance || (background == Local::toBool(*s2)))
1421         Вызывает mBuffer.mData.set(n2, background)
1422       Иначе
1423         Вызывает mBuffer.mData.set(n2, Local::toBool(*s2))
```

<a id="sym-1875903"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyFromDense::Local::toBool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1405 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::copyFromDense::Local::toBool(const DenseValueType & v)
```

AST · строки 1405–1405

```
1405 Возвращает !math::isZero(v)
```

<a id="sym-1875904"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1437 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine(const LeafNode & other,CombineOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1437–1449

```
1439 Объявляет — CombineArgs<bool> args;
1440 Цикл — for (Index i = 0; i < SIZE; ++i)
1441   Объявляет — bool result = false, aVal = mBuffer.mData.isOn(i), bVal = other.mBuffer.mData.isOn(i);
1442   Вызывает op(args.setARef(aVal) .setAIsActive(aVal) .setBRef(bVal) .setBIsActive(bVal) .setResultRef(result))
1447   Вызывает mBuffer.mData.set(i, result)
```

<a id="sym-1875905"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1455 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine(bool value,bool valueIsActive,CombineOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1455–1466

```
1457 Объявляет — CombineArgs<bool> args;
1458 Вызывает args.setBRef(value).setBIsActive(valueIsActive)
1459 Цикл — for (Index i = 0; i < SIZE; ++i)
1460   Объявляет — bool result = false, aVal = mBuffer.mData.isOn(i);
1461   Вызывает op(args.setARef(aVal) .setAIsActive(aVal) .setResultRef(result))
1464   Вызывает mBuffer.mData.set(i, result)
```

<a id="sym-1875906"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1475 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2(const LeafNode & other,const OtherType & value,bool valueIsActive,CombineOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1475–1487

```
1478 Объявляет — CombineArgs<bool, OtherType> args;
1479 Вызывает args.setBRef(value).setBIsActive(valueIsActive)
1480 Цикл — for (Index i = 0; i < SIZE; ++i)
1481   Объявляет — bool result = false, aVal = other.mBuffer.mData.isOn(i);
1482   Вызывает op(args.setARef(aVal) .setAIsActive(aVal) .setResultRef(result))
1485   Вызывает mBuffer.mData.set(i, result)
```

<a id="sym-1875907"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1493 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2(bool value,const OtherNodeT & other,bool valueIsActive,CombineOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1493–1505

```
1496 Объявляет — CombineArgs<bool, typename OtherNodeT::ValueType> args;
1497 Вызывает args.setARef(value).setAIsActive(valueIsActive)
1498 Цикл — for (Index i = 0; i < SIZE; ++i)
1499   Объявляет — bool result = false, bVal = other.mBuffer.mData.isOn(i);
1500   Вызывает op(args.setBRef(bVal) .setBIsActive(bVal) .setResultRef(result))
1503   Вызывает mBuffer.mData.set(i, result)
```

<a id="sym-1875908"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafNodeMask.h, строка 1511 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafNode::combine2(const LeafNode & b0,const OtherNodeT & b1,CombineOp & op)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAF_NODE_MASK_HAS_BEEN_INCLUDED
```

AST · строки 1511–1523

```
1513 Объявляет — CombineArgs<bool, typename OtherNodeT::ValueType> args;
1514 Цикл — for (Index i = 0; i < SIZE; ++i)
1515   Объявляет — bool result = false, b0Val = b0.mBuffer.mData.isOn(i), b1Val = b1.mBuffer.mData.isOn(i);
1516   Вызывает op(args.setARef(b0Val) .setAIsActive(b0Val) .setBRef(b1Val) .setBIsActive(b1Val) .setResultRef(result))
1521   Вызывает mBuffer.mData.set(i, result)
```

<a id="sym-1875909"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeFilter::valid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 47 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::NodeFilter::valid(size_t)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-1875910"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeList

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 58 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeList()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1875911"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 60 · function

```
NodeT & openvdb::OPENVDB_VERSION_NAME::tree::NodeList::operator ()(size_t n) const
```

Границы Ctags · строки 60–60

```
60 Вызывает OPENVDB_ASSERT(n<mNodeCount)
60 Возвращает *(mNodes[n])
```

<a id="sym-1875912"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 62 · function

```
NodeT * & openvdb::OPENVDB_VERSION_NAME::tree::NodeList::operator [](size_t n)
```

Границы Ctags · строки 62–62

```
62 Вызывает OPENVDB_ASSERT(n<mNodeCount)
62 Возвращает mNodes[n]
```

<a id="sym-1875913"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 64 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::NodeList::nodeCount() const
```

AST · строки 64–64

```
64 Возвращает mNodeCount
```

<a id="sym-1875914"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 66 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeList::clear()
```

AST · строки 66–71

```
68 Вызывает mNodePtrs.reset()
69 Записывает в mNodes значение nullptr
70 Записывает в mNodeCount значение 0
```

<a id="sym-1875915"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::initRootChildren

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 75 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::NodeList::initRootChildren(RootT & root)
```

AST с фрагментами · строки 75–102

```
79 Объявляет — size_t nodeCount = root.childCount();
81 Если (nodeCount != mNodeCount)
82   Если (nodeCount > 0)
83     Вызывает mNodePtrs.reset(new NodeT*[nodeCount])
84     Записывает в mNodes значение mNodePtrs.get()
85   Иначе
86     Вызывает mNodePtrs.reset()
87     Записывает в mNodes значение nullptr
89   Записывает в mNodeCount значение nodeCount
92 Если (mNodeCount == 0)
92   Возвращает false
96 Объявляет — NodeT** nodePtr = mNodes;
97 Цикл — for (auto iter = root.beginChildOn(); iter; ++iter)
98   Записывает в *nodePtr++ значение &iter.getValue()
101 Возвращает true
```

<a id="sym-1875916"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::initNodeChildren

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 106 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::NodeList::initNodeChildren(ParentsT & parents,const NodeFilterT & nodeFilter=NodeFilterT (),bool serial=false)
```

AST с фрагментами · строки 106–186

```
110 Объявляет — std::vector<Index64> nodeCounts;
111 Если (serial)
112   Вызывает nodeCounts.reserve(parents.nodeCount())
113   Цикл — for (size_t i = 0; i < parents.nodeCount(); i++)
114     Если (!nodeFilter.valid(i))
114       Вызывает nodeCounts.push_back(0)
115     Иначе
115       Вызывает nodeCounts.push_back(parents(i).childCount())
117 Иначе
118   Вызывает nodeCounts.resize(parents.nodeCount())
119   Вызывает tbb::parallel_for( // with typical node sizes and SSE enabled, there are only a handful // of instructions executed per-operation with a default grainsize // of 1, so increase to 64 to reduce parallel scheduling overhead tbb::blocked_range<Index64>(0, parents.nodeCount(), /*grainsize=*/64), [&](tbb::blocked_range<Index64>& range) { for (Index64 i = range.begin(); i < range.end(); i++) { if (!nodeFilter.valid(i)) nodeCounts[i] = 0; else nodeCounts[i] = parents(i).childCount(); } } )
136 Цикл — for (size_t i = 1; i < nodeCounts.size(); i++)
137   Обновляет nodeCounts[i] операцией += с nodeCounts[i-1]
140 Объявляет — const size_t nodeCount = nodeCounts.empty() ? 0 : nodeCounts.back();
144 Если (nodeCount != mNodeCount)
145   Если (nodeCount > 0)
146     Вызывает mNodePtrs.reset(new NodeT*[nodeCount])
147     Записывает в mNodes значение mNodePtrs.get()
148   Иначе
149     Вызывает mNodePtrs.reset()
150     Записывает в mNodes значение nullptr
152   Записывает в mNodeCount значение nodeCount
155 Если (mNodeCount == 0)
155   Возвращает false
159 Если (serial)
160   Объявляет — NodeT** nodePtr = mNodes;
161   Цикл — for (size_t i = 0; i < parents.nodeCount(); i++)
162     Если (!nodeFilter.valid(i))
162       Переходит к следующей итерации — continue;
163     Цикл — for (auto iter = parents(i).beginChildOn(); iter; ++iter)
164       Записывает в *nodePtr++ значение &iter.getValue()
167 Иначе
168   Вызывает tbb::parallel_for( tbb::blocked_range<Index64>(0, parents.nodeCount()), [&](tbb::blocked_range<Index64>& range) { Index64 i = range.begin(); NodeT** nodePtr = mNodes; if (i > 0) nodePtr += nodeCounts[i-1]; for ( ; i < range.end(); i++) { if (!nodeFilter.valid(i)) continue; for (auto iter = parents(i).beginChildOn(); iter; ++iter) { *nodePtr++ = &iter.getValue(); } } } )
185 Возвращает true
```

<a id="sym-1875917"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::initNodeChildren::__anona67667280102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 125 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeList::initNodeChildren::__anona67667280102(tbb::blocked_range<Index64>& range)
```

Лямбда AST · строки 125–130

```
124 Захват лямбды — [&]
126 Цикл — for (Index64 i = range.begin(); i < range.end(); i++)
127   Если (!nodeFilter.valid(i))
127     Записывает в nodeCounts[i] значение 0
128   Иначе
128     Записывает в nodeCounts[i] значение parents(i).childCount()
```

<a id="sym-1875918"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::initNodeChildren::__anona67667280202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 171 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeList::initNodeChildren::__anona67667280202(tbb::blocked_range<Index64>& range)
```

Лямбда AST · строки 171–181

```
170 Захват лямбды — [&]
172 Объявляет — Index64 i = range.begin();
173 Объявляет — NodeT** nodePtr = mNodes;
174 Если (i > 0)
174   Обновляет nodePtr операцией += с nodeCounts[i-1]
175 Цикл — for ( ; i < range.end(); i++)
176   Если (!nodeFilter.valid(i))
176     Переходит к следующей итерации — continue;
177   Цикл — for (auto iter = parents(i).beginChildOn(); iter; ++iter)
178     Записывает в *nodePtr++ значение &iter.getValue()
```

<a id="sym-1875919"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::NodeRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 192 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::NodeRange(size_t begin,size_t end,const NodeList & nodeList,size_t grainSize=1)
```

AST · строки 192–193

```
192 Инициализирует — : mEnd(end), mBegin(begin), mGrainSize(grainSize), mNodeList(nodeList)
193 Пустое тело функции.
```

<a id="sym-1875920"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::NodeRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 195 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::NodeRange(NodeRange & r,tbb::split)
```

AST · строки 195–197

```
195 Инициализирует — : mEnd(r.mEnd), mBegin(doSplit(r)), mGrainSize(r.mGrainSize), mNodeList(r.mNodeList)
197 Пустое тело функции.
```

<a id="sym-1875921"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 199 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::size() const
```

AST · строки 199–199

```
199 Возвращает mEnd - mBegin
```

<a id="sym-1875922"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::grainsize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 201 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::grainsize() const
```

AST · строки 201–201

```
201 Возвращает mGrainSize
```

<a id="sym-1875923"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::nodeList

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 203 · function

```
const NodeList & openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::nodeList() const
```

Границы Ctags · строки 203–203

```
203 Возвращает mNodeList
```

<a id="sym-1875924"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 205 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::empty() const
```

AST · строки 205–205

```
205 Возвращает !(mBegin < mEnd)
```

<a id="sym-1875925"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::is_divisible

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 207 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::is_divisible() const
```

AST · строки 207–207

```
207 Возвращает mGrainSize < this->size()
```

<a id="sym-1875926"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::Iterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 212 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::Iterator(const NodeRange & range,size_t pos)
```

AST · строки 212–215

```
212 Инициализирует — : mRange(range), mPos(pos)
214 Вызывает OPENVDB_ASSERT(this->isValid())
```

<a id="sym-1875927"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::Iterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 216 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::Iterator(const Iterator &)
```

Явное объявление · строки 216–216

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1875928"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 217 · prototype

```
Iterator & openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::operator =(const Iterator &)
```

Явное объявление · строки 217–217

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1875929"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 219 · function

```
Iterator & openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::operator ++()
```

Границы Ctags · строки 219–219

```
219 Операция — ++mPos
219 Возвращает *this
```

<a id="sym-1875930"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 221 · function

```
NodeT & openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::operator *() const
```

Возвращает результат mRange.mNodeList с аргументами mPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 221–221

```
221 Возвращает mRange.mNodeList(mPos)
```

<a id="sym-1875931"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::operator ->

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 223 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::operator ->() const
```

AST с фрагментами · строки 223–223

```
223 Возвращает &(this->operator*())
```

<a id="sym-1875932"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::pos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 225 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::pos() const
```

AST · строки 225–225

```
225 Возвращает mPos
```

<a id="sym-1875933"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::isValid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 226 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::isValid() const
```

AST · строки 226–226

```
226 Возвращает mPos>=mRange.mBegin && mPos<=mRange.mEnd
```

<a id="sym-1875934"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 228 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::test() const
```

Результат определяет оператор < для левого операнда mPos и правого операнда mRange.mEnd.

AST · строки 228–228

```
228 Возвращает mPos < mRange.mEnd
```

<a id="sym-1875935"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 230 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::operator bool() const
```

Возвращает результат this->test без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 230–230

```
230 Возвращает this->test()
```

<a id="sym-1875936"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 232 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::empty() const
```

AST · строки 232–232

```
232 Возвращает !this->test()
```

<a id="sym-1875937"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 233 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::operator !=(const Iterator & other) const
```

AST · строки 233–236

```
235 Возвращает (mPos != other.mPos) || (&mRange != &other.mRange)
```

<a id="sym-1875938"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 237 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::operator ==(const Iterator & other) const
```

AST · строки 237–237

```
237 Возвращает !(*this != other)
```

<a id="sym-1875939"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::nodeRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 238 · function

```
const NodeRange & openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::Iterator::nodeRange() const
```

Границы Ctags · строки 238–238

```
238 Возвращает mRange
```

<a id="sym-1875940"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 245 · function

```
Iterator openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::begin() const
```

Возвращает результат Iterator с аргументами *this, mBegin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–245

```
245 Возвращает Iterator(*this, mBegin)
```

<a id="sym-1875941"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::end

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 247 · function

```
Iterator openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::end() const
```

Возвращает результат Iterator с аргументами *this, mEnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает Iterator(*this, mEnd)
```

<a id="sym-1875942"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::doSplit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 253 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeRange::doSplit(NodeRange & r)
```

AST · строки 253–259

```
255 Вызывает OPENVDB_ASSERT(r.is_divisible())
256 Объявляет — size_t middle = r.mBegin + (r.mEnd - r.mBegin) / 2u;
257 Записывает в r.mEnd значение middle
258 Возвращает middle
```

<a id="sym-1875943"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::nodeRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 263 · function

```
NodeRange openvdb::OPENVDB_VERSION_NAME::tree::NodeList::nodeRange(size_t grainsize=1) const
```

AST · строки 263–266

```
265 Возвращает NodeRange(0, this->nodeCount(), *this, grainsize)
```

<a id="sym-1875944"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 269 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeList::foreach(const NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 269–273

```
271 Объявляет — NodeTransformerCopy<NodeOp> transform(op);
272 Вызывает transform.run(this->nodeRange(grainSize), threaded)
```

<a id="sym-1875945"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::reduce

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 276 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeList::reduce(NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 276–280

```
278 Объявляет — NodeReducer<NodeOp> transform(op);
279 Вызывает transform.run(this->nodeRange(grainSize), threaded)
```

<a id="sym-1875946"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::foreachWithIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 285 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeList::foreachWithIndex(const NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 285–289

```
287 Объявляет — NodeTransformer<NodeOp, OpWithIndex> transform(op);
288 Вызывает transform.run(this->nodeRange(grainSize), threaded)
```

<a id="sym-1875947"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::reduceWithIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 293 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeList::reduceWithIndex(NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 293–297

```
295 Объявляет — NodeReducer<NodeOp, OpWithIndex> transform(op);
296 Вызывает transform.run(this->nodeRange(grainSize), threaded)
```

<a id="sym-1875948"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::OpWithoutIndex::eval

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 306 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeList::OpWithoutIndex::eval(T & node,typename NodeRange::Iterator & iter)
```

Передаёт управление node с аргументами *iter. Сам вызов записан как отдельная инструкция.

AST · строки 306–306

```
306 Вызывает node(*iter)
```

<a id="sym-1875949"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::OpWithIndex::eval

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 314 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeList::OpWithIndex::eval(T & node,typename NodeRange::Iterator & iter)
```

AST · строки 314–314

```
314 Вызывает node(*iter, iter.pos())
```

<a id="sym-1875950"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeTransformerCopy::NodeTransformerCopy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 321 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeTransformerCopy::NodeTransformerCopy(const NodeOp & nodeOp)
```

AST · строки 321–323

```
321 Инициализирует — : mNodeOp(nodeOp)
322 Пустое тело функции.
```

<a id="sym-1875951"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeTransformerCopy::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 324 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeTransformerCopy::run(const NodeRange & range,bool threaded=true)
```

AST · строки 324–327

```
326 Операция — threaded ? tbb::parallel_for(range, *this) : (*this)(range)
```

<a id="sym-1875952"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeTransformerCopy::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 328 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeTransformerCopy::operator ()(const NodeRange & range) const
```

AST · строки 328–333

```
330 Цикл — for (typename NodeRange::Iterator it = range.begin(); it; ++it)
331   Вызывает OpT::eval(mNodeOp, it)
```

<a id="sym-1875953"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeTransformer::NodeTransformer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 341 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeTransformer::NodeTransformer(const NodeOp & nodeOp)
```

AST · строки 341–343

```
341 Инициализирует — : mNodeOp(nodeOp)
342 Пустое тело функции.
```

<a id="sym-1875954"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeTransformer::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 344 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeTransformer::run(const NodeRange & range,bool threaded=true)
```

AST · строки 344–347

```
346 Операция — threaded ? tbb::parallel_for(range, *this) : (*this)(range)
```

<a id="sym-1875955"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeTransformer::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 348 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeTransformer::operator ()(const NodeRange & range) const
```

AST · строки 348–353

```
350 Цикл — for (typename NodeRange::Iterator it = range.begin(); it; ++it)
351   Вызывает OpT::eval(mNodeOp, it)
```

<a id="sym-1875956"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeReducer::NodeReducer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 361 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeReducer::NodeReducer(NodeOp & nodeOp)
```

AST · строки 361–363

```
361 Инициализирует — : mNodeOp(&nodeOp)
362 Пустое тело функции.
```

<a id="sym-1875957"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeReducer::NodeReducer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 364 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeReducer::NodeReducer(const NodeReducer & other,tbb::split)
```

AST · строки 364–368

```
365 Инициализирует — : mNodeOpPtr(std::make_unique<NodeOp>(*(other.mNodeOp), tbb::split())) , mNodeOp(mNodeOpPtr.get())
367 Пустое тело функции.
```

<a id="sym-1875958"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeReducer::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 369 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeReducer::run(const NodeRange & range,bool threaded=true)
```

AST · строки 369–372

```
371 Операция — threaded ? tbb::parallel_reduce(range, *this) : (*this)(range)
```

<a id="sym-1875959"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeReducer::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 373 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeReducer::operator ()(const NodeRange & range)
```

AST · строки 373–378

```
375 Цикл — for (typename NodeRange::Iterator it = range.begin(); it; ++it)
376   Вызывает OpT::eval(*mNodeOp, it)
```

<a id="sym-1875960"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeReducer::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 379 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeList::NodeReducer::join(const NodeReducer & other)
```

AST · строки 379–382

```
381 Вызывает mNodeOp->join(*(other.mNodeOp))
```

<a id="sym-1875961"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::NodeManagerLink

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 409 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::NodeManagerLink()
```

Явное объявление · строки 409–409

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1875962"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 411 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::clear()
```

AST · строки 411–411

```
411 Вызывает mList.clear()
411 Вызывает mNext.clear()
```

<a id="sym-1875963"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::initRootChildren

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 414 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::initRootChildren(RootT & root,bool serial=false)
```

AST · строки 414–418

```
416 Вызывает mList.initRootChildren(root)
417 Вызывает mNext.initNodeChildren(mList, serial)
```

<a id="sym-1875964"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::initNodeChildren

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 421 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::initNodeChildren(ParentsT & parents,bool serial=false)
```

AST · строки 421–425

```
423 Вызывает mList.initNodeChildren(parents, NodeFilter(), serial)
424 Вызывает mNext.initNodeChildren(mList, serial)
```

<a id="sym-1875965"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 427 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::nodeCount() const
```

AST · строки 427–427

```
427 Возвращает mList.nodeCount() + mNext.nodeCount()
```

<a id="sym-1875966"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 429 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::nodeCount(Index i) const
```

AST · строки 429–432

```
431 Возвращает i==NodeT::LEVEL ? mList.nodeCount() : mNext.nodeCount(i)
```

<a id="sym-1875967"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::foreachBottomUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 435 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::foreachBottomUp(const NodeOp & op,bool threaded,size_t grainSize)
```

AST · строки 435–439

```
437 Вызывает mNext.foreachBottomUp(op, threaded, grainSize)
438 Вызывает mList.foreach(op, threaded, grainSize)
```

<a id="sym-1875968"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::foreachTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 442 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::foreachTopDown(const NodeOp & op,bool threaded,size_t grainSize)
```

AST · строки 442–446

```
444 Вызывает mList.foreach(op, threaded, grainSize)
445 Вызывает mNext.foreachTopDown(op, threaded, grainSize)
```

<a id="sym-1875969"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::reduceBottomUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 449 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::reduceBottomUp(NodeOp & op,bool threaded,size_t grainSize)
```

AST · строки 449–453

```
451 Вызывает mNext.reduceBottomUp(op, threaded, grainSize)
452 Вызывает mList.reduce(op, threaded, grainSize)
```

<a id="sym-1875970"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::reduceTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 456 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::reduceTopDown(NodeOp & op,bool threaded,size_t grainSize)
```

AST · строки 456–460

```
458 Вызывает mList.reduce(op, threaded, grainSize)
459 Вызывает mNext.reduceTopDown(op, threaded, grainSize)
```

<a id="sym-1875971"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::NodeManagerLink

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 478 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::NodeManagerLink()
```

Явное объявление · строки 478–478

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1875972"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 481 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::clear()
```

Передаёт управление mList.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 481–481

```
481 Вызывает mList.clear()
```

<a id="sym-1875973"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::initRootChildren

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 484 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::initRootChildren(RootT & root,bool=false)
```

Передаёт управление mList.initRootChildren с аргументами root. Сам вызов записан как отдельная инструкция.

AST · строки 484–484

```
484 Вызывает mList.initRootChildren(root)
```

<a id="sym-1875974"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::initNodeChildren

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 487 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::initNodeChildren(ParentsT & parents,bool serial=false)
```

AST · строки 487–487

```
487 Вызывает mList.initNodeChildren(parents, NodeFilter(), serial)
```

<a id="sym-1875975"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 489 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::nodeCount() const
```

Возвращает результат mList.nodeCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–489

```
489 Возвращает mList.nodeCount()
```

<a id="sym-1875976"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 491 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::nodeCount(Index) const
```

Возвращает результат mList.nodeCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 491–491

```
491 Возвращает mList.nodeCount()
```

<a id="sym-1875977"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::foreachBottomUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 494 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::foreachBottomUp(const NodeOp & op,bool threaded,size_t grainSize)
```

Передаёт управление mList.foreach с аргументами op, threaded, grainSize. Сам вызов записан как отдельная инструкция.

AST · строки 494–497

```
496 Вызывает mList.foreach(op, threaded, grainSize)
```

<a id="sym-1875978"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::foreachTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 500 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::foreachTopDown(const NodeOp & op,bool threaded,size_t grainSize)
```

Передаёт управление mList.foreach с аргументами op, threaded, grainSize. Сам вызов записан как отдельная инструкция.

AST · строки 500–503

```
502 Вызывает mList.foreach(op, threaded, grainSize)
```

<a id="sym-1875979"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::reduceBottomUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 506 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::reduceBottomUp(NodeOp & op,bool threaded,size_t grainSize)
```

Передаёт управление mList.reduce с аргументами op, threaded, grainSize. Сам вызов записан как отдельная инструкция.

AST · строки 506–509

```
508 Вызывает mList.reduce(op, threaded, grainSize)
```

<a id="sym-1875980"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::reduceTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 512 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManagerLink::reduceTopDown(NodeOp & op,bool threaded,size_t grainSize)
```

Передаёт управление mList.reduce с аргументами op, threaded, grainSize. Сам вызов записан как отдельная инструкция.

AST · строки 512–515

```
514 Вызывает mList.reduce(op, threaded, grainSize)
```

<a id="sym-1875981"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 543 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager(TreeOrLeafManagerT & tree,bool serial=false)
```

AST · строки 543–547

```
544 Инициализирует — : mRoot(tree.root())
546 Вызывает this->rebuild(serial)
```

<a id="sym-1875982"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 549 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager(const NodeManager &)
```

Явное объявление · строки 549–549

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1875983"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 552 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::clear()
```

Передаёт управление mChain.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 552–552

```
552 Вызывает mChain.clear()
```

<a id="sym-1875984"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::rebuild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 556 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::rebuild(bool serial=false)
```

Передаёт управление mChain.initRootChildren с аргументами mRoot, serial. Сам вызов записан как отдельная инструкция.

AST · строки 556–556

```
556 Вызывает mChain.initRootChildren(mRoot, serial)
```

<a id="sym-1875985"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::root

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 559 · function

```
const RootNodeType & openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::root() const
```

Границы Ctags · строки 559–559

```
559 Возвращает mRoot
```

<a id="sym-1875986"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 562 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount() const
```

Возвращает результат mChain.nodeCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–562

```
562 Возвращает mChain.nodeCount()
```

<a id="sym-1875987"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 566 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount(Index i) const
```

Возвращает результат mChain.nodeCount с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 566–566

```
566 Возвращает mChain.nodeCount(i)
```

<a id="sym-1875988"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachBottomUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 625 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachBottomUp(const NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 625–629

```
627 Вызывает mChain.foreachBottomUp(op, threaded, grainSize)
628 Вызывает op(mRoot)
```

<a id="sym-1875989"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 632 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachTopDown(const NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 632–636

```
634 Вызывает op(mRoot)
635 Вызывает mChain.foreachTopDown(op, threaded, grainSize)
```

<a id="sym-1875990"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceBottomUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 699 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceBottomUp(NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 699–703

```
701 Вызывает mChain.reduceBottomUp(op, threaded, grainSize)
702 Вызывает op(mRoot)
```

<a id="sym-1875991"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 706 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceTopDown(NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 706–710

```
708 Вызывает op(mRoot)
709 Вызывает mChain.reduceTopDown(op, threaded, grainSize)
```

<a id="sym-1875992"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ForeachFilterOp::ForeachFilterOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 727 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::ForeachFilterOp::ForeachFilterOp(const OpT & op,openvdb::Index64 size)
```

AST · строки 727–730

```
728 Инициализирует — : mOp(op) , mValidPtr(std::make_unique<bool[]>(size)) , mValid(mValidPtr.get())
730 Пустое тело функции.
```

<a id="sym-1875993"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ForeachFilterOp::ForeachFilterOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 732 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::ForeachFilterOp::ForeachFilterOp(const ForeachFilterOp & other)
```

AST · строки 732–734

```
733 Инициализирует — : mOp(other.mOp) , mValid(other.mValid)
734 Пустое тело функции.
```

<a id="sym-1875994"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ForeachFilterOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 737 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ForeachFilterOp::operator ()(NodeT & node,size_t idx) const
```

AST · строки 737–740

```
739 Записывает в mValid[idx] значение mOp(node, idx)
```

<a id="sym-1875995"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ForeachFilterOp::valid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 742 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::ForeachFilterOp::valid(size_t idx) const
```

Возвращает результат индексирования mValid значением idx. Проверка допустимости индекса внутри оператора [] зависит от типа mValid.

AST · строки 742–742

```
742 Возвращает mValid[idx]
```

<a id="sym-1875996"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ForeachFilterOp::op

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 744 · function

```
const OpT & openvdb::OPENVDB_VERSION_NAME::tree::ForeachFilterOp::op() const
```

Границы Ctags · строки 744–744

```
744 Возвращает mOp
```

<a id="sym-1875997"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ReduceFilterOp::ReduceFilterOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 758 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::ReduceFilterOp::ReduceFilterOp(OpT & op,openvdb::Index64 size)
```

AST · строки 758–761

```
759 Инициализирует — : mOp(&op) , mValidPtr(std::make_unique<bool[]>(size)) , mValid(mValidPtr.get())
761 Пустое тело функции.
```

<a id="sym-1875998"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ReduceFilterOp::ReduceFilterOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 763 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::ReduceFilterOp::ReduceFilterOp(const ReduceFilterOp & other)
```

AST · строки 763–765

```
764 Инициализирует — : mOp(other.mOp) , mValid(other.mValid)
765 Пустое тело функции.
```

<a id="sym-1875999"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ReduceFilterOp::ReduceFilterOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 767 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::ReduceFilterOp::ReduceFilterOp(const ReduceFilterOp & other,tbb::split)
```

AST · строки 767–770

```
768 Инициализирует — : mOpPtr(std::make_unique<OpT>(*(other.mOp), tbb::split())) , mOp(mOpPtr.get()) , mValid(other.mValid)
770 Пустое тело функции.
```

<a id="sym-1876000"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ReduceFilterOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 773 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ReduceFilterOp::operator ()(NodeT & node,size_t idx) const
```

AST · строки 773–776

```
775 Записывает в mValid[idx] значение (*mOp)(node, idx)
```

