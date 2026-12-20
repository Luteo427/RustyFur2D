# Записи 66001–67000

[По модулям](README.md) · [Предыдущий том](symbols-0066.md) · [Следующий том](symbols-0068.md)

<a id="sym-66001"></a>

## gs4::SpliceData::Impl::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.h, строка 34 · prototype

```
Impl * gs4::SpliceData::Impl::create(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0066.md#sym-65990)

<a id="sym-66002"></a>

## gs4::SpliceData::Impl::destroy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.h, строка 35 · prototype

```
void gs4::SpliceData::Impl::destroy(Impl * instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-66003"></a>

## gs4::SpliceData::Impl::Impl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.h, строка 38 · prototype

```
gs4::SpliceData::Impl::Impl(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0066.md#sym-65992)

<a id="sym-66004"></a>

## gs4::SpliceData::Impl::registerGenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.h, строка 40 · prototype

```
void gs4::SpliceData::Impl::registerGenePool(StringView name,const RegionAffiliationReader * reader,const GenePool * genePool)
```

[Разбор связанной реализации](symbols-0066.md#sym-65993)

<a id="sym-66005"></a>

## gs4::SpliceData::Impl::unregisterGenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.h, строка 41 · prototype

```
void gs4::SpliceData::Impl::unregisterGenePool(StringView name)
```

[Разбор связанной реализации](symbols-0066.md#sym-65994)

<a id="sym-66006"></a>

## gs4::SpliceData::Impl::getPoolParams

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.h, строка 43 · prototype

```
PoolSpliceParams * gs4::SpliceData::Impl::getPoolParams(StringView name)
```

[Разбор связанной реализации](symbols-0066.md#sym-65995)

<a id="sym-66007"></a>

## gs4::SpliceData::Impl::getAllPoolParams

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.h, строка 44 · prototype

```
Vector<const PoolSpliceParamsImpl * > gs4::SpliceData::Impl::getAllPoolParams() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65998)

<a id="sym-66008"></a>

## gs4::SpliceData::Impl::setBaseArchetype

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.h, строка 46 · prototype

```
void gs4::SpliceData::Impl::setBaseArchetype(const dna::Reader * baseArchetype)
```

[Разбор связанной реализации](symbols-0066.md#sym-65996)

<a id="sym-66009"></a>

## gs4::SpliceData::Impl::getBaseArchetype

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.h, строка 47 · prototype

```
const RawGenes & gs4::SpliceData::Impl::getBaseArchetype() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65999)

<a id="sym-66010"></a>

## gs4::SpliceData::Impl::cacheAll

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.h, строка 49 · prototype

```
void gs4::SpliceData::Impl::cacheAll()
```

[Разбор связанной реализации](symbols-0066.md#sym-66000)

<a id="sym-66011"></a>

## gs4::SpliceData::Impl::accustimizePoolsAndBaseArch

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.h, строка 52 · prototype

```
void gs4::SpliceData::Impl::accustimizePoolsAndBaseArch()
```

[Разбор связанной реализации](symbols-0066.md#sym-65997)

<a id="sym-66012"></a>

## gs4::SpliceWeights::SpliceWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceWeights.cpp, строка 14 · function

```
gs4::SpliceWeights::SpliceWeights(std::uint16_t dnaCount,std::uint16_t regionCount,MemoryResource * memRes)
```

AST · строки 14–16

```
14 Инициализирует — : weights{dnaCount, regionCount, memRes}
15 Пустое тело функции.
```

<a id="sym-66013"></a>

## gs4::SpliceWeights::get

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceWeights.cpp, строка 18 · function

```
ConstArrayView<float> gs4::SpliceWeights::get(std::uint16_t dnaIndex) const
```

AST · строки 18–21

```
19 Вызывает assert(dnaIndex < weights.columnCount())
20 Возвращает weights[dnaIndex]
```

<a id="sym-66014"></a>

## gs4::SpliceWeights::getData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceWeights.cpp, строка 23 · function

```
const Matrix2D<float> & gs4::SpliceWeights::getData() const
```

Границы Ctags · строки 23–25

```
24 Возвращает weights
```

<a id="sym-66015"></a>

## gs4::SpliceWeights::getDNACount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceWeights.cpp, строка 27 · function

```
std::uint16_t gs4::SpliceWeights::getDNACount() const
```

AST · строки 27–29

```
28 Возвращает static_cast<std::uint16_t>(weights.rowCount())
```

<a id="sym-66016"></a>

## gs4::SpliceWeights::getRegionCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceWeights.cpp, строка 31 · function

```
std::uint16_t gs4::SpliceWeights::getRegionCount() const
```

AST · строки 31–33

```
32 Возвращает static_cast<std::uint16_t>(weights.columnCount())
```

<a id="sym-66017"></a>

## gs4::SpliceWeights::set

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceWeights.cpp, строка 35 · function

```
void gs4::SpliceWeights::set(std::uint16_t dnaStartIndex,ConstArrayView<float> weights_)
```

AST · строки 35–39

```
36 Вызывает assert(dnaStartIndex + weights_.size() / getRegionCount() <= getDNACount())
37 Объявляет — float* destination = weights.data() + dnaStartIndex * getRegionCount();
38 Вызывает safeCopy(weights_.data(), weights_.data() + weights_.size(), destination, weights_.size())
```

<a id="sym-66018"></a>

## gs4::SpliceWeights::SpliceWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceWeights.h, строка 16 · prototype

```
gs4::SpliceWeights::SpliceWeights(std::uint16_t dnaCount,std::uint16_t regionCount,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0067.md#sym-66012)

<a id="sym-66019"></a>

## gs4::SpliceWeights::set

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceWeights.h, строка 17 · prototype

```
void gs4::SpliceWeights::set(std::uint16_t dnaStartIndex,ConstArrayView<float> weights)
```

[Разбор связанной реализации](symbols-0067.md#sym-66017)

<a id="sym-66020"></a>

## gs4::SpliceWeights::get

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceWeights.h, строка 19 · prototype

```
ConstArrayView<float> gs4::SpliceWeights::get(std::uint16_t dnaIdx) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66013)

<a id="sym-66021"></a>

## gs4::SpliceWeights::getData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceWeights.h, строка 20 · prototype

```
const Matrix2D<float> & gs4::SpliceWeights::getData() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66014)

<a id="sym-66022"></a>

## gs4::SpliceWeights::getDNACount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceWeights.h, строка 21 · prototype

```
std::uint16_t gs4::SpliceWeights::getDNACount() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66015)

<a id="sym-66023"></a>

## gs4::SpliceWeights::getRegionCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceWeights.h, строка 22 · prototype

```
std::uint16_t gs4::SpliceWeights::getRegionCount() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66016)

<a id="sym-66024"></a>

## gs4::VertexWeights::VertexWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/VertexWeights.cpp, строка 16 · function

```
gs4::VertexWeights::VertexWeights(const VertexRegionAffiliationReader * regionAffiliationReader,MemoryResource * memRes)
```

AST · строки 16–31

```
16 Инициализирует — : weights{memRes}, regionAffiliations{memRes}
19 Объявляет — std::uint16_t meshCount = regionAffiliationReader->getMeshCount();
21 Цикл — for (std::uint16_t meshIdx = 0; meshIdx < meshCount; meshIdx++)
22   Объявляет — const std::uint32_t vertexCount = regionAffiliationReader->getVertexCount(meshIdx);
23   Вызывает regionAffiliations.appendRow(vertexCount, RegionAffiliation<>{memRes})
24   Объявляет — auto mesh = regionAffiliations[meshIdx];
25   Цикл — for (std::uint32_t vtxIdx = 0; vtxIdx < vertexCount; vtxIdx++)
26     Объявляет — auto indices = regionAffiliationReader->getVertexRegionIndices(meshIdx, vtxIdx);
27     Объявляет — auto values = regionAffiliationReader->getVertexRegionAffiliation(meshIdx, vtxIdx);
28     Записывает в mesh[vtxIdx] значение RegionAffiliation<>{indices, values, memRes}
```

<a id="sym-66025"></a>

## gs4::VertexWeights::empty

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/VertexWeights.cpp, строка 33 · function

```
bool gs4::VertexWeights::empty() const
```

Возвращает результат weights.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–35

```
34 Возвращает weights.empty()
```

<a id="sym-66026"></a>

## gs4::VertexWeights::clear

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/VertexWeights.cpp, строка 37 · function

```
void gs4::VertexWeights::clear()
```

Передаёт управление weights.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–39

```
38 Вызывает weights.clear()
```

<a id="sym-66027"></a>

## gs4::VertexWeights::compute

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/VertexWeights.cpp, строка 41 · function

```
void gs4::VertexWeights::compute(const SpliceWeights & spliceWeights,ConstArrayView<std::uint16_t> meshIndices,ConstArrayView<std::uint16_t> dnaIndices)
```

AST · строки 41–87

```
44 Вызывает clear()
45 Объявляет — auto meshCount = static_cast<std::uint16_t>(regionAffiliations.rowCount());
46 Вызывает weights.resize(meshCount)
47 Объявляет — const auto spliceWeightsData = spliceWeights.getData();
48 Объявляет — const constexpr auto blockSize = XYZTiledMatrix<16u>::value_type::size();
49 Объявляет — const std::uint16_t dnaCount = spliceWeights.getDNACount();
50 Объявляет — auto memRes = weights.get_allocator().getMemoryResource();
52 Перебор — for (std::uint16_t meshIndex : meshIndices)
54   Объявляет — auto meshRAF = regionAffiliations[meshIndex];
55   Объявляет — const auto vertexCount = static_cast<std::uint32_t>(meshRAF.size());
56   Объявляет — const auto endIdx = vertexCount / blockSize;
57   Объявляет — const auto remainder = vertexCount % blockSize;
58   Объявляет — const auto blockCount = endIdx + (1u && remainder);
60   Объявляет — auto& mesh = weights[meshIndex];
61   Записывает в mesh значение TiledMatrix2D<16u>{blockCount, dnaCount, memRes}
63   Цикл — for (std::uint32_t blockIdx = 0u; blockIdx < endIdx; ++blockIdx)
65     Перебор — for (std::uint16_t dnaIdx : dnaIndices)
66       Объявляет — auto vtxIdx = blockIdx * blockSize;
67       Объявляет — const auto spliceWeightsPerRegion = spliceWeightsData[dnaIdx];
68       Объявляет — auto& block = mesh[blockIdx][dnaIdx];
70       Цикл — for (std::size_t i = 0; i < blockSize; i += 4u)
71         Объявляет — const auto targetIndex = static_cast<std::uint32_t>(vtxIdx + i);
72         Записывает в block[i] значение meshRAF[targetIndex + 0u].totalWeightAcrossRegions(spliceWeightsPerRegion)
73         Записывает в block[i + 1u] значение meshRAF[targetIndex + 1u].totalWeightAcrossRegions(spliceWeightsPerRegion)
74         Записывает в block[i + 2u] значение meshRAF[targetIndex + 2u].totalWeightAcrossRegions(spliceWeightsPerRegion)
75         Записывает в block[i + 3u] значение meshRAF[targetIndex + 3u].totalWeightAcrossRegions(spliceWeightsPerRegion)
79   Объявляет — auto vtxIdx = vertexCount - remainder;
80   Цикл — for (std::uint16_t i = 0; i < remainder; i++)
81     Перебор — for (std::uint16_t dnaIdx : dnaIndices)
82       Записывает в mesh[blockCount - 1u][dnaIdx][i] значение meshRAF[vtxIdx].totalWeightAcrossRegions(spliceWeightsData[dnaIdx])
84     Операция — vtxIdx++
```

<a id="sym-66028"></a>

## gs4::VertexWeights::getData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/VertexWeights.cpp, строка 93 · function

```
const Vector<TiledMatrix2D<16u>> & gs4::VertexWeights::getData() const
```

Границы Ctags · строки 93–95

```
94 Возвращает weights
```

<a id="sym-66029"></a>

## gs4::VertexWeights::VertexWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/VertexWeights.h, строка 20 · prototype

```
gs4::VertexWeights::VertexWeights(const VertexRegionAffiliationReader * regionAffiliationReader,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0067.md#sym-66024)

<a id="sym-66030"></a>

## gs4::VertexWeights::compute

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/VertexWeights.h, строка 21 · prototype

```
void gs4::VertexWeights::compute(const SpliceWeights & spliceWeights,ConstArrayView<std::uint16_t> meshIndices,ConstArrayView<std::uint16_t> dnaIndices)
```

[Разбор связанной реализации](symbols-0067.md#sym-66027)

<a id="sym-66031"></a>

## gs4::VertexWeights::clear

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/VertexWeights.h, строка 24 · prototype

```
void gs4::VertexWeights::clear()
```

[Разбор связанной реализации](symbols-0067.md#sym-66026)

<a id="sym-66032"></a>

## gs4::VertexWeights::empty

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/VertexWeights.h, строка 25 · prototype

```
bool gs4::VertexWeights::empty() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66025)

<a id="sym-66033"></a>

## gs4::VertexWeights::getData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/VertexWeights.h, строка 26 · prototype

```
const Vector<TiledMatrix2D<16u>> & gs4::VertexWeights::getData() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66028)

<a id="sym-66034"></a>

## gs4::BlendShapeBlockFactory::BlendShapeBlockFactory

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapeDeltas.cpp, строка 13 · function

```
gs4::BlendShapeBlockFactory::BlendShapeBlockFactory(const Reader * dna,std::uint16_t meshIndex,std::uint16_t blendShapeIndex)
```

AST · строки 13–19

```
13 Инициализирует — : xs{dna->getBlendShapeTargetDeltaXs(meshIndex, blendShapeIndex)}, ys{dna->getBlendShapeTargetDeltaYs(meshIndex, blendShapeIndex)}, zs{dna->getBlendShapeTargetDeltaZs(meshIndex, blendShapeIndex)}, indices{dna->getBlendShapeTargetVertexIndices(meshIndex, blendShapeIndex)}, i{}
18 Пустое тело функции.
```

<a id="sym-66035"></a>

## gs4::BlendShapeBlockFactory::vertexIndex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapeDeltas.cpp, строка 21 · function

```
std::uint32_t gs4::BlendShapeBlockFactory::vertexIndex()
```

AST · строки 21–26

```
22 Если (i < indices.size())
23   Возвращает indices[i]
25 Возвращает std::numeric_limits<std::uint32_t>::max()
```

<a id="sym-66036"></a>

## gs4::BlendShapeBlockFactory::advanceTo

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapeDeltas.cpp, строка 28 · function

```
void gs4::BlendShapeBlockFactory::advanceTo(std::uint32_t targetIndex)
```

AST · строки 28–32

```
29 Цикл с условием — while (vertexIndex() < targetIndex)
30   Операция — ++i
```

<a id="sym-66037"></a>

## gs4::BlendShapeBlockFactory::makeBlock

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapeDeltas.cpp, строка 34 · function

```
XYZBlock<BlockSize> gs4::BlendShapeBlockFactory::makeBlock()
```

AST · строки 34–47

```
35 Объявляет — XYZBlock<BlockSize> block{};
36 Объявляет — const std::uint32_t blockIndex = vertexIndex() / BlockSize;
37 Объявляет — const std::uint32_t minVtxIndex = blockIndex * BlockSize;
38 Объявляет — const std::uint32_t maxVtxIndex = (blockIndex + 1u) * BlockSize;
39 Цикл с условием — while (i < indices.size() && indices[i] < maxVtxIndex && indices[i] >= minVtxIndex)
40   Объявляет — const std::uint32_t j = indices[i] - minVtxIndex;
41   Записывает в block.Xs[j] значение xs[i]
42   Записывает в block.Ys[j] значение ys[i]
43   Записывает в block.Zs[j] значение zs[i]
44   Операция — i++
46 Возвращает block
```

<a id="sym-66038"></a>

## gs4::BlendShapeDeltasFactory::operator ()

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapeDeltas.cpp, строка 58 · function

```
BlendShapeDeltas<BlockSize> gs4::BlendShapeDeltasFactory::operator ()(const Reader * deltaArchetype,ConstArrayView<const Reader * > dnas,MemoryResource * memRes)
```

AST · строки 58–137

```
61 Объявляет — BlendShapeDeltas<BlockSize> deltas{memRes};
62 Объявляет — const std::uint16_t meshCount = deltaArchetype->getMeshCount();
63 Объявляет — std::uint32_t totalBlendShapeCount = 0;
64 Объявляет — std::size_t totalVertexCount = 0u;
65 Цикл — for (std::uint16_t meshIndex = 0u; meshIndex < meshCount; meshIndex++)
66   Объявляет — const std::uint16_t bsCount = deltaArchetype->getBlendShapeTargetCount(meshIndex);
67   Обновляет totalBlendShapeCount операцией += с bsCount
68   Цикл — for (std::uint16_t bsIndex = 0u; bsIndex < bsCount; bsIndex++)
69     Обновляет totalVertexCount операцией += с deltaArchetype->getBlendShapeTargetVertexIndices(meshIndex, bsIndex).size()
72 Если (totalVertexCount == 0u)
73   Возвращает 0
75 Объявляет — const std::size_t approxBucketCount = totalVertexCount / BlockSize;
76 Объявляет — const std::size_t approxBlockCount = approxBucketCount * (dnas.size());
77 Вызывает deltas.bucketOffsets.reserve(meshCount, totalBlendShapeCount)
78 Вызывает deltas.bucketVertexIndices.reserve(approxBucketCount)
79 Вызывает deltas.archBlocks.reserve(approxBucketCount)
80 Вызывает deltas.bucketDNABlockOffsets.reserve(approxBucketCount)
81 Вызывает deltas.dnaIndices.reserve(approxBlockCount)
82 Вызывает deltas.dnaBlocks.reserve(approxBlockCount)
84 Объявляет — const auto dnaCount = static_cast<std::uint16_t>(dnas.size());
86 Объявляет — std::size_t blocksOffset = 0u;
87 Цикл — for (std::uint16_t meshIdx = 0u; meshIdx < meshCount; meshIdx++)
88   Объявляет — const std::uint32_t vertexCount = deltaArchetype->getVertexPositionCount(meshIdx);
89   Объявляет — const std::uint16_t bsCount = deltaArchetype->getBlendShapeTargetCount(meshIdx);
90   Объявляет — const auto maxBlockCount = vertexCount / BlockSize + (1u && vertexCount % BlockSize);
91   Вызывает deltas.bucketOffsets.appendRow(bsCount)
93   Цикл — for (std::uint16_t bsIdx = 0; bsIdx < bsCount; bsIdx++)
94     Записывает в deltas.bucketOffsets[meshIdx][bsIdx] значение deltas.archBlocks.size()
95     Объявляет — BlendShapeBlockFactory<BlockSize> archBlendShapeBlockFactory{deltaArchetype, meshIdx, bsIdx};
96     Объявляет — Vector<BlendShapeBlockFactory<BlockSize>> dnaBlendShapeBlockFactories{memRes};
97     Вызывает dnaBlendShapeBlockFactories.reserve(dnaCount)
98     Цикл — for (std::size_t dnaIdx = 0; dnaIdx < dnaCount; dnaIdx++)
99       Вызывает dnaBlendShapeBlockFactories.emplace_back(dnas[dnaIdx], meshIdx, bsIdx)
102     Цикл — for (std::uint32_t bucketIdx = 0u; bucketIdx < maxBlockCount; bucketIdx++)
103       Объявляет — const std::uint32_t minVtxIndex = bucketIdx * BlockSize;
104       Объявляет — const std::uint32_t maxVtxIndex = (bucketIdx + 1u) * BlockSize;
105       Объявляет — std::uint16_t blocksAdded = 0u;
107       Цикл — for (std::uint16_t dnaIdx = 0; dnaIdx < dnaCount; dnaIdx++)
108         Вызывает dnaBlendShapeBlockFactories[dnaIdx].advanceTo(minVtxIndex)
109         Если (dnaBlendShapeBlockFactories[dnaIdx].vertexIndex() < maxVtxIndex)
110           Вызывает deltas.dnaBlocks.push_back(dnaBlendShapeBlockFactories[dnaIdx].makeBlock())
111           Вызывает deltas.dnaIndices.push_back(dnaIdx)
112           Операция — blocksAdded++
116       Вызывает archBlendShapeBlockFactory.advanceTo(minVtxIndex)
117       Если (archBlendShapeBlockFactory.vertexIndex() < maxVtxIndex)
118         Вызывает deltas.archBlocks.push_back(archBlendShapeBlockFactory.makeBlock())
119         Вызывает deltas.bucketDNABlockOffsets.push_back(blocksOffset)
120         Вызывает deltas.bucketVertexIndices.push_back(minVtxIndex)
121         Обновляет blocksOffset операцией += с blocksAdded
122       Иначе
122         Если (blocksAdded > 0)
125           Вызывает deltas.archBlocks.push_back({})
126           Вызывает deltas.bucketDNABlockOffsets.push_back(blocksOffset)
127           Вызывает deltas.bucketVertexIndices.push_back(minVtxIndex)
128           Обновляет blocksOffset операцией += с blocksAdded
132   Вызывает deltas.bucketOffsets.append(deltas.bucketOffsets.rowCount() - 1u, deltas.archBlocks.size())
133   Вызывает deltas.shrinkToFit()
135 Вызывает deltas.bucketDNABlockOffsets.push_back(blocksOffset)
136 Возвращает deltas
```

<a id="sym-66039"></a>

## gs4::BlendShapeDeltas::BlendShapeDeltas

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapeDeltas.h, строка 28 · function

```
gs4::BlendShapeDeltas::BlendShapeDeltas(MemoryResource * memRes)
```

AST · строки 28–35

```
28 Инициализирует — : bucketOffsets{memRes}, bucketVertexIndices{memRes}, bucketDNABlockOffsets{memRes}, archBlocks{memRes}, dnaIndices{memRes}, dnaBlocks{memRes}
34 Пустое тело функции.
```

<a id="sym-66040"></a>

## gs4::BlendShapeDeltas::getBlockSize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapeDeltas.h, строка 37 · function

```
std::uint16_t gs4::BlendShapeDeltas::getBlockSize() const
```

AST · строки 37–39

```
38 Возвращает BlockSize
```

<a id="sym-66041"></a>

## gs4::BlendShapeDeltas::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapeDeltas.h, строка 42 · function

```
void gs4::BlendShapeDeltas::serialize(Archive & archive)
```

Передаёт управление archive с аргументами bucketOffsets, bucketVertexIndices, bucketDNABlockOffsets, archBlocks, dnaIndices, dnaBlocks. Сам вызов записан как отдельная инструкция.

AST · строки 42–44

```
43 Вызывает archive(bucketOffsets, bucketVertexIndices, bucketDNABlockOffsets, archBlocks, dnaIndices, dnaBlocks)
```

<a id="sym-66042"></a>

## gs4::BlendShapeDeltas::shrinkToFit

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapeDeltas.h, строка 46 · function

```
void gs4::BlendShapeDeltas::shrinkToFit()
```

AST · строки 46–53

```
47 Вызывает bucketOffsets.shrinkToFit()
48 Вызывает bucketVertexIndices.shrink_to_fit()
49 Вызывает bucketDNABlockOffsets.shrink_to_fit()
50 Вызывает archBlocks.shrink_to_fit()
51 Вызывает dnaIndices.shrink_to_fit()
52 Вызывает dnaBlocks.shrink_to_fit()
```

<a id="sym-66043"></a>

## gs4::BlendShapeDeltasFactory::operator ()

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapeDeltas.h, строка 70 · prototype

```
BlendShapeDeltas<BlockSize> gs4::BlendShapeDeltasFactory::operator ()(const Reader * deltaArchetype,ConstArrayView<const Reader * > dnas,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0067.md#sym-66038)

<a id="sym-66044"></a>

## gs4::BlendShapePool::BlendShapePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapePool.cpp, строка 17 · function

```
gs4::BlendShapePool::BlendShapePool(MemoryResource * memRes_)
```

AST · строки 17–20

```
17 Инициализирует — : vertexIndices{memRes_}, deltas{memRes_}
19 Пустое тело функции.
```

<a id="sym-66045"></a>

## gs4::BlendShapePool::BlendShapePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapePool.cpp, строка 22 · function

```
gs4::BlendShapePool::BlendShapePool(const Reader * deltaArchetype,ConstArrayView<const Reader * > dnas,MemoryResource * memRes_)
```

AST · строки 22–26

```
22 Инициализирует — : vertexIndices{memRes_}, deltas{BlendShapeDeltasFactory<4>()(deltaArchetype, dnas, memRes_)}
25 Вызывает fillVertexIndices(deltaArchetype, dnas, memRes_)
```

<a id="sym-66046"></a>

## gs4::BlendShapePool::fillVertexIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapePool.cpp, строка 28 · function

```
void gs4::BlendShapePool::fillVertexIndices(const Reader * deltaArchetype,ConstArrayView<const Reader * > dnas,MemoryResource * memRes)
```

AST · строки 28–55

```
29 Объявляет — const std::uint16_t meshCount = deltaArchetype->getMeshCount();
30 Объявляет — const auto dnaCount = static_cast<std::uint16_t>(dnas.size());
31 Вызывает vertexIndices.resize(meshCount, VariableWidthMatrix<std::uint32_t>{memRes})
32 Цикл — for (std::uint16_t meshIdx = 0u; meshIdx < meshCount; meshIdx++)
33   Объявляет — const std::uint32_t vertexCount = deltaArchetype->getVertexPositionCount(meshIdx);
34   Объявляет — const std::uint16_t bsCount = deltaArchetype->getBlendShapeTargetCount(meshIdx);
35   Вызывает vertexIndices[meshIdx].reserve(bsCount, bsCount * vertexCount)
36   Цикл — for (std::uint16_t bsIdx = 0; bsIdx < bsCount; bsIdx++)
37     Объявляет — Vector<char> containsVertexIndex{vertexCount, cFalse, memRes};
38     Объявляет — Vector<std::uint32_t> blendShapeVertexIndices{vertexCount, {}, memRes};
39     Цикл — for (std::size_t dnaIdx = 0; dnaIdx < dnaCount; dnaIdx++)
40       Перебор — for (const auto vertexIndex : dnas[dnaIdx]->getBlendShapeTargetVertexIndices(meshIdx, bsIdx))
41         Записывает в containsVertexIndex[vertexIndex] значение cTrue
44     Объявляет — std::size_t vertexIndexCount = 0u;
45     Цикл — for (std::uint32_t i = 0; i < containsVertexIndex.size(); i++)
46       Если (containsVertexIndex[i] == cTrue)
47         Записывает в blendShapeVertexIndices[vertexIndexCount] значение i
48         Операция — vertexIndexCount++
51     Вызывает vertexIndices[meshIdx].appendRow(ConstArrayView<std::uint32_t>{blendShapeVertexIndices.data(), vertexIndexCount})
53   Вызывает vertexIndices[meshIdx].shrinkToFit()
```

<a id="sym-66047"></a>

## gs4::BlendShapePool::getBlendShapeTargetDeltas

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapePool.cpp, строка 57 · function

```
const BlendShapeDeltas<4u> & gs4::BlendShapePool::getBlendShapeTargetDeltas() const
```

Границы Ctags · строки 57–59

```
58 Возвращает deltas
```

<a id="sym-66048"></a>

## gs4::BlendShapePool::getVertexIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapePool.cpp, строка 61 · function

```
ConstArrayView<VariableWidthMatrix<std::uint32_t>> gs4::BlendShapePool::getVertexIndices() const
```

AST · строки 61–63

```
62 Возвращает {vertexIndices.data(), vertexIndices.size()}
```

<a id="sym-66049"></a>

## gs4::BlendShapePool::getBlendShapeCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapePool.cpp, строка 65 · function

```
std::uint16_t gs4::BlendShapePool::getBlendShapeCount(std::uint16_t meshIndex) const
```

AST · строки 65–70

```
66 Если (meshIndex >= vertexIndices.size())
67   Возвращает 0u
69 Возвращает static_cast<std::uint16_t>(vertexIndices[meshIndex].rowCount())
```

<a id="sym-66050"></a>

## gs4::BlendShapePool::BlendShapePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapePool.h, строка 19 · prototype

```
gs4::BlendShapePool::BlendShapePool(MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0067.md#sym-66044)

<a id="sym-66051"></a>

## gs4::BlendShapePool::BlendShapePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapePool.h, строка 20 · prototype

```
gs4::BlendShapePool::BlendShapePool(const Reader * deltaArchetype,ConstArrayView<const Reader * > dnas,MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0067.md#sym-66045)

<a id="sym-66052"></a>

## gs4::BlendShapePool::getVertexIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapePool.h, строка 22 · prototype

```
ConstArrayView<VariableWidthMatrix<std::uint32_t>> gs4::BlendShapePool::getVertexIndices() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66048)

<a id="sym-66053"></a>

## gs4::BlendShapePool::getBlendShapeTargetDeltas

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapePool.h, строка 23 · prototype

```
const BlendShapeDeltas<4u> & gs4::BlendShapePool::getBlendShapeTargetDeltas() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66047)

<a id="sym-66054"></a>

## gs4::BlendShapePool::getBlendShapeCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapePool.h, строка 24 · prototype

```
std::uint16_t gs4::BlendShapePool::getBlendShapeCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66049)

<a id="sym-66055"></a>

## gs4::BlendShapePool::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapePool.h, строка 27 · function

```
void gs4::BlendShapePool::serialize(Archive & archive)
```

AST · строки 27–30

```
28 Вызывает archive(vertexIndices)
29 Вызывает archive(deltas)
```

<a id="sym-66056"></a>

## gs4::BlendShapePool::fillVertexIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/BlendShapePool.h, строка 33 · prototype

```
void gs4::BlendShapePool::fillVertexIndices(const Reader * deltaArchetype,ConstArrayView<const Reader * > dnas,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0067.md#sym-66046)

<a id="sym-66057"></a>

## gs4::__anon932b22730111::getMetaData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 29 · function

```
GenePoolImpl::MetaData gs4::__anon932b22730111::getMetaData(const Reader * deltaArchetype,ConstArrayView<const Reader * > dnas,GenePoolMask genePoolMask,MemoryResource * memRes)
```

AST · строки 29–55

```
33 Объявляет — GenePoolImpl::MetaData metadata{memRes};
34 Вызывает metadata.names.reserve(dnas.size())
35 Вызывает metadata.genders.reserve(dnas.size())
36 Вызывает metadata.ages.reserve(dnas.size())
37 Перебор — for (const auto dna : dnas)
38   Вызывает metadata.names.push_back(String<char>{dna->getName().c_str(), memRes})
39   Вызывает metadata.genders.push_back(static_cast<std::uint16_t>(dna->getGender()))
40   Вызывает metadata.ages.push_back(dna->getAge())
42 Вызывает metadata.jointNames.reserve(deltaArchetype->getJointCount())
43 Цикл — for (std::uint16_t ji = 0u; ji < deltaArchetype->getJointCount(); ji++)
44   Вызывает metadata.jointNames.push_back(String<char>{deltaArchetype->getJointName(ji).c_str(), memRes})
46 Записывает в metadata.dbMaxLOD значение deltaArchetype->getDBMaxLOD()
47 Вызывает metadata.vertexCountPerMesh.reserve(deltaArchetype->getMeshCount())
48 Записывает в metadata.dbName значение String<char>{deltaArchetype->getDBName(), memRes}
49 Записывает в metadata.dbComplexity значение String<char>{deltaArchetype->getDBComplexity(), memRes}
50 Записывает в metadata.genePoolMask значение genePoolMask
51 Цикл — for (std::uint16_t meshIndex = 0u; meshIndex < deltaArchetype->getMeshCount(); meshIndex++)
52   Вызывает metadata.vertexCountPerMesh.push_back(deltaArchetype->getVertexPositionCount(meshIndex))
54 Возвращает metadata
```

<a id="sym-66058"></a>

## gs4::GenePoolImpl::GenePoolImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 59 · function

```
gs4::GenePoolImpl::GenePoolImpl(const Reader * deltaArchetype,ConstArrayView<const Reader * > dnas,GenePoolMask genePoolMask,MemoryResource * memRes_)
```

AST · строки 59–88

```
62 Инициализирует — : memRes{memRes_}, metadata{getMetaData(deltaArchetype, dnas, genePoolMask, memRes_)}, neutralMeshes{memRes}, blendShapes{memRes}, neutralJoints{memRes}, skinWeights{memRes}, jointBehavior{memRes}
71 Объявляет — auto isMasked = [this](GenePoolMask poolType) { return (metadata.genePoolMask & poolType) != poolType; };
73 Если (!isMasked(GenePoolMask::NeutralMeshes))
74   Записывает в neutralMeshes значение {deltaArchetype, dnas, memRes}
76 Если (!isMasked(GenePoolMask::BlendShapes))
77   Записывает в blendShapes значение {deltaArchetype, dnas, memRes}
79 Если (!isMasked(GenePoolMask::SkinWeights))
80   Записывает в skinWeights значение {dnas, memRes}
82 Если (!isMasked(GenePoolMask::NeutralJoints))
83   Записывает в neutralJoints значение {deltaArchetype, dnas, memRes}
85 Если (!isMasked(GenePoolMask::JointBehavior))
86   Записывает в jointBehavior значение {deltaArchetype, dnas, memRes}
```

<a id="sym-66059"></a>

## gs4::GenePoolImpl::GenePoolImpl::__anon932b22730202

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 71 · function

```
gs4::GenePoolImpl::GenePoolImpl::__anon932b22730202(GenePoolMask poolType)
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — [this]
71 Возвращает (metadata.genePoolMask & poolType) != poolType
```

<a id="sym-66060"></a>

## gs4::GenePoolImpl::GenePoolImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 90 · function

```
gs4::GenePoolImpl::GenePoolImpl(MemoryResource * memRes_)
```

AST · строки 90–98

```
90 Инициализирует — : memRes{memRes_}, metadata{memRes}, neutralMeshes{memRes}, blendShapes{memRes}, neutralJoints{memRes}, skinWeights{memRes}, jointBehavior{memRes}
97 Пустое тело функции.
```

<a id="sym-66061"></a>

## gs4::GenePoolImpl::getDNACount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 100 · function

```
std::uint16_t gs4::GenePoolImpl::getDNACount() const
```

AST · строки 100–102

```
101 Возвращает static_cast<std::uint16_t>(metadata.names.size())
```

<a id="sym-66062"></a>

## gs4::GenePoolImpl::getDNAName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 104 · function

```
StringView gs4::GenePoolImpl::getDNAName(std::uint16_t dnaIndex) const
```

AST · строки 104–109

```
105 Если (dnaIndex >= metadata.names.size())
106   Возвращает {}
108 Возвращает metadata.names[dnaIndex]
```

<a id="sym-66063"></a>

## gs4::GenePoolImpl::getDNAGender

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 111 · function

```
dna::Gender gs4::GenePoolImpl::getDNAGender(std::uint16_t dnaIndex) const
```

AST · строки 111–116

```
112 Если (dnaIndex >= metadata.genders.size())
113   Возвращает {}
115 Возвращает static_cast<dna::Gender>(metadata.genders[dnaIndex])
```

<a id="sym-66064"></a>

## gs4::GenePoolImpl::getDNAAge

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 118 · function

```
std::uint16_t gs4::GenePoolImpl::getDNAAge(std::uint16_t dnaIndex) const
```

AST · строки 118–123

```
119 Если (dnaIndex >= metadata.ages.size())
120   Возвращает 0u
122 Возвращает metadata.ages[dnaIndex]
```

<a id="sym-66065"></a>

## gs4::GenePoolImpl::getMeshCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 125 · function

```
std::uint16_t gs4::GenePoolImpl::getMeshCount() const
```

AST · строки 125–127

```
126 Возвращает static_cast<std::uint16_t>(metadata.vertexCountPerMesh.size())
```

<a id="sym-66066"></a>

## gs4::GenePoolImpl::getVertexCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 129 · function

```
std::uint32_t gs4::GenePoolImpl::getVertexCount(std::uint16_t meshIndex) const
```

AST · строки 129–134

```
130 Если (meshIndex < metadata.vertexCountPerMesh.size())
131   Возвращает metadata.vertexCountPerMesh[meshIndex]
133 Возвращает 0u
```

<a id="sym-66067"></a>

## gs4::GenePoolImpl::getVertexPositionCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 136 · function

```
std::uint32_t gs4::GenePoolImpl::getVertexPositionCount(std::uint16_t meshIndex) const
```

Возвращает результат neutralMeshes.getVertexCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–138

```
137 Возвращает neutralMeshes.getVertexCount(meshIndex)
```

<a id="sym-66068"></a>

## gs4::GenePoolImpl::getDNAVertexPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 140 · function

```
Vector3 gs4::GenePoolImpl::getDNAVertexPosition(std::uint16_t dnaIndex,std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

Возвращает результат neutralMeshes.getDNAVertexPosition с аргументами dnaIndex, meshIndex, vertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–142

```
141 Возвращает neutralMeshes.getDNAVertexPosition(dnaIndex, meshIndex, vertexIndex)
```

<a id="sym-66069"></a>

## gs4::GenePoolImpl::getArchetypeVertexPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 144 · function

```
Vector3 gs4::GenePoolImpl::getArchetypeVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

Возвращает результат neutralMeshes.getArchetypeVertexPosition с аргументами meshIndex, vertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–146

```
145 Возвращает neutralMeshes.getArchetypeVertexPosition(meshIndex, vertexIndex)
```

<a id="sym-66070"></a>

## gs4::GenePoolImpl::getBlendShapeTargetCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 148 · function

```
std::uint16_t gs4::GenePoolImpl::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

Возвращает результат blendShapes.getBlendShapeCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–150

```
149 Возвращает blendShapes.getBlendShapeCount(meshIndex)
```

<a id="sym-66071"></a>

## gs4::GenePoolImpl::getSkinWeightsCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 152 · function

```
std::uint32_t gs4::GenePoolImpl::getSkinWeightsCount(std::uint16_t meshIndex) const
```

Возвращает результат skinWeights.getSkinWeightsCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–154

```
153 Возвращает skinWeights.getSkinWeightsCount(meshIndex)
```

<a id="sym-66072"></a>

## gs4::GenePoolImpl::getMaximumInfluencesPerVertex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 156 · function

```
std::uint16_t gs4::GenePoolImpl::getMaximumInfluencesPerVertex(std::uint16_t meshIndex) const
```

Возвращает результат skinWeights.getMaximumInfluencesPerVertex с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–158

```
157 Возвращает skinWeights.getMaximumInfluencesPerVertex(meshIndex)
```

<a id="sym-66073"></a>

## gs4::GenePoolImpl::getNeutralJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 160 · function

```
std::uint16_t gs4::GenePoolImpl::getNeutralJointCount() const
```

Возвращает результат neutralJoints.getJointCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–162

```
161 Возвращает neutralJoints.getJointCount()
```

<a id="sym-66074"></a>

## gs4::GenePoolImpl::getJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 164 · function

```
std::uint16_t gs4::GenePoolImpl::getJointCount() const
```

AST · строки 164–166

```
165 Возвращает static_cast<std::uint16_t>(metadata.jointNames.size())
```

<a id="sym-66075"></a>

## gs4::GenePoolImpl::getJointName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 168 · function

```
StringView gs4::GenePoolImpl::getJointName(std::uint16_t jointIndex) const
```

AST · строки 168–173

```
169 Если (jointIndex >= metadata.jointNames.size())
170   Возвращает {}
172 Возвращает metadata.jointNames[jointIndex]
```

<a id="sym-66076"></a>

## gs4::GenePoolImpl::getJointGroupCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 175 · function

```
std::uint16_t gs4::GenePoolImpl::getJointGroupCount() const
```

Возвращает результат jointBehavior.getJointGroupCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–177

```
176 Возвращает jointBehavior.getJointGroupCount()
```

<a id="sym-66077"></a>

## gs4::GenePoolImpl::getDNANeutralJointWorldTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 179 · function

```
Vector3 gs4::GenePoolImpl::getDNANeutralJointWorldTranslation(std::uint16_t dnaIndex,std::uint16_t jointIndex) const
```

Возвращает результат neutralJoints.getDNANeutralJointWorldTranslation с аргументами dnaIndex, jointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–181

```
180 Возвращает neutralJoints.getDNANeutralJointWorldTranslation(dnaIndex, jointIndex)
```

<a id="sym-66078"></a>

## gs4::GenePoolImpl::getArchetypeNeutralJointWorldTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 183 · function

```
Vector3 gs4::GenePoolImpl::getArchetypeNeutralJointWorldTranslation(std::uint16_t jointIndex) const
```

Возвращает результат neutralJoints.getArchetypeNeutralJointWorldTranslation с аргументами jointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–185

```
184 Возвращает neutralJoints.getArchetypeNeutralJointWorldTranslation(jointIndex)
```

<a id="sym-66079"></a>

## gs4::GenePoolImpl::getDNANeutralJointWorldRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 187 · function

```
Vector3 gs4::GenePoolImpl::getDNANeutralJointWorldRotation(std::uint16_t dnaIndex,std::uint16_t jointIndex) const
```

Возвращает результат neutralJoints.getDNANeutralJointWorldRotation с аргументами dnaIndex, jointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–189

```
188 Возвращает neutralJoints.getDNANeutralJointWorldRotation(dnaIndex, jointIndex)
```

<a id="sym-66080"></a>

## gs4::GenePoolImpl::getArchetypeNeutralJointWorldRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 191 · function

```
Vector3 gs4::GenePoolImpl::getArchetypeNeutralJointWorldRotation(std::uint16_t jointIndex) const
```

Возвращает результат neutralJoints.getArchetypeNeutralJointWorldRotation с аргументами jointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–193

```
192 Возвращает neutralJoints.getArchetypeNeutralJointWorldRotation(jointIndex)
```

<a id="sym-66081"></a>

## gs4::GenePoolImpl::getNeutralMeshes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 195 · function

```
ConstArrayView<XYZTiledMatrix<16u>> gs4::GenePoolImpl::getNeutralMeshes() const
```

Возвращает результат neutralMeshes.getData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–197

```
196 Возвращает neutralMeshes.getData()
```

<a id="sym-66082"></a>

## gs4::GenePoolImpl::getBlendShapeTargetDeltas

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 199 · function

```
const BlendShapeDeltas<4u> & gs4::GenePoolImpl::getBlendShapeTargetDeltas() const
```

Возвращает результат blendShapes.getBlendShapeTargetDeltas без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 199–201

```
200 Возвращает blendShapes.getBlendShapeTargetDeltas()
```

<a id="sym-66083"></a>

## gs4::GenePoolImpl::getBlendShapeTargetVertexIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 203 · function

```
ConstArrayView<VariableWidthMatrix<std::uint32_t>> gs4::GenePoolImpl::getBlendShapeTargetVertexIndices() const
```

Возвращает результат blendShapes.getVertexIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–205

```
204 Возвращает blendShapes.getVertexIndices()
```

<a id="sym-66084"></a>

## gs4::GenePoolImpl::getSkinWeightValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 207 · function

```
const VariableWidthMatrix<TiledMatrix2D<16u>> & gs4::GenePoolImpl::getSkinWeightValues() const
```

Возвращает результат skinWeights.getWeights без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 207–209

```
208 Возвращает skinWeights.getWeights()
```

<a id="sym-66085"></a>

## gs4::GenePoolImpl::getSkinWeightJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 211 · function

```
ConstArrayView<VariableWidthMatrix<std::uint16_t>> gs4::GenePoolImpl::getSkinWeightJointIndices() const
```

Возвращает результат skinWeights.getJointIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–213

```
212 Возвращает skinWeights.getJointIndices()
```

<a id="sym-66086"></a>

## gs4::GenePoolImpl::getNeutralJoints

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 215 · function

```
const XYZTiledMatrix<16u> & gs4::GenePoolImpl::getNeutralJoints(JointAttribute jointAttribute) const
```

Границы Ctags · строки 215–221

```
216 Если (jointAttribute == JointAttribute::Rotation)
217   Возвращает neutralJoints.getDNAData<JointAttribute::Rotation>()
218 Иначе
219   Возвращает neutralJoints.getDNAData<JointAttribute::Translation>()
```

<a id="sym-66087"></a>

## gs4::GenePoolImpl::getJointBehaviorInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 223 · function

```
const VariableWidthMatrix<std::uint16_t> & gs4::GenePoolImpl::getJointBehaviorInputIndices() const
```

Возвращает результат jointBehavior.getInputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 223–225

```
224 Возвращает jointBehavior.getInputIndices()
```

<a id="sym-66088"></a>

## gs4::GenePoolImpl::getJointBehaviorOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 227 · function

```
const VariableWidthMatrix<std::uint16_t> & gs4::GenePoolImpl::getJointBehaviorOutputIndices() const
```

Возвращает результат jointBehavior.getOutputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 227–229

```
228 Возвращает jointBehavior.getOutputIndices()
```

<a id="sym-66089"></a>

## gs4::GenePoolImpl::getJointBehaviorLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 231 · function

```
const VariableWidthMatrix<std::uint16_t> & gs4::GenePoolImpl::getJointBehaviorLODs() const
```

Возвращает результат jointBehavior.getLODs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 231–233

```
232 Возвращает jointBehavior.getLODs()
```

<a id="sym-66090"></a>

## gs4::GenePoolImpl::getJointBehaviorValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 235 · function

```
ConstArrayView<SingleJointBehavior> gs4::GenePoolImpl::getJointBehaviorValues() const
```

Возвращает результат jointBehavior.getJointValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–237

```
236 Возвращает jointBehavior.getJointValues()
```

<a id="sym-66091"></a>

## gs4::GenePoolImpl::getMemoryResource

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.cpp, строка 239 · function

```
MemoryResource * gs4::GenePoolImpl::getMemoryResource() const
```

AST · строки 239–241

```
240 Возвращает memRes
```

<a id="sym-66092"></a>

## gs4::GenePoolImpl::SectionLookupTable::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 39 · function

```
void gs4::GenePoolImpl::SectionLookupTable::serialize(Archive & archive)
```

Передаёт управление archive с аргументами neutralMeshes, blendShapes, neutralJoints, skinWeights, jointBehavior, metadata. Сам вызов записан как отдельная инструкция.

AST · строки 39–41

```
40 Вызывает archive(neutralMeshes, blendShapes, neutralJoints, skinWeights, jointBehavior, metadata)
```

<a id="sym-66093"></a>

## gs4::GenePoolImpl::MetaData::MetaData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 55 · function

```
gs4::GenePoolImpl::MetaData::MetaData(MemoryResource * memRes)
```

AST · строки 55–65

```
55 Инициализирует — : names{memRes}, genders{memRes}, ages{memRes}, jointNames{memRes}, dbMaxLOD{}, dbName{memRes}, dbComplexity{memRes}, vertexCountPerMesh{memRes}, genePoolMask{GenePoolMask::All}
64 Пустое тело функции.
```

<a id="sym-66094"></a>

## gs4::GenePoolImpl::MetaData::MetaData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 67 · function

```
gs4::GenePoolImpl::MetaData::MetaData(const Vector<String<char>> & names_,const Vector<std::uint16_t> & genders_,const Vector<std::uint16_t> & ages_,const Vector<String<char>> & jointNames_,std::uint16_t dbMaxLOD_,String<char> dbName_,String<char> dbComplexity_,const Vector<std::uint32_t> & vertexCountPerMesh_,GenePoolMask genePoolMask_,MemoryResource * memRes)
```

AST · строки 67–86

```
76 Инициализирует — : names{names_, memRes}, genders{genders_, memRes}, ages{ages_, memRes}, jointNames{jointNames_, memRes}, dbMaxLOD{dbMaxLOD_}, dbName{dbName_, memRes}, dbComplexity{dbComplexity_, memRes}, vertexCountPerMesh{vertexCountPerMesh_, memRes}, genePoolMask{genePoolMask_}
85 Пустое тело функции.
```

<a id="sym-66095"></a>

## gs4::GenePoolImpl::MetaData::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 89 · function

```
void gs4::GenePoolImpl::MetaData::serialize(Archive & archive)
```

Передаёт управление archive с аргументами names, genders, ages, jointNames, dbMaxLOD, dbName, dbComplexity, vertexCountPerMesh, genePoolMask. Сам вызов записан как отдельная инструкция.

AST · строки 89–91

```
90 Вызывает archive(names, genders, ages, jointNames, dbMaxLOD, dbName, dbComplexity, vertexCountPerMesh, genePoolMask)
```

<a id="sym-66096"></a>

## gs4::GenePoolImpl::getSignature

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 95 · function

```
const Signature<3> gs4::GenePoolImpl::getSignature()
```

AST · строки 95–97

```
96 Возвращает Signature<3>{{'G', 'N', 'P'}}
```

<a id="sym-66097"></a>

## gs4::GenePoolImpl::getEoF

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 99 · function

```
const Signature<3> gs4::GenePoolImpl::getEoF()
```

AST · строки 99–101

```
100 Возвращает Signature<3>{{'P', 'N', 'G'}}
```

<a id="sym-66098"></a>

## gs4::GenePoolImpl::GenePoolImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 104 · prototype

```
gs4::GenePoolImpl::GenePoolImpl(const Reader * deltaArchetype,ConstArrayView<const Reader * > dnas,GenePoolMask genePoolMask,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0067.md#sym-66058)

<a id="sym-66099"></a>

## gs4::GenePoolImpl::GenePoolImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 109 · prototype

```
gs4::GenePoolImpl::GenePoolImpl(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0067.md#sym-66060)

<a id="sym-66100"></a>

## gs4::GenePoolImpl::getDNACount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 111 · prototype

```
std::uint16_t gs4::GenePoolImpl::getDNACount() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66061)

<a id="sym-66101"></a>

## gs4::GenePoolImpl::getDNAName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 112 · prototype

```
StringView gs4::GenePoolImpl::getDNAName(std::uint16_t dnaIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66062)

<a id="sym-66102"></a>

## gs4::GenePoolImpl::getDNAGender

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 113 · prototype

```
dna::Gender gs4::GenePoolImpl::getDNAGender(std::uint16_t dnaIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66063)

<a id="sym-66103"></a>

## gs4::GenePoolImpl::getDNAAge

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 114 · prototype

```
std::uint16_t gs4::GenePoolImpl::getDNAAge(std::uint16_t dnaIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66064)

<a id="sym-66104"></a>

## gs4::GenePoolImpl::getMeshCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 116 · prototype

```
std::uint16_t gs4::GenePoolImpl::getMeshCount() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66065)

<a id="sym-66105"></a>

## gs4::GenePoolImpl::getVertexCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 117 · prototype

```
std::uint32_t gs4::GenePoolImpl::getVertexCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66066)

<a id="sym-66106"></a>

## gs4::GenePoolImpl::getVertexPositionCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 118 · prototype

```
std::uint32_t gs4::GenePoolImpl::getVertexPositionCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66067)

<a id="sym-66107"></a>

## gs4::GenePoolImpl::getDNAVertexPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 119 · prototype

```
Vector3 gs4::GenePoolImpl::getDNAVertexPosition(std::uint16_t dnaIndex,std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66068)

<a id="sym-66108"></a>

## gs4::GenePoolImpl::getArchetypeVertexPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 120 · prototype

```
Vector3 gs4::GenePoolImpl::getArchetypeVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66069)

<a id="sym-66109"></a>

## gs4::GenePoolImpl::getBlendShapeTargetCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 122 · prototype

```
std::uint16_t gs4::GenePoolImpl::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66070)

<a id="sym-66110"></a>

## gs4::GenePoolImpl::getSkinWeightsCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 124 · prototype

```
std::uint32_t gs4::GenePoolImpl::getSkinWeightsCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66071)

<a id="sym-66111"></a>

## gs4::GenePoolImpl::getMaximumInfluencesPerVertex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 125 · prototype

```
std::uint16_t gs4::GenePoolImpl::getMaximumInfluencesPerVertex(std::uint16_t meshIdx) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66072)

<a id="sym-66112"></a>

## gs4::GenePoolImpl::getNeutralJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 127 · prototype

```
std::uint16_t gs4::GenePoolImpl::getNeutralJointCount() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66073)

<a id="sym-66113"></a>

## gs4::GenePoolImpl::getJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 129 · prototype

```
std::uint16_t gs4::GenePoolImpl::getJointCount() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66074)

<a id="sym-66114"></a>

## gs4::GenePoolImpl::getJointName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 130 · prototype

```
StringView gs4::GenePoolImpl::getJointName(std::uint16_t jointIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66075)

<a id="sym-66115"></a>

## gs4::GenePoolImpl::getJointGroupCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 131 · prototype

```
std::uint16_t gs4::GenePoolImpl::getJointGroupCount() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66076)

<a id="sym-66116"></a>

## gs4::GenePoolImpl::getDNANeutralJointWorldTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 133 · prototype

```
Vector3 gs4::GenePoolImpl::getDNANeutralJointWorldTranslation(std::uint16_t dnaIndex,std::uint16_t jointIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66077)

<a id="sym-66117"></a>

## gs4::GenePoolImpl::getArchetypeNeutralJointWorldTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 134 · prototype

```
Vector3 gs4::GenePoolImpl::getArchetypeNeutralJointWorldTranslation(std::uint16_t jointIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66078)

<a id="sym-66118"></a>

## gs4::GenePoolImpl::getDNANeutralJointWorldRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 135 · prototype

```
Vector3 gs4::GenePoolImpl::getDNANeutralJointWorldRotation(std::uint16_t dnaIndex,std::uint16_t jointIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66079)

<a id="sym-66119"></a>

## gs4::GenePoolImpl::getArchetypeNeutralJointWorldRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 136 · prototype

```
Vector3 gs4::GenePoolImpl::getArchetypeNeutralJointWorldRotation(std::uint16_t jointIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66080)

<a id="sym-66120"></a>

## gs4::GenePoolImpl::getNeutralMeshes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 138 · prototype

```
ConstArrayView<XYZTiledMatrix<16u>> gs4::GenePoolImpl::getNeutralMeshes() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66081)

<a id="sym-66121"></a>

## gs4::GenePoolImpl::getBlendShapeTargetDeltas

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 140 · prototype

```
const BlendShapeDeltas<4u> & gs4::GenePoolImpl::getBlendShapeTargetDeltas() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66082)

<a id="sym-66122"></a>

## gs4::GenePoolImpl::getBlendShapeTargetVertexIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 141 · prototype

```
ConstArrayView<VariableWidthMatrix<std::uint32_t>> gs4::GenePoolImpl::getBlendShapeTargetVertexIndices() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66083)

<a id="sym-66123"></a>

## gs4::GenePoolImpl::getSkinWeightValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 143 · prototype

```
const VariableWidthMatrix<TiledMatrix2D<16u>> & gs4::GenePoolImpl::getSkinWeightValues() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66084)

<a id="sym-66124"></a>

## gs4::GenePoolImpl::getSkinWeightJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 144 · prototype

```
ConstArrayView<VariableWidthMatrix<std::uint16_t>> gs4::GenePoolImpl::getSkinWeightJointIndices() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66085)

<a id="sym-66125"></a>

## gs4::GenePoolImpl::getNeutralJoints

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 146 · prototype

```
const XYZTiledMatrix<16u> & gs4::GenePoolImpl::getNeutralJoints(JointAttribute jointAttribute) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66086)

<a id="sym-66126"></a>

## gs4::GenePoolImpl::getJointBehaviorInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 148 · prototype

```
const VariableWidthMatrix<std::uint16_t> & gs4::GenePoolImpl::getJointBehaviorInputIndices() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66087)

<a id="sym-66127"></a>

## gs4::GenePoolImpl::getJointBehaviorOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 149 · prototype

```
const VariableWidthMatrix<std::uint16_t> & gs4::GenePoolImpl::getJointBehaviorOutputIndices() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66088)

<a id="sym-66128"></a>

## gs4::GenePoolImpl::getJointBehaviorLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 150 · prototype

```
const VariableWidthMatrix<std::uint16_t> & gs4::GenePoolImpl::getJointBehaviorLODs() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66089)

<a id="sym-66129"></a>

## gs4::GenePoolImpl::getJointBehaviorValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 151 · prototype

```
ConstArrayView<SingleJointBehavior> gs4::GenePoolImpl::getJointBehaviorValues() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66090)

<a id="sym-66130"></a>

## gs4::GenePoolImpl::getMemoryResource

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 153 · prototype

```
MemoryResource * gs4::GenePoolImpl::getMemoryResource() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66091)

<a id="sym-66131"></a>

## gs4::GenePoolImpl::save

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 156 · function

```
void gs4::GenePoolImpl::save(Archive & archive)
```

AST · строки 156–173

```
157 Объявляет — SectionLookupTable sections;
158 Вызывает archive(getSignature(), version, sections)
160 Вызывает archive(terse::proxy(sections.metadata), metadata, terse::proxy(sections.neutralMeshes), neutralMeshes, terse::proxy(sections.blendShapes), blendShapes, terse::proxy(sections.neutralJoints), neutralJoints, terse::proxy(sections.skinWeights), skinWeights, terse::proxy(sections.jointBehavior), jointBehavior, getEoF())
```

<a id="sym-66132"></a>

## gs4::GenePoolImpl::load

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 176 · function

```
void gs4::GenePoolImpl::load(Archive & archive)
```

AST · строки 176–199

```
177 Объявляет — SectionLookupTable sections;
178 Объявляет — auto signature = getSignature();
179 Объявляет — auto eof = getEoF();
180 Вызывает archive(signature, version)
181 Если (signature.matches() && version.matches())
182   Вызывает archive(sections)
184   Вызывает archive(terse::proxy(sections.metadata), metadata, terse::proxy(sections.neutralMeshes), neutralMeshes, terse::proxy(sections.blendShapes), blendShapes, terse::proxy(sections.neutralJoints), neutralJoints, terse::proxy(sections.skinWeights), skinWeights, terse::proxy(sections.jointBehavior), jointBehavior, eof)
197   Вызывает assert(eof.matches())
```

<a id="sym-66133"></a>

## gs4::GenePoolImpl::~GenePoolImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolImpl.h, строка 201 · prototype

```
gs4::GenePoolImpl::~GenePoolImpl()
```

Явное объявление · строки 201–201

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66134"></a>

## gs4::__anone7e358920111::compatible

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 13 · function

```
FORCE_INLINE bool gs4::__anone7e358920111::compatible(const Reader * lhs,const Reader * rhs)
```

AST · строки 13–37

```
14 Если ((lhs == nullptr) || (rhs == nullptr))
15   Возвращает false
17 Если ((lhs->getDBName() != rhs->getDBName()) || (lhs->getDBMaxLOD() != rhs->getDBMaxLOD()) || (lhs->getDBComplexity() != rhs->getDBComplexity()))
19   Возвращает false
21 Если (lhs->getMeshCount() != rhs->getMeshCount())
22   Возвращает false
24 Объявляет — std::uint16_t meshCount = lhs->getMeshCount();
25 Если (lhs->getJointCount() != rhs->getJointCount())
26   Возвращает false
28 Цикл — for (std::uint16_t meshIdx = 0u; meshIdx < meshCount; meshIdx++)
29   Если (lhs->getVertexPositionCount(meshIdx) != rhs->getVertexPositionCount(meshIdx))
30     Возвращает false
32   Если (lhs->getBlendShapeTargetCount(meshIdx) != rhs->getBlendShapeTargetCount(meshIdx))
33     Возвращает false
36 Возвращает true
```

<a id="sym-66135"></a>

## gs4::GenePool::~GenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 49 · prototype

```
gs4::GenePool::~GenePool()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66136"></a>

## gs4::GenePool::GenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 50 · prototype

```
gs4::GenePool::GenePool(GenePool && rhs)
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66137"></a>

## gs4::GenePool::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 51 · prototype

```
GenePool & gs4::GenePool::operator =(GenePool && rhs)
```

Явное объявление · строки 51–51

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-66138"></a>

## gs4::GenePoolInterface::~Impl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 52 · prototype

```
gs4::GenePoolInterface::~Impl()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66139"></a>

## gs4::NullGenePoolImpl::~NullGenePoolImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 53 · prototype

```
gs4::NullGenePoolImpl::~NullGenePoolImpl()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66140"></a>

## gs4::GenePool::GenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 55 · function

```
gs4::GenePool::GenePool(const Reader * deltaArchetype,const Reader ** dnas,std::uint16_t dnaCount,GenePoolMask genePoolMask,MemoryResource * memRes)
```

AST · строки 55–61

```
59 Инициализирует — : pImpl{makeScoped<GenePoolInterface>(deltaArchetype, dnas, dnaCount, genePoolMask, memRes)}
60 Пустое тело функции.
```

<a id="sym-66141"></a>

## gs4::GenePool::GenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 63 · function

```
gs4::GenePool::GenePool(BoundedIOStream * stream,GenePoolMask mask,MemoryResource * memRes)
```

AST · строки 63–67

```
63 Инициализирует — : pImpl{makeScoped<GenePoolInterface>(memRes)}
65 Объявляет — FilteredInputArchive archive{stream, mask, memRes};
66 Операция — archive >> *static_cast<GenePoolImpl*>(pImpl.get())
```

<a id="sym-66142"></a>

## gs4::GenePool::dump

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 69 · function

```
void gs4::GenePool::dump(BoundedIOStream * stream,GenePoolMask mask)
```

AST · строки 69–75

```
70 Объявляет — auto genePoolImpl = pImpl.get();
71 Если (!genePoolImpl->getIsNullGenePool())
72   Объявляет — FilteredOutputArchive archive{stream, mask, genePoolImpl->getMemoryResource()};
73   Операция — archive << *static_cast<GenePoolImpl*>(genePoolImpl)
```

<a id="sym-66143"></a>

## gs4::GenePool::getDNACount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 77 · function

```
std::uint16_t gs4::GenePool::getDNACount() const
```

Возвращает результат pImpl->getDNACount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–79

```
78 Возвращает pImpl->getDNACount()
```

<a id="sym-66144"></a>

## gs4::GenePool::getDNAName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 81 · function

```
StringView gs4::GenePool::getDNAName(std::uint16_t dnaIndex) const
```

Возвращает результат pImpl->getDNAName с аргументами dnaIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–83

```
82 Возвращает pImpl->getDNAName(dnaIndex)
```

<a id="sym-66145"></a>

## gs4::GenePool::getDNAGender

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 85 · function

```
dna::Gender gs4::GenePool::getDNAGender(std::uint16_t dnaIndex) const
```

Возвращает результат pImpl->getDNAGender с аргументами dnaIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–87

```
86 Возвращает pImpl->getDNAGender(dnaIndex)
```

<a id="sym-66146"></a>

## gs4::GenePool::getDNAAge

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 89 · function

```
std::uint16_t gs4::GenePool::getDNAAge(std::uint16_t dnaIndex) const
```

Возвращает результат pImpl->getDNAAge с аргументами dnaIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–91

```
90 Возвращает pImpl->getDNAAge(dnaIndex)
```

<a id="sym-66147"></a>

## gs4::GenePool::getMeshCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 93 · function

```
std::uint16_t gs4::GenePool::getMeshCount() const
```

Возвращает результат pImpl->getMeshCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–95

```
94 Возвращает pImpl->getMeshCount()
```

<a id="sym-66148"></a>

## gs4::GenePool::getVertexPositionCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 97 · function

```
std::uint32_t gs4::GenePool::getVertexPositionCount(std::uint16_t meshIndex) const
```

Возвращает результат pImpl->getVertexPositionCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–99

```
98 Возвращает pImpl->getVertexPositionCount(meshIndex)
```

<a id="sym-66149"></a>

## gs4::GenePool::getDNAVertexPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 101 · function

```
Vector3 gs4::GenePool::getDNAVertexPosition(std::uint16_t dnaIndex,std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

Возвращает результат pImpl->getDNAVertexPosition с аргументами dnaIndex, meshIndex, vertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–103

```
102 Возвращает pImpl->getDNAVertexPosition(dnaIndex, meshIndex, vertexIndex)
```

<a id="sym-66150"></a>

## gs4::GenePool::getArchetypeVertexPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 105 · function

```
Vector3 gs4::GenePool::getArchetypeVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

Возвращает результат pImpl->getArchetypeVertexPosition с аргументами meshIndex, vertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–107

```
106 Возвращает pImpl->getArchetypeVertexPosition(meshIndex, vertexIndex)
```

<a id="sym-66151"></a>

## gs4::GenePool::getJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 109 · function

```
std::uint16_t gs4::GenePool::getJointCount() const
```

Возвращает результат pImpl->getJointCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–111

```
110 Возвращает pImpl->getJointCount()
```

<a id="sym-66152"></a>

## gs4::GenePool::getJointName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 113 · function

```
StringView gs4::GenePool::getJointName(std::uint16_t jointIndex) const
```

Возвращает результат pImpl->getJointName с аргументами jointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–115

```
114 Возвращает pImpl->getJointName(jointIndex)
```

<a id="sym-66153"></a>

## gs4::GenePool::getDNANeutralJointWorldTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 117 · function

```
Vector3 gs4::GenePool::getDNANeutralJointWorldTranslation(std::uint16_t dnaIndex,std::uint16_t jointIndex) const
```

Возвращает результат pImpl->getDNANeutralJointWorldTranslation с аргументами dnaIndex, jointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–119

```
118 Возвращает pImpl->getDNANeutralJointWorldTranslation(dnaIndex, jointIndex)
```

<a id="sym-66154"></a>

## gs4::GenePool::getArchetypeNeutralJointWorldTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 121 · function

```
Vector3 gs4::GenePool::getArchetypeNeutralJointWorldTranslation(std::uint16_t jointIndex) const
```

Возвращает результат pImpl->getArchetypeNeutralJointWorldTranslation с аргументами jointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–123

```
122 Возвращает pImpl->getArchetypeNeutralJointWorldTranslation(jointIndex)
```

<a id="sym-66155"></a>

## gs4::GenePool::getDNANeutralJointWorldRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 125 · function

```
Vector3 gs4::GenePool::getDNANeutralJointWorldRotation(std::uint16_t dnaIndex,std::uint16_t jointIndex) const
```

Возвращает результат pImpl->getDNANeutralJointWorldRotation с аргументами dnaIndex, jointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–127

```
126 Возвращает pImpl->getDNANeutralJointWorldRotation(dnaIndex, jointIndex)
```

<a id="sym-66156"></a>

## gs4::GenePool::getArchetypeNeutralJointWorldRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 129 · function

```
Vector3 gs4::GenePool::getArchetypeNeutralJointWorldRotation(std::uint16_t jointIndex) const
```

Возвращает результат pImpl->getArchetypeNeutralJointWorldRotation с аргументами jointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–131

```
130 Возвращает pImpl->getArchetypeNeutralJointWorldRotation(jointIndex)
```

<a id="sym-66157"></a>

## gs4::GenePoolInterface::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 133 · function

```
GenePoolInterface * gs4::GenePoolInterface::create(const Reader * deltaArchetype,const Reader ** dnas,std::uint16_t dnaCount,GenePoolMask genePoolMask,MemoryResource * memRes)
```

AST · строки 133–153

```
138 Вызывает status.reset()
139 Если (dnaCount == 0u)
140   Вызывает status.set(GenePool::DNAsEmpty)
141   Объявляет — PolyAllocator<NullGenePoolImpl> alloc{memRes};
142   Возвращает alloc.newObject(memRes)
144 Цикл — for (std::size_t i = 0; i < dnaCount; i++)
145   Если (!compatible(deltaArchetype, dnas[i]))
146     Вызывает status.set(GenePool::DNAMismatch, i)
147     Объявляет — PolyAllocator<NullGenePoolImpl> alloc{memRes};
148     Возвращает alloc.newObject(memRes)
151 Объявляет — PolyAllocator<GenePoolImpl> alloc{memRes};
152 Возвращает alloc.newObject(deltaArchetype, ConstArrayView<const Reader*>{dnas, dnaCount}, genePoolMask, memRes)
```

<a id="sym-66158"></a>

## gs4::GenePoolInterface::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 155 · function

```
GenePoolInterface * gs4::GenePoolInterface::create(MemoryResource * memRes)
```

AST · строки 155–158

```
156 Объявляет — PolyAllocator<GenePoolImpl> alloc{memRes};
157 Возвращает alloc.newObject(memRes)
```

<a id="sym-66159"></a>

## gs4::GenePoolInterface::destroy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.cpp, строка 160 · function

```
void gs4::GenePoolInterface::destroy(GenePoolInterface * instance)
```

AST · строки 160–163

```
161 Объявляет — PolyAllocator<Impl> alloc{instance->getMemoryResource()};
162 Вызывает alloc.deleteObject(instance)
```

<a id="sym-66160"></a>

## gs4::GenePool::Impl::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 25 · prototype

```
GenePoolInterface * gs4::GenePool::Impl::create(const Reader * deltaArchetype,const Reader ** dnas,std::uint16_t dnaCount,GenePoolMask genePoolMask,MemoryResource * memRes)
```

Реализация для этой записи пока не установлена.

<a id="sym-66161"></a>

## gs4::GenePool::Impl::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 31 · prototype

```
GenePoolInterface * gs4::GenePool::Impl::create(MemoryResource * memRes)
```

Реализация для этой записи пока не установлена.

<a id="sym-66162"></a>

## gs4::GenePool::Impl::destroy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 33 · prototype

```
void gs4::GenePool::Impl::destroy(GenePoolInterface * instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-66163"></a>

## gs4::GenePool::Impl::~Impl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 36 · prototype

```
gs4::GenePool::Impl::~Impl()
```

Реализация для этой записи пока не установлена.

<a id="sym-66164"></a>

## gs4::GenePool::Impl::getDNACount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 38 · prototype

```
std::uint16_t gs4::GenePool::Impl::getDNACount() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66165"></a>

## gs4::GenePool::Impl::getDNAName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 39 · prototype

```
StringView gs4::GenePool::Impl::getDNAName(std::uint16_t dnaIndex) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66166"></a>

## gs4::GenePool::Impl::getDNAGender

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 40 · prototype

```
dna::Gender gs4::GenePool::Impl::getDNAGender(std::uint16_t dnaIndex) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66167"></a>

## gs4::GenePool::Impl::getDNAAge

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 41 · prototype

```
std::uint16_t gs4::GenePool::Impl::getDNAAge(std::uint16_t dnaIndex) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66168"></a>

## gs4::GenePool::Impl::getMeshCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 43 · prototype

```
std::uint16_t gs4::GenePool::Impl::getMeshCount() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66169"></a>

## gs4::GenePool::Impl::getVertexCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 44 · prototype

```
std::uint32_t gs4::GenePool::Impl::getVertexCount(std::uint16_t meshIndex) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66170"></a>

## gs4::GenePool::Impl::getVertexPositionCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 45 · prototype

```
std::uint32_t gs4::GenePool::Impl::getVertexPositionCount(std::uint16_t meshIndex) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66171"></a>

## gs4::GenePool::Impl::getDNAVertexPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 46 · prototype

```
Vector3 gs4::GenePool::Impl::getDNAVertexPosition(std::uint16_t dnaIndex,std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66172"></a>

## gs4::GenePool::Impl::getArchetypeVertexPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 47 · prototype

```
Vector3 gs4::GenePool::Impl::getArchetypeVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66173"></a>

## gs4::GenePool::Impl::getBlendShapeTargetCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 49 · prototype

```
std::uint16_t gs4::GenePool::Impl::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66174"></a>

## gs4::GenePool::Impl::getSkinWeightsCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 51 · prototype

```
std::uint32_t gs4::GenePool::Impl::getSkinWeightsCount(std::uint16_t meshIndex) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66175"></a>

## gs4::GenePool::Impl::getMaximumInfluencesPerVertex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 52 · prototype

```
std::uint16_t gs4::GenePool::Impl::getMaximumInfluencesPerVertex(std::uint16_t meshIdx) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66176"></a>

## gs4::GenePool::Impl::getNeutralJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 54 · prototype

```
std::uint16_t gs4::GenePool::Impl::getNeutralJointCount() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66177"></a>

## gs4::GenePool::Impl::getJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 56 · prototype

```
std::uint16_t gs4::GenePool::Impl::getJointCount() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66178"></a>

## gs4::GenePool::Impl::getJointName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 57 · prototype

```
StringView gs4::GenePool::Impl::getJointName(std::uint16_t jointIndex) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66179"></a>

## gs4::GenePool::Impl::getJointGroupCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 58 · prototype

```
std::uint16_t gs4::GenePool::Impl::getJointGroupCount() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66180"></a>

## gs4::GenePool::Impl::getDNANeutralJointWorldTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 60 · prototype

```
Vector3 gs4::GenePool::Impl::getDNANeutralJointWorldTranslation(std::uint16_t dnaIndex,std::uint16_t jointIndex) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66181"></a>

## gs4::GenePool::Impl::getArchetypeNeutralJointWorldTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 61 · prototype

```
Vector3 gs4::GenePool::Impl::getArchetypeNeutralJointWorldTranslation(std::uint16_t jointIndex) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66182"></a>

## gs4::GenePool::Impl::getDNANeutralJointWorldRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 62 · prototype

```
Vector3 gs4::GenePool::Impl::getDNANeutralJointWorldRotation(std::uint16_t dnaIndex,std::uint16_t jointIndex) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66183"></a>

## gs4::GenePool::Impl::getArchetypeNeutralJointWorldRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 63 · prototype

```
Vector3 gs4::GenePool::Impl::getArchetypeNeutralJointWorldRotation(std::uint16_t jointIndex) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66184"></a>

## gs4::GenePool::Impl::getNeutralMeshes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 65 · prototype

```
ConstArrayView<XYZTiledMatrix<16u>> gs4::GenePool::Impl::getNeutralMeshes() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66185"></a>

## gs4::GenePool::Impl::getBlendShapeTargetDeltas

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 67 · prototype

```
const BlendShapeDeltas<4u> & gs4::GenePool::Impl::getBlendShapeTargetDeltas() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66186"></a>

## gs4::GenePool::Impl::getBlendShapeTargetVertexIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 68 · prototype

```
ConstArrayView<VariableWidthMatrix<std::uint32_t>> gs4::GenePool::Impl::getBlendShapeTargetVertexIndices() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66187"></a>

## gs4::GenePool::Impl::getSkinWeightValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 70 · prototype

```
const VariableWidthMatrix<TiledMatrix2D<16u>> & gs4::GenePool::Impl::getSkinWeightValues() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66188"></a>

## gs4::GenePool::Impl::getSkinWeightJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 71 · prototype

```
ConstArrayView<VariableWidthMatrix<std::uint16_t>> gs4::GenePool::Impl::getSkinWeightJointIndices() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66189"></a>

## gs4::GenePool::Impl::getNeutralJoints

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 73 · prototype

```
const XYZTiledMatrix<16u> & gs4::GenePool::Impl::getNeutralJoints(JointAttribute jointAttribute) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66190"></a>

## gs4::GenePool::Impl::getJointBehaviorInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 75 · prototype

```
const VariableWidthMatrix<std::uint16_t> & gs4::GenePool::Impl::getJointBehaviorInputIndices() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66191"></a>

## gs4::GenePool::Impl::getJointBehaviorOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 76 · prototype

```
const VariableWidthMatrix<std::uint16_t> & gs4::GenePool::Impl::getJointBehaviorOutputIndices() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66192"></a>

## gs4::GenePool::Impl::getJointBehaviorLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 77 · prototype

```
const VariableWidthMatrix<std::uint16_t> & gs4::GenePool::Impl::getJointBehaviorLODs() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66193"></a>

## gs4::GenePool::Impl::getJointBehaviorValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 78 · prototype

```
ConstArrayView<SingleJointBehavior> gs4::GenePool::Impl::getJointBehaviorValues() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66194"></a>

## gs4::GenePool::Impl::getIsNullGenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 80 · function

```
bool gs4::GenePool::Impl::getIsNullGenePool() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–82

```
81 Возвращает false
```

<a id="sym-66195"></a>

## gs4::GenePool::Impl::getMemoryResource

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/GenePoolInterface.h, строка 84 · prototype

```
MemoryResource * gs4::GenePool::Impl::getMemoryResource() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66196"></a>

## gs4::JointBehaviorPool::JointBehaviorPool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/JointBehaviorPool.cpp, строка 29 · function

```
gs4::JointBehaviorPool::JointBehaviorPool(MemoryResource * memRes_)
```

AST · строки 29–35

```
29 Инициализирует — : memRes{memRes_}, jointValues{memRes}, inIndices{memRes}, outIndices{memRes}, LODs{memRes}
34 Пустое тело функции.
```

<a id="sym-66197"></a>

## gs4::JointBehaviorPool::JointBehaviorPool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/JointBehaviorPool.cpp, строка 37 · function

```
gs4::JointBehaviorPool::JointBehaviorPool(const Reader * deltaArchetype,ConstArrayView<const Reader * > dnas,MemoryResource * memRes_)
```

AST · строки 37–86

```
37 Инициализирует — : memRes{memRes_}, jointValues{memRes}, inIndices{memRes}, outIndices{memRes}, LODs{memRes}
44 Объявляет — const std::size_t jointGroupCount = deltaArchetype->getJointGroupCount();
45 Если (jointGroupCount == 0)
46   Завершает вызов без значения
48 Вызывает LODs.reserve(jointGroupCount, jointGroupCount * deltaArchetype->getDBMaxLOD())
49 Объявляет — const auto rawControlCount = static_cast<std::size_t>(deltaArchetype->getRawControlCount());
50 Объявляет — const auto psdCount = static_cast<std::size_t>(deltaArchetype->getPSDCount());
51 Вызывает inIndices.reserve(jointGroupCount, rawControlCount + psdCount)
52 Объявляет — const std::size_t jointCount = deltaArchetype->getJointCount();
53 Объявляет — const std::size_t maxOutputCount = jointCount * 9ul;
54 Вызывает outIndices.reserve(jointGroupCount, maxOutputCount)
55 Вызывает jointValues.resize(jointCount)
57 Объявляет — Vector<std::uint16_t> outputIndicesHolder{maxOutputCount, {}, memRes};
59 Цикл — for (std::uint16_t jntGroupIdx = 0; jntGroupIdx < jointGroupCount; jntGroupIdx++)
60   Вызывает inIndices.appendRow(deltaArchetype->getJointGroupInputIndices(jntGroupIdx))
61   Вызывает LODs.appendRow(deltaArchetype->getJointGroupLODs(jntGroupIdx).size())
62   Объявляет — JointGroupOutputIndicesMerger merger{deltaArchetype->getJointGroupJointIndices(jntGroupIdx), memRes};
63   Перебор — for (auto dna : dnas)
64     Вызывает merger.add(dna->getJointGroupOutputIndices(jntGroupIdx), dna->getJointGroupLODs(jntGroupIdx))
66   Вызывает merger.add(deltaArchetype->getJointGroupOutputIndices(jntGroupIdx), deltaArchetype->getJointGroupLODs(jntGroupIdx))
67   Вызывает merger.merge(outputIndicesHolder.begin(), LODs[jntGroupIdx].end())
68   Вызывает outIndices.appendRow({outputIndicesHolder.data(), LODs[jntGroupIdx][0u]})
70   Перебор — for (auto outIdx : outIndices[jntGroupIdx])
71     Объявляет — auto archValues = getJointValuesForOutputIndex(deltaArchetype, jntGroupIdx, outIdx);
72     Объявляет — Vector<ConstArrayView<float>> dnaBlock{dnas.size(), {}, memRes};
73     Вызывает std::transform(dnas.begin(), dnas.end(), dnaBlock.begin(), [jntGroupIdx, outIdx](const Reader* dna) { return getJointValuesForOutputIndex(dna, jntGroupIdx, outIdx); })
76     Объявляет — auto inputCount = static_cast<std::uint16_t>(inIndices[jntGroupIdx].size());
77     Объявляет — auto outPos = static_cast<std::uint8_t>(outIdx % 9);
78     Объявляет — auto jointIndex = static_cast<std::uint16_t>(outIdx / 9);
79     Вызывает jointValues[jointIndex].setValues(inputCount, outPos, archValues, {dnaBlock.data(), dnaBlock.size()})
83 Вызывает LODs.shrinkToFit()
84 Вызывает inIndices.shrinkToFit()
85 Вызывает outIndices.shrinkToFit()
```

<a id="sym-66198"></a>

## gs4::JointBehaviorPool::JointBehaviorPool::__anon5d0b86360102

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/JointBehaviorPool.cpp, строка 73 · function

```
gs4::JointBehaviorPool::JointBehaviorPool::__anon5d0b86360102(const Reader* dna)
```

Лямбда AST · строки 73–75

```
73 Захват лямбды — [jntGroupIdx, outIdx]
74 Возвращает getJointValuesForOutputIndex(dna, jntGroupIdx, outIdx)
```

<a id="sym-66199"></a>

## gs4::JointBehaviorPool::getJointValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/JointBehaviorPool.cpp, строка 88 · function

```
ConstArrayView<SingleJointBehavior> gs4::JointBehaviorPool::getJointValues() const
```

AST · строки 88–90

```
89 Возвращает {jointValues.data(), jointValues.size()}
```

<a id="sym-66200"></a>

## gs4::JointBehaviorPool::getInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/JointBehaviorPool.cpp, строка 92 · function

```
const VariableWidthMatrix<std::uint16_t> & gs4::JointBehaviorPool::getInputIndices() const
```

Границы Ctags · строки 92–94

```
93 Возвращает inIndices
```

<a id="sym-66201"></a>

## gs4::JointBehaviorPool::getOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/JointBehaviorPool.cpp, строка 96 · function

```
const VariableWidthMatrix<std::uint16_t> & gs4::JointBehaviorPool::getOutputIndices() const
```

Границы Ctags · строки 96–98

```
97 Возвращает outIndices
```

<a id="sym-66202"></a>

## gs4::JointBehaviorPool::getLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/JointBehaviorPool.cpp, строка 100 · function

```
const VariableWidthMatrix<std::uint16_t> & gs4::JointBehaviorPool::getLODs() const
```

Границы Ctags · строки 100–102

```
101 Возвращает LODs
```

<a id="sym-66203"></a>

## gs4::JointBehaviorPool::getJointGroupCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/JointBehaviorPool.cpp, строка 104 · function

```
std::uint16_t gs4::JointBehaviorPool::getJointGroupCount() const
```

AST · строки 104–106

```
105 Возвращает static_cast<std::uint16_t>(inIndices.rowCount())
```

<a id="sym-66204"></a>

## gs4::JointBehaviorPool::JointBehaviorPool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/JointBehaviorPool.h, строка 27 · prototype

```
gs4::JointBehaviorPool::JointBehaviorPool(MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0067.md#sym-66196)

<a id="sym-66205"></a>

## gs4::JointBehaviorPool::JointBehaviorPool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/JointBehaviorPool.h, строка 28 · prototype

```
gs4::JointBehaviorPool::JointBehaviorPool(const Reader * deltaArchetype,ConstArrayView<const Reader * > dnas,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0067.md#sym-66197)

<a id="sym-66206"></a>

## gs4::JointBehaviorPool::getInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/JointBehaviorPool.h, строка 30 · prototype

```
const VariableWidthMatrix<std::uint16_t> & gs4::JointBehaviorPool::getInputIndices() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66200)

<a id="sym-66207"></a>

## gs4::JointBehaviorPool::getOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/JointBehaviorPool.h, строка 31 · prototype

```
const VariableWidthMatrix<std::uint16_t> & gs4::JointBehaviorPool::getOutputIndices() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66201)

<a id="sym-66208"></a>

## gs4::JointBehaviorPool::getLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/JointBehaviorPool.h, строка 32 · prototype

```
const VariableWidthMatrix<std::uint16_t> & gs4::JointBehaviorPool::getLODs() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66202)

<a id="sym-66209"></a>

## gs4::JointBehaviorPool::getJointValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/JointBehaviorPool.h, строка 33 · prototype

```
ConstArrayView<SingleJointBehavior> gs4::JointBehaviorPool::getJointValues() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66199)

<a id="sym-66210"></a>

## gs4::JointBehaviorPool::getJointGroupCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/JointBehaviorPool.h, строка 34 · prototype

```
std::uint16_t gs4::JointBehaviorPool::getJointGroupCount() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66203)

<a id="sym-66211"></a>

## gs4::JointBehaviorPool::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/JointBehaviorPool.h, строка 37 · function

```
void gs4::JointBehaviorPool::serialize(Archive & archive)
```

Передаёт управление archive с аргументами jointValues, inIndices, outIndices, LODs. Сам вызов записан как отдельная инструкция.

AST · строки 37–39

```
38 Вызывает archive(jointValues, inIndices, outIndices, LODs)
```

<a id="sym-66212"></a>

## gs4::NeutralJointPool::NeutralJointPool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.cpp, строка 13 · function

```
gs4::NeutralJointPool::NeutralJointPool(MemoryResource * memRes)
```

AST · строки 13–17

```
13 Инициализирует — : dnaTranslations{memRes}, dnaRotations{memRes}, archJoints{memRes}
16 Пустое тело функции.
```

<a id="sym-66213"></a>

## gs4::NeutralJointPool::NeutralJointPool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.cpp, строка 19 · function

```
gs4::NeutralJointPool::NeutralJointPool(const Reader * deltaArchetype,ConstArrayView<const Reader * > dnas,MemoryResource * memRes)
```

AST · строки 19–72

```
19 Инициализирует — : dnaTranslations{memRes}, dnaRotations{memRes}, archJoints{deltaArchetype, memRes}
23 Объявляет — const std::size_t dnaCount = dnas.size();
24 Объявляет — const auto jointCount = static_cast<std::uint16_t>(archJoints.translations.size());
25 Объявляет — static constexpr std::uint16_t blockSize = XYZTiledMatrix<16u>::value_type::size();
26 Объявляет — const auto endIdx = static_cast<std::uint16_t>(jointCount / blockSize);
27 Объявляет — const auto remainder = static_cast<std::uint16_t>(jointCount % blockSize);
28 Объявляет — const auto blockCount = static_cast<std::uint16_t>(endIdx + (1u && remainder));
30 Записывает в dnaTranslations значение XYZTiledMatrix<16u>{blockCount, dnaCount, memRes}
31 Записывает в dnaRotations значение XYZTiledMatrix<16u>{blockCount, dnaCount, memRes}
32 Если (jointCount == 0)
33   Завершает вызов без значения
36 Объявляет — auto getJointParentIndex = std::bind(&dna::DefinitionReader::getJointParentIndex, deltaArchetype, std::placeholders::_1);
38 Вызывает toWorldSpace(getJointParentIndex, archJoints)
39 Цикл — for (std::size_t dnaIdx = 0; dnaIdx < dnaCount; dnaIdx++)
40   Объявляет — RawNeutralJoints dnaJoints{dnas[dnaIdx], memRes};
41   Вызывает toWorldSpace(getJointParentIndex, dnaJoints)
43   Объявляет — const auto setValues = [](const RawVector3Vector& dnaJoints_, const RawVector3Vector& archJoints_, XYZBlock<16>& dest, std::uint16_t jntIdx) { const auto offset = static_cast<std::uint16_t>(jntIdx % blockSize); dest.Xs[offset] = dnaJoints_.xs[jntIdx] - archJoints_.xs[jntIdx]; dest.Ys[offset] = dnaJoints_.ys[jntIdx] - archJoints_.ys[jntIdx]; dest.Zs[offset] = dnaJoints_.zs[jntIdx] - archJoints_.zs[jntIdx]; };
53   Цикл — for (std::uint16_t blockIdx = 0u; blockIdx < endIdx; blockIdx++)
54     Объявляет — auto& destTranslation = dnaTranslations[blockIdx][dnaIdx];
55     Объявляет — auto& destRotation = dnaRotations[blockIdx][dnaIdx];
56     Объявляет — const auto startIdx = static_cast<std::uint16_t>(blockIdx * blockSize);
57     Цикл — for (std::uint16_t offset = 0; offset < blockSize; offset++)
58       Объявляет — const auto jntIdx = static_cast<std::uint16_t>(startIdx + offset);
59       Вызывает setValues(dnaJoints.translations, archJoints.translations, destTranslation, jntIdx)
60       Вызывает setValues(dnaJoints.rotations, archJoints.rotations, destRotation, jntIdx)
63   Объявляет — const auto lastBlockIndex = blockCount - 1u;
64   Объявляет — auto& destTranslation = dnaTranslations[lastBlockIndex][dnaIdx];
65   Объявляет — auto& destRotation = dnaRotations[lastBlockIndex][dnaIdx];
66   Объявляет — const auto jointStartIndex = static_cast<std::uint16_t>(endIdx * blockSize);
67   Цикл — for (auto jntIdx = jointStartIndex; jntIdx < jointCount; jntIdx++)
68     Вызывает setValues(dnaJoints.translations, archJoints.translations, destTranslation, jntIdx)
69     Вызывает setValues(dnaJoints.rotations, archJoints.rotations, destRotation, jntIdx)
```

<a id="sym-66214"></a>

## gs4::NeutralJointPool::NeutralJointPool::__anon8bb79bc10102

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.cpp, строка 46 · function

```
gs4::NeutralJointPool::NeutralJointPool::__anon8bb79bc10102(const RawVector3Vector& dnaJoints_, const RawVector3Vector& archJoints_, XYZBlock<16>& dest, std::uint16_t jntIdx)
```

Лямбда AST · строки 46–51

```
43 Захват лямбды — []
47 Объявляет — const auto offset = static_cast<std::uint16_t>(jntIdx % blockSize);
48 Записывает в dest.Xs[offset] значение dnaJoints_.xs[jntIdx] - archJoints_.xs[jntIdx]
49 Записывает в dest.Ys[offset] значение dnaJoints_.ys[jntIdx] - archJoints_.ys[jntIdx]
50 Записывает в dest.Zs[offset] значение dnaJoints_.zs[jntIdx] - archJoints_.zs[jntIdx]
```

<a id="sym-66215"></a>

## gs4::NeutralJointPool::getDNAData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.cpp, строка 75 · function

```
const XYZTiledMatrix<16u> & gs4::NeutralJointPool::getDNAData() const
```

Границы Ctags · строки 75–77

```
76 Возвращает dnaTranslations
```

<a id="sym-66216"></a>

## gs4::NeutralJointPool::getDNAData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.cpp, строка 80 · function

```
const XYZTiledMatrix<16u> & gs4::NeutralJointPool::getDNAData() const
```

Границы Ctags · строки 80–82

```
81 Возвращает dnaRotations
```

<a id="sym-66217"></a>

## gs4::NeutralJointPool::getJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.cpp, строка 84 · function

```
std::uint16_t gs4::NeutralJointPool::getJointCount() const
```

AST · строки 84–86

```
85 Возвращает static_cast<std::uint16_t>(archJoints.translations.size())
```

<a id="sym-66218"></a>

## gs4::NeutralJointPool::getDNANeutralJointWorldTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.cpp, строка 88 · function

```
Vector3 gs4::NeutralJointPool::getDNANeutralJointWorldTranslation(std::uint16_t dnaIndex,std::uint16_t jointIndex) const
```

AST · строки 88–107

```
89 Если (jointIndex >= archJoints.translations.size())
90   Возвращает {}
92 Объявляет — const constexpr auto blockSize = XYZTiledMatrix<16u>::value_type::size();
93 Объявляет — const auto bucketIndex = static_cast<std::size_t>(jointIndex / blockSize);
94 Объявляет — auto bucket = dnaTranslations[bucketIndex];
95 Если (dnaIndex >= bucket.size())
96   Возвращает {}
98 Объявляет — Vector3 jointTranslation{archJoints.translations.xs[jointIndex], archJoints.translations.ys[jointIndex], archJoints.translations.zs[jointIndex]};
101 Объявляет — const auto& dnaBlock = bucket[dnaIndex];
102 Объявляет — const auto offset = static_cast<std::uint32_t>(jointIndex % blockSize);
103 Обновляет jointTranslation.x операцией += с dnaBlock.Xs[offset]
104 Обновляет jointTranslation.y операцией += с dnaBlock.Ys[offset]
105 Обновляет jointTranslation.z операцией += с dnaBlock.Zs[offset]
106 Возвращает jointTranslation
```

<a id="sym-66219"></a>

## gs4::NeutralJointPool::getArchetypeNeutralJointWorldTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.cpp, строка 109 · function

```
Vector3 gs4::NeutralJointPool::getArchetypeNeutralJointWorldTranslation(std::uint16_t jointIndex) const
```

AST · строки 109–116

```
110 Если (jointIndex >= archJoints.translations.size())
111   Возвращает {}
113 Возвращает {archJoints.translations.xs[jointIndex], archJoints.translations.ys[jointIndex], archJoints.translations.zs[jointIndex]}
```

<a id="sym-66220"></a>

## gs4::NeutralJointPool::getDNANeutralJointWorldRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.cpp, строка 118 · function

```
Vector3 gs4::NeutralJointPool::getDNANeutralJointWorldRotation(std::uint16_t dnaIndex,std::uint16_t jointIndex) const
```

AST · строки 118–137

```
119 Если (jointIndex >= archJoints.rotations.size())
120   Возвращает {}
122 Объявляет — const constexpr auto blockSize = XYZTiledMatrix<16u>::value_type::size();
123 Объявляет — const auto bucketIndex = static_cast<std::size_t>(jointIndex / blockSize);
124 Объявляет — auto bucket = dnaRotations[bucketIndex];
125 Если (dnaIndex >= bucket.size())
126   Возвращает {}
128 Объявляет — Vector3 jointRotation{archJoints.rotations.xs[jointIndex], archJoints.rotations.ys[jointIndex], archJoints.rotations.zs[jointIndex]};
131 Объявляет — const auto& dnaBlock = bucket[dnaIndex];
132 Объявляет — const auto offset = static_cast<std::size_t>(jointIndex % blockSize);
133 Обновляет jointRotation.x операцией += с dnaBlock.Xs[offset]
134 Обновляет jointRotation.y операцией += с dnaBlock.Ys[offset]
135 Обновляет jointRotation.z операцией += с dnaBlock.Zs[offset]
136 Возвращает jointRotation
```

<a id="sym-66221"></a>

## gs4::NeutralJointPool::getArchetypeNeutralJointWorldRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.cpp, строка 139 · function

```
Vector3 gs4::NeutralJointPool::getArchetypeNeutralJointWorldRotation(std::uint16_t jointIndex) const
```

AST · строки 139–144

```
140 Если (jointIndex >= archJoints.rotations.size())
141   Возвращает {}
143 Возвращает {archJoints.rotations.xs[jointIndex], archJoints.rotations.ys[jointIndex], archJoints.rotations.zs[jointIndex]}
```

<a id="sym-66222"></a>

## tdm::load

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.h, строка 15 · function

```
void tdm::load(Archive & archive,tdm::coord_sys & value)
```

AST · строки 15–29

```
16 Объявляет — std::uint32_t tmp = {};
18 Вызывает archive.label("x")
19 Вызывает archive(tmp)
20 Записывает в value.x значение static_cast<tdm::axis_dir>(tmp)
22 Вызывает archive.label("y")
23 Вызывает archive(tmp)
24 Записывает в value.y значение static_cast<tdm::axis_dir>(tmp)
26 Вызывает archive.label("z")
27 Вызывает archive(tmp)
28 Записывает в value.z значение static_cast<tdm::axis_dir>(tmp)
```

<a id="sym-66223"></a>

## tdm::save

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.h, строка 32 · function

```
void tdm::save(Archive & archive,tdm::coord_sys & value)
```

AST · строки 32–41

```
33 Вызывает archive.label("x")
34 Вызывает archive(static_cast<std::uint32_t>(value.x))
36 Вызывает archive.label("y")
37 Вызывает archive(static_cast<std::uint32_t>(value.y))
39 Вызывает archive.label("z")
40 Вызывает archive(static_cast<std::uint32_t>(value.z))
```

<a id="sym-66224"></a>

## tdm::load

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.h, строка 49 · function

```
void tdm::load(Archive & archive,tdm::rot_seq & value)
```

AST · строки 49–54

```
50 Вызывает archive.label("value")
51 Объявляет — std::uint32_t tmp = {};
52 Вызывает archive(tmp)
53 Записывает в value значение static_cast<tdm::rot_seq>(tmp)
```

<a id="sym-66225"></a>

## tdm::save

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.h, строка 57 · function

```
void tdm::save(Archive & archive,tdm::rot_seq & value)
```

AST · строки 57–60

```
58 Вызывает archive.label("value")
59 Вызывает archive(static_cast<std::uint32_t>(value))
```

<a id="sym-66226"></a>

## tdm::load

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.h, строка 68 · function

```
void tdm::load(Archive & archive,tdm::rot_sign & value)
```

AST · строки 68–82

```
69 Объявляет — std::uint32_t tmp = {};
71 Вызывает archive.label("x")
72 Вызывает archive(tmp)
73 Записывает в value.x значение static_cast<tdm::rot_dir>(tmp)
75 Вызывает archive.label("y")
76 Вызывает archive(tmp)
77 Записывает в value.y значение static_cast<tdm::rot_dir>(tmp)
79 Вызывает archive.label("z")
80 Вызывает archive(tmp)
81 Записывает в value.z значение static_cast<tdm::rot_dir>(tmp)
```

<a id="sym-66227"></a>

## tdm::save

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.h, строка 85 · function

```
void tdm::save(Archive & archive,tdm::rot_sign & value)
```

AST · строки 85–94

```
86 Вызывает archive.label("x")
87 Вызывает archive(static_cast<std::uint32_t>(value.x))
89 Вызывает archive.label("y")
90 Вызывает archive(static_cast<std::uint32_t>(value.y))
92 Вызывает archive.label("z")
93 Вызывает archive(static_cast<std::uint32_t>(value.z))
```

<a id="sym-66228"></a>

## gs4::NeutralJointPool::NeutralJointPool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.h, строка 103 · prototype

```
gs4::NeutralJointPool::NeutralJointPool(MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0067.md#sym-66212)

<a id="sym-66229"></a>

## gs4::NeutralJointPool::NeutralJointPool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.h, строка 104 · prototype

```
gs4::NeutralJointPool::NeutralJointPool(const Reader * deltaArchetype,ConstArrayView<const Reader * > dnas,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0067.md#sym-66213)

<a id="sym-66230"></a>

## gs4::NeutralJointPool::getDNAData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.h, строка 106 · prototype

```
const XYZTiledMatrix<16u> & gs4::NeutralJointPool::getDNAData() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0067.md#sym-66215) · [вариант 2](symbols-0067.md#sym-66216)

<a id="sym-66231"></a>

## gs4::NeutralJointPool::getJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.h, строка 108 · prototype

```
std::uint16_t gs4::NeutralJointPool::getJointCount() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66217)

<a id="sym-66232"></a>

## gs4::NeutralJointPool::getDNANeutralJointWorldTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.h, строка 110 · prototype

```
Vector3 gs4::NeutralJointPool::getDNANeutralJointWorldTranslation(std::uint16_t dnaIndex,std::uint16_t jointIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66218)

<a id="sym-66233"></a>

## gs4::NeutralJointPool::getArchetypeNeutralJointWorldTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.h, строка 111 · prototype

```
Vector3 gs4::NeutralJointPool::getArchetypeNeutralJointWorldTranslation(std::uint16_t jointIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66219)

<a id="sym-66234"></a>

## gs4::NeutralJointPool::getDNANeutralJointWorldRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.h, строка 112 · prototype

```
Vector3 gs4::NeutralJointPool::getDNANeutralJointWorldRotation(std::uint16_t dnaIndex,std::uint16_t jointIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66220)

<a id="sym-66235"></a>

## gs4::NeutralJointPool::getArchetypeNeutralJointWorldRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.h, строка 113 · prototype

```
Vector3 gs4::NeutralJointPool::getArchetypeNeutralJointWorldRotation(std::uint16_t jointIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66221)

<a id="sym-66236"></a>

## gs4::NeutralJointPool::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.h, строка 116 · function

```
void gs4::NeutralJointPool::serialize(Archive & archive)
```

Передаёт управление archive с аргументами dnaTranslations, dnaRotations, archJoints. Сам вызов записан как отдельная инструкция.

AST · строки 116–118

```
117 Вызывает archive(dnaTranslations, dnaRotations, archJoints)
```

<a id="sym-66237"></a>

## gs4::NeutralJointPool::getDNAData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.h, строка 127 · prototype

```
const XYZTiledMatrix<16u> & gs4::NeutralJointPool::getDNAData() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0067.md#sym-66215) · [вариант 2](symbols-0067.md#sym-66216)

<a id="sym-66238"></a>

## gs4::NeutralJointPool::getDNAData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralJointPool.h, строка 130 · prototype

```
const XYZTiledMatrix<16u> & gs4::NeutralJointPool::getDNAData() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0067.md#sym-66215) · [вариант 2](symbols-0067.md#sym-66216)

<a id="sym-66239"></a>

## gs4::NeutralMeshPool::NeutralMeshPool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralMeshPool.cpp, строка 13 · function

```
gs4::NeutralMeshPool::NeutralMeshPool(MemoryResource * memRes)
```

AST · строки 13–16

```
13 Инициализирует — : dnas{memRes}, arch{memRes}
15 Пустое тело функции.
```

<a id="sym-66240"></a>

## gs4::NeutralMeshPool::NeutralMeshPool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralMeshPool.cpp, строка 18 · function

```
gs4::NeutralMeshPool::NeutralMeshPool(const Reader * deltaArchetype,ConstArrayView<const Reader * > dnaReaders,MemoryResource * memRes)
```

AST · строки 18–64

```
18 Инициализирует — : dnas{memRes}, arch{memRes}
21 Объявляет — const constexpr auto blockSize = XYZTiledMatrix<16u>::value_type::size();
22 Объявляет — std::size_t dnaCount = dnaReaders.size();
24 Объявляет — std::uint16_t meshCount = deltaArchetype->getMeshCount();
25 Вызывает dnas.reserve(meshCount)
26 Вызывает arch.reserve(meshCount)
28 Цикл — for (std::uint16_t meshIdx = 0u; meshIdx < meshCount; meshIdx++)
29   Объявляет — std::uint32_t vertexCount = deltaArchetype->getVertexPositionCount(meshIdx);
30   Объявляет — const auto endIdx = vertexCount / blockSize;
31   Объявляет — const auto remainder = vertexCount % blockSize;
32   Объявляет — const auto blockCount = endIdx + (1u && remainder);
33   Вызывает dnas.emplace_back(blockCount, dnaCount)
34   Вызывает arch.emplace_back(deltaArchetype->getVertexPositionXs(meshIdx), deltaArchetype->getVertexPositionYs(meshIdx), deltaArchetype->getVertexPositionZs(meshIdx), memRes)
38   Если (blockCount == 0)
39     Переходит к следующей итерации — continue;
42   Цикл — for (std::size_t dnaIdx = 0; dnaIdx < dnaCount; dnaIdx++)
43     Объявляет — ConstVec3VectorView dnaMeshView{dnaReaders[dnaIdx]->getVertexPositionXs(meshIdx), dnaReaders[dnaIdx]->getVertexPositionYs(meshIdx), dnaReaders[dnaIdx]->getVertexPositionZs(meshIdx)};
47     Цикл — for (std::uint32_t blockIdx = 0u; blockIdx < endIdx; ++blockIdx)
48       Цикл — for (std::uint32_t i = 0; i < blockSize; i++)
49         Объявляет — const std::uint32_t vtxIdx = blockIdx * blockSize + i;
50         Записывает в dnas[meshIdx][blockIdx][dnaIdx].Xs[i] значение dnaMeshView.Xs[vtxIdx] - arch[meshIdx].xs[vtxIdx]
51         Записывает в dnas[meshIdx][blockIdx][dnaIdx].Ys[i] значение dnaMeshView.Ys[vtxIdx] - arch[meshIdx].ys[vtxIdx]
52         Записывает в dnas[meshIdx][blockIdx][dnaIdx].Zs[i] значение dnaMeshView.Zs[vtxIdx] - arch[meshIdx].zs[vtxIdx]
56     Цикл — for (std::uint32_t i = 0u; i < remainder; i++)
57       Объявляет — const std::uint32_t vtxIdx = endIdx * blockSize + i;
58       Записывает в dnas[meshIdx][blockCount - 1u][dnaIdx].Xs[i] значение dnaMeshView.Xs[vtxIdx] - arch[meshIdx].xs[vtxIdx]
59       Записывает в dnas[meshIdx][blockCount - 1u][dnaIdx].Ys[i] значение dnaMeshView.Ys[vtxIdx] - arch[meshIdx].ys[vtxIdx]
60       Записывает в dnas[meshIdx][blockCount - 1u][dnaIdx].Zs[i] значение dnaMeshView.Zs[vtxIdx] - arch[meshIdx].zs[vtxIdx]
```

<a id="sym-66241"></a>

## gs4::NeutralMeshPool::getData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralMeshPool.cpp, строка 66 · function

```
ConstArrayView<XYZTiledMatrix<16u>> gs4::NeutralMeshPool::getData() const
```

AST · строки 66–68

```
67 Возвращает {dnas.data(), dnas.size()}
```

<a id="sym-66242"></a>

## gs4::NeutralMeshPool::getDNAVertexPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralMeshPool.cpp, строка 70 · function

```
Vec3 gs4::NeutralMeshPool::getDNAVertexPosition(std::uint16_t dnaIndex,std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 70–85

```
71 Если ((meshIndex >= arch.size()) || (vertexIndex >= arch[meshIndex].size()))
72   Возвращает {}
74 Если ((meshIndex >= dnas.size()) || (dnas[meshIndex].size() == 0u) || (dnaIndex >= dnas[meshIndex][0].size()))
75   Возвращает {}
77 Объявляет — Vec3 vertex{arch[meshIndex].xs[vertexIndex], arch[meshIndex].ys[vertexIndex], arch[meshIndex].zs[vertexIndex]};
78 Объявляет — const constexpr auto blockSize = XYZTiledMatrix<16u>::value_type::size();
79 Объявляет — const auto& block = dnas[meshIndex][vertexIndex / blockSize][dnaIndex];
80 Объявляет — const std::uint32_t offset = vertexIndex % blockSize;
81 Обновляет vertex.x операцией += с block.Xs[offset]
82 Обновляет vertex.y операцией += с block.Ys[offset]
83 Обновляет vertex.z операцией += с block.Zs[offset]
84 Возвращает vertex
```

<a id="sym-66243"></a>

## gs4::NeutralMeshPool::getArchetypeVertexPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralMeshPool.cpp, строка 87 · function

```
Vec3 gs4::NeutralMeshPool::getArchetypeVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 87–92

```
88 Если ((meshIndex >= arch.size()) || (vertexIndex >= arch[meshIndex].size()))
89   Возвращает {}
91 Возвращает {arch[meshIndex].xs[vertexIndex], arch[meshIndex].ys[vertexIndex], arch[meshIndex].zs[vertexIndex]}
```

<a id="sym-66244"></a>

## gs4::NeutralMeshPool::getVertexCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralMeshPool.cpp, строка 94 · function

```
std::uint32_t gs4::NeutralMeshPool::getVertexCount(std::uint16_t meshIndex) const
```

AST · строки 94–99

```
95 Если (meshIndex >= arch.size())
96   Возвращает 0u
98 Возвращает static_cast<std::uint32_t>(arch[meshIndex].size())
```

<a id="sym-66245"></a>

## gs4::NeutralMeshPool::NeutralMeshPool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralMeshPool.h, строка 16 · prototype

```
gs4::NeutralMeshPool::NeutralMeshPool(MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0067.md#sym-66239)

<a id="sym-66246"></a>

## gs4::NeutralMeshPool::NeutralMeshPool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralMeshPool.h, строка 17 · prototype

```
gs4::NeutralMeshPool::NeutralMeshPool(const Reader * deltaArchetype,ConstArrayView<const Reader * > dnaReaders,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0067.md#sym-66240)

<a id="sym-66247"></a>

## gs4::NeutralMeshPool::getData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralMeshPool.h, строка 18 · prototype

```
ConstArrayView<XYZTiledMatrix<16u>> gs4::NeutralMeshPool::getData() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66241)

<a id="sym-66248"></a>

## gs4::NeutralMeshPool::getDNAVertexPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralMeshPool.h, строка 19 · prototype

```
Vec3 gs4::NeutralMeshPool::getDNAVertexPosition(std::uint16_t dnaIndex,std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66242)

<a id="sym-66249"></a>

## gs4::NeutralMeshPool::getArchetypeVertexPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralMeshPool.h, строка 20 · prototype

```
Vec3 gs4::NeutralMeshPool::getArchetypeVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66243)

<a id="sym-66250"></a>

## gs4::NeutralMeshPool::getVertexCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralMeshPool.h, строка 21 · prototype

```
std::uint32_t gs4::NeutralMeshPool::getVertexCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66244)

<a id="sym-66251"></a>

## gs4::NeutralMeshPool::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NeutralMeshPool.h, строка 24 · function

```
void gs4::NeutralMeshPool::serialize(Archive & archive)
```

Передаёт управление archive с аргументами dnas, arch. Сам вызов записан как отдельная инструкция.

AST · строки 24–26

```
25 Вызывает archive(dnas, arch)
```

<a id="sym-66252"></a>

## gs4::NullGenePoolImpl::NullGenePoolImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 15 · function

```
gs4::NullGenePoolImpl::NullGenePoolImpl(MemoryResource * memRes_)
```

AST · строки 15–21

```
15 Инициализирует — : memRes{memRes_}, emptyXYZTiledMatrix{memRes}, emptyVariableWidth16iMatrix{memRes}, emptyVariableTiledMatrix2DMatrix{memRes}, blendShapeDeltas{memRes_}
20 Пустое тело функции.
```

<a id="sym-66253"></a>

## gs4::NullGenePoolImpl::~NullGenePoolImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 23 · prototype

```
gs4::NullGenePoolImpl::~NullGenePoolImpl()
```

[Разбор связанной реализации](symbols-0067.md#sym-66139)

<a id="sym-66254"></a>

## gs4::NullGenePoolImpl::getDNACount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 25 · function

```
std::uint16_t gs4::NullGenePoolImpl::getDNACount() const
```

AST · строки 25–27

```
26 Возвращает 0u
```

<a id="sym-66255"></a>

## gs4::NullGenePoolImpl::getDNAName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 29 · function

```
StringView gs4::NullGenePoolImpl::getDNAName(std::uint16_t) const
```

AST · строки 29–31

```
30 Возвращает {}
```

<a id="sym-66256"></a>

## gs4::NullGenePoolImpl::getDNAGender

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 33 · function

```
dna::Gender gs4::NullGenePoolImpl::getDNAGender(std::uint16_t) const
```

AST · строки 33–35

```
34 Возвращает dna::Gender::other
```

<a id="sym-66257"></a>

## gs4::NullGenePoolImpl::getDNAAge

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 37 · function

```
std::uint16_t gs4::NullGenePoolImpl::getDNAAge(std::uint16_t) const
```

AST · строки 37–39

```
38 Возвращает 0u
```

<a id="sym-66258"></a>

## gs4::NullGenePoolImpl::getMeshCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 41 · function

```
std::uint16_t gs4::NullGenePoolImpl::getMeshCount() const
```

AST · строки 41–43

```
42 Возвращает 0u
```

<a id="sym-66259"></a>

## gs4::NullGenePoolImpl::getVertexCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 45 · function

```
std::uint32_t gs4::NullGenePoolImpl::getVertexCount(std::uint16_t) const
```

AST · строки 45–47

```
46 Возвращает 0u
```

<a id="sym-66260"></a>

## gs4::NullGenePoolImpl::getVertexPositionCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 49 · function

```
std::uint32_t gs4::NullGenePoolImpl::getVertexPositionCount(std::uint16_t) const
```

AST · строки 49–51

```
50 Возвращает 0u
```

<a id="sym-66261"></a>

## gs4::NullGenePoolImpl::getDNAVertexPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 53 · function

```
Vector3 gs4::NullGenePoolImpl::getDNAVertexPosition(std::uint16_t,std::uint16_t,std::uint32_t) const
```

AST · строки 53–55

```
54 Возвращает {}
```

<a id="sym-66262"></a>

## gs4::NullGenePoolImpl::getArchetypeVertexPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 57 · function

```
Vector3 gs4::NullGenePoolImpl::getArchetypeVertexPosition(std::uint16_t,std::uint32_t) const
```

AST · строки 57–59

```
58 Возвращает {}
```

<a id="sym-66263"></a>

## gs4::NullGenePoolImpl::getBlendShapeTargetCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 61 · function

```
std::uint16_t gs4::NullGenePoolImpl::getBlendShapeTargetCount(std::uint16_t) const
```

AST · строки 61–63

```
62 Возвращает 0u
```

<a id="sym-66264"></a>

## gs4::NullGenePoolImpl::getSkinWeightsCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 65 · function

```
std::uint32_t gs4::NullGenePoolImpl::getSkinWeightsCount(std::uint16_t) const
```

AST · строки 65–67

```
66 Возвращает 0u
```

<a id="sym-66265"></a>

## gs4::NullGenePoolImpl::getMaximumInfluencesPerVertex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 69 · function

```
std::uint16_t gs4::NullGenePoolImpl::getMaximumInfluencesPerVertex(std::uint16_t) const
```

AST · строки 69–71

```
70 Возвращает 0u
```

<a id="sym-66266"></a>

## gs4::NullGenePoolImpl::getNeutralJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 73 · function

```
std::uint16_t gs4::NullGenePoolImpl::getNeutralJointCount() const
```

AST · строки 73–75

```
74 Возвращает 0u
```

<a id="sym-66267"></a>

## gs4::NullGenePoolImpl::getJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 77 · function

```
std::uint16_t gs4::NullGenePoolImpl::getJointCount() const
```

AST · строки 77–79

```
78 Возвращает 0u
```

<a id="sym-66268"></a>

## gs4::NullGenePoolImpl::getJointName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 81 · function

```
StringView gs4::NullGenePoolImpl::getJointName(std::uint16_t) const
```

AST · строки 81–83

```
82 Возвращает {}
```

<a id="sym-66269"></a>

## gs4::NullGenePoolImpl::getJointGroupCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 85 · function

```
std::uint16_t gs4::NullGenePoolImpl::getJointGroupCount() const
```

AST · строки 85–87

```
86 Возвращает 0u
```

<a id="sym-66270"></a>

## gs4::NullGenePoolImpl::getDNANeutralJointWorldTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 89 · function

```
Vector3 gs4::NullGenePoolImpl::getDNANeutralJointWorldTranslation(std::uint16_t,std::uint16_t) const
```

AST · строки 89–91

```
90 Возвращает {}
```

<a id="sym-66271"></a>

## gs4::NullGenePoolImpl::getArchetypeNeutralJointWorldTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 93 · function

```
Vector3 gs4::NullGenePoolImpl::getArchetypeNeutralJointWorldTranslation(std::uint16_t) const
```

AST · строки 93–95

```
94 Возвращает {}
```

<a id="sym-66272"></a>

## gs4::NullGenePoolImpl::getDNANeutralJointWorldRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 97 · function

```
Vector3 gs4::NullGenePoolImpl::getDNANeutralJointWorldRotation(std::uint16_t,std::uint16_t) const
```

AST · строки 97–99

```
98 Возвращает {}
```

<a id="sym-66273"></a>

## gs4::NullGenePoolImpl::getArchetypeNeutralJointWorldRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 101 · function

```
Vector3 gs4::NullGenePoolImpl::getArchetypeNeutralJointWorldRotation(std::uint16_t) const
```

AST · строки 101–103

```
102 Возвращает {}
```

<a id="sym-66274"></a>

## gs4::NullGenePoolImpl::getNeutralMeshes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 105 · function

```
ConstArrayView<XYZTiledMatrix<16u>> gs4::NullGenePoolImpl::getNeutralMeshes() const
```

AST · строки 105–107

```
106 Возвращает {}
```

<a id="sym-66275"></a>

## gs4::NullGenePoolImpl::getBlendShapeTargetDeltas

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 109 · function

```
const BlendShapeDeltas<4u> & gs4::NullGenePoolImpl::getBlendShapeTargetDeltas() const
```

Границы Ctags · строки 109–111

```
110 Возвращает blendShapeDeltas
```

<a id="sym-66276"></a>

## gs4::NullGenePoolImpl::getBlendShapeTargetVertexIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 113 · function

```
ConstArrayView<VariableWidthMatrix<std::uint32_t>> gs4::NullGenePoolImpl::getBlendShapeTargetVertexIndices() const
```

AST · строки 113–115

```
114 Возвращает {}
```

<a id="sym-66277"></a>

## gs4::NullGenePoolImpl::getSkinWeightValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 117 · function

```
const VariableWidthMatrix<TiledMatrix2D<16u>> & gs4::NullGenePoolImpl::getSkinWeightValues() const
```

Границы Ctags · строки 117–119

```
118 Возвращает emptyVariableTiledMatrix2DMatrix
```

<a id="sym-66278"></a>

## gs4::NullGenePoolImpl::getSkinWeightJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 121 · function

```
ConstArrayView<VariableWidthMatrix<std::uint16_t>> gs4::NullGenePoolImpl::getSkinWeightJointIndices() const
```

AST · строки 121–123

```
122 Возвращает {}
```

<a id="sym-66279"></a>

## gs4::NullGenePoolImpl::getNeutralJoints

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 125 · function

```
const XYZTiledMatrix<16u> & gs4::NullGenePoolImpl::getNeutralJoints(JointAttribute) const
```

Границы Ctags · строки 125–127

```
126 Возвращает emptyXYZTiledMatrix
```

<a id="sym-66280"></a>

## gs4::NullGenePoolImpl::getJointBehaviorInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 129 · function

```
const VariableWidthMatrix<std::uint16_t> & gs4::NullGenePoolImpl::getJointBehaviorInputIndices() const
```

Границы Ctags · строки 129–131

```
130 Возвращает emptyVariableWidth16iMatrix
```

<a id="sym-66281"></a>

## gs4::NullGenePoolImpl::getJointBehaviorOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 133 · function

```
const VariableWidthMatrix<std::uint16_t> & gs4::NullGenePoolImpl::getJointBehaviorOutputIndices() const
```

Границы Ctags · строки 133–135

```
134 Возвращает emptyVariableWidth16iMatrix
```

<a id="sym-66282"></a>

## gs4::NullGenePoolImpl::getJointBehaviorLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 137 · function

```
const VariableWidthMatrix<std::uint16_t> & gs4::NullGenePoolImpl::getJointBehaviorLODs() const
```

Границы Ctags · строки 137–139

```
138 Возвращает emptyVariableWidth16iMatrix
```

<a id="sym-66283"></a>

## gs4::NullGenePoolImpl::getJointBehaviorValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 141 · function

```
ConstArrayView<SingleJointBehavior> gs4::NullGenePoolImpl::getJointBehaviorValues() const
```

AST · строки 141–143

```
142 Возвращает {}
```

<a id="sym-66284"></a>

## gs4::NullGenePoolImpl::getIsNullGenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 145 · function

```
bool gs4::NullGenePoolImpl::getIsNullGenePool() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 145–147

```
146 Возвращает true
```

<a id="sym-66285"></a>

## gs4::NullGenePoolImpl::getMemoryResource

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/NullGenePoolImpl.h, строка 149 · function

```
MemoryResource * gs4::NullGenePoolImpl::getMemoryResource() const
```

AST · строки 149–151

```
150 Возвращает memRes
```

<a id="sym-66286"></a>

## gs4::OutputIndexTargetOffsets::OutputIndexTargetOffsets

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/OutputIndexTargetOffsets.cpp, строка 8 · function

```
gs4::OutputIndexTargetOffsets::OutputIndexTargetOffsets(std::uint16_t jointCount,MemoryResource * memRes_)
```

AST · строки 8–11

```
8 Инициализирует — : offsets{memRes_}
10 Записывает в offsets значение Matrix2D<std::uint8_t>{jointCount, 9u, memRes_}
```

<a id="sym-66287"></a>

## gs4::OutputIndexTargetOffsets::OutputIndexTargetOffsets::get

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/OutputIndexTargetOffsets.cpp, строка 13 · function

```
const Matrix2D<std::uint8_t> & gs4::OutputIndexTargetOffsets::OutputIndexTargetOffsets::get() const
```

Границы Ctags · строки 13–15

```
14 Возвращает offsets
```

<a id="sym-66288"></a>

## gs4::OutputIndexTargetOffsets::mapJointGroup

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/OutputIndexTargetOffsets.cpp, строка 17 · function

```
void gs4::OutputIndexTargetOffsets::mapJointGroup(ConstArrayView<std::uint16_t> outputIndices,ConstArrayView<std::uint16_t> targetOutputIndices)
```

AST · строки 17–25

```
19 Перебор — for (auto outIndex : outputIndices)
20   Объявляет — auto jntIndex = static_cast<std::uint16_t>(outIndex / 9);
21   Объявляет — auto outIndexTargetOffsetIt = std::find(targetOutputIndices.begin(), targetOutputIndices.end(), outIndex);
22   Объявляет — auto outPos = static_cast<std::size_t>(outIndex % 9);
23   Записывает в offsets[jntIndex][outPos] значение static_cast<std::uint8_t>(std::distance(targetOutputIndices.begin(), outIndexTargetOffsetIt))
```

<a id="sym-66289"></a>

## gs4::OutputIndexTargetOffsets::OutputIndexTargetOffsets

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/OutputIndexTargetOffsets.h, строка 27 · prototype

```
gs4::OutputIndexTargetOffsets::OutputIndexTargetOffsets(std::uint16_t jointCount,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0067.md#sym-66286)

<a id="sym-66290"></a>

## gs4::OutputIndexTargetOffsets::mapJointGroup

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/OutputIndexTargetOffsets.h, строка 28 · prototype

```
void gs4::OutputIndexTargetOffsets::mapJointGroup(ConstArrayView<std::uint16_t> poolOutputIndices,ConstArrayView<std::uint16_t> archOutputIndices)
```

[Разбор связанной реализации](symbols-0067.md#sym-66288)

<a id="sym-66291"></a>

## gs4::OutputIndexTargetOffsets::get

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/OutputIndexTargetOffsets.h, строка 29 · prototype

```
const Matrix2D<std::uint8_t> & gs4::OutputIndexTargetOffsets::get() const
```

Реализация для этой записи пока не установлена.

<a id="sym-66292"></a>

## gs4::__anon48f4cee40111::getTransformationMatrix

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/RawNeutralJoints.cpp, строка 10 · function

```
fmat4 gs4::__anon48f4cee40111::getTransformationMatrix(const RawNeutralJoints & neutralJoints,std::uint16_t jointIndex)
```

AST · строки 10–18

```
11 Объявляет — const auto& translations = neutralJoints.translations;
12 Объявляет — const tdm::fvec3 translation{translations.xs[jointIndex], translations.ys[jointIndex], translations.zs[jointIndex]};
13 Объявляет — const auto& rotations = neutralJoints.rotations;
14 Объявляет — const tdm::frad3 rotation{tdm::frad{rotations.xs[jointIndex]}, tdm::frad{rotations.ys[jointIndex]}, tdm::frad{rotations.zs[jointIndex]}};
17 Возвращает tdm::rotate(rotation, neutralJoints.rotationSequence, neutralJoints.rotationSigns) * tdm::translate(translation)
```

<a id="sym-66293"></a>

## gs4::__anon48f4cee40111::setNeutralJoint

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/RawNeutralJoints.cpp, строка 20 · function

```
void gs4::__anon48f4cee40111::setNeutralJoint(std::uint16_t jointIndex,const fmat4 & transformationMatrix,RawNeutralJoints & neutralJoints)
```

AST · строки 20–32

```
21 Объявляет — auto& translations = neutralJoints.translations;
22 Объявляет — const auto t = extractTranslationVector(transformationMatrix);
23 Записывает в translations.xs[jointIndex] значение t[0]
24 Записывает в translations.ys[jointIndex] значение t[1]
25 Записывает в translations.zs[jointIndex] значение t[2]
27 Объявляет — auto& rotations = neutralJoints.rotations;
28 Объявляет — const auto r = extractRotationVector(transformationMatrix);
29 Записывает в rotations.xs[jointIndex] значение r[0].value
30 Записывает в rotations.ys[jointIndex] значение r[1].value
31 Записывает в rotations.zs[jointIndex] значение r[2].value
```

<a id="sym-66294"></a>

## gs4::toWorldSpace

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/RawNeutralJoints.cpp, строка 36 · function

```
void gs4::toWorldSpace(std::function<std::uint16_t (std::uint16_t)> getJointParentIndex,RawNeutralJoints & neutralJoints)
```

AST · строки 36–50

```
37 Объявляет — MemoryResource* memRes = neutralJoints.translations.xs.get_allocator().getMemoryResource();
38 Объявляет — const auto jointCount = static_cast<std::uint16_t>(neutralJoints.translations.xs.size());
39 Объявляет — Vector<tdm::fmat4> transformationMatrices{jointCount, {}, memRes};
41 Цикл — for (std::uint16_t jntIdx = 0u; jntIdx < jointCount; jntIdx++)
42   Объявляет — const std::uint16_t parentIdx = getJointParentIndex(jntIdx);
43   Вызывает assert(parentIdx <= jntIdx)
44   Записывает в transformationMatrices[jntIdx] значение getTransformationMatrix(neutralJoints, jntIdx)
45   Если (parentIdx != jntIdx)
46     Обновляет transformationMatrices[jntIdx] операцией *= с transformationMatrices[parentIdx]
48   Вызывает setNeutralJoint(jntIdx, transformationMatrices[jntIdx], neutralJoints)
```

<a id="sym-66295"></a>

## gs4::toLocalSpace

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/RawNeutralJoints.cpp, строка 52 · function

```
void gs4::toLocalSpace(std::function<std::uint16_t (std::uint16_t)> getJointParentIndex,RawNeutralJoints & neutralJoints)
```

AST · строки 52–70

```
53 Объявляет — MemoryResource* memRes = neutralJoints.translations.xs.get_allocator().getMemoryResource();
54 Объявляет — const auto jointCount = static_cast<std::uint16_t>(neutralJoints.translations.xs.size());
55 Объявляет — Vector<tdm::fmat4> transformationMatrices{jointCount, {}, memRes};
57 Цикл — for (std::uint16_t jntIdx = 0u; jntIdx < jointCount; jntIdx++)
58   Объявляет — const std::uint16_t parentIdx = getJointParentIndex(jntIdx);
59   Вызывает assert(parentIdx <= jntIdx)
60   Записывает в transformationMatrices[jntIdx] значение getTransformationMatrix(neutralJoints, jntIdx)
61   Если (parentIdx == jntIdx)
63     Вызывает setNeutralJoint(jntIdx, transformationMatrices[jntIdx], neutralJoints)
64     Переходит к следующей итерации — continue;
66   Объявляет — const auto& parentGlobal = transformationMatrices[parentIdx];
67   Объявляет — const auto localSpace = transformationMatrices[jntIdx] * tdm::inverse(parentGlobal);
68   Вызывает setNeutralJoint(jntIdx, localSpace, neutralJoints)
```

<a id="sym-66296"></a>

## gs4::RawNeutralJoints::RawNeutralJoints

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/RawNeutralJoints.h, строка 13 · function

```
gs4::RawNeutralJoints::RawNeutralJoints(MemoryResource * memRes)
```

AST · строки 13–16

```
13 Инициализирует — : translations{memRes}, rotations{memRes}
15 Пустое тело функции.
```

<a id="sym-66297"></a>

## gs4::RawNeutralJoints::RawNeutralJoints

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/RawNeutralJoints.h, строка 18 · function

```
gs4::RawNeutralJoints::RawNeutralJoints(const Reader * dna,MemoryResource * memRes)
```

AST · строки 18–32

```
18 Инициализирует — : translations{dna->getNeutralJointTranslationXs(), dna->getNeutralJointTranslationYs(), dna->getNeutralJointTranslationZs(), memRes}, rotations{dna->getNeutralJointRotationXs(), dna->getNeutralJointRotationYs(), dna->getNeutralJointRotationZs(), memRes}, coordinateSystem{dna->getCoordinateSystem()}, rotationSequence{dna->getRotationSequence()}, rotationSigns{dna->getRotationSign()}
28 Объявляет — auto toRadians = [](float& r) { r = tdm::radians(r); };
29 Вызывает std::for_each(rotations.xs.begin(), rotations.xs.end(), toRadians)
30 Вызывает std::for_each(rotations.ys.begin(), rotations.ys.end(), toRadians)
31 Вызывает std::for_each(rotations.zs.begin(), rotations.zs.end(), toRadians)
```

<a id="sym-66298"></a>

## gs4::RawNeutralJoints::RawNeutralJoints::__anond5fcef090102

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/RawNeutralJoints.h, строка 28 · function

```
gs4::RawNeutralJoints::RawNeutralJoints::__anond5fcef090102(float& r)
```

Лямбда AST · строки 28–28

```
28 Захват лямбды — []
28 Записывает в r значение tdm::radians(r)
```

<a id="sym-66299"></a>

## gs4::RawNeutralJoints::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/RawNeutralJoints.h, строка 35 · function

```
void gs4::RawNeutralJoints::serialize(Archive & archive)
```

Передаёт управление archive с аргументами translations, rotations, coordinateSystem, rotationSequence, rotationSigns. Сам вызов записан как отдельная инструкция.

AST · строки 35–37

```
36 Вызывает archive(translations, rotations, coordinateSystem, rotationSequence, rotationSigns)
```

<a id="sym-66300"></a>

## gs4::toWorldSpace

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/RawNeutralJoints.h, строка 46 · prototype

```
void gs4::toWorldSpace(std::function<std::uint16_t (std::uint16_t)> getJointParentIndex,RawNeutralJoints & neutralJoints)
```

[Разбор связанной реализации](symbols-0067.md#sym-66294)

<a id="sym-66301"></a>

## gs4::toLocalSpace

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/RawNeutralJoints.h, строка 47 · prototype

```
void gs4::toLocalSpace(std::function<std::uint16_t (std::uint16_t)> getJointParentIndex,RawNeutralJoints & neutralJoints)
```

[Разбор связанной реализации](symbols-0067.md#sym-66295)

<a id="sym-66302"></a>

## gs4::SingleJointBehavior::SingleJointBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.cpp, строка 12 · function

```
gs4::SingleJointBehavior::SingleJointBehavior(const allocator_type & allocator)
```

AST · строки 12–17

```
12 Инициализирует — : outputIndexBlocks{allocator}, outputOffsets{allocator}, translationCount{0u}
16 Вызывает outputIndexBlocks.resize(9u)
```

<a id="sym-66303"></a>

## gs4::SingleJointBehavior::SingleJointBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.cpp, строка 19 · function

```
gs4::SingleJointBehavior::SingleJointBehavior(const SingleJointBehavior & rhs,const allocator_type & allocator)
```

AST · строки 19–23

```
19 Инициализирует — : outputIndexBlocks{rhs.outputIndexBlocks, allocator}, outputOffsets{rhs.outputOffsets, allocator}, translationCount{rhs.translationCount}
22 Пустое тело функции.
```

<a id="sym-66304"></a>

## gs4::SingleJointBehavior::SingleJointBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.cpp, строка 25 · function

```
gs4::SingleJointBehavior::SingleJointBehavior(SingleJointBehavior && rhs,const allocator_type & allocator)
```

AST · строки 25–29

```
25 Инициализирует — : outputIndexBlocks{std::move(rhs.outputIndexBlocks), allocator}, outputOffsets{std::move(rhs.outputOffsets), allocator}, translationCount{rhs.translationCount}
28 Пустое тело функции.
```

<a id="sym-66305"></a>

## gs4::SingleJointBehavior::setOutputPositionValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.cpp, строка 31 · function

```
void gs4::SingleJointBehavior::setOutputPositionValues(std::uint8_t outPos,std::uint16_t dnaIdx,ConstArrayView<float> valuesToOperate)
```

AST · строки 31–45

```
34 Объявляет — constexpr std::size_t blockSize = 16u;
35 Объявляет — auto vBlockCount = outputIndexBlocks[outPos].rowCount();
36 Объявляет — auto vBlockRemainder = valuesToOperate.size() % blockSize;
38 Цикл — for (std::size_t vBlockIndex = 0u; vBlockIndex < vBlockCount - (1u && vBlockRemainder); vBlockIndex++)
39   Объявляет — auto blockValues = valuesToOperate.subview(vBlockIndex * blockSize, blockSize);
40   Вызывает std::copy_n(blockValues.data(), blockValues.size(), outputIndexBlocks[outPos][vBlockIndex][dnaIdx].v)
42 Объявляет — std::size_t lastVBLockIndex = static_cast<std::uint16_t>(vBlockCount - 1u);
43 Объявляет — auto blockValues = valuesToOperate.subview(lastVBLockIndex * blockSize, vBlockRemainder);
44 Вызывает std::copy_n(blockValues.data(), blockValues.size(), outputIndexBlocks[outPos][lastVBLockIndex][dnaIdx].v)
```

<a id="sym-66306"></a>

## gs4::SingleJointBehavior::setValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.cpp, строка 47 · function

```
void gs4::SingleJointBehavior::setValues(std::uint16_t inputCount,std::uint8_t outPos,ConstArrayView<float> deltaArchValues,ConstArrayView<ConstArrayView<float>> dnaOutputIndexBlocks)
```

AST · строки 47–77

```
51 Объявляет — auto dnaCount = static_cast<std::uint16_t>(dnaOutputIndexBlocks.size());
52 Объявляет — std::size_t blockCount = getBlockCount(inputCount);
54 Если (std::find(outputOffsets.begin(), outputOffsets.end(), outPos) == outputOffsets.end())
55   Вызывает outputOffsets.push_back(outPos)
56   Вызывает std::sort(outputOffsets.begin(), outputOffsets.end())
57   Если (outPos < 3u)
58     Операция — translationCount++
62 Объявляет — auto memRes = outputIndexBlocks.get_allocator().getMemoryResource();
63 Если (outputIndexBlocks[outPos].rowCount() != blockCount)
64   Записывает в outputIndexBlocks[outPos] значение TiledMatrix2D<16>{blockCount, dnaCount, memRes}
66 Объявляет — auto archValues = deltaArchValues;
67 Объявляет — Vector<float> negativeArch{inputCount, {}, memRes};
68 Вызывает std::transform(archValues.begin(), archValues.end(), negativeArch.begin(), [](float v) { return v * -1; })
69 Цикл — for (std::uint16_t dnaIdx = 0; dnaIdx < dnaCount; dnaIdx++)
70   Объявляет — Vector<float> valueHolder{negativeArch, memRes};
71   Объявляет — auto dnaValues = dnaOutputIndexBlocks[dnaIdx];
72   Цикл — for (std::size_t i = 0; i < dnaValues.size(); i++)
73     Обновляет valueHolder[i] операцией += с dnaValues[i]
75   Вызывает setOutputPositionValues(outPos, dnaIdx, {valueHolder.data(), inputCount})
```

<a id="sym-66307"></a>

## gs4::SingleJointBehavior::setValues::__anon7924673e0102

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.cpp, строка 68 · function

```
gs4::SingleJointBehavior::setValues::__anon7924673e0102(float v)
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — []
68 Возвращает v * -1
```

<a id="sym-66308"></a>

## gs4::SingleJointBehavior::getValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.cpp, строка 79 · function

```
ConstArrayView<TiledMatrix2D<16>> gs4::SingleJointBehavior::getValues() const
```

AST · строки 79–81

```
80 Возвращает {outputIndexBlocks.data(), outputIndexBlocks.size()}
```

<a id="sym-66309"></a>

## gs4::SingleJointBehavior::getOutputOffsets

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.cpp, строка 83 · function

```
ConstArrayView<std::uint8_t> gs4::SingleJointBehavior::getOutputOffsets() const
```

AST · строки 83–85

```
84 Возвращает {outputOffsets.data(), outputOffsets.size()}
```

<a id="sym-66310"></a>

## gs4::SingleJointBehavior::getTranslationCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.cpp, строка 87 · function

```
std::uint8_t gs4::SingleJointBehavior::getTranslationCount() const
```

AST · строки 87–89

```
88 Возвращает translationCount
```

<a id="sym-66311"></a>

## gs4::SingleJointBehavior::SingleJointBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.h, строка 18 · prototype

```
gs4::SingleJointBehavior::SingleJointBehavior(const allocator_type & allocator)
```

[Разбор связанной реализации](symbols-0067.md#sym-66302)

<a id="sym-66312"></a>

## gs4::SingleJointBehavior::SingleJointBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.h, строка 20 · prototype

```
gs4::SingleJointBehavior::SingleJointBehavior(const SingleJointBehavior & rhs,const allocator_type & allocator)
```

[Разбор связанной реализации](symbols-0067.md#sym-66303)

<a id="sym-66313"></a>

## gs4::SingleJointBehavior::SingleJointBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.h, строка 21 · prototype

```
gs4::SingleJointBehavior::SingleJointBehavior(SingleJointBehavior && rhs,const allocator_type & allocator)
```

[Разбор связанной реализации](symbols-0067.md#sym-66304)

<a id="sym-66314"></a>

## gs4::SingleJointBehavior::SingleJointBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.h, строка 23 · prototype

```
gs4::SingleJointBehavior::SingleJointBehavior(const SingleJointBehavior &)
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66315"></a>

## gs4::SingleJointBehavior::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.h, строка 24 · prototype

```
SingleJointBehavior & gs4::SingleJointBehavior::operator =(const SingleJointBehavior &)
```

Явное объявление · строки 24–24

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-66316"></a>

## gs4::SingleJointBehavior::SingleJointBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.h, строка 26 · prototype

```
gs4::SingleJointBehavior::SingleJointBehavior(SingleJointBehavior &&)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66317"></a>

## gs4::SingleJointBehavior::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.h, строка 27 · prototype

```
SingleJointBehavior & gs4::SingleJointBehavior::operator =(SingleJointBehavior &&)
```

Явное объявление · строки 27–27

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-66318"></a>

## gs4::SingleJointBehavior::setValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.h, строка 29 · prototype

```
void gs4::SingleJointBehavior::setValues(std::uint16_t inputCount,std::uint8_t outPos,ConstArrayView<float> deltaArchValues,ConstArrayView<ConstArrayView<float>> dnaValues)
```

[Разбор связанной реализации](symbols-0067.md#sym-66306)

<a id="sym-66319"></a>

## gs4::SingleJointBehavior::getValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.h, строка 34 · prototype

```
ConstArrayView<TiledMatrix2D<16>> gs4::SingleJointBehavior::getValues() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66308)

<a id="sym-66320"></a>

## gs4::SingleJointBehavior::getOutputOffsets

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.h, строка 35 · prototype

```
ConstArrayView<std::uint8_t> gs4::SingleJointBehavior::getOutputOffsets() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66309)

<a id="sym-66321"></a>

## gs4::SingleJointBehavior::getTranslationCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.h, строка 36 · prototype

```
std::uint8_t gs4::SingleJointBehavior::getTranslationCount() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66310)

<a id="sym-66322"></a>

## gs4::SingleJointBehavior::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.h, строка 39 · function

```
void gs4::SingleJointBehavior::serialize(Archive & archive)
```

Передаёт управление archive с аргументами outputIndexBlocks, outputOffsets, translationCount. Сам вызов записан как отдельная инструкция.

AST · строки 39–41

```
40 Вызывает archive(outputIndexBlocks, outputOffsets, translationCount)
```

<a id="sym-66323"></a>

## gs4::SingleJointBehavior::setOutputPositionValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SingleJointBehavior.h, строка 44 · prototype

```
void gs4::SingleJointBehavior::setOutputPositionValues(std::uint8_t outPos,std::uint16_t dnaIdx,ConstArrayView<float> valuesToOperate)
```

[Разбор связанной реализации](symbols-0067.md#sym-66305)

<a id="sym-66324"></a>

## gs4::SkinWeightPool::SkinWeightPool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.cpp, строка 16 · function

```
gs4::SkinWeightPool::SkinWeightPool(MemoryResource * memRes)
```

AST · строки 16–20

```
16 Инициализирует — : jointIndices{memRes}, weights{memRes}, maximumInfluencesPerVertexPerMesh{memRes}
19 Пустое тело функции.
```

<a id="sym-66325"></a>

## gs4::SkinWeightPool::SkinWeightPool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.cpp, строка 22 · function

```
gs4::SkinWeightPool::SkinWeightPool(ConstArrayView<const Reader * > dnas,MemoryResource * memRes)
```

AST · строки 22–33

```
22 Инициализирует — : jointIndices{memRes}, weights{memRes}, maximumInfluencesPerVertexPerMesh{memRes}
26 Объявляет — std::uint16_t meshCount = dnas[0]->getMeshCount();
27 Вызывает resizeAndReserve(dnas[0])
29 Цикл — for (std::uint16_t meshIdx = 0u; meshIdx < meshCount; meshIdx++)
30   Вызывает initializeJointIndices(dnas, meshIdx)
31   Вызывает generateBlocks(dnas, meshIdx)
```

<a id="sym-66326"></a>

## gs4::SkinWeightPool::resizeAndReserve

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.cpp, строка 35 · function

```
void gs4::SkinWeightPool::resizeAndReserve(const Reader * dna)
```

AST · строки 35–49

```
36 Объявляет — const std::uint16_t meshCount = dna->getMeshCount();
37 Вызывает maximumInfluencesPerVertexPerMesh.reserve(meshCount)
39 Вызывает jointIndices.resize(meshCount)
40 Объявляет — std::uint32_t totalSkinWeightsCount = 0u;
41 Цикл — for (std::uint16_t meshIdx = 0u; meshIdx < meshCount; meshIdx++)
42   Объявляет — const std::uint32_t skinWeightsCount = dna->getSkinWeightsCount(meshIdx);
43   Обновляет totalSkinWeightsCount операцией += с skinWeightsCount
44   Объявляет — const std::uint16_t maximumInfluencePerVertex = dna->getMaximumInfluencePerVertex(meshIdx);
45   Вызывает maximumInfluencesPerVertexPerMesh.push_back(maximumInfluencePerVertex)
46   Вызывает jointIndices[meshIdx].reserve(skinWeightsCount, skinWeightsCount * maximumInfluencePerVertex)
48 Вызывает weights.reserve(meshCount, totalSkinWeightsCount)
```

<a id="sym-66327"></a>

## gs4::SkinWeightPool::initializeJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.cpp, строка 51 · function

```
void gs4::SkinWeightPool::initializeJointIndices(ConstArrayView<const Reader * > dnas,std::uint16_t meshIndex)
```

AST · строки 51–71

```
52 Объявляет — MemoryResource* memRes = jointIndices.get_allocator().getMemoryResource();
53 Объявляет — const std::uint16_t jointCount = dnas[0]->getJointCount();
54 Объявляет — const std::uint32_t skinWeightsCount = dnas[0]->getSkinWeightsCount(meshIndex);
56 Объявляет — Vector<std::uint16_t> jIndices{jointCount, 0u, memRes};
57 Объявляет — Vector<ConstArrayView<std::uint16_t>> jointIndicesPerDNA{dnas.size(), {}, memRes};
59 Цикл — for (std::uint32_t vtxIdx = 0u; vtxIdx < skinWeightsCount; vtxIdx++)
60   Цикл — for (std::size_t dnaIdx = 0u; dnaIdx < dnas.size(); dnaIdx++)
61     Записывает в jointIndicesPerDNA[dnaIdx] значение dnas[dnaIdx]->getSkinWeightsJointIndices(meshIndex, vtxIdx)
63   Объявляет — auto jIndicesEnd = mergeIndices({jointIndicesPerDNA.data(), jointIndicesPerDNA.size()}, static_cast<std::uint16_t>(jointCount - 1u), jIndices.begin(), memRes);
67   Объявляет — auto jIndicesCount = static_cast<std::size_t>(std::distance(jIndices.begin(), jIndicesEnd));
68   Вызывает jointIndices[meshIndex].appendRow({jIndices.data(), jIndicesCount})
70 Вызывает jointIndices[meshIndex].shrinkToFit()
```

<a id="sym-66328"></a>

## gs4::SkinWeightPool::generateBlocks

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.cpp, строка 73 · function

```
void gs4::SkinWeightPool::generateBlocks(ConstArrayView<const Reader * > dnas,std::uint16_t meshIndex)
```

AST · строки 73–87

```
74 Объявляет — constexpr std::uint16_t blockSize = TiledMatrix2D<16u>::value_type::size();
75 Объявляет — std::uint32_t skinWeightCount = getSkinWeightsCount(meshIndex);
76 Объявляет — const auto endIdx = skinWeightCount / blockSize;
77 Объявляет — const auto remainder = static_cast<std::uint16_t>(skinWeightCount % blockSize);
78 Объявляет — const auto blockCount = endIdx + (1u && remainder);
79 Вызывает weights.appendRow(blockCount, TiledMatrix2D<16u>{weights.getAllocator().getMemoryResource()})
81 Цикл — for (std::uint32_t blockIdx = 0u; blockIdx < endIdx; ++blockIdx)
82   Вызывает generateBlock(dnas, meshIndex, blockIdx, blockSize)
84 Если (remainder != 0u)
85   Вызывает generateBlock(dnas, meshIndex, blockCount - 1u, remainder)
```

<a id="sym-66329"></a>

## gs4::SkinWeightPool::generateBlock

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.cpp, строка 89 · function

```
void gs4::SkinWeightPool::generateBlock(ConstArrayView<const Reader * > dnas,std::uint16_t meshIndex,std::uint32_t blockIdx,std::uint16_t blockSize)
```

AST · строки 89–123

```
93 Объявляет — std::uint32_t vtxIdx = blockIdx * TiledMatrix2D<16u>::value_type::size();
95 Объявляет — auto mapBlockJointIndices = [this, blockSize, meshIndex, vtxIdx](Matrix2D<std::uint16_t>& jointIndexToTargetIndex) { std::uint8_t maximumJointCount = 0u; for (std::uint16_t vtxOffset = 0; vtxOffset < blockSize; vtxOffset++) { const auto vtxJntIndices = jointIndices[meshIndex][vtxIdx + vtxOffset]; inverseMapping<std::uint16_t>(vtxJntIndices, jointIndexToTargetIndex[vtxOffset]); if (maximumJointCount < vtxJntIndices.size()) { maximumJointCount = static_cast<std::uint8_t>(vtxJntIndices.size()); } } return maximumJointCount; };
107 Объявляет — MemoryResource* memRes = weights.getAllocator().getMemoryResource();
108 Объявляет — Matrix2D<std::uint16_t> jointIndexToTargetIndex{blockSize, dnas[0]->getJointCount(), memRes};
109 Объявляет — std::uint8_t maximumJointCountInBlock = mapBlockJointIndices(jointIndexToTargetIndex);
111 Записывает в weights[meshIndex][blockIdx] значение TiledMatrix2D<16u>{dnas.size(), maximumJointCountInBlock, memRes}
112 Цикл — for (std::uint16_t dnaIdx = 0; dnaIdx < dnas.size(); dnaIdx++)
113   Цикл — for (std::uint32_t vtxOffset = 0; vtxOffset < blockSize; vtxOffset++)
114     Объявляет — auto dnaSkinWeights = dnas[dnaIdx]->getSkinWeightsValues(meshIndex, vtxIdx + vtxOffset);
115     Объявляет — auto dnaJointIndices = dnas[dnaIdx]->getSkinWeightsJointIndices(meshIndex, vtxIdx + vtxOffset);
116     Цикл — for (std::uint16_t j = 0; j < dnaJointIndices.size(); j++)
117       Объявляет — const std::uint16_t dnaJointIndex = dnaJointIndices[j];
118       Объявляет — const std::uint16_t targetIndex = jointIndexToTargetIndex[vtxOffset][dnaJointIndex];
119       Записывает в weights[meshIndex][blockIdx][dnaIdx][targetIndex][vtxOffset] значение dnaSkinWeights[j]
```

<a id="sym-66330"></a>

## gs4::SkinWeightPool::generateBlock::__anon8d23a11f0102

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.cpp, строка 95 · function

```
gs4::SkinWeightPool::generateBlock::__anon8d23a11f0102(Matrix2D<std::uint16_t>& jointIndexToTargetIndex)
```

Лямбда AST · строки 95–105

```
95 Захват лямбды — [this, blockSize, meshIndex, vtxIdx]
96 Объявляет — std::uint8_t maximumJointCount = 0u;
97 Цикл — for (std::uint16_t vtxOffset = 0; vtxOffset < blockSize; vtxOffset++)
98   Объявляет — const auto vtxJntIndices = jointIndices[meshIndex][vtxIdx + vtxOffset];
99   Вызывает inverseMapping<std::uint16_t>(vtxJntIndices, jointIndexToTargetIndex[vtxOffset])
100   Если (maximumJointCount < vtxJntIndices.size())
101     Записывает в maximumJointCount значение static_cast<std::uint8_t>(vtxJntIndices.size())
104 Возвращает maximumJointCount
```

<a id="sym-66331"></a>

## gs4::SkinWeightPool::getWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.cpp, строка 125 · function

```
const VariableWidthMatrix<TiledMatrix2D<16u>> & gs4::SkinWeightPool::getWeights() const
```

Границы Ctags · строки 125–127

```
126 Возвращает weights
```

<a id="sym-66332"></a>

## gs4::SkinWeightPool::getJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.cpp, строка 129 · function

```
ConstArrayView<VariableWidthMatrix<std::uint16_t>> gs4::SkinWeightPool::getJointIndices() const
```

AST · строки 129–131

```
130 Возвращает {jointIndices.data(), jointIndices.size()}
```

<a id="sym-66333"></a>

## gs4::SkinWeightPool::getMaximumInfluencesPerVertex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.cpp, строка 133 · function

```
std::uint16_t gs4::SkinWeightPool::getMaximumInfluencesPerVertex(std::uint16_t meshIdx) const
```

AST · строки 133–138

```
134 Если (meshIdx < maximumInfluencesPerVertexPerMesh.size())
135   Возвращает maximumInfluencesPerVertexPerMesh[meshIdx]
137 Возвращает 0u
```

<a id="sym-66334"></a>

## gs4::SkinWeightPool::getSkinWeightsCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.cpp, строка 140 · function

```
std::uint32_t gs4::SkinWeightPool::getSkinWeightsCount(std::uint16_t meshIdx) const
```

AST · строки 140–145

```
141 Если (meshIdx < jointIndices.size())
142   Возвращает static_cast<std::uint32_t>(jointIndices[meshIdx].rowCount())
144 Возвращает 0u
```

<a id="sym-66335"></a>

## gs4::SkinWeightPool::SkinWeightPool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.h, строка 15 · prototype

```
gs4::SkinWeightPool::SkinWeightPool(MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0067.md#sym-66324)

<a id="sym-66336"></a>

## gs4::SkinWeightPool::SkinWeightPool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.h, строка 16 · prototype

```
gs4::SkinWeightPool::SkinWeightPool(ConstArrayView<const Reader * > dnas,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0067.md#sym-66325)

<a id="sym-66337"></a>

## gs4::SkinWeightPool::getWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.h, строка 17 · prototype

```
const VariableWidthMatrix<TiledMatrix2D<16u>> & gs4::SkinWeightPool::getWeights() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66331)

<a id="sym-66338"></a>

## gs4::SkinWeightPool::getJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.h, строка 18 · prototype

```
ConstArrayView<VariableWidthMatrix<std::uint16_t>> gs4::SkinWeightPool::getJointIndices() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66332)

<a id="sym-66339"></a>

## gs4::SkinWeightPool::getMaximumInfluencesPerVertex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.h, строка 19 · prototype

```
std::uint16_t gs4::SkinWeightPool::getMaximumInfluencesPerVertex(std::uint16_t meshIdx) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66333)

<a id="sym-66340"></a>

## gs4::SkinWeightPool::getSkinWeightsCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.h, строка 20 · prototype

```
std::uint32_t gs4::SkinWeightPool::getSkinWeightsCount(std::uint16_t meshIdx) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66334)

<a id="sym-66341"></a>

## gs4::SkinWeightPool::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.h, строка 23 · function

```
void gs4::SkinWeightPool::serialize(Archive & archive)
```

Передаёт управление archive с аргументами jointIndices, weights, maximumInfluencesPerVertexPerMesh. Сам вызов записан как отдельная инструкция.

AST · строки 23–25

```
24 Вызывает archive(jointIndices, weights, maximumInfluencesPerVertexPerMesh)
```

<a id="sym-66342"></a>

## gs4::SkinWeightPool::resizeAndReserve

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.h, строка 28 · prototype

```
void gs4::SkinWeightPool::resizeAndReserve(const Reader * dna)
```

[Разбор связанной реализации](symbols-0067.md#sym-66326)

<a id="sym-66343"></a>

## gs4::SkinWeightPool::initializeJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.h, строка 29 · prototype

```
void gs4::SkinWeightPool::initializeJointIndices(ConstArrayView<const Reader * > dnas,std::uint16_t meshIndex)
```

[Разбор связанной реализации](symbols-0067.md#sym-66327)

<a id="sym-66344"></a>

## gs4::SkinWeightPool::generateBlocks

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.h, строка 30 · prototype

```
void gs4::SkinWeightPool::generateBlocks(ConstArrayView<const Reader * > dnas,std::uint16_t meshIndex)
```

[Разбор связанной реализации](symbols-0067.md#sym-66328)

<a id="sym-66345"></a>

## gs4::SkinWeightPool::generateBlock

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/SkinWeightPool.h, строка 31 · prototype

```
void gs4::SkinWeightPool::generateBlock(ConstArrayView<const Reader * > dnas,std::uint16_t meshIndex,std::uint32_t blockIdx,std::uint16_t blockSize)
```

[Разбор связанной реализации](symbols-0067.md#sym-66329)

<a id="sym-66346"></a>

## gs4::FilteredInputArchive::FilteredInputArchive

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredInputArchive.cpp, строка 23 · function

```
gs4::FilteredInputArchive::FilteredInputArchive(BoundedIOStream * stream_,GenePoolMask mask_,MemoryResource * memRes_)
```

AST · строки 23–28

```
23 Инициализирует — : BaseArchive{this, stream_}, stream{stream_}, memRes{memRes_}, mask{mask_}
27 Пустое тело функции.
```

<a id="sym-66347"></a>

## gs4::FilteredInputArchive::isMasked

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredInputArchive.cpp, строка 30 · function

```
bool gs4::FilteredInputArchive::isMasked(GenePoolMask poolType)
```

AST · строки 30–32

```
31 Возвращает (mask & poolType) != poolType
```

<a id="sym-66348"></a>

## gs4::FilteredInputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredInputArchive.cpp, строка 34 · function

```
void gs4::FilteredInputArchive::process(GenePoolImpl::MetaData & dest)
```

AST · строки 34–38

```
35 Записывает в dest.genePoolMask значение dest.genePoolMask & mask
36 Вызывает BaseArchive::process(dest)
37 Записывает в mask значение dest.genePoolMask
```

<a id="sym-66349"></a>

## gs4::FilteredInputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredInputArchive.cpp, строка 40 · function

```
void gs4::FilteredInputArchive::process(NeutralMeshPool & dest)
```

AST · строки 40–45

```
41 Если (isMasked(GenePoolMask::NeutralMeshes))
42   Завершает вызов без значения
44 Вызывает BaseArchive::process(dest)
```

<a id="sym-66350"></a>

## gs4::FilteredInputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredInputArchive.cpp, строка 47 · function

```
void gs4::FilteredInputArchive::process(BlendShapePool & dest)
```

AST · строки 47–52

```
48 Если (isMasked(GenePoolMask::BlendShapes))
49   Завершает вызов без значения
51 Вызывает BaseArchive::process(dest)
```

<a id="sym-66351"></a>

## gs4::FilteredInputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredInputArchive.cpp, строка 54 · function

```
void gs4::FilteredInputArchive::process(NeutralJointPool & dest)
```

AST · строки 54–59

```
55 Если (isMasked(GenePoolMask::NeutralJoints))
56   Завершает вызов без значения
58 Вызывает BaseArchive::process(dest)
```

<a id="sym-66352"></a>

## gs4::FilteredInputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredInputArchive.cpp, строка 61 · function

```
void gs4::FilteredInputArchive::process(SkinWeightPool & dest)
```

AST · строки 61–66

```
62 Если (isMasked(GenePoolMask::SkinWeights))
63   Завершает вызов без значения
65 Вызывает BaseArchive::process(dest)
```

<a id="sym-66353"></a>

## gs4::FilteredInputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredInputArchive.cpp, строка 68 · function

```
void gs4::FilteredInputArchive::process(JointBehaviorPool & dest)
```

AST · строки 68–73

```
69 Если (isMasked(GenePoolMask::JointBehavior))
70   Завершает вызов без значения
72 Вызывает BaseArchive::process(dest)
```

<a id="sym-66354"></a>

## gs4::FilteredInputArchive::FilteredInputArchive

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredInputArchive.h, строка 30 · prototype

```
gs4::FilteredInputArchive::FilteredInputArchive(BoundedIOStream * stream_,GenePoolMask mask_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0067.md#sym-66346)

<a id="sym-66355"></a>

## gs4::FilteredInputArchive::isMasked

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredInputArchive.h, строка 33 · prototype

```
bool gs4::FilteredInputArchive::isMasked(GenePoolMask poolType)
```

[Разбор связанной реализации](symbols-0067.md#sym-66347)

<a id="sym-66356"></a>

## gs4::FilteredInputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredInputArchive.h, строка 34 · prototype

```
void gs4::FilteredInputArchive::process(GenePoolImpl::MetaData & dest)
```

[Разбор связанной реализации](symbols-0067.md#sym-66348)

<a id="sym-66357"></a>

## gs4::FilteredInputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredInputArchive.h, строка 35 · prototype

```
void gs4::FilteredInputArchive::process(NeutralMeshPool & dest)
```

[Разбор связанной реализации](symbols-0067.md#sym-66349)

<a id="sym-66358"></a>

## gs4::FilteredInputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredInputArchive.h, строка 36 · prototype

```
void gs4::FilteredInputArchive::process(BlendShapePool & dest)
```

[Разбор связанной реализации](symbols-0067.md#sym-66350)

<a id="sym-66359"></a>

## gs4::FilteredInputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredInputArchive.h, строка 37 · prototype

```
void gs4::FilteredInputArchive::process(NeutralJointPool & dest)
```

[Разбор связанной реализации](symbols-0067.md#sym-66351)

<a id="sym-66360"></a>

## gs4::FilteredInputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredInputArchive.h, строка 38 · prototype

```
void gs4::FilteredInputArchive::process(SkinWeightPool & dest)
```

[Разбор связанной реализации](symbols-0067.md#sym-66352)

<a id="sym-66361"></a>

## gs4::FilteredInputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredInputArchive.h, строка 39 · prototype

```
void gs4::FilteredInputArchive::process(JointBehaviorPool & dest)
```

[Разбор связанной реализации](symbols-0067.md#sym-66353)

<a id="sym-66362"></a>

## gs4::FilteredInputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredInputArchive.h, строка 42 · function

```
void gs4::FilteredInputArchive::process(Args &&...args)
```

AST · строки 42–44

```
43 Вызывает BaseArchive::process(std::forward<Args>(args)...)
```

<a id="sym-66363"></a>

## gs4::FilteredOutputArchive::FilteredOutputArchive

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredOutputArchive.cpp, строка 23 · function

```
gs4::FilteredOutputArchive::FilteredOutputArchive(BoundedIOStream * stream_,GenePoolMask mask_,MemoryResource * memRes_)
```

AST · строки 23–28

```
23 Инициализирует — : BaseArchive{this, stream_}, stream{stream_}, memRes{memRes_}, mask{mask_}
27 Пустое тело функции.
```

<a id="sym-66364"></a>

## gs4::FilteredOutputArchive::isMasked

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredOutputArchive.cpp, строка 30 · function

```
bool gs4::FilteredOutputArchive::isMasked(GenePoolMask poolType)
```

AST · строки 30–32

```
31 Возвращает (mask & poolType) != poolType
```

<a id="sym-66365"></a>

## gs4::FilteredOutputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredOutputArchive.cpp, строка 34 · function

```
void gs4::FilteredOutputArchive::process(GenePoolImpl::MetaData & source)
```

AST · строки 34–38

```
35 Вызывает BaseArchive::process(source)
36 Записывает в source.genePoolMask значение source.genePoolMask & mask
37 Записывает в mask значение source.genePoolMask
```

<a id="sym-66366"></a>

## gs4::FilteredOutputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredOutputArchive.cpp, строка 40 · function

```
void gs4::FilteredOutputArchive::process(NeutralMeshPool & source)
```

AST · строки 40–45

```
41 Если (isMasked(GenePoolMask::NeutralMeshes))
42   Завершает вызов без значения
44 Вызывает BaseArchive::process(source)
```

<a id="sym-66367"></a>

## gs4::FilteredOutputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredOutputArchive.cpp, строка 47 · function

```
void gs4::FilteredOutputArchive::process(BlendShapePool & source)
```

AST · строки 47–52

```
48 Если (isMasked(GenePoolMask::BlendShapes))
49   Завершает вызов без значения
51 Вызывает BaseArchive::process(source)
```

<a id="sym-66368"></a>

## gs4::FilteredOutputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredOutputArchive.cpp, строка 54 · function

```
void gs4::FilteredOutputArchive::process(NeutralJointPool & source)
```

AST · строки 54–59

```
55 Если (isMasked(GenePoolMask::NeutralJoints))
56   Завершает вызов без значения
58 Вызывает BaseArchive::process(source)
```

<a id="sym-66369"></a>

## gs4::FilteredOutputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredOutputArchive.cpp, строка 61 · function

```
void gs4::FilteredOutputArchive::process(SkinWeightPool & source)
```

AST · строки 61–66

```
62 Если (isMasked(GenePoolMask::SkinWeights))
63   Завершает вызов без значения
65 Вызывает BaseArchive::process(source)
```

<a id="sym-66370"></a>

## gs4::FilteredOutputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredOutputArchive.cpp, строка 68 · function

```
void gs4::FilteredOutputArchive::process(JointBehaviorPool & source)
```

AST · строки 68–73

```
69 Если (isMasked(GenePoolMask::JointBehavior))
70   Завершает вызов без значения
72 Вызывает BaseArchive::process(source)
```

<a id="sym-66371"></a>

## gs4::FilteredOutputArchive::FilteredOutputArchive

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredOutputArchive.h, строка 30 · prototype

```
gs4::FilteredOutputArchive::FilteredOutputArchive(BoundedIOStream * stream_,GenePoolMask mask_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0067.md#sym-66363)

<a id="sym-66372"></a>

## gs4::FilteredOutputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredOutputArchive.h, строка 33 · prototype

```
void gs4::FilteredOutputArchive::process(GenePoolImpl::MetaData & source)
```

[Разбор связанной реализации](symbols-0067.md#sym-66365)

<a id="sym-66373"></a>

## gs4::FilteredOutputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredOutputArchive.h, строка 34 · prototype

```
void gs4::FilteredOutputArchive::process(NeutralMeshPool & source)
```

[Разбор связанной реализации](symbols-0067.md#sym-66366)

<a id="sym-66374"></a>

## gs4::FilteredOutputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredOutputArchive.h, строка 35 · prototype

```
void gs4::FilteredOutputArchive::process(BlendShapePool & source)
```

[Разбор связанной реализации](symbols-0067.md#sym-66367)

<a id="sym-66375"></a>

## gs4::FilteredOutputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredOutputArchive.h, строка 36 · prototype

```
void gs4::FilteredOutputArchive::process(NeutralJointPool & source)
```

[Разбор связанной реализации](symbols-0067.md#sym-66368)

<a id="sym-66376"></a>

## gs4::FilteredOutputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredOutputArchive.h, строка 37 · prototype

```
void gs4::FilteredOutputArchive::process(SkinWeightPool & source)
```

[Разбор связанной реализации](symbols-0067.md#sym-66369)

<a id="sym-66377"></a>

## gs4::FilteredOutputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredOutputArchive.h, строка 38 · prototype

```
void gs4::FilteredOutputArchive::process(JointBehaviorPool & source)
```

[Разбор связанной реализации](symbols-0067.md#sym-66370)

<a id="sym-66378"></a>

## gs4::FilteredOutputArchive::isMasked

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredOutputArchive.h, строка 40 · prototype

```
bool gs4::FilteredOutputArchive::isMasked(GenePoolMask poolType)
```

[Разбор связанной реализации](symbols-0067.md#sym-66364)

<a id="sym-66379"></a>

## gs4::FilteredOutputArchive::process

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/genepool/stream/FilteredOutputArchive.h, строка 43 · function

```
void gs4::FilteredOutputArchive::process(Args &&...args)
```

AST · строки 43–45

```
44 Вызывает BaseArchive::process(std::forward<Args>(args)...)
```

<a id="sym-66380"></a>

## gs4::BlendShapeRawGenes::BlendShapeRawGenes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/BlendShapeRawGenes.cpp, строка 17 · function

```
gs4::BlendShapeRawGenes::BlendShapeRawGenes(MemoryResource * memRes_)
```

AST · строки 17–20

```
17 Инициализирует — : memRes(memRes_), blendShapeTargets{memRes_}
19 Пустое тело функции.
```

<a id="sym-66381"></a>

## gs4::BlendShapeRawGenes::set

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/BlendShapeRawGenes.cpp, строка 22 · function

```
void gs4::BlendShapeRawGenes::set(const Reader * dna)
```

AST · строки 22–48

```
23 Вызывает blendShapeTargets.clear()
24 Объявляет — std::uint16_t meshCount = dna->getMeshCount();
25 Цикл — for (std::uint16_t meshIdx = 0u; meshIdx < meshCount; meshIdx++)
26   Объявляет — const std::uint32_t vertexCount = dna->getVertexPositionCount(meshIdx);
27   Объявляет — const std::uint16_t bsCount = dna->getBlendShapeTargetCount(meshIdx);
28   Вызывает blendShapeTargets.appendRow(bsCount, RawBlendShapeTarget{memRes})
30   Цикл — for (std::uint16_t bsIdx = 0; bsIdx < bsCount; bsIdx++)
31     Объявляет — auto& blendShapeTarget = blendShapeTargets[meshIdx][bsIdx];
32     Вызывает blendShapeTarget.deltas.resize(vertexCount)
34     Объявляет — auto dnaIndices = dna->getBlendShapeTargetVertexIndices(meshIdx, bsIdx);
35     Объявляет — ConstVec3VectorView dnaDenseView{dna->getBlendShapeTargetDeltaXs(meshIdx, bsIdx), dna->getBlendShapeTargetDeltaYs(meshIdx, bsIdx), dna->getBlendShapeTargetDeltaZs(meshIdx, bsIdx)};
38     Цикл — for (std::size_t i = 0u; i < dnaIndices.size(); i++)
39       Объявляет — std::uint32_t idx = dnaIndices[i];
40       Записывает в blendShapeTarget.deltas.xs[idx] значение dnaDenseView.Xs[i]
41       Записывает в blendShapeTarget.deltas.ys[idx] значение dnaDenseView.Ys[i]
42       Записывает в blendShapeTarget.deltas.zs[idx] значение dnaDenseView.Zs[i]
44     Вызывает blendShapeTarget.vertexIndices.assign(dnaIndices.begin(), dnaIndices.end())
45     Записывает в blendShapeTarget.blendShapeChannelIndex значение dna->getBlendShapeChannelIndex(meshIdx, bsIdx)
```

<a id="sym-66382"></a>

## gs4::BlendShapeRawGenes::accustomize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/BlendShapeRawGenes.cpp, строка 50 · function

```
void gs4::BlendShapeRawGenes::accustomize(ConstArrayView<const VariableWidthMatrix<std::uint32_t>> blendShapeIndicesOther)
```

AST · строки 50–75

```
51 Если (blendShapeTargets.size() == 0u)
52   Завершает вызов без значения
54 Цикл — for (std::uint16_t meshIdx = 0u; meshIdx < blendShapeIndicesOther.size(); meshIdx++)
55   Объявляет — std::size_t bsCount = blendShapeIndicesOther[meshIdx].rowCount();
57   Цикл — for (std::uint16_t bsIdx = 0u; bsIdx < bsCount; bsIdx++)
58     Объявляет — auto& blendShapeTarget = blendShapeTargets[meshIdx][bsIdx];
59     Объявляет — auto& vertexIndices = blendShapeTarget.vertexIndices;
60     Объявляет — auto otherVertexIndices = blendShapeIndicesOther[meshIdx][bsIdx];
62     Объявляет — DynArray<std::uint32_t> resultingIndices{memRes};
63     Вызывает resultingIndices.resize(vertexIndices.size() + otherVertexIndices.size())
64     Объявляет — auto onePastLastAdded = mergeIndices(otherVertexIndices, ConstArrayView<std::uint32_t>{vertexIndices}, static_cast<std::uint32_t>(blendShapeTarget.deltas.size() - 1u), resultingIndices.begin(), memRes);
69     Объявляет — auto resultingSize = static_cast<std::size_t>(std::distance(resultingIndices.begin(), onePastLastAdded));
71     Вызывает resultingIndices.resize(resultingSize)
72     Записывает в vertexIndices значение std::move(resultingIndices)
```

<a id="sym-66383"></a>

## gs4::BlendShapeRawGenes::getBlendShapeTargets

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/BlendShapeRawGenes.cpp, строка 77 · function

```
const VariableWidthMatrix<RawBlendShapeTarget> & gs4::BlendShapeRawGenes::getBlendShapeTargets() const
```

Границы Ctags · строки 77–79

```
78 Возвращает blendShapeTargets
```

<a id="sym-66384"></a>

## gs4::BlendShapeRawGenes::BlendShapeRawGenes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/BlendShapeRawGenes.h, строка 15 · prototype

```
gs4::BlendShapeRawGenes::BlendShapeRawGenes(MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0067.md#sym-66380)

<a id="sym-66385"></a>

## gs4::BlendShapeRawGenes::set

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/BlendShapeRawGenes.h, строка 17 · prototype

```
void gs4::BlendShapeRawGenes::set(const Reader * dna)
```

[Разбор связанной реализации](symbols-0067.md#sym-66381)

<a id="sym-66386"></a>

## gs4::BlendShapeRawGenes::accustomize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/BlendShapeRawGenes.h, строка 18 · prototype

```
void gs4::BlendShapeRawGenes::accustomize(ConstArrayView<VariableWidthMatrix<std::uint32_t>> blendShapeTargetVertexIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-66387"></a>

## gs4::BlendShapeRawGenes::getBlendShapeTargets

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/BlendShapeRawGenes.h, строка 20 · prototype

```
const VariableWidthMatrix<RawBlendShapeTarget> & gs4::BlendShapeRawGenes::getBlendShapeTargets() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66383)

<a id="sym-66388"></a>

## gs4::JointBehaviorRawGenes::JointBehaviorRawGenes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/JointBehaviorRawGenes.cpp, строка 19 · function

```
gs4::JointBehaviorRawGenes::JointBehaviorRawGenes(MemoryResource * memRes_)
```

AST · строки 19–23

```
19 Инициализирует — : memRes(memRes_), jointGroups{memRes_}, jointCount{0u}
22 Пустое тело функции.
```

<a id="sym-66389"></a>

## gs4::JointBehaviorRawGenes::set

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/JointBehaviorRawGenes.cpp, строка 25 · function

```
void gs4::JointBehaviorRawGenes::set(const Reader * dna)
```

AST · строки 25–48

```
26 Объявляет — std::uint16_t jointGroupCount = dna->getJointGroupCount();
27 Вызывает jointGroups.resize(jointGroupCount, RawJointGroup{memRes})
28 Записывает в jointCount значение dna->getJointCount()
30 Цикл — for (std::uint16_t jntGrpIdx = 0; jntGrpIdx < jointGroupCount; jntGrpIdx++)
31   Объявляет — auto& jointGroup = jointGroups[jntGrpIdx];
33   Объявляет — auto values = dna->getJointGroupValues(jntGrpIdx);
34   Вызывает jointGroup.values.assign(values.begin(), values.end())
36   Объявляет — auto jointIndices = dna->getJointGroupJointIndices(jntGrpIdx);
37   Вызывает jointGroup.jointIndices.assign(jointIndices.begin(), jointIndices.end())
39   Объявляет — auto outIndices = dna->getJointGroupOutputIndices(jntGrpIdx);
40   Вызывает jointGroup.outputIndices.assign(outIndices.begin(), outIndices.end())
42   Объявляет — auto inputIndices = dna->getJointGroupInputIndices(jntGrpIdx);
43   Вызывает jointGroup.inputIndices.assign(inputIndices.begin(), inputIndices.end())
45   Объявляет — auto lods = dna->getJointGroupLODs(jntGrpIdx);
46   Вызывает jointGroup.lods.assign(lods.begin(), lods.end())
```

<a id="sym-66390"></a>

## gs4::JointBehaviorRawGenes::accustomizeJointGroup

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/JointBehaviorRawGenes.cpp, строка 50 · function

```
void gs4::JointBehaviorRawGenes::accustomizeJointGroup(ConstArrayView<std::uint16_t> outputIndicesOther,ConstArrayView<std::uint16_t> lodsOther,std::uint16_t jointGroupIndex)
```

AST · строки 50–72

```
53 Объявляет — RawJointGroup& jointGroup = jointGroups[jointGroupIndex];
55 Объявляет — JointGroupOutputIndicesMerger merger{ConstArrayView<std::uint16_t>{jointGroup.jointIndices}, memRes};
56 Вызывает merger.add(jointGroup)
57 Вызывает merger.add(outputIndicesOther, lodsOther)
59 Объявляет — RawJointGroup accustomedJointGroup{memRes};
60 Вызывает accustomedJointGroup.jointIndices.assign(jointGroup.jointIndices.begin(), jointGroup.jointIndices.end())
61 Вызывает accustomedJointGroup.inputIndices.assign(jointGroup.inputIndices.begin(), jointGroup.inputIndices.end())
62 Вызывает accustomedJointGroup.outputIndices.resize(jointGroup.outputIndices.size() + outputIndicesOther.size())
63 Вызывает accustomedJointGroup.lods.resize(jointGroup.lods.size())
65 Вызывает merger.merge(accustomedJointGroup.outputIndices.begin(), accustomedJointGroup.lods.end())
67 Вызывает accustomedJointGroup.outputIndices.resize(accustomedJointGroup.lods[0])
68 Вызывает accustomedJointGroup.values.resize(accustomedJointGroup.lods[0] * accustomedJointGroup.inputIndices.size())
70 Вызывает copyJointGroupValues(jointGroup, accustomedJointGroup)
71 Записывает в jointGroup значение std::move(accustomedJointGroup)
```

<a id="sym-66391"></a>

## gs4::JointBehaviorRawGenes::accustomize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/JointBehaviorRawGenes.cpp, строка 74 · function

```
void gs4::JointBehaviorRawGenes::accustomize(const VariableWidthMatrix<std::uint16_t> & outputIndicesOther,const VariableWidthMatrix<std::uint16_t> & lodsOther)
```

AST · строки 74–83

```
76 Если (jointGroups.size() == 0)
77   Завершает вызов без значения
80 Цикл — for (std::uint16_t jntGrpIdx = 0; jntGrpIdx < outputIndicesOther.rowCount(); jntGrpIdx++)
81   Вызывает accustomizeJointGroup(outputIndicesOther[jntGrpIdx], lodsOther[jntGrpIdx], jntGrpIdx)
```

<a id="sym-66392"></a>

## gs4::JointBehaviorRawGenes::getJointGroups

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/JointBehaviorRawGenes.cpp, строка 85 · function

```
ConstArrayView<RawJointGroup> gs4::JointBehaviorRawGenes::getJointGroups() const
```

AST · строки 85–87

```
86 Возвращает {jointGroups.data(), jointGroups.size()}
```

<a id="sym-66393"></a>

## gs4::JointBehaviorRawGenes::JointBehaviorRawGenes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/JointBehaviorRawGenes.h, строка 19 · prototype

```
gs4::JointBehaviorRawGenes::JointBehaviorRawGenes(MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0067.md#sym-66388)

<a id="sym-66394"></a>

## gs4::JointBehaviorRawGenes::set

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/JointBehaviorRawGenes.h, строка 21 · prototype

```
void gs4::JointBehaviorRawGenes::set(const Reader * dna)
```

[Разбор связанной реализации](symbols-0067.md#sym-66389)

<a id="sym-66395"></a>

## gs4::JointBehaviorRawGenes::accustomize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/JointBehaviorRawGenes.h, строка 22 · prototype

```
void gs4::JointBehaviorRawGenes::accustomize(const VariableWidthMatrix<std::uint16_t> & outputIndicesOther,const VariableWidthMatrix<std::uint16_t> & lodsOther)
```

[Разбор связанной реализации](symbols-0067.md#sym-66391)

<a id="sym-66396"></a>

## gs4::JointBehaviorRawGenes::accustomizeJointGroup

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/JointBehaviorRawGenes.h, строка 24 · prototype

```
void gs4::JointBehaviorRawGenes::accustomizeJointGroup(ConstArrayView<std::uint16_t> outputIndicesOther,ConstArrayView<std::uint16_t> lodsOther,std::uint16_t jointGroupIndex)
```

[Разбор связанной реализации](symbols-0067.md#sym-66390)

<a id="sym-66397"></a>

## gs4::JointBehaviorRawGenes::getJointGroups

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/JointBehaviorRawGenes.h, строка 28 · prototype

```
ConstArrayView<RawJointGroup> gs4::JointBehaviorRawGenes::getJointGroups() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66392)

<a id="sym-66398"></a>

## gs4::JointGroupOutputIndicesMerger::JointGroupOutputIndicesMerger

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/JointGroupOutputIndicesMerger.h, строка 15 · function

```
gs4::JointGroupOutputIndicesMerger::JointGroupOutputIndicesMerger(ConstArrayView<std::uint16_t> jointIndices_,MemoryResource * memRes_)
```

AST · строки 15–20

```
15 Инициализирует — : memRes{memRes_}, jointIndices{jointIndices_}, outputIndices{memRes_}, lods{memRes_}
19 Пустое тело функции.
```

<a id="sym-66399"></a>

## gs4::JointGroupOutputIndicesMerger::add

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/JointGroupOutputIndicesMerger.h, строка 22 · function

```
void gs4::JointGroupOutputIndicesMerger::add(const RawJointGroup & jointGroup)
```

Передаёт управление add с аргументами ConstArrayView<std::uint16_t>{jointGroup.outputIndices}, ConstArrayView<std::uint16_t>{jointGroup.lods}. Сам вызов записан как отдельная инструкция.

AST · строки 22–24

```
23 Вызывает add(ConstArrayView<std::uint16_t>{jointGroup.outputIndices}, ConstArrayView<std::uint16_t>{jointGroup.lods})
```

<a id="sym-66400"></a>

## gs4::JointGroupOutputIndicesMerger::add

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/JointGroupOutputIndicesMerger.h, строка 26 · function

```
void gs4::JointGroupOutputIndicesMerger::add(ConstArrayView<std::uint16_t> outputIndices_,ConstArrayView<std::uint16_t> lods_)
```

AST · строки 26–29

```
27 Вызывает outputIndices.push_back(outputIndices_)
28 Вызывает lods.push_back(lods_)
```

<a id="sym-66401"></a>

## gs4::JointGroupOutputIndicesMerger::reserve

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/JointGroupOutputIndicesMerger.h, строка 31 · function

```
void gs4::JointGroupOutputIndicesMerger::reserve(std::uint16_t size)
```

AST · строки 31–34

```
32 Вызывает outputIndices.reserve(size)
33 Вызывает lods.reserve(size)
```

<a id="sym-66402"></a>

## gs4::JointGroupOutputIndicesMerger::merge

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/JointGroupOutputIndicesMerger.h, строка 37 · function

```
TOutputIndicesOuputIter gs4::JointGroupOutputIndicesMerger::merge(TOutputIndicesOuputIter outputIndicesIter,ULODReverseOutputIter lodsOnePastLast)
```

AST · строки 37–54

```
38 Объявляет — Vector<ConstArrayView<std::uint16_t>> outputIndicesForLODVec{outputIndices.size(), {}, memRes};
39 Объявляет — ArrayView<ConstArrayView<std::uint16_t>> outputIndicesForLOD{outputIndicesForLODVec};
40 Объявляет — auto maxOutputIndex = static_cast<std::uint16_t>((*std::max_element(jointIndices.begin(), jointIndices.end()) + 1u) * 9u);
42 Объявляет — auto onePastLastAdded = outputIndicesIter;
43 Цикл — for (std::size_t lodIdxPlusOne = lods[0].size(); lodIdxPlusOne > 0; --lodIdxPlusOne)
44   Объявляет — auto lodIdx = static_cast<std::uint16_t>(lodIdxPlusOne - 1u);
46   Цикл — for (std::uint16_t i = 0; i < outputIndices.size(); i++)
47     Записывает в outputIndicesForLOD[i] значение getOutputIndicesIntroducedByLOD(outputIndices[i], lods[i], lodIdx)
49   Записывает в onePastLastAdded значение mergeIndices({outputIndicesForLOD}, maxOutputIndex, onePastLastAdded, memRes)
50   Операция — lodsOnePastLast--
51   Записывает в *lodsOnePastLast значение static_cast<std::uint16_t>(std::distance(outputIndicesIter, onePastLastAdded))
53 Возвращает onePastLastAdded
```

<a id="sym-66403"></a>

## gs4::RawGenes::RawGenes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.cpp, строка 28 · function

```
gs4::RawGenes::RawGenes(MemoryResource * memRes_)
```

AST · строки 28–36

```
28 Инициализирует — : memRes{memRes_}, neutralMeshes{memRes}, vertexCountPerMesh{memRes}, blendShapes{memRes}, jointBehavior{memRes}, neutralJoints{memRes}, skinWeights{memRes}
35 Пустое тело функции.
```

<a id="sym-66404"></a>

## gs4::RawGenes::set

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.cpp, строка 38 · function

```
void gs4::RawGenes::set(const Reader * dna)
```

AST · строки 38–46

```
39 Записывает в neutralMeshes значение getNeutralMeshesFromDNA(dna, memRes)
40 Вызывает blendShapes.set(dna)
41 Вызывает jointBehavior.set(dna)
42 Записывает в neutralJoints значение RawNeutralJoints{dna, memRes}
43 Объявляет — auto getJointParentIndex = std::bind(&dna::DefinitionReader::getJointParentIndex, dna, std::placeholders::_1);
44 Вызывает toWorldSpace(getJointParentIndex, neutralJoints)
45 Записывает в skinWeights значение getSkinWeightFromDNA(dna, memRes)
```

<a id="sym-66405"></a>

## gs4::RawGenes::getNeutralJoints

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.cpp, строка 48 · function

```
const RawVector3Vector & gs4::RawGenes::getNeutralJoints(JointAttribute jointAttribute) const
```

Границы Ctags · строки 48–53

```
49 Если (jointAttribute == JointAttribute::Translation)
50   Возвращает neutralJoints.translations
52 Возвращает neutralJoints.rotations
```

<a id="sym-66406"></a>

## gs4::RawGenes::accustomize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.cpp, строка 55 · function

```
void gs4::RawGenes::accustomize(const GenePoolInterface * genePool)
```

AST · строки 55–58

```
56 Вызывает blendShapes.accustomize(genePool->getBlendShapeTargetVertexIndices())
57 Вызывает jointBehavior.accustomize(genePool->getJointBehaviorOutputIndices(), genePool->getJointBehaviorLODs())
```

<a id="sym-66407"></a>

## gs4::RawGenes::getMeshCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.cpp, строка 60 · function

```
std::uint16_t gs4::RawGenes::getMeshCount() const
```

AST · строки 60–62

```
61 Возвращает static_cast<std::uint16_t>(neutralMeshes.size())
```

<a id="sym-66408"></a>

## gs4::RawGenes::getJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.cpp, строка 64 · function

```
std::uint16_t gs4::RawGenes::getJointCount() const
```

AST · строки 64–66

```
65 Возвращает static_cast<std::uint16_t>(neutralJoints.translations.size())
```

<a id="sym-66409"></a>

## gs4::RawGenes::getVertexCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.cpp, строка 68 · function

```
std::uint32_t gs4::RawGenes::getVertexCount(std::uint16_t meshIndex) const
```

AST · строки 68–73

```
69 Если (meshIndex < neutralMeshes.size())
70   Возвращает static_cast<std::uint16_t>(neutralMeshes[meshIndex].size())
72 Возвращает 0u
```

<a id="sym-66410"></a>

## gs4::RawGenes::getSkinWeightsCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.cpp, строка 75 · function

```
std::uint32_t gs4::RawGenes::getSkinWeightsCount(std::uint16_t meshIndex) const
```

AST · строки 75–80

```
76 Если (meshIndex < skinWeights.size())
77   Возвращает static_cast<std::uint16_t>(skinWeights[meshIndex].size())
79 Возвращает 0u
```

<a id="sym-66411"></a>

## gs4::RawGenes::getNeutralMeshes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.cpp, строка 82 · function

```
ConstArrayView<RawVector3Vector> gs4::RawGenes::getNeutralMeshes() const
```

AST · строки 82–84

```
83 Возвращает {neutralMeshes.data(), neutralMeshes.size()}
```

<a id="sym-66412"></a>

## gs4::RawGenes::getBlendShapeTargets

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.cpp, строка 86 · function

```
const VariableWidthMatrix<RawBlendShapeTarget> & gs4::RawGenes::getBlendShapeTargets() const
```

Возвращает результат blendShapes.getBlendShapeTargets без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–88

```
87 Возвращает blendShapes.getBlendShapeTargets()
```

<a id="sym-66413"></a>

## gs4::RawGenes::getJointGroups

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.cpp, строка 90 · function

```
ConstArrayView<RawJointGroup> gs4::RawGenes::getJointGroups() const
```

Возвращает результат jointBehavior.getJointGroups без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–92

```
91 Возвращает jointBehavior.getJointGroups()
```

<a id="sym-66414"></a>

## gs4::RawGenes::getSkinWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.cpp, строка 94 · function

```
ConstArrayView<Vector<RawVertexSkinWeights>> gs4::RawGenes::getSkinWeights() const
```

AST · строки 94–96

```
95 Возвращает {skinWeights.data(), skinWeights.size()}
```

<a id="sym-66415"></a>

## gs4::RawGenes::RawGenes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.h, строка 22 · prototype

```
gs4::RawGenes::RawGenes(MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0067.md#sym-66403)

<a id="sym-66416"></a>

## gs4::RawGenes::set

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.h, строка 24 · prototype

```
void gs4::RawGenes::set(const Reader * dna)
```

[Разбор связанной реализации](symbols-0067.md#sym-66404)

<a id="sym-66417"></a>

## gs4::RawGenes::getMeshCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.h, строка 26 · prototype

```
std::uint16_t gs4::RawGenes::getMeshCount() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66407)

<a id="sym-66418"></a>

## gs4::RawGenes::getJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.h, строка 27 · prototype

```
std::uint16_t gs4::RawGenes::getJointCount() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66408)

<a id="sym-66419"></a>

## gs4::RawGenes::getVertexCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.h, строка 28 · prototype

```
std::uint32_t gs4::RawGenes::getVertexCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66409)

<a id="sym-66420"></a>

## gs4::RawGenes::getSkinWeightsCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.h, строка 29 · prototype

```
std::uint32_t gs4::RawGenes::getSkinWeightsCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66410)

<a id="sym-66421"></a>

## gs4::RawGenes::getNeutralMeshes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.h, строка 31 · prototype

```
ConstArrayView<RawVector3Vector> gs4::RawGenes::getNeutralMeshes() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66411)

<a id="sym-66422"></a>

## gs4::RawGenes::getBlendShapeTargets

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.h, строка 32 · prototype

```
const VariableWidthMatrix<RawBlendShapeTarget> & gs4::RawGenes::getBlendShapeTargets() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66412)

<a id="sym-66423"></a>

## gs4::RawGenes::getJointGroups

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.h, строка 33 · prototype

```
ConstArrayView<RawJointGroup> gs4::RawGenes::getJointGroups() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66413)

<a id="sym-66424"></a>

## gs4::RawGenes::getNeutralJoints

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.h, строка 34 · prototype

```
const RawVector3Vector & gs4::RawGenes::getNeutralJoints(JointAttribute jointAttribute) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66405)

<a id="sym-66425"></a>

## gs4::RawGenes::getSkinWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.h, строка 35 · prototype

```
ConstArrayView<Vector<RawVertexSkinWeights>> gs4::RawGenes::getSkinWeights() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66414)

<a id="sym-66426"></a>

## gs4::RawGenes::accustomize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenes.h, строка 37 · prototype

```
void gs4::RawGenes::accustomize(const GenePoolInterface * genePool)
```

[Разбор связанной реализации](symbols-0067.md#sym-66406)

<a id="sym-66427"></a>

## gs4::getJointValuesForOutputIndex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenesUtils.h, строка 27 · function

```
ConstArrayView<float> gs4::getJointValuesForOutputIndex(ConstArrayView<std::uint16_t> outputIndices,ConstArrayView<float> values,std::size_t inputCount,std::uint16_t outputIndex)
```

AST · строки 27–39

```
31 Объявляет — auto outIndexIt = std::find(outputIndices.begin(), outputIndices.end(), outputIndex);
32 Объявляет — std::size_t offset = 0u;
33 Объявляет — std::size_t size = 0u;
34 Если (outIndexIt != outputIndices.end())
35   Записывает в offset значение static_cast<std::size_t>(std::distance(outputIndices.begin(), outIndexIt)) * inputCount
36   Записывает в size значение inputCount
38 Возвращает values.subview(offset, size)
```

<a id="sym-66428"></a>

## gs4::getJointValuesForOutputIndex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenesUtils.h, строка 41 · function

```
ConstArrayView<float> gs4::getJointValuesForOutputIndex(const RawJointGroup & jointGroup,std::uint16_t outputIndex)
```

AST · строки 41–46

```
42 Возвращает getJointValuesForOutputIndex(ConstArrayView<std::uint16_t>{jointGroup.outputIndices}, ConstArrayView<float>{jointGroup.values}, jointGroup.inputIndices.size(), outputIndex)
```

<a id="sym-66429"></a>

## gs4::getJointValuesForOutputIndex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenesUtils.h, строка 48 · function

```
ConstArrayView<float> gs4::getJointValuesForOutputIndex(const Reader * dna,std::uint16_t jointGroupIndex,std::uint16_t outputIndex)
```

AST · строки 48–55

```
51 Возвращает getJointValuesForOutputIndex(dna->getJointGroupOutputIndices(jointGroupIndex), dna->getJointGroupValues(jointGroupIndex), dna->getJointGroupInputIndices(jointGroupIndex).size(), outputIndex)
```

<a id="sym-66430"></a>

## gs4::getOutputIndicesIntroducedByLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenesUtils.h, строка 57 · function

```
ConstArrayView<std::uint16_t> gs4::getOutputIndicesIntroducedByLOD(ConstArrayView<std::uint16_t> outputIndices,ConstArrayView<std::uint16_t> lods,std::uint16_t lodIndex)
```

AST · строки 57–65

```
60 Объявляет — std::size_t offset = 0u;
61 Если (lodIndex + 1u < lods.size())
62   Записывает в offset значение lods[lodIndex + 1u]
64 Возвращает outputIndices.subview(offset, lods[lodIndex] - offset)
```

<a id="sym-66431"></a>

## gs4::copyJointGroupValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenesUtils.h, строка 67 · function

```
void gs4::copyJointGroupValues(const RawJointGroup & srcJointGroup,RawJointGroup & destJointGroup)
```

AST · строки 67–75

```
68 Вызывает assert(srcJointGroup.inputIndices.size() == destJointGroup.inputIndices.size())
69 Объявляет — auto insertIt = destJointGroup.values.begin();
70 Цикл — for (std::uint16_t outPos = 0u; outPos < destJointGroup.outputIndices.size(); outPos++)
71   Объявляет — const auto outputIndexValues = getJointValuesForOutputIndex(srcJointGroup, destJointGroup.outputIndices[outPos]);
72   Вызывает safeCopy(outputIndexValues.begin(), outputIndexValues.end(), insertIt, outputIndexValues.size())
73   Вызывает std::advance(insertIt, srcJointGroup.inputIndices.size())
```

<a id="sym-66432"></a>

## gs4::getNeutralMeshesFromDNA

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenesUtils.h, строка 77 · function

```
Vector<RawVector3Vector> gs4::getNeutralMeshesFromDNA(const Reader * dna,MemoryResource * memRes)
```

AST · строки 77–88

```
78 Объявляет — Vector<RawVector3Vector> neutralMeshes{memRes};
79 Объявляет — const std::uint16_t meshCount = dna->getMeshCount();
80 Вызывает neutralMeshes.reserve(meshCount)
81 Цикл — for (std::uint16_t meshIdx = 0u; meshIdx < meshCount; meshIdx++)
82   Объявляет — auto xs = dna->getVertexPositionXs(meshIdx);
83   Объявляет — auto ys = dna->getVertexPositionYs(meshIdx);
84   Объявляет — auto zs = dna->getVertexPositionZs(meshIdx);
85   Вызывает neutralMeshes.emplace_back(xs, ys, zs, memRes)
87 Возвращает neutralMeshes
```

<a id="sym-66433"></a>

## gs4::getNeutralJointsFromDNA

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenesUtils.h, строка 91 · function

```
RawVector3Vector gs4::getNeutralJointsFromDNA(const Reader * dna,MemoryResource * memRes)
```

AST · строки 91–94

```
92 Объявляет — auto values = getJointAttributeValues<JT>(dna);
93 Возвращает {values.Xs, values.Ys, values.Zs, memRes}
```

<a id="sym-66434"></a>

## gs4::getSkinWeightFromDNA

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/rawgenes/RawGenesUtils.h, строка 96 · function

```
Matrix<RawVertexSkinWeights> gs4::getSkinWeightFromDNA(const Reader * dna,MemoryResource * memRes)
```

AST · строки 96–114

```
97 Объявляет — Matrix<RawVertexSkinWeights> skinWeights{memRes};
98 Объявляет — std::uint16_t meshCount = dna->getMeshCount();
99 Вызывает skinWeights.resize(meshCount)
100 Цикл — for (std::uint16_t meshIdx = 0; meshIdx < meshCount; meshIdx++)
101   Объявляет — std::uint32_t vertexCount = dna->getVertexPositionCount(meshIdx);
102   Вызывает skinWeights[meshIdx].resize(vertexCount, RawVertexSkinWeights{memRes})
103   Цикл — for (std::uint16_t vtxIdx = 0; vtxIdx < vertexCount; vtxIdx++)
104     Объявляет — RawVertexSkinWeights& vtxSkinWeights = skinWeights[meshIdx][vtxIdx];
106     Объявляет — auto weights = dna->getSkinWeightsValues(meshIdx, vtxIdx);
107     Вызывает vtxSkinWeights.weights.assign(weights.begin(), weights.end())
109     Объявляет — auto jointIndices = dna->getSkinWeightsJointIndices(meshIdx, vtxIdx);
110     Вызывает vtxSkinWeights.jointIndices.assign(jointIndices.begin(), jointIndices.end())
113 Возвращает skinWeights
```

<a id="sym-66435"></a>

## gs4::__anone1f4828b0111::CompareFloat::operator ()

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Block.h, строка 24 · function

```
bool gs4::__anone1f4828b0111::CompareFloat::operator ()(float a,float b) const
```

AST · строки 24–26

```
25 Возвращает std::abs(a - b) < 0.0001f
```

<a id="sym-66436"></a>

## gs4::XYZBlock::size

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Block.h, строка 37 · function

```
std::uint16_t gs4::XYZBlock::size()
```

AST · строки 37–39

```
38 Возвращает BlockSize
```

<a id="sym-66437"></a>

## gs4::XYZBlock::totalSize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Block.h, строка 41 · function

```
std::uint16_t gs4::XYZBlock::totalSize()
```

AST · строки 41–43

```
42 Возвращает BlockSize * 3u
```

<a id="sym-66438"></a>

## gs4::XYZBlock::operator ==

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Block.h, строка 45 · function

```
bool gs4::XYZBlock::operator ==(const XYZBlock<BlockSize> other) const
```

AST · строки 45–49

```
46 Возвращает std::equal(std::begin(Xs), std::end(Xs), std::begin(other.Xs), CompareFloat{}) && std::equal(std::begin(Ys), std::end(Ys), std::begin(other.Ys), CompareFloat{}) && std::equal(std::begin(Zs), std::end(Zs), std::begin(other.Zs), CompareFloat{})
```

<a id="sym-66439"></a>

## gs4::XYZBlock::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Block.h, строка 52 · function

```
void gs4::XYZBlock::serialize(Archive & archive)
```

AST · строки 52–62

```
53 Перебор — for (auto& x : Xs)
54   Вызывает archive(x)
56 Перебор — for (auto& y : Ys)
57   Вызывает archive(y)
59 Перебор — for (auto& z : Zs)
60   Вызывает archive(z)
```

<a id="sym-66440"></a>

## gs4::VBlock::operator []

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Block.h, строка 69 · function

```
float & gs4::VBlock::operator [](std::size_t index)
```

Границы Ctags · строки 69–72

```
70 Вызывает assert(index < BlockSize)
71 Возвращает v[index]
```

<a id="sym-66441"></a>

## gs4::VBlock::operator []

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Block.h, строка 74 · function

```
const float & gs4::VBlock::operator [](std::size_t index) const
```

Границы Ctags · строки 74–77

```
75 Вызывает assert(index < BlockSize)
76 Возвращает v[index]
```

<a id="sym-66442"></a>

## gs4::VBlock::size

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Block.h, строка 79 · function

```
std::uint16_t gs4::VBlock::size()
```

AST · строки 79–81

```
80 Возвращает BlockSize
```

<a id="sym-66443"></a>

## gs4::VBlock::operator ==

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Block.h, строка 83 · function

```
bool gs4::VBlock::operator ==(const VBlock<BlockSize> & other) const
```

AST · строки 83–85

```
84 Возвращает std::equal(std::begin(v), std::end(v), std::begin(other.v), CompareFloat{})
```

<a id="sym-66444"></a>

## gs4::VBlock::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Block.h, строка 88 · function

```
void gs4::VBlock::serialize(Archive & archive)
```

AST · строки 88–92

```
89 Перебор — for (auto& element : v)
90   Вызывает archive(element)
```

<a id="sym-66445"></a>

## gs4::getPaddedCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/BlockStorage.h, строка 23 · function

```
std::size_t gs4::getPaddedCount(std::size_t count,std::uint16_t blockSize)
```

AST · строки 23–26

```
24 Объявляет — std::size_t remainder = count % blockSize;
25 Возвращает count - remainder + (blockSize * static_cast<std::size_t>(1u && remainder))
```

<a id="sym-66446"></a>

## gs4::getBlockCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/BlockStorage.h, строка 28 · function

```
std::size_t gs4::getBlockCount(std::size_t count)
```

AST · строки 28–31

```
29 Объявляет — constexpr std::uint16_t blockSize = XYZTiledMatrix<16u>::value_type::size();
30 Возвращает count / blockSize + (static_cast<std::size_t>(1u && count % blockSize))
```

<a id="sym-66447"></a>

## gs4::constructWithPadding

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/BlockStorage.h, строка 33 · function

```
RawVector3Vector gs4::constructWithPadding(const RawVector3Vector & elements,MemoryResource * memRes,std::uint16_t blockSize=XYZTiledMatrix<16u>::value_type::size ())
```

AST · строки 33–42

```
36 Объявляет — RawVector3Vector paddedElements{memRes};
37 Вызывает paddedElements.resize(getPaddedCount(elements.size(), blockSize))
38 Вызывает safeCopy(elements.xs.begin(), elements.xs.end(), paddedElements.xs.begin(), paddedElements.xs.size())
39 Вызывает safeCopy(elements.ys.begin(), elements.ys.end(), paddedElements.ys.begin(), paddedElements.ys.size())
40 Вызывает safeCopy(elements.zs.begin(), elements.zs.end(), paddedElements.zs.begin(), paddedElements.zs.size())
41 Возвращает paddedElements
```

<a id="sym-66448"></a>

## gs4::BlockSplicer::splice

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/BlockStorage.h, строка 47 · function

```
void gs4::BlockSplicer::splice(Matrix2DView<const XYZBlock<16u>> dnas,Matrix2DView<const VBlock<16u>> weights,ConstArrayView<std::uint16_t> dnaIndices,Vec3VectorView result,float scale)
```

AST · строки 47–101

```
52 Операция — using TF256 = typename GetTF256<CT>::type;
53 Объявляет — float* destX = result.Xs.data();
54 Объявляет — float* destY = result.Ys.data();
55 Объявляет — float* destZ = result.Zs.data();
56 Объявляет — const TF256 scale256(scale);
58 Цикл — for (std::uint32_t blockIdx = 0; blockIdx < weights.rowCount(); blockIdx++)
59   Объявляет — auto sumX0 = TF256::fromAlignedSource(destX);
60   Объявляет — auto sumX1 = TF256::fromAlignedSource(destX + 8u);
62   Объявляет — auto sumY0 = TF256::fromAlignedSource(destY);
63   Объявляет — auto sumY1 = TF256::fromAlignedSource(destY + 8u);
65   Объявляет — auto sumZ0 = TF256::fromAlignedSource(destZ);
66   Объявляет — auto sumZ1 = TF256::fromAlignedSource(destZ + 8u);
68   Объявляет — auto weightBlock = weights[blockIdx];
69   Объявляет — auto dnaBlock = dnas[blockIdx];
71   Перебор — for (std::uint16_t dnaIdx : dnaIndices)
72     Объявляет — const auto& weight = weightBlock[dnaIdx];
73     Объявляет — const auto& dna = dnaBlock[dnaIdx];
75     Объявляет — const auto weight0 = scale256 * TF256::fromAlignedSource(weight.v);
76     Объявляет — const auto weight2 = scale256 * TF256::fromAlignedSource(weight.v + 8u);
78     Обновляет sumX0 операцией += с TF256::fromAlignedSource(dna.Xs) * weight0
79     Обновляет sumX1 операцией += с TF256::fromAlignedSource(dna.Xs + 8u) * weight2
81     Обновляет sumY0 операцией += с TF256::fromAlignedSource(dna.Ys) * weight0
82     Обновляет sumY1 операцией += с TF256::fromAlignedSource(dna.Ys + 8u) * weight2
84     Обновляет sumZ0 операцией += с TF256::fromAlignedSource(dna.Zs) * weight0
85     Обновляет sumZ1 операцией += с TF256::fromAlignedSource(dna.Zs + 8u) * weight2
88   Вызывает sumX0.alignedStore(destX)
89   Вызывает sumX1.alignedStore(destX + 8u)
91   Вызывает sumY0.alignedStore(destY)
92   Вызывает sumY1.alignedStore(destY + 8u)
94   Вызывает sumZ0.alignedStore(destZ)
95   Вызывает sumZ1.alignedStore(destZ + 8u)
97   Обновляет destX операцией += с 16u
98   Обновляет destY операцией += с 16u
99   Обновляет destZ операцией += с 16u
```

<a id="sym-66449"></a>

## gs4::BlockSplicer::splice

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/BlockStorage.h, строка 107 · function

```
void gs4::BlockSplicer::splice(Matrix2DView<const XYZBlock<16u>> dnas,Matrix2DView<const VBlock<16u>> weights,ConstArrayView<std::uint16_t> dnaIndices,Vec3VectorView result,float scale)
```

AST · строки 107–181

```
112 Операция — using TF128 = typename GetTF128<CalculationType::SSE>::type;
113 Объявляет — float* destX = result.Xs.data();
114 Объявляет — float* destY = result.Ys.data();
115 Объявляет — float* destZ = result.Zs.data();
116 Объявляет — const TF128 scale128(scale);
118 Цикл — for (std::uint32_t blockIdx = 0; blockIdx < weights.rowCount(); blockIdx++)
119   Объявляет — auto sumX0 = TF128::fromAlignedSource(destX);
120   Объявляет — auto sumX1 = TF128::fromAlignedSource(destX + 4u);
121   Объявляет — auto sumX2 = TF128::fromAlignedSource(destX + 8u);
122   Объявляет — auto sumX3 = TF128::fromAlignedSource(destX + 12u);
124   Объявляет — auto sumY0 = TF128::fromAlignedSource(destY);
125   Объявляет — auto sumY1 = TF128::fromAlignedSource(destY + 4u);
126   Объявляет — auto sumY2 = TF128::fromAlignedSource(destY + 8u);
127   Объявляет — auto sumY3 = TF128::fromAlignedSource(destY + 12u);
129   Объявляет — auto sumZ0 = TF128::fromAlignedSource(destZ);
130   Объявляет — auto sumZ1 = TF128::fromAlignedSource(destZ + 4u);
131   Объявляет — auto sumZ2 = TF128::fromAlignedSource(destZ + 8u);
132   Объявляет — auto sumZ3 = TF128::fromAlignedSource(destZ + 12u);
134   Объявляет — auto weightBlock = weights[blockIdx];
135   Объявляет — auto dnaBlock = dnas[blockIdx];
137   Перебор — for (std::uint16_t dnaIdx : dnaIndices)
138     Объявляет — const auto& weight = weightBlock[dnaIdx];
139     Объявляет — const auto& dna = dnaBlock[dnaIdx];
141     Объявляет — const auto weight0 = scale128 * TF128::fromAlignedSource(weight.v);
142     Объявляет — const auto weight1 = scale128 * TF128::fromAlignedSource(weight.v + 4u);
143     Объявляет — const auto weight2 = scale128 * TF128::fromAlignedSource(weight.v + 8u);
144     Объявляет — const auto weight3 = scale128 * TF128::fromAlignedSource(weight.v + 12u);
146     Обновляет sumX0 операцией += с TF128::fromAlignedSource(dna.Xs) * weight0
147     Обновляет sumX1 операцией += с TF128::fromAlignedSource(dna.Xs + 4u) * weight1
148     Обновляет sumX2 операцией += с TF128::fromAlignedSource(dna.Xs + 8u) * weight2
149     Обновляет sumX3 операцией += с TF128::fromAlignedSource(dna.Xs + 12u) * weight3
151     Обновляет sumY0 операцией += с TF128::fromAlignedSource(dna.Ys) * weight0
152     Обновляет sumY1 операцией += с TF128::fromAlignedSource(dna.Ys + 4u) * weight1
153     Обновляет sumY2 операцией += с TF128::fromAlignedSource(dna.Ys + 8u) * weight2
154     Обновляет sumY3 операцией += с TF128::fromAlignedSource(dna.Ys + 12u) * weight3
156     Обновляет sumZ0 операцией += с TF128::fromAlignedSource(dna.Zs) * weight0
157     Обновляет sumZ1 операцией += с TF128::fromAlignedSource(dna.Zs + 4u) * weight1
158     Обновляет sumZ2 операцией += с TF128::fromAlignedSource(dna.Zs + 8u) * weight2
159     Обновляет sumZ3 операцией += с TF128::fromAlignedSource(dna.Zs + 12u) * weight3
162   Вызывает sumX0.alignedStore(destX)
163   Вызывает sumX1.alignedStore(destX + 4u)
164   Вызывает sumX2.alignedStore(destX + 8u)
165   Вызывает sumX3.alignedStore(destX + 12u)
167   Вызывает sumY0.alignedStore(destY)
168   Вызывает sumY1.alignedStore(destY + 4u)
169   Вызывает sumY2.alignedStore(destY + 8u)
170   Вызывает sumY3.alignedStore(destY + 12u)
172   Вызывает sumZ0.alignedStore(destZ)
173   Вызывает sumZ1.alignedStore(destZ + 4u)
174   Вызывает sumZ2.alignedStore(destZ + 8u)
175   Вызывает sumZ3.alignedStore(destZ + 12u)
177   Обновляет destX операцией += с 16u
178   Обновляет destY операцией += с 16u
179   Обновляет destZ операцией += с 16u
```

<a id="sym-66450"></a>

## gs4::ExpectedValue::ExpectedValue

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/ExpectedValue.h, строка 12 · function

```
gs4::ExpectedValue::ExpectedValue(const T & value)
```

AST · строки 12–15

```
12 Инициализирует — : expected{value}, got{}
14 Пустое тело функции.
```

<a id="sym-66451"></a>

## gs4::ExpectedValue::load

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/ExpectedValue.h, строка 18 · function

```
void gs4::ExpectedValue::load(Archive & archive)
```

AST · строки 18–21

```
19 Вызывает archive.label("value")
20 Вызывает archive(got)
```

<a id="sym-66452"></a>

## gs4::ExpectedValue::save

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/ExpectedValue.h, строка 24 · function

```
void gs4::ExpectedValue::save(Archive & archive)
```

AST · строки 24–28

```
25 Вызывает archive.label("value")
26 Вызывает archive(expected)
27 Записывает в got значение expected
```

<a id="sym-66453"></a>

## gs4::ExpectedValue::matches

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/ExpectedValue.h, строка 30 · function

```
bool gs4::ExpectedValue::matches() const
```

AST · строки 30–32

```
31 Возвращает (expected == got)
```

<a id="sym-66454"></a>

## gs4::Matrix2D::Matrix2D

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 48 · function

```
gs4::Matrix2D::Matrix2D(const allocator_type & alloc)
```

AST · строки 48–52

```
48 Инициализирует — : rows{}, columns{}, values{alloc}
51 Пустое тело функции.
```

<a id="sym-66455"></a>

## gs4::Matrix2D::Matrix2D

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 54 · function

```
gs4::Matrix2D::Matrix2D(index_type rows_,index_type columns_,const allocator_type & alloc)
```

AST · строки 54–59

```
54 Инициализирует — : rows{rows_}, columns{columns_}, values{rows * columns, value_type{}, alloc}
57 Пустое тело функции.
```

<a id="sym-66456"></a>

## gs4::Matrix2D::Matrix2D

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 61 · function

```
gs4::Matrix2D::Matrix2D(index_type rows_,index_type columns_,const_reference initial,const allocator_type & alloc)
```

AST · строки 61–65

```
61 Инициализирует — : rows{rows_}, columns{columns_}, values{rows_ * columns_, initial, alloc}
64 Пустое тело функции.
```

<a id="sym-66457"></a>

## gs4::Matrix2D::Matrix2D

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 67 · function

```
gs4::Matrix2D::Matrix2D(const Matrix2D & rhs,const allocator_type & alloc)
```

AST · строки 67–71

```
67 Инициализирует — : rows{rhs.rows}, columns{rhs.columns}, values{rhs.values.data(), rhs.values.size(), alloc}
70 Пустое тело функции.
```

<a id="sym-66458"></a>

## gs4::Matrix2D::~Matrix2D

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 73 · prototype

```
gs4::Matrix2D::~Matrix2D()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66459"></a>

## gs4::Matrix2D::Matrix2D

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 75 · prototype

```
gs4::Matrix2D::Matrix2D(const Matrix2D &)
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66460"></a>

## gs4::Matrix2D::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 76 · prototype

```
Matrix2D & gs4::Matrix2D::operator =(const Matrix2D &)
```

Явное объявление · строки 76–76

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-66461"></a>

## gs4::Matrix2D::Matrix2D

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 78 · prototype

```
gs4::Matrix2D::Matrix2D(Matrix2D &&)
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66462"></a>

## gs4::Matrix2D::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 79 · prototype

```
Matrix2D & gs4::Matrix2D::operator =(Matrix2D &&)
```

Явное объявление · строки 79–79

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-66463"></a>

## gs4::Matrix2D::operator []

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 81 · function

```
slice_type gs4::Matrix2D::operator [](index_type row)
```

AST · строки 81–84

```
82 Вызывает assert(row < rowCount())
83 Возвращает {rowAt(row), columnCount()}
```

<a id="sym-66464"></a>

## gs4::Matrix2D::operator []

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 86 · function

```
const_slice_type gs4::Matrix2D::operator [](index_type row) const
```

AST · строки 86–89

```
87 Вызывает assert(row < rowCount())
88 Возвращает {rowAt(row), columnCount()}
```

<a id="sym-66465"></a>

## gs4::Matrix2D::rowCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 91 · function

```
index_type gs4::Matrix2D::rowCount() const
```

AST · строки 91–93

```
92 Возвращает rows
```

<a id="sym-66466"></a>

## gs4::Matrix2D::columnCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 95 · function

```
index_type gs4::Matrix2D::columnCount() const
```

AST · строки 95–97

```
96 Возвращает columns
```

<a id="sym-66467"></a>

## gs4::Matrix2D::size

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 99 · function

```
std::size_t gs4::Matrix2D::size() const
```

Возвращает результат values.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–101

```
100 Возвращает values.size()
```

<a id="sym-66468"></a>

## gs4::Matrix2D::data

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 103 · function

```
pointer gs4::Matrix2D::data()
```

Возвращает результат values.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–105

```
104 Возвращает values.data()
```

<a id="sym-66469"></a>

## gs4::Matrix2D::data

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 107 · function

```
const_pointer gs4::Matrix2D::data() const
```

Возвращает результат values.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–109

```
108 Возвращает values.data()
```

<a id="sym-66470"></a>

## gs4::Matrix2D::getAllocator

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 111 · function

```
allocator_type gs4::Matrix2D::getAllocator() const
```

Возвращает результат values.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–113

```
112 Возвращает values.get_allocator()
```

<a id="sym-66471"></a>

## gs4::Matrix2D::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 116 · function

```
void gs4::Matrix2D::serialize(Archive & archive)
```

Передаёт управление archive с аргументами rows, columns, values. Сам вызов записан как отдельная инструкция.

AST · строки 116–118

```
117 Вызывает archive(rows, columns, values)
```

<a id="sym-66472"></a>

## gs4::Matrix2D::rowAt

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 121 · function

```
pointer gs4::Matrix2D::rowAt(index_type index)
```

AST · строки 121–123

```
122 Возвращает const_cast<pointer>(const_cast<const Matrix2D*>(this)->rowAt(index))
```

<a id="sym-66473"></a>

## gs4::Matrix2D::rowAt

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 125 · function

```
const_pointer gs4::Matrix2D::rowAt(index_type index) const
```

AST · строки 125–127

```
126 Возвращает values.data() + (index * columnCount())
```

<a id="sym-66474"></a>

## gs4::Matrix2DView::Matrix2DView

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 154 · function

```
gs4::Matrix2DView::Matrix2DView(pointer ptr_,index_type rows_,index_type columns_)
```

AST · строки 154–158

```
154 Инициализирует — : ptr{ptr_}, rows{rows_}, columns{columns_}
157 Пустое тело функции.
```

<a id="sym-66475"></a>

## gs4::Matrix2DView::Matrix2DView

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 161 · function

```
gs4::Matrix2DView::Matrix2DView(const Matrix2D<U,Allocator> & matrix)
```

AST · строки 161–165

```
161 Инициализирует — : ptr{matrix.data()}, rows{matrix.rowCount()}, columns{matrix.columnCount()}
164 Пустое тело функции.
```

<a id="sym-66476"></a>

## gs4::Matrix2DView::Matrix2DView

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 168 · function

```
gs4::Matrix2DView::Matrix2DView(Matrix2D<U,Allocator> & matrix)
```

AST · строки 168–172

```
168 Инициализирует — : ptr{matrix.data()}, rows{matrix.rowCount()}, columns{matrix.columnCount()}
171 Пустое тело функции.
```

<a id="sym-66477"></a>

## gs4::Matrix2DView::~Matrix2DView

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 174 · prototype

```
gs4::Matrix2DView::~Matrix2DView()
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66478"></a>

## gs4::Matrix2DView::Matrix2DView

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 176 · function

```
gs4::Matrix2DView::Matrix2DView(const Matrix2DView & other)
```

AST · строки 176–180

```
176 Инициализирует — : ptr{other.ptr}, rows{other.rowCount()}, columns{other.columnCount()}
179 Пустое тело функции.
```

<a id="sym-66479"></a>

## gs4::Matrix2DView::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 182 · prototype

```
Matrix2DView & gs4::Matrix2DView::operator =(const Matrix2DView &)
```

Явное объявление · строки 182–182

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-66480"></a>

## gs4::Matrix2DView::Matrix2DView

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 184 · prototype

```
gs4::Matrix2DView::Matrix2DView(Matrix2DView &&)
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66481"></a>

## gs4::Matrix2DView::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 185 · prototype

```
Matrix2DView & gs4::Matrix2DView::operator =(Matrix2DView &&)
```

Явное объявление · строки 185–185

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-66482"></a>

## gs4::Matrix2DView::rowCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 187 · function

```
index_type gs4::Matrix2DView::rowCount() const
```

AST · строки 187–189

```
188 Возвращает rows
```

<a id="sym-66483"></a>

## gs4::Matrix2DView::columnCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 191 · function

```
index_type gs4::Matrix2DView::columnCount() const
```

AST · строки 191–193

```
192 Возвращает columns
```

<a id="sym-66484"></a>

## gs4::Matrix2DView::size

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 195 · function

```
std::size_t gs4::Matrix2DView::size() const
```

AST · строки 195–197

```
196 Возвращает rowCount() * columnCount()
```

<a id="sym-66485"></a>

## gs4::Matrix2DView::operator []

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 199 · function

```
slice_type gs4::Matrix2DView::operator [](index_type row)
```

AST · строки 199–202

```
200 Вызывает assert(row < rowCount())
201 Возвращает {rowAt(row), columnCount()}
```

<a id="sym-66486"></a>

## gs4::Matrix2DView::operator []

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 204 · function

```
const_slice_type gs4::Matrix2DView::operator [](index_type row) const
```

AST · строки 204–207

```
205 Вызывает assert(row < rowCount())
206 Возвращает {rowAt(row), columnCount()}
```

<a id="sym-66487"></a>

## gs4::Matrix2DView::data

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 209 · function

```
pointer gs4::Matrix2DView::data()
```

AST · строки 209–211

```
210 Возвращает ptr
```

<a id="sym-66488"></a>

## gs4::Matrix2DView::data

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 213 · function

```
const_pointer gs4::Matrix2DView::data() const
```

AST · строки 213–215

```
214 Возвращает ptr
```

<a id="sym-66489"></a>

## gs4::Matrix2DView::rowAt

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 218 · function

```
pointer gs4::Matrix2DView::rowAt(index_type index)
```

AST · строки 218–220

```
219 Возвращает const_cast<pointer>(const_cast<const Matrix2DView*>(this)->rowAt(index))
```

<a id="sym-66490"></a>

## gs4::Matrix2DView::rowAt

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 222 · function

```
const_pointer gs4::Matrix2DView::rowAt(index_type index) const
```

AST · строки 222–224

```
223 Возвращает ptr + (index * columnCount())
```

<a id="sym-66491"></a>

## gs4::Matrix3D::Matrix3D

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 250 · function

```
gs4::Matrix3D::Matrix3D(const allocator_type & allocator_)
```

AST · строки 250–252

```
250 Инициализирует — : Matrix3D{0u, 0u, 0u, allocator_}
251 Пустое тело функции.
```

<a id="sym-66492"></a>

## gs4::Matrix3D::Matrix3D

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 254 · function

```
gs4::Matrix3D::Matrix3D(index_type zCount,index_type yCount,index_type xCount,allocator_type allocator_)
```

AST · строки 254–259

```
254 Инициализирует — : values{zCount * yCount * xCount, value_type{}, allocator_}, z{zCount}, y{yCount}, x{xCount}
258 Пустое тело функции.
```

<a id="sym-66493"></a>

## gs4::Matrix3D::Matrix3D

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 261 · function

```
gs4::Matrix3D::Matrix3D(const Matrix3D & rhs,const allocator_type & allocator_)
```

AST · строки 261–266

```
261 Инициализирует — : values{rhs.values.data(), rhs.values.size(), allocator_}, z{rhs.zCount()}, y{rhs.yCount()}, x{rhs.xCount()}
265 Пустое тело функции.
```

<a id="sym-66494"></a>

## gs4::Matrix3D::Matrix3D

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 268 · function

```
gs4::Matrix3D::Matrix3D(const Matrix3D & rhs)
```

AST · строки 268–273

```
268 Инициализирует — : values{rhs.values}, z{rhs.zCount()}, y{rhs.yCount()}, x{rhs.xCount()}
272 Пустое тело функции.
```

<a id="sym-66495"></a>

## gs4::Matrix3D::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 275 · function

```
Matrix3D & gs4::Matrix3D::operator =(const Matrix3D & rhs)
```

Границы Ctags · строки 275–279

```
276 Объявляет — Matrix3D tmp{rhs};
277 Записывает в *this значение std::move(tmp)
278 Возвращает *this
```

<a id="sym-66496"></a>

## gs4::Matrix3D::Matrix3D

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 281 · prototype

```
gs4::Matrix3D::Matrix3D(Matrix3D && rhs)
```

Явное объявление · строки 281–281

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66497"></a>

## gs4::Matrix3D::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 282 · prototype

```
Matrix3D & gs4::Matrix3D::operator =(Matrix3D && rhs)
```

Явное объявление · строки 282–282

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-66498"></a>

## gs4::Matrix3D::zCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 284 · function

```
index_type gs4::Matrix3D::zCount() const
```

AST · строки 284–286

```
285 Возвращает z
```

<a id="sym-66499"></a>

## gs4::Matrix3D::yCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 288 · function

```
index_type gs4::Matrix3D::yCount() const
```

AST · строки 288–290

```
289 Возвращает y
```

<a id="sym-66500"></a>

## gs4::Matrix3D::xCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 292 · function

```
index_type gs4::Matrix3D::xCount() const
```

AST · строки 292–294

```
293 Возвращает x
```

<a id="sym-66501"></a>

## gs4::Matrix3D::size

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 296 · function

```
std::size_t gs4::Matrix3D::size() const
```

AST · строки 296–298

```
297 Возвращает z * y * x
```

<a id="sym-66502"></a>

## gs4::Matrix3D::operator []

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 300 · function

```
slice_type gs4::Matrix3D::operator [](index_type zi)
```

AST · строки 300–303

```
301 Вызывает assert(zi < zCount())
302 Возвращает {xAt(zi), yCount(), xCount()}
```

<a id="sym-66503"></a>

## gs4::Matrix3D::operator []

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 305 · function

```
const_slice_type gs4::Matrix3D::operator [](index_type zi) const
```

AST · строки 305–308

```
306 Вызывает assert(zi < zCount())
307 Возвращает {xAt(zi), yCount(), xCount()}
```

<a id="sym-66504"></a>

## gs4::Matrix3D::data

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 310 · function

```
pointer gs4::Matrix3D::data()
```

Возвращает результат values.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–312

```
311 Возвращает values.data()
```

<a id="sym-66505"></a>

## gs4::Matrix3D::data

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 314 · function

```
const_pointer gs4::Matrix3D::data() const
```

Возвращает результат values.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–316

```
315 Возвращает values.data()
```

<a id="sym-66506"></a>

## gs4::Matrix3D::getAllocator

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 318 · function

```
allocator_type gs4::Matrix3D::getAllocator() const
```

Возвращает результат values.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–320

```
319 Возвращает values.get_allocator()
```

<a id="sym-66507"></a>

## gs4::Matrix3D::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 323 · function

```
void gs4::Matrix3D::serialize(Archive & archive)
```

Передаёт управление archive с аргументами values, z, y, x. Сам вызов записан как отдельная инструкция.

AST · строки 323–325

```
324 Вызывает archive(values, z, y, x)
```

<a id="sym-66508"></a>

## gs4::Matrix3D::xAt

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 328 · function

```
pointer gs4::Matrix3D::xAt(index_type zi)
```

AST · строки 328–330

```
329 Возвращает const_cast<pointer>(const_cast<const Matrix3D*>(this)->xAt(zi))
```

<a id="sym-66509"></a>

## gs4::Matrix3D::xAt

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Matrix.h, строка 332 · function

```
const_pointer gs4::Matrix3D::xAt(index_type zi) const
```

AST · строки 332–334

```
333 Возвращает data() + (zi * yCount() * xCount())
```

<a id="sym-66510"></a>

## gs4::makePImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/PImplExtractor.h, строка 12 · function

```
ScopedPtr<T,FactoryDestroy<T>> gs4::makePImpl(Args &&...args)
```

AST · строки 12–14

```
13 Возвращает ScopedPtr<T, FactoryDestroy<T>>{FactoryCreate<T>{}(std::forward<Args>(args)...)}
```

<a id="sym-66511"></a>

## gs4::PImplExtractor::get

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/PImplExtractor.h, строка 35 · function

```
const_impl_ptr gs4::PImplExtractor::get(const_wrapper_reference holder)
```

Возвращает результат holder.pImpl.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–37

```
36 Возвращает holder.pImpl.get()
```

<a id="sym-66512"></a>

## gs4::PImplExtractor::get

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/PImplExtractor.h, строка 39 · function

```
impl_ptr gs4::PImplExtractor::get(wrapper_reference holder)
```

AST · строки 39–41

```
40 Возвращает const_cast<impl_ptr>(get(const_cast<const_wrapper_reference>(holder)))
```

<a id="sym-66513"></a>

## gs4::PImplExtractor::get

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/PImplExtractor.h, строка 43 · function

```
const_impl_ptr gs4::PImplExtractor::get(const_wrapper_ptr holder)
```

Возвращает результат holder->pImpl.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–45

```
44 Возвращает holder->pImpl.get()
```

<a id="sym-66514"></a>

## gs4::PImplExtractor::get

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/PImplExtractor.h, строка 47 · function

```
impl_ptr gs4::PImplExtractor::get(wrapper_ptr holder)
```

AST · строки 47–49

```
48 Возвращает const_cast<impl_ptr>(get(const_cast<const_wrapper_ptr>(holder)))
```

<a id="sym-66515"></a>

## gs4::PImplExtractor::get

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/PImplExtractor.h, строка 52 · function

```
const_impl_ptr gs4::PImplExtractor::get(const_wrapper_smart_ptr<TDestroyer> & holder)
```

AST · строки 52–54

```
53 Возвращает holder.get()->pImpl.get()
```

<a id="sym-66516"></a>

## gs4::PImplExtractor::get

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/PImplExtractor.h, строка 57 · function

```
impl_ptr gs4::PImplExtractor::get(wrapper_smart_ptr<TDestroyer> & holder)
```

AST · строки 57–59

```
58 Возвращает holder.get()->pImpl.get()
```

<a id="sym-66517"></a>

## gs4::Signature::Signature

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Signature.h, строка 17 · function

```
gs4::Signature::Signature(SignatureValueType bytes)
```

AST · строки 17–19

```
17 Инициализирует — : value{bytes}
18 Пустое тело функции.
```

<a id="sym-66518"></a>

## gs4::Signature::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Signature.h, строка 22 · function

```
void gs4::Signature::serialize(Archive & archive)
```

AST · строки 22–25

```
23 Вызывает archive.label("data")
24 Вызывает archive(value)
```

<a id="sym-66519"></a>

## gs4::Signature::matches

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Signature.h, строка 27 · function

```
bool gs4::Signature::matches() const
```

Возвращает результат value.matches без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–29

```
28 Возвращает value.matches()
```

<a id="sym-66520"></a>

## gs4::VariableWidthMatrix::Iterator::Iterator

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 48 · function

```
gs4::VariableWidthMatrix::Iterator::Iterator(const_pointer valuesPtr_,Vector<index_type>::const_iterator indicesIter_)
```

AST · строки 48–51

```
48 Инициализирует — : indicesIter{indicesIter_}, valuesPtr{valuesPtr_}
50 Пустое тело функции.
```

<a id="sym-66521"></a>

## gs4::VariableWidthMatrix::Iterator::operator *

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 53 · function

```
ConstArrayView<T> gs4::VariableWidthMatrix::Iterator::operator *() const
```

AST · строки 53–57

```
54 Объявляет — auto ptr = valuesPtr + (*indicesIter);
55 Объявляет — auto sz = *(indicesIter + 1) - (*indicesIter);
56 Возвращает {ptr, sz}
```

<a id="sym-66522"></a>

## gs4::VariableWidthMatrix::Iterator::operator ++

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 59 · function

```
Iterator & gs4::VariableWidthMatrix::Iterator::operator ++()
```

Границы Ctags · строки 59–62

```
60 Операция — indicesIter++
61 Возвращает *this
```

<a id="sym-66523"></a>

## gs4::VariableWidthMatrix::Iterator::operator ++

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 64 · function

```
Iterator gs4::VariableWidthMatrix::Iterator::operator ++(int)
```

AST · строки 64–68

```
65 Объявляет — Iterator tmp = *this;
66 Операция — ++(*this)
67 Возвращает tmp
```

<a id="sym-66524"></a>

## gs4::VariableWidthMatrix::Iterator::operator --

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 70 · function

```
Iterator & gs4::VariableWidthMatrix::Iterator::operator --()
```

Границы Ctags · строки 70–73

```
71 Операция — indicesIter--
72 Возвращает *this
```

<a id="sym-66525"></a>

## gs4::VariableWidthMatrix::Iterator::operator --

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 75 · function

```
Iterator gs4::VariableWidthMatrix::Iterator::operator --(int)
```

AST · строки 75–79

```
76 Объявляет — Iterator tmp = *this;
77 Операция — --(*this)
78 Возвращает tmp
```

<a id="sym-66526"></a>

## gs4::VariableWidthMatrix::operator ==

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 81 · function

```
bool gs4::VariableWidthMatrix::operator ==(const Iterator & a,const Iterator & b)
```

AST · строки 81–83

```
82 Возвращает a.indicesIter == b.indicesIter && a.valuesPtr == b.valuesPtr
```

<a id="sym-66527"></a>

## gs4::VariableWidthMatrix::operator !=

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 85 · function

```
bool gs4::VariableWidthMatrix::operator !=(const Iterator & a,const Iterator & b)
```

AST · строки 85–87

```
86 Возвращает !(a == b)
```

<a id="sym-66528"></a>

## gs4::VariableWidthMatrix::VariableWidthMatrix

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 95 · function

```
gs4::VariableWidthMatrix::VariableWidthMatrix(const allocator_type & allocator)
```

AST · строки 95–98

```
95 Инициализирует — : rowIndices{1u, static_cast<index_type>(0), allocator}, values{allocator}
97 Пустое тело функции.
```

<a id="sym-66529"></a>

## gs4::VariableWidthMatrix::VariableWidthMatrix

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 100 · function

```
gs4::VariableWidthMatrix::VariableWidthMatrix(const VariableWidthMatrix & rhs,const allocator_type & alloc)
```

AST · строки 100–103

```
100 Инициализирует — : rowIndices{rhs.rowIndices, alloc}, values{rhs.values, alloc}
102 Пустое тело функции.
```

<a id="sym-66530"></a>

## gs4::VariableWidthMatrix::VariableWidthMatrix

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 105 · function

```
gs4::VariableWidthMatrix::VariableWidthMatrix(VariableWidthMatrix && rhs,const allocator_type & alloc)
```

AST · строки 105–108

```
105 Инициализирует — : rowIndices{rhs.rowIndices, alloc}, values{std::move(rhs.values), alloc}
107 Пустое тело функции.
```

<a id="sym-66531"></a>

## gs4::VariableWidthMatrix::VariableWidthMatrix

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 110 · prototype

```
gs4::VariableWidthMatrix::VariableWidthMatrix(const VariableWidthMatrix &)
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66532"></a>

## gs4::VariableWidthMatrix::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 111 · prototype

```
VariableWidthMatrix & gs4::VariableWidthMatrix::operator =(const VariableWidthMatrix &)
```

Явное объявление · строки 111–111

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-66533"></a>

## gs4::VariableWidthMatrix::VariableWidthMatrix

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 113 · prototype

```
gs4::VariableWidthMatrix::VariableWidthMatrix(VariableWidthMatrix &&)
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66534"></a>

## gs4::VariableWidthMatrix::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 114 · prototype

```
VariableWidthMatrix & gs4::VariableWidthMatrix::operator =(VariableWidthMatrix &&)
```

Явное объявление · строки 114–114

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-66535"></a>

## gs4::VariableWidthMatrix::~VariableWidthMatrix

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 116 · prototype

```
gs4::VariableWidthMatrix::~VariableWidthMatrix()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66536"></a>

## gs4::VariableWidthMatrix::operator []

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 118 · function

```
slice_type gs4::VariableWidthMatrix::operator [](index_type row)
```

AST · строки 118–121

```
119 Вызывает assert(row < rowCount())
120 Возвращает {rowAt(row), columnCount(row)}
```

<a id="sym-66537"></a>

## gs4::VariableWidthMatrix::operator []

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 123 · function

```
const_slice_type gs4::VariableWidthMatrix::operator [](index_type row) const
```

AST · строки 123–126

```
124 Вызывает assert(row < rowCount())
125 Возвращает {rowAt(row), columnCount(row)}
```

<a id="sym-66538"></a>

## gs4::VariableWidthMatrix::rowCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 128 · function

```
index_type gs4::VariableWidthMatrix::rowCount() const
```

AST · строки 128–130

```
129 Возвращает rowIndices.size() - 1u
```

<a id="sym-66539"></a>

## gs4::VariableWidthMatrix::columnCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 132 · function

```
index_type gs4::VariableWidthMatrix::columnCount(index_type row) const
```

AST · строки 132–135

```
133 Вызывает assert(row < rowCount())
134 Возвращает rowIndices[row + 1] - rowIndices[row]
```

<a id="sym-66540"></a>

## gs4::VariableWidthMatrix::size

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 137 · function

```
std::size_t gs4::VariableWidthMatrix::size() const
```

Возвращает результат values.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–139

```
138 Возвращает values.size()
```

<a id="sym-66541"></a>

## gs4::VariableWidthMatrix::data

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 141 · function

```
pointer gs4::VariableWidthMatrix::data()
```

Возвращает результат values.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–143

```
142 Возвращает values.data()
```

<a id="sym-66542"></a>

## gs4::VariableWidthMatrix::data

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 145 · function

```
const_pointer gs4::VariableWidthMatrix::data() const
```

Возвращает результат values.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–147

```
146 Возвращает values.data()
```

<a id="sym-66543"></a>

## gs4::VariableWidthMatrix::getAllocator

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 149 · function

```
allocator_type gs4::VariableWidthMatrix::getAllocator() const
```

Возвращает результат values.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–151

```
150 Возвращает values.get_allocator()
```

<a id="sym-66544"></a>

## gs4::VariableWidthMatrix::appendRow

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 153 · function

```
void gs4::VariableWidthMatrix::appendRow(const_slice_type row)
```

AST · строки 153–156

```
154 Вызывает values.insert(values.end(), row.begin(), row.end())
155 Вызывает rowIndices.push_back(rowIndices[rowIndices.size() - 1u] + static_cast<index_type>(row.size()))
```

<a id="sym-66545"></a>

## gs4::VariableWidthMatrix::appendRow

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 158 · function

```
void gs4::VariableWidthMatrix::appendRow(index_type columnCount)
```

AST · строки 158–161

```
159 Вызывает values.insert(values.end(), columnCount, value_type{})
160 Вызывает rowIndices.push_back(rowIndices[rowIndices.size() - 1u] + columnCount)
```

<a id="sym-66546"></a>

## gs4::VariableWidthMatrix::appendRow

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 163 · function

```
void gs4::VariableWidthMatrix::appendRow(index_type columnCount,const_reference value)
```

AST · строки 163–166

```
164 Вызывает values.insert(values.end(), columnCount, value)
165 Вызывает rowIndices.push_back(rowIndices[rowIndices.size() - 1u] + columnCount)
```

<a id="sym-66547"></a>

## gs4::VariableWidthMatrix::append

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 168 · function

```
void gs4::VariableWidthMatrix::append(index_type row,const_reference element)
```

AST · строки 168–170

```
169 Вызывает insert(row, columnCount(row), element)
```

<a id="sym-66548"></a>

## gs4::VariableWidthMatrix::insert

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 172 · function

```
void gs4::VariableWidthMatrix::insert(index_type row,index_type column,const_reference element)
```

AST · строки 172–179

```
173 Вызывает assert(row < rowCount())
174 Вызывает assert(column <= columnCount(row))
175 Вызывает values.insert(std::next(values.begin(), static_cast<int>(rowIndices[row] + column)), element)
176 Цикл — for (std::size_t i = row + 1u; i < rowIndices.size(); i++)
177   Операция — rowIndices[i]++
```

<a id="sym-66549"></a>

## gs4::VariableWidthMatrix::reserve

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 181 · function

```
void gs4::VariableWidthMatrix::reserve(index_type rowCount,index_type valueCount)
```

AST · строки 181–184

```
182 Вызывает rowIndices.reserve(rowCount)
183 Вызывает values.reserve(valueCount)
```

<a id="sym-66550"></a>

## gs4::VariableWidthMatrix::shrinkToFit

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 186 · function

```
void gs4::VariableWidthMatrix::shrinkToFit()
```

AST · строки 186–189

```
187 Вызывает rowIndices.shrink_to_fit()
188 Вызывает values.shrink_to_fit()
```

<a id="sym-66551"></a>

## gs4::VariableWidthMatrix::clear

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 191 · function

```
void gs4::VariableWidthMatrix::clear()
```

AST · строки 191–194

```
192 Вызывает rowIndices.resize(1u)
193 Вызывает values.clear()
```

<a id="sym-66552"></a>

## gs4::VariableWidthMatrix::begin

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 196 · function

```
Iterator gs4::VariableWidthMatrix::begin()
```

AST · строки 196–198

```
197 Возвращает Iterator{values.data(), rowIndices.begin()}
```

<a id="sym-66553"></a>

## gs4::VariableWidthMatrix::begin

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 200 · function

```
const Iterator gs4::VariableWidthMatrix::begin() const
```

AST · строки 200–202

```
201 Возвращает Iterator{values.data(), rowIndices.begin()}
```

<a id="sym-66554"></a>

## gs4::VariableWidthMatrix::end

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 204 · function

```
Iterator gs4::VariableWidthMatrix::end()
```

AST · строки 204–206

```
205 Возвращает Iterator{values.data(), std::prev(rowIndices.end())}
```

<a id="sym-66555"></a>

## gs4::VariableWidthMatrix::end

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 208 · function

```
const Iterator gs4::VariableWidthMatrix::end() const
```

AST · строки 208–210

```
209 Возвращает Iterator{values.data(), std::prev(rowIndices.end())}
```

<a id="sym-66556"></a>

## gs4::VariableWidthMatrix::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 213 · function

```
void gs4::VariableWidthMatrix::serialize(Archive & archive)
```

Передаёт управление archive с аргументами rowIndices, values. Сам вызов записан как отдельная инструкция.

AST · строки 213–215

```
214 Вызывает archive(rowIndices, values)
```

<a id="sym-66557"></a>

## gs4::VariableWidthMatrix::rowAt

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 218 · function

```
pointer gs4::VariableWidthMatrix::rowAt(index_type index)
```

AST · строки 218–220

```
219 Возвращает const_cast<pointer>(const_cast<const VariableWidthMatrix*>(this)->rowAt(index))
```

<a id="sym-66558"></a>

## gs4::VariableWidthMatrix::rowAt

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/VariableWidthMatrix.h, строка 222 · function

```
const_pointer gs4::VariableWidthMatrix::rowAt(index_type index) const
```

AST · строки 222–224

```
223 Возвращает values.data() + rowIndices[index]
```

<a id="sym-66559"></a>

## gs4::Vec3VectorView::Vec3VectorView

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Vec3.h, строка 23 · function

```
gs4::Vec3VectorView::Vec3VectorView(RawVector3Vector & vec)
```

AST · строки 23–27

```
23 Инициализирует — : Xs{vec.xs}, Ys{vec.ys}, Zs{vec.zs}
26 Пустое тело функции.
```

<a id="sym-66560"></a>

## gs4::ExpectedVersion::ExpectedVersion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Version.h, строка 15 · function

```
gs4::ExpectedVersion::ExpectedVersion(std::uint16_t generation_,std::uint16_t version_)
```

AST · строки 15–18

```
15 Инициализирует — : generation{generation_}, version{version_}
17 Пустое тело функции.
```

<a id="sym-66561"></a>

## gs4::ExpectedVersion::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Version.h, строка 21 · function

```
void gs4::ExpectedVersion::serialize(Archive & archive)
```

Передаёт управление archive с аргументами generation, version. Сам вызов записан как отдельная инструкция.

AST · строки 21–23

```
22 Вызывает archive(generation, version)
```

<a id="sym-66562"></a>

## gs4::ExpectedVersion::matches

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/types/Version.h, строка 25 · function

```
bool gs4::ExpectedVersion::matches() const
```

AST · строки 25–27

```
26 Возвращает (generation.matches() && version.matches())
```

<a id="sym-66563"></a>

## gs4::mergeIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/utils/Algorithm.h, строка 22 · function

```
OutIter gs4::mergeIndices(ConstArrayView<ConstArrayView<T>> multipleIndices,T maximumIndex,OutIter outputIter,MemoryResource * memRes)
```

AST · строки 22–40

```
26 Объявляет — T maximumSize = static_cast<T>(maximumIndex + 1u);
27 Объявляет — DynArray<char> contains{maximumSize, cFalse, memRes};
28 Объявляет — const auto mark = [&contains](T index) { contains[index] = cTrue; };
29 Перебор — for (auto indices : multipleIndices)
30   Вызывает std::for_each(indices.begin(), indices.end(), mark)
32 Объявляет — auto dest = outputIter;
33 Цикл — for (T i = 0; i < maximumSize; i++)
34   Если (contains[i])
35     Записывает в *dest значение i
36     Операция — ++dest
39 Возвращает dest
```

<a id="sym-66564"></a>

## gs4::mergeIndices::__anon03384ee30102

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/utils/Algorithm.h, строка 28 · function

```
gs4::mergeIndices::__anon03384ee30102(T index)
```

Лямбда AST · строки 28–28

```
28 Захват лямбды — [&contains]
28 Записывает в contains[index] значение cTrue
```

<a id="sym-66565"></a>

## gs4::mergeIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/utils/Algorithm.h, строка 43 · function

```
OutIter gs4::mergeIndices(ConstArrayView<T> indices,ConstArrayView<T> otherIndices,T maximumIndex,OutIter outputIter,MemoryResource * memRes)
```

AST · строки 43–50

```
48 Объявляет — std::array<ConstArrayView<T>, 2u> multipleIndices{indices, otherIndices};
49 Возвращает mergeIndices({multipleIndices.data(), multipleIndices.size()}, maximumIndex, outputIter, memRes)
```

<a id="sym-66566"></a>

## gs4::inverseMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/utils/Algorithm.h, строка 53 · function

```
void gs4::inverseMapping(ConstArrayView<T> indices,ArrayView<T> inverseIndices)
```

AST · строки 53–58

```
54 Вызывает assert(indices.size() == 0 || *std::max_element(indices.begin(), indices.end()) < inverseIndices.size())
55 Цикл — for (std::uint16_t i = 0; i < indices.size(); i++)
56   Записывает в inverseIndices[indices[i]] значение i
```

<a id="sym-66567"></a>

## gs4::extractTranslationMatrix

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/utils/Algorithm.h, строка 60 · function

```
fmat4 gs4::extractTranslationMatrix(const fmat4 & transformationMatrix)
```

AST · строки 60–66

```
61 Объявляет — auto t = fmat4::identity();
62 Записывает в t(3, 0) значение transformationMatrix(3, 0)
63 Записывает в t(3, 1) значение transformationMatrix(3, 1)
64 Записывает в t(3, 2) значение transformationMatrix(3, 2)
65 Возвращает t
```

<a id="sym-66568"></a>

## gs4::extractRotationMatrix

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/utils/Algorithm.h, строка 68 · function

```
fmat4 gs4::extractRotationMatrix(const fmat4 & transformationMatrix)
```

AST · строки 68–74

```
69 Объявляет — auto r = transformationMatrix;
70 Записывает в r(3, 0) значение 0.0f
71 Записывает в r(3, 1) значение 0.0f
72 Записывает в r(3, 2) значение 0.0f
73 Возвращает r
```

<a id="sym-66569"></a>

## gs4::extractTranslationVector

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/utils/Algorithm.h, строка 76 · function

```
fvec3 gs4::extractTranslationVector(const fmat4 & transformationMatrix)
```

AST · строки 76–78

```
77 Возвращает {transformationMatrix(3, 0), transformationMatrix(3, 1), transformationMatrix(3, 2)}
```

<a id="sym-66570"></a>

## gs4::extractRotationVector

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/utils/Algorithm.h, строка 80 · function

```
frad3 gs4::extractRotationVector(const fmat4 & transformationMatrix)
```

AST · строки 80–100

```
81 Объявляет — frad3 angle{};
82 Объявляет — const auto r = extractRotationMatrix(transformationMatrix);
83 Объявляет — const auto r02 = r(0, 2);
84 Если (r02 < 1.0f)
85   Если (r02 > -1.0f)
86     Записывает в angle[0] значение tdm::frad{std::atan2(r(1, 2), r(2, 2))}
87     Записывает в angle[1] значение tdm::frad{std::asin(-r02)}
88     Записывает в angle[2] значение tdm::frad{std::atan2(r(0, 1), r(0, 0))}
89   Иначе
90     Записывает в angle[0] значение tdm::frad{std::atan2(-r(2, 1), r(1, 1))}
91     Записывает в angle[1] значение tdm::frad{static_cast<float>(tdm::pi() / 2.0f)}
92     Записывает в angle[2] значение tdm::frad{0}
94 Иначе
95   Записывает в angle[0] значение tdm::frad{-std::atan2(-r(2, 1), r(1, 1))}
96   Записывает в angle[1] значение tdm::frad{static_cast<float>(-tdm::pi() / 2.0f)}
97   Записывает в angle[2] значение tdm::frad{0}
99 Возвращает angle
```

<a id="sym-66571"></a>

## gs4::advanced

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/utils/IterTools.h, строка 23 · function

```
TIterator gs4::advanced(TIterator source,TDistance distance)
```

AST · строки 23–26

```
24 Вызывает std::advance(source, distance)
25 Возвращает source
```

<a id="sym-66572"></a>

## gs4::advanceWhile

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/utils/IterTools.h, строка 29 · function

```
TIterator::difference_type gs4::advanceWhile(TIterator & it,const TIterator & end,Predicate pred)
```

AST · строки 29–35

```
30 Объявляет — const auto start = it;
31 Цикл с условием — while (it != end && pred(*it))
32   Операция — ++it
34 Возвращает it - start
```

<a id="sym-66573"></a>

## gs4::safeCopy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/utils/IterTools.h, строка 38 · function

```
void gs4::safeCopy(const TInputIterator & start,const TInputIterator & end,TOutputIterator destination,std::size_t size)
```

AST · строки 38–49

```
39 Ветка препроцессора — #if defined(_MSC_VER) && !defined(__clang__) && (_MSC_VER < 1938)
40   Ветка препроцессора — #if (_MSC_VER >= 1900) && (__cplusplus >= 202002L)
41     Вызывает std::copy(start, end, std::span{destination, size}.begin())
42     Ветка препроцессора — #else
43       Вызывает std::copy(start, end, stdext::make_checked_array_iterator(destination, size))
45   Ветка препроцессора — #else
46     Вызывает UNUSED(size)
47     Вызывает std::copy(start, end, destination)
```

<a id="sym-66574"></a>

## gs4::VersionInfo::getMajorVersion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/version/GSVersionInfo.cpp, строка 20 · function

```
int gs4::VersionInfo::getMajorVersion()
```

AST · строки 20–22

```
21 Возвращает majorVersion
```

<a id="sym-66575"></a>

## gs4::VersionInfo::getMinorVersion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/version/GSVersionInfo.cpp, строка 24 · function

```
int gs4::VersionInfo::getMinorVersion()
```

AST · строки 24–26

```
25 Возвращает minorVersion
```

<a id="sym-66576"></a>

## gs4::VersionInfo::getPatchVersion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/version/GSVersionInfo.cpp, строка 28 · function

```
int gs4::VersionInfo::getPatchVersion()
```

AST · строки 28–30

```
29 Возвращает patchVersion
```

<a id="sym-66577"></a>

## gs4::VersionInfo::getVersionString

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/version/GSVersionInfo.cpp, строка 32 · function

```
StringView gs4::VersionInfo::getVersionString()
```

AST · строки 32–34

```
33 Возвращает {versionString, std::strlen(versionString)}
```

<a id="sym-66578"></a>

## raf::BaseImpl::BaseImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/BaseImpl.h, строка 12 · function

```
raf::BaseImpl::BaseImpl(MemoryResource * memRes_)
```

AST · строки 12–15

```
12 Инициализирует — : memRes{memRes_}, regionAffiliation{memRes}
14 Пустое тело функции.
```

<a id="sym-66579"></a>

## raf::BaseImpl::~BaseImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/BaseImpl.h, строка 17 · prototype

```
raf::BaseImpl::~BaseImpl()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66580"></a>

## raf::BaseImpl::BaseImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/BaseImpl.h, строка 19 · prototype

```
raf::BaseImpl::BaseImpl(const BaseImpl &)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-66581"></a>

## raf::BaseImpl::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/BaseImpl.h, строка 20 · prototype

```
BaseImpl & raf::BaseImpl::operator =(const BaseImpl &)
```

Явное объявление · строки 20–20

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-66582"></a>

## raf::BaseImpl::BaseImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/BaseImpl.h, строка 22 · prototype

```
raf::BaseImpl::BaseImpl(BaseImpl && rhs)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-66583"></a>

## raf::BaseImpl::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/BaseImpl.h, строка 23 · prototype

```
BaseImpl & raf::BaseImpl::operator =(BaseImpl &&)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-66584"></a>

## raf::BaseImpl::getMemoryResource

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/BaseImpl.h, строка 26 · function

```
MemoryResource * raf::BaseImpl::getMemoryResource()
```

AST · строки 26–28

```
27 Возвращает memRes
```

<a id="sym-66585"></a>

## raf::ReaderImpl::ReaderImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/ReaderImpl.h, строка 27 · prototype

```
raf::ReaderImpl::ReaderImpl(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0067.md#sym-66595)

<a id="sym-66586"></a>

## raf::ReaderImpl::getJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/ReaderImpl.h, строка 30 · prototype

```
std::uint16_t raf::ReaderImpl::getJointCount() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66596)

Комментарий исходника

```
JointRegionAffiliationReader methods
```

<a id="sym-66587"></a>

## raf::ReaderImpl::getJointRegionIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/ReaderImpl.h, строка 31 · prototype

```
ConstArrayView<std::uint16_t> raf::ReaderImpl::getJointRegionIndices(std::uint16_t jointIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66597)

<a id="sym-66588"></a>

## raf::ReaderImpl::getJointRegionAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/ReaderImpl.h, строка 32 · prototype

```
ConstArrayView<float> raf::ReaderImpl::getJointRegionAffiliation(std::uint16_t jointIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66598)

<a id="sym-66589"></a>

## raf::ReaderImpl::getMeshCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/ReaderImpl.h, строка 35 · prototype

```
std::uint16_t raf::ReaderImpl::getMeshCount() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66599)

Комментарий исходника

```
VertexRegionAffiliationReader methods
```

<a id="sym-66590"></a>

## raf::ReaderImpl::getVertexCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/ReaderImpl.h, строка 36 · prototype

```
std::uint32_t raf::ReaderImpl::getVertexCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66600)

<a id="sym-66591"></a>

## raf::ReaderImpl::getVertexRegionIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/ReaderImpl.h, строка 37 · prototype

```
ConstArrayView<std::uint16_t> raf::ReaderImpl::getVertexRegionIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66601)

<a id="sym-66592"></a>

## raf::ReaderImpl::getVertexRegionAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/ReaderImpl.h, строка 38 · prototype

```
ConstArrayView<float> raf::ReaderImpl::getVertexRegionAffiliation(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66602)

<a id="sym-66593"></a>

## raf::ReaderImpl::getRegionCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/ReaderImpl.h, строка 41 · prototype

```
std::uint16_t raf::ReaderImpl::getRegionCount() const
```

[Разбор связанной реализации](symbols-0067.md#sym-66603)

Комментарий исходника

```
RegionAffiliationReader methods
```

<a id="sym-66594"></a>

## raf::ReaderImpl::getRegionName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/ReaderImpl.h, строка 42 · prototype

```
StringView raf::ReaderImpl::getRegionName(std::uint16_t regionIndex) const
```

[Разбор связанной реализации](symbols-0067.md#sym-66604)

<a id="sym-66595"></a>

## raf::ReaderImpl::ReaderImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/ReaderImpl.h, строка 50 · function

```
raf::ReaderImpl::ReaderImpl(MemoryResource * memRes_)
```

AST · строки 50–52

```
50 Инициализирует — : BaseImpl{memRes_}
51 Пустое тело функции.
```

<a id="sym-66596"></a>

## raf::ReaderImpl::getJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/ReaderImpl.h, строка 63 · function

```
std::uint16_t raf::ReaderImpl::getJointCount() const
```

AST · строки 63–65

```
64 Возвращает static_cast<std::uint16_t>(regionAffiliation.jointRegions.size())
```

<a id="sym-66597"></a>

## raf::ReaderImpl::getJointRegionIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/ReaderImpl.h, строка 68 · function

```
ConstArrayView<std::uint16_t> raf::ReaderImpl::getJointRegionIndices(std::uint16_t jointIndex) const
```

AST · строки 68–73

```
69 Если (getJointCount() <= jointIndex)
70   Возвращает {}
72 Возвращает ConstArrayView<std::uint16_t>{regionAffiliation.jointRegions[jointIndex].regionIndices}
```

<a id="sym-66598"></a>

## raf::ReaderImpl::getJointRegionAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/ReaderImpl.h, строка 76 · function

```
ConstArrayView<float> raf::ReaderImpl::getJointRegionAffiliation(std::uint16_t jointIndex) const
```

AST · строки 76–81

```
77 Если (getJointCount() <= jointIndex)
78   Возвращает {}
80 Возвращает ConstArrayView<float>{regionAffiliation.jointRegions[jointIndex].values}
```

<a id="sym-66599"></a>

## raf::ReaderImpl::getMeshCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/ReaderImpl.h, строка 84 · function

```
std::uint16_t raf::ReaderImpl::getMeshCount() const
```

AST · строки 84–86

```
85 Возвращает static_cast<std::uint16_t>(regionAffiliation.vertexRegions.size())
```

<a id="sym-66600"></a>

## raf::ReaderImpl::getVertexCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/ReaderImpl.h, строка 89 · function

```
std::uint32_t raf::ReaderImpl::getVertexCount(std::uint16_t meshIndex) const
```

AST · строки 89–94

```
90 Если (getMeshCount() <= meshIndex)
91   Возвращает {}
93 Возвращает static_cast<std::uint32_t>(regionAffiliation.vertexRegions[meshIndex].size())
```

<a id="sym-66601"></a>

## raf::ReaderImpl::getVertexRegionIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/ReaderImpl.h, строка 97 · function

```
ConstArrayView<std::uint16_t> raf::ReaderImpl::getVertexRegionIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 97–103

```
99 Если ((getMeshCount() <= meshIndex) || (getVertexCount(meshIndex) <= vertexIndex))
100   Возвращает {}
102 Возвращает ConstArrayView<std::uint16_t>{regionAffiliation.vertexRegions[meshIndex][vertexIndex].regionIndices}
```

<a id="sym-66602"></a>

## raf::ReaderImpl::getVertexRegionAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/ReaderImpl.h, строка 106 · function

```
ConstArrayView<float> raf::ReaderImpl::getVertexRegionAffiliation(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 106–112

```
108 Если ((getMeshCount() <= meshIndex) || (getVertexCount(meshIndex) <= vertexIndex))
109   Возвращает {}
111 Возвращает ConstArrayView<float>{regionAffiliation.vertexRegions[meshIndex][vertexIndex].values}
```

<a id="sym-66603"></a>

## raf::ReaderImpl::getRegionCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/ReaderImpl.h, строка 115 · function

```
std::uint16_t raf::ReaderImpl::getRegionCount() const
```

AST · строки 115–117

```
116 Возвращает static_cast<std::uint16_t>(regionAffiliation.regionNames.size())
```

<a id="sym-66604"></a>

## raf::ReaderImpl::getRegionName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/ReaderImpl.h, строка 120 · function

```
StringView raf::ReaderImpl::getRegionName(std::uint16_t regionIndex) const
```

AST · строки 120–125

```
121 Если (regionIndex < regionAffiliation.regionNames.size())
122   Возвращает StringView{regionAffiliation.regionNames[regionIndex]}
124 Возвращает {}
```

<a id="sym-66605"></a>

## raf::RawRegionAffiliation::RawRegionAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliation.h, строка 24 · function

```
raf::RawRegionAffiliation::RawRegionAffiliation(MemoryResource * memRes)
```

AST · строки 24–27

```
24 Инициализирует — : regionIndices{memRes}, values{memRes}
26 Пустое тело функции.
```

<a id="sym-66606"></a>

## raf::RawRegionAffiliation::RawRegionAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliation.h, строка 30 · function

```
raf::RawRegionAffiliation::RawRegionAffiliation(const TUInt16Container & regionIndices_,const TFloatContainer & values_,MemoryResource * memRes)
```

AST · строки 30–36

```
30 Инициализирует — : regionIndices{regionIndices_.size(), 0u, memRes}, values{values_.size(), 0.0f, memRes}
33 Вызывает assert(regionIndices_.size() == values_.size())
34 Вызывает std::copy(regionIndices_.cbegin(), regionIndices_.cend(), regionIndices.begin())
35 Вызывает std::copy(values_.cbegin(), values_.cend(), values.begin())
```

<a id="sym-66607"></a>

## raf::RawRegionAffiliation::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliation.h, строка 39 · function

```
void raf::RawRegionAffiliation::serialize(Archive & archive)
```

AST · строки 39–47

```
40 Объявляет — auto version = static_cast<Version*>(archive.getUserData());
42 Если (version->matches(1, 0))
43   Вызывает archive(values, regionIndices)
44 Иначе
44   Если (version->matches(1, 1))
45     Вызывает archive(regionIndices, values)
```

<a id="sym-66608"></a>

## raf::RegionAffiliation::RegionAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliation.h, строка 58 · function

```
raf::RegionAffiliation::RegionAffiliation(MemoryResource * memRes)
```

AST · строки 58–62

```
58 Инициализирует — : vertexRegions{memRes}, jointRegions{memRes}, regionNames{memRes}
61 Пустое тело функции.
```

<a id="sym-66609"></a>

## raf::RegionAffiliation::load

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliation.h, строка 65 · function

```
void raf::RegionAffiliation::load(Archive & archive)
```

AST · строки 65–83

```
66 Вызывает archive(signature, version)
67 Если (!signature.matches())
68   Завершает вызов без значения
71 Объявляет — auto oldUserData = archive.getUserData();
72 Вызывает archive.setUserData(&version)
74 Если (version.matches(1, 0))
75   Объявляет — std::uint16_t regionCount = {};
76   Вызывает archive(vertexRegions, jointRegions, regionCount, eof)
77   Вызывает regionNames.resize(regionCount)
78 Иначе
78   Если (version.matches(1, 1))
79     Вызывает archive(vertexRegions, jointRegions, regionNames, eof)
82 Вызывает archive.setUserData(oldUserData)
```

<a id="sym-66610"></a>

## raf::RegionAffiliation::save

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliation.h, строка 86 · function

```
void raf::RegionAffiliation::save(Archive & archive)
```

AST · строки 86–100

```
87 Вызывает archive(signature, version)
89 Объявляет — auto oldUserData = archive.getUserData();
90 Вызывает archive.setUserData(&version)
92 Если (version.matches(1, 0))
93   Объявляет — auto regionCount = static_cast<std::uint16_t>(regionNames.size());
94   Вызывает archive(vertexRegions, jointRegions, regionCount, eof)
95 Иначе
95   Если (version.matches(1, 1))
96     Вызывает archive(vertexRegions, jointRegions, regionNames, eof)
99 Вызывает archive.setUserData(oldUserData)
```

<a id="sym-66611"></a>

## raf::RegionAffiliationBinaryStreamReader::~RegionAffiliationBinaryStreamReader

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationBinaryStreamReaderImpl.cpp, строка 15 · prototype

```
raf::RegionAffiliationBinaryStreamReader::~RegionAffiliationBinaryStreamReader()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66612"></a>

## raf::RegionAffiliationBinaryStreamReader::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationBinaryStreamReaderImpl.cpp, строка 17 · function

```
RegionAffiliationBinaryStreamReader * raf::RegionAffiliationBinaryStreamReader::create(BoundedIOStream * stream,MemoryResource * memRes)
```

AST · строки 17–21

```
19 Объявляет — PolyAllocator<RegionAffiliationBinaryStreamReaderImpl> alloc{memRes};
20 Возвращает alloc.newObject(stream, memRes)
```

<a id="sym-66613"></a>

## raf::RegionAffiliationBinaryStreamReader::destroy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationBinaryStreamReaderImpl.cpp, строка 23 · function

```
void raf::RegionAffiliationBinaryStreamReader::destroy(RegionAffiliationBinaryStreamReader * instance)
```

AST · строки 23–28

```
25 Объявляет — auto reader = static_cast<RegionAffiliationBinaryStreamReaderImpl*>(instance);
26 Объявляет — PolyAllocator<RegionAffiliationBinaryStreamReaderImpl> alloc{reader->getMemoryResource()};
27 Вызывает alloc.deleteObject(reader)
```

<a id="sym-66614"></a>

## raf::RegionAffiliationBinaryStreamReaderImpl::RegionAffiliationBinaryStreamReaderImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationBinaryStreamReaderImpl.cpp, строка 30 · function

```
raf::RegionAffiliationBinaryStreamReaderImpl::RegionAffiliationBinaryStreamReaderImpl(BoundedIOStream * stream_,MemoryResource * memRes_)
```

AST · строки 30–35

```
31 Инициализирует — : BaseImpl{memRes_}, ReaderImpl{memRes_}, stream{stream_}
34 Пустое тело функции.
```

<a id="sym-66615"></a>

## raf::RegionAffiliationBinaryStreamReaderImpl::read

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationBinaryStreamReaderImpl.cpp, строка 37 · function

```
void raf::RegionAffiliationBinaryStreamReaderImpl::read()
```

AST · строки 37–62

```
38 Вызывает status.reset()
39 Объявляет — trio::StreamScope scope{stream};
40 Если (!Status::isOk())
41   Вызывает status.set(IOError, Status::get().message)
42   Завершает вызов без значения
44 Объявляет — terse::BinaryInputArchive<BoundedIOStream> archive{stream};
45 Операция — archive >> regionAffiliation
47 Если (!Status::isOk())
48   Завершает вызов без значения
51 Если (!regionAffiliation.signature.matches())
52   Вызывает status.set(SignatureMismatchError, regionAffiliation.signature.value.expected.data(), regionAffiliation.signature.value.got.data())
55   Завершает вызов без значения
58 Если (!regionAffiliation.version.supported())
59   Вызывает status.set(VersionMismatchError, regionAffiliation.version.generation, regionAffiliation.version.version)
60   Завершает вызов без значения
```

<a id="sym-66616"></a>

## raf::RegionAffiliationBinaryStreamReaderImpl::RegionAffiliationBinaryStreamReaderImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationBinaryStreamReaderImpl.h, строка 13 · prototype

```
raf::RegionAffiliationBinaryStreamReaderImpl::RegionAffiliationBinaryStreamReaderImpl(BoundedIOStream * stream_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0067.md#sym-66614)

<a id="sym-66617"></a>

## raf::RegionAffiliationBinaryStreamReaderImpl::read

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationBinaryStreamReaderImpl.h, строка 15 · prototype

```
void raf::RegionAffiliationBinaryStreamReaderImpl::read()
```

[Разбор связанной реализации](symbols-0067.md#sym-66615)

<a id="sym-66618"></a>

## raf::RegionAffiliationBinaryStreamWriter::~RegionAffiliationBinaryStreamWriter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationBinaryStreamWriterImpl.cpp, строка 15 · prototype

```
raf::RegionAffiliationBinaryStreamWriter::~RegionAffiliationBinaryStreamWriter()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66619"></a>

## raf::RegionAffiliationBinaryStreamWriter::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationBinaryStreamWriterImpl.cpp, строка 17 · function

```
RegionAffiliationBinaryStreamWriter * raf::RegionAffiliationBinaryStreamWriter::create(BoundedIOStream * stream,MemoryResource * memRes)
```

AST · строки 17–21

```
19 Объявляет — PolyAllocator<RegionAffiliationBinaryStreamWriterImpl> alloc{memRes};
20 Возвращает alloc.newObject(stream, memRes)
```

<a id="sym-66620"></a>

## raf::RegionAffiliationBinaryStreamWriter::destroy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationBinaryStreamWriterImpl.cpp, строка 23 · function

```
void raf::RegionAffiliationBinaryStreamWriter::destroy(RegionAffiliationBinaryStreamWriter * instance)
```

AST · строки 23–28

```
25 Объявляет — auto writer = static_cast<RegionAffiliationBinaryStreamWriterImpl*>(instance);
26 Объявляет — PolyAllocator<RegionAffiliationBinaryStreamWriterImpl> alloc{writer->getMemoryResource()};
27 Вызывает alloc.deleteObject(writer)
```

<a id="sym-66621"></a>

## raf::RegionAffiliationBinaryStreamWriterImpl::RegionAffiliationBinaryStreamWriterImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationBinaryStreamWriterImpl.cpp, строка 30 · function

```
raf::RegionAffiliationBinaryStreamWriterImpl::RegionAffiliationBinaryStreamWriterImpl(BoundedIOStream * stream_,MemoryResource * memRes_)
```

AST · строки 30–35

```
31 Инициализирует — : BaseImpl{memRes_}, WriterImpl{memRes_}, stream{stream_}
34 Пустое тело функции.
```

<a id="sym-66622"></a>

## raf::RegionAffiliationBinaryStreamWriterImpl::write

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationBinaryStreamWriterImpl.cpp, строка 37 · function

```
void raf::RegionAffiliationBinaryStreamWriterImpl::write()
```

AST · строки 37–47

```
38 Вызывает status.reset()
39 Объявляет — trio::StreamScope scope{stream};
40 Если (!Status::isOk())
41   Вызывает status.set(IOError, Status::get().message)
42   Завершает вызов без значения
44 Объявляет — terse::BinaryOutputArchive<BoundedIOStream> archive{stream};
45 Операция — archive << regionAffiliation
46 Вызывает archive.sync()
```

<a id="sym-66623"></a>

## raf::RegionAffiliationBinaryStreamWriterImpl::RegionAffiliationBinaryStreamWriterImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationBinaryStreamWriterImpl.h, строка 13 · prototype

```
raf::RegionAffiliationBinaryStreamWriterImpl::RegionAffiliationBinaryStreamWriterImpl(BoundedIOStream * stream_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0067.md#sym-66621)

<a id="sym-66624"></a>

## raf::RegionAffiliationBinaryStreamWriterImpl::write

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationBinaryStreamWriterImpl.h, строка 15 · prototype

```
void raf::RegionAffiliationBinaryStreamWriterImpl::write()
```

[Разбор связанной реализации](symbols-0067.md#sym-66622)

<a id="sym-66625"></a>

## raf::RegionAffiliationJSONStreamReader::~RegionAffiliationJSONStreamReader

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationJSONStreamReaderImpl.cpp, строка 14 · prototype

```
raf::RegionAffiliationJSONStreamReader::~RegionAffiliationJSONStreamReader()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66626"></a>

## raf::RegionAffiliationJSONStreamReader::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationJSONStreamReaderImpl.cpp, строка 16 · function

```
RegionAffiliationJSONStreamReader * raf::RegionAffiliationJSONStreamReader::create(BoundedIOStream * stream,MemoryResource * memRes)
```

AST · строки 16–19

```
17 Объявляет — PolyAllocator<RegionAffiliationJSONStreamReaderImpl> alloc{memRes};
18 Возвращает alloc.newObject(stream, memRes)
```

<a id="sym-66627"></a>

## raf::RegionAffiliationJSONStreamReader::destroy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationJSONStreamReaderImpl.cpp, строка 21 · function

```
void raf::RegionAffiliationJSONStreamReader::destroy(RegionAffiliationJSONStreamReader * instance)
```

AST · строки 21–26

```
23 Объявляет — auto reader = static_cast<RegionAffiliationJSONStreamReaderImpl*>(instance);
24 Объявляет — PolyAllocator<RegionAffiliationJSONStreamReaderImpl> alloc{reader->getMemoryResource()};
25 Вызывает alloc.deleteObject(reader)
```

<a id="sym-66628"></a>

## raf::RegionAffiliationJSONStreamReaderImpl::RegionAffiliationJSONStreamReaderImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationJSONStreamReaderImpl.cpp, строка 28 · function

```
raf::RegionAffiliationJSONStreamReaderImpl::RegionAffiliationJSONStreamReaderImpl(BoundedIOStream * stream_,MemoryResource * memRes_)
```

AST · строки 28–32

```
28 Инициализирует — : BaseImpl{memRes_}, ReaderImpl{memRes_}, stream{stream_}
31 Пустое тело функции.
```

<a id="sym-66629"></a>

## raf::RegionAffiliationJSONStreamReaderImpl::read

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationJSONStreamReaderImpl.cpp, строка 34 · function

```
void raf::RegionAffiliationJSONStreamReaderImpl::read()
```

AST · строки 34–59

```
35 Вызывает status.reset()
36 Объявляет — trio::StreamScope scope{stream};
37 Если (!Status::isOk())
38   Вызывает status.set(IOError, Status::get().message)
39   Завершает вызов без значения
41 Объявляет — terse::JSONInputArchive<BoundedIOStream> archive{stream};
42 Операция — archive >> regionAffiliation
44 Если (!Status::isOk())
45   Завершает вызов без значения
48 Если (!regionAffiliation.signature.matches())
49   Вызывает status.set(SignatureMismatchError, regionAffiliation.signature.value.expected.data(), regionAffiliation.signature.value.got.data())
52   Завершает вызов без значения
55 Если (!regionAffiliation.version.supported())
56   Вызывает status.set(VersionMismatchError, regionAffiliation.version.generation, regionAffiliation.version.version)
57   Завершает вызов без значения
```

<a id="sym-66630"></a>

## raf::RegionAffiliationJSONStreamReaderImpl::RegionAffiliationJSONStreamReaderImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationJSONStreamReaderImpl.h, строка 13 · prototype

```
raf::RegionAffiliationJSONStreamReaderImpl::RegionAffiliationJSONStreamReaderImpl(BoundedIOStream * stream_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0067.md#sym-66628)

<a id="sym-66631"></a>

## raf::RegionAffiliationJSONStreamReaderImpl::read

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationJSONStreamReaderImpl.h, строка 15 · prototype

```
void raf::RegionAffiliationJSONStreamReaderImpl::read()
```

[Разбор связанной реализации](symbols-0067.md#sym-66629)

<a id="sym-66632"></a>

## raf::RegionAffiliationJSONStreamWriter::~RegionAffiliationJSONStreamWriter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationJSONStreamWriterImpl.cpp, строка 14 · prototype

```
raf::RegionAffiliationJSONStreamWriter::~RegionAffiliationJSONStreamWriter()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66633"></a>

## raf::RegionAffiliationJSONStreamWriter::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationJSONStreamWriterImpl.cpp, строка 16 · function

```
RegionAffiliationJSONStreamWriter * raf::RegionAffiliationJSONStreamWriter::create(BoundedIOStream * stream,std::uint32_t indentWidth,MemoryResource * memRes)
```

AST · строки 16–21

```
19 Объявляет — PolyAllocator<RegionAffiliationJSONStreamWriterImpl> alloc{memRes};
20 Возвращает alloc.newObject(stream, indentWidth, memRes)
```

<a id="sym-66634"></a>

## raf::RegionAffiliationJSONStreamWriter::destroy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationJSONStreamWriterImpl.cpp, строка 23 · function

```
void raf::RegionAffiliationJSONStreamWriter::destroy(RegionAffiliationJSONStreamWriter * instance)
```

AST · строки 23–28

```
25 Объявляет — auto writer = static_cast<RegionAffiliationJSONStreamWriterImpl*>(instance);
26 Объявляет — PolyAllocator<RegionAffiliationJSONStreamWriterImpl> alloc{writer->getMemoryResource()};
27 Вызывает alloc.deleteObject(writer)
```

<a id="sym-66635"></a>

## raf::RegionAffiliationJSONStreamWriterImpl::RegionAffiliationJSONStreamWriterImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationJSONStreamWriterImpl.cpp, строка 30 · function

```
raf::RegionAffiliationJSONStreamWriterImpl::RegionAffiliationJSONStreamWriterImpl(BoundedIOStream * stream_,std::uint32_t indentWidth_,MemoryResource * memRes_)
```

AST · строки 30–37

```
32 Инициализирует — : BaseImpl{memRes_}, WriterImpl{memRes_}, stream{stream_}, indentWidth{indentWidth_}
36 Пустое тело функции.
```

<a id="sym-66636"></a>

## raf::RegionAffiliationJSONStreamWriterImpl::write

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationJSONStreamWriterImpl.cpp, строка 39 · function

```
void raf::RegionAffiliationJSONStreamWriterImpl::write()
```

AST · строки 39–49

```
40 Вызывает status.reset()
41 Объявляет — trio::StreamScope scope{stream};
42 Если (!Status::isOk())
43   Вызывает status.set(IOError, Status::get().message)
44   Завершает вызов без значения
46 Объявляет — terse::JSONOutputArchive<BoundedIOStream> archive{stream, indentWidth};
47 Операция — archive << regionAffiliation
48 Вызывает archive.sync()
```

<a id="sym-66637"></a>

## raf::RegionAffiliationJSONStreamWriterImpl::RegionAffiliationJSONStreamWriterImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationJSONStreamWriterImpl.h, строка 13 · prototype

```
raf::RegionAffiliationJSONStreamWriterImpl::RegionAffiliationJSONStreamWriterImpl(BoundedIOStream * stream_,std::uint32_t indentWidth_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0067.md#sym-66635)

<a id="sym-66638"></a>

## raf::RegionAffiliationJSONStreamWriterImpl::write

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationJSONStreamWriterImpl.h, строка 15 · prototype

```
void raf::RegionAffiliationJSONStreamWriterImpl::write()
```

[Разбор связанной реализации](symbols-0067.md#sym-66636)

<a id="sym-66639"></a>

## raf::VertexRegionAffiliationReader::~VertexRegionAffiliationReader

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationStreamReader.cpp, строка 7 · prototype

```
raf::VertexRegionAffiliationReader::~VertexRegionAffiliationReader()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66640"></a>

## raf::JointRegionAffiliationReader::~JointRegionAffiliationReader

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationStreamReader.cpp, строка 8 · prototype

```
raf::JointRegionAffiliationReader::~JointRegionAffiliationReader()
```

Явное объявление · строки 8–8

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66641"></a>

## raf::RegionAffiliationReader::~RegionAffiliationReader

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationStreamReader.cpp, строка 9 · prototype

```
raf::RegionAffiliationReader::~RegionAffiliationReader()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66642"></a>

## raf::RegionAffiliationStreamReader::~RegionAffiliationStreamReader

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationStreamReader.cpp, строка 10 · prototype

```
raf::RegionAffiliationStreamReader::~RegionAffiliationStreamReader()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66643"></a>

## raf::VertexRegionAffiliationWriter::~VertexRegionAffiliationWriter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationStreamWriter.cpp, строка 7 · prototype

```
raf::VertexRegionAffiliationWriter::~VertexRegionAffiliationWriter()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66644"></a>

## raf::JointRegionAffiliationWriter::~JointRegionAffiliationWriter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationStreamWriter.cpp, строка 8 · prototype

```
raf::JointRegionAffiliationWriter::~JointRegionAffiliationWriter()
```

Явное объявление · строки 8–8

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66645"></a>

## raf::RegionAffiliationWriter::~RegionAffiliationWriter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationStreamWriter.cpp, строка 9 · prototype

```
raf::RegionAffiliationWriter::~RegionAffiliationWriter()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66646"></a>

## raf::RegionAffiliationStreamWriter::~RegionAffiliationStreamWriter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/RegionAffiliationStreamWriter.cpp, строка 10 · prototype

```
raf::RegionAffiliationStreamWriter::~RegionAffiliationStreamWriter()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-66647"></a>

## raf::ensureHasSize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 26 · function

```
std::enable_if<std::is_constructible<typename TContainer::value_type,MemoryResource * >::value>::type raf::ensureHasSize(TContainer & target,std::size_t size)
```

AST с фрагментами · строки 26–31

```
27 Вызывает target.reserve(size)
28 Цикл с условием — while (target.size() < size)
29   Вызывает target.push_back(typename TContainer::value_type(target.get_allocator().getMemoryResource()))
```

<a id="sym-66648"></a>

## raf::ensureHasSize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 35 · function

```
std::enable_if<!std::is_constructible<typename TContainer::value_type,MemoryResource * >::value>::type raf::ensureHasSize(TContainer & target,std::size_t size)
```

AST · строки 35–39

```
36 Если (target.size() < size)
37   Вызывает target.resize(size)
```

<a id="sym-66649"></a>

## raf::getAt

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 42 · function

```
std::enable_if<std::is_integral<U>::value,typename TContainer::value_type &>::type raf::getAt(TContainer & target,U index)
```

AST · строки 42–45

```
43 Вызывает ensureHasSize(target, index + 1ul)
44 Возвращает target[index]
```

<a id="sym-66650"></a>

## raf::setAt

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 48 · function

```
std::enable_if<std::is_integral<TSize>::value>::type raf::setAt(TContainer & target,TSize index,const TValue & value)
```

AST · строки 48–50

```
49 Записывает в getAt(target, index) значение value
```

<a id="sym-66651"></a>

## raf::WriterImpl::WriterImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 58 · prototype

```
raf::WriterImpl::WriterImpl(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0067.md#sym-66664)

<a id="sym-66652"></a>

## raf::WriterImpl::setJointRegionIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 61 · prototype

```
void raf::WriterImpl::setJointRegionIndices(std::uint16_t jointIndex,const std::uint16_t * regionIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0067.md#sym-66665)

Комментарий исходника

```
JointRegionAffiliationWriter methods
```

<a id="sym-66653"></a>

## raf::WriterImpl::setJointRegionAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 62 · prototype

```
void raf::WriterImpl::setJointRegionAffiliation(std::uint16_t jointIndex,const float * regionAffiliationValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0067.md#sym-66666)

<a id="sym-66654"></a>

## raf::WriterImpl::clearJointAffiliations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 63 · prototype

```
void raf::WriterImpl::clearJointAffiliations()
```

[Разбор связанной реализации](symbols-0067.md#sym-66667)

<a id="sym-66655"></a>

## raf::WriterImpl::deleteJointAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 64 · prototype

```
void raf::WriterImpl::deleteJointAffiliation(std::uint16_t jointIndex)
```

[Разбор связанной реализации](symbols-0067.md#sym-66668)

<a id="sym-66656"></a>

## raf::WriterImpl::setVertexRegionIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 67 · prototype

```
void raf::WriterImpl::setVertexRegionIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex,const std::uint16_t * regionIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0067.md#sym-66669)

Комментарий исходника

```
VertexRegionAffiliationWriter methods
```

<a id="sym-66657"></a>

## raf::WriterImpl::setVertexRegionAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 71 · prototype

```
void raf::WriterImpl::setVertexRegionAffiliation(std::uint16_t meshIndex,std::uint32_t vertexIndex,const float * regionAffiliationValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0067.md#sym-66670)

<a id="sym-66658"></a>

## raf::WriterImpl::clearVertexAffiliations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 75 · prototype

```
void raf::WriterImpl::clearVertexAffiliations()
```

[Разбор связанной реализации](symbols-0067.md#sym-66671)

<a id="sym-66659"></a>

## raf::WriterImpl::clearVertexAffiliations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 76 · prototype

```
void raf::WriterImpl::clearVertexAffiliations(std::uint16_t meshIndex)
```

[Разбор связанной реализации](symbols-0067.md#sym-66672)

<a id="sym-66660"></a>

## raf::WriterImpl::deleteVertexAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 77 · prototype

```
void raf::WriterImpl::deleteVertexAffiliation(std::uint16_t meshIndex,std::uint32_t vertexIndex)
```

[Разбор связанной реализации](symbols-0067.md#sym-66673)

<a id="sym-66661"></a>

## raf::WriterImpl::clearRegionNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 80 · prototype

```
void raf::WriterImpl::clearRegionNames()
```

[Разбор связанной реализации](symbols-0067.md#sym-66674)

Комментарий исходника

```
RegionAffiliationWriter methods
```

<a id="sym-66662"></a>

## raf::WriterImpl::setRegionName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 81 · prototype

```
void raf::WriterImpl::setRegionName(std::uint16_t regionIndex,const char * regionName)
```

[Разбор связанной реализации](symbols-0067.md#sym-66675)

<a id="sym-66663"></a>

## raf::WriterImpl::setFrom

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 82 · prototype

```
void raf::WriterImpl::setFrom(const RegionAffiliationReader * source)
```

[Разбор связанной реализации](symbols-0067.md#sym-66676)

<a id="sym-66664"></a>

## raf::WriterImpl::WriterImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 90 · function

```
raf::WriterImpl::WriterImpl(MemoryResource * memRes_)
```

AST · строки 90–92

```
90 Инициализирует — : BaseImpl{memRes_}
91 Пустое тело функции.
```

<a id="sym-66665"></a>

## raf::WriterImpl::setJointRegionIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 103 · function

```
void raf::WriterImpl::setJointRegionIndices(std::uint16_t jointIndex,const std::uint16_t * regionIndices,std::uint16_t count)
```

AST · строки 103–108

```
106 Объявляет — auto& jointRegion = getAt(regionAffiliation.jointRegions, jointIndex);
107 Вызывает jointRegion.regionIndices.assign(regionIndices, regionIndices + count)
```

<a id="sym-66666"></a>

## raf::WriterImpl::setJointRegionAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 111 · function

```
void raf::WriterImpl::setJointRegionAffiliation(std::uint16_t jointIndex,const float * regionAffiliationValues,std::uint16_t count)
```

AST · строки 111–116

```
114 Объявляет — auto& jointRegion = getAt(regionAffiliation.jointRegions, jointIndex);
115 Вызывает jointRegion.values.assign(regionAffiliationValues, regionAffiliationValues + count)
```

<a id="sym-66667"></a>

## raf::WriterImpl::clearJointAffiliations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 119 · function

```
void raf::WriterImpl::clearJointAffiliations()
```

Передаёт управление regionAffiliation.jointRegions.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–121

```
120 Вызывает regionAffiliation.jointRegions.clear()
```

<a id="sym-66668"></a>

## raf::WriterImpl::deleteJointAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 124 · function

```
void raf::WriterImpl::deleteJointAffiliation(std::uint16_t jointIndex)
```

AST · строки 124–129

```
125 Если (jointIndex < regionAffiliation.jointRegions.size())
126   Объявляет — auto& joints = regionAffiliation.jointRegions;
127   Вызывает joints.erase(std::next(joints.begin(), jointIndex))
```

<a id="sym-66669"></a>

## raf::WriterImpl::setVertexRegionIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 132 · function

```
void raf::WriterImpl::setVertexRegionIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex,const std::uint16_t * regionIndices,std::uint16_t count)
```

AST · строки 132–139

```
136 Объявляет — auto& mesh = getAt(regionAffiliation.vertexRegions, meshIndex);
137 Объявляет — auto& vertex = getAt(mesh, vertexIndex);
138 Вызывает vertex.regionIndices.assign(regionIndices, regionIndices + count)
```

<a id="sym-66670"></a>

## raf::WriterImpl::setVertexRegionAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 142 · function

```
void raf::WriterImpl::setVertexRegionAffiliation(std::uint16_t meshIndex,std::uint32_t vertexIndex,const float * regionAffiliationValues,std::uint16_t count)
```

AST · строки 142–149

```
146 Объявляет — auto& mesh = getAt(regionAffiliation.vertexRegions, meshIndex);
147 Объявляет — auto& vertex = getAt(mesh, vertexIndex);
148 Вызывает vertex.values.assign(regionAffiliationValues, regionAffiliationValues + count)
```

<a id="sym-66671"></a>

## raf::WriterImpl::clearVertexAffiliations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 152 · function

```
void raf::WriterImpl::clearVertexAffiliations()
```

Передаёт управление regionAffiliation.vertexRegions.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 152–154

```
153 Вызывает regionAffiliation.vertexRegions.clear()
```

<a id="sym-66672"></a>

## raf::WriterImpl::clearVertexAffiliations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 157 · function

```
void raf::WriterImpl::clearVertexAffiliations(std::uint16_t meshIndex)
```

AST · строки 157–161

```
158 Если (meshIndex < regionAffiliation.vertexRegions.size())
159   Вызывает regionAffiliation.vertexRegions[meshIndex].clear()
```

<a id="sym-66673"></a>

## raf::WriterImpl::deleteVertexAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 164 · function

```
void raf::WriterImpl::deleteVertexAffiliation(std::uint16_t meshIndex,std::uint32_t vertexIndex)
```

AST · строки 164–171

```
165 Если (meshIndex < regionAffiliation.vertexRegions.size())
166   Объявляет — auto& mesh = regionAffiliation.vertexRegions[meshIndex];
167   Если (vertexIndex < mesh.size())
168     Вызывает mesh.erase(std::next(mesh.begin(), meshIndex))
```

<a id="sym-66674"></a>

## raf::WriterImpl::clearRegionNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 174 · function

```
void raf::WriterImpl::clearRegionNames()
```

Передаёт управление regionAffiliation.regionNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–176

```
175 Вызывает regionAffiliation.regionNames.clear()
```

<a id="sym-66675"></a>

## raf::WriterImpl::setRegionName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 179 · function

```
void raf::WriterImpl::setRegionName(std::uint16_t regionIndex,const char * regionName)
```

AST · строки 179–181

```
180 Записывает в getAt(regionAffiliation.regionNames, regionIndex) значение regionName
```

<a id="sym-66676"></a>

## raf::WriterImpl::setFrom

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/WriterImpl.h, строка 184 · function

```
void raf::WriterImpl::setFrom(const RegionAffiliationReader * source)
```

AST · строки 184–209

```
185 Вызывает clearRegionNames()
186 Цикл — for (std::uint16_t riPlusOne = source->getRegionCount(); riPlusOne > 0u; riPlusOne--)
187   Объявляет — const auto ri = static_cast<std::uint16_t>(riPlusOne - 1u);
188   Вызывает setRegionName(ri, source->getRegionName(ri))
190 Вызывает clearJointAffiliations()
191 Цикл — for (std::uint16_t jiPlusOne = source->getJointCount(); jiPlusOne > 0; jiPlusOne--)
192   Объявляет — const auto ji = static_cast<std::uint16_t>(jiPlusOne - 1u);
193   Объявляет — ConstArrayView<float> values = source->getJointRegionAffiliation(ji);
194   Объявляет — ConstArrayView<std::uint16_t> indices = source->getJointRegionIndices(ji);
195   Вызывает setJointRegionAffiliation(ji, values.data(), static_cast<std::uint16_t>(values.size()))
196   Вызывает setJointRegionIndices(ji, indices.data(), static_cast<std::uint16_t>(indices.size()))
198 Вызывает clearVertexAffiliations()
199 Цикл — for (std::uint16_t miPlusOne = source->getMeshCount(); miPlusOne > 0; miPlusOne--)
200   Объявляет — const auto mi = static_cast<std::uint16_t>(miPlusOne - 1u);
201   Цикл — for (std::uint32_t viPlusOne = source->getVertexCount(mi); viPlusOne > 0; viPlusOne--)
202     Объявляет — const auto vi = viPlusOne - 1u;
203     Объявляет — ConstArrayView<float> values = source->getVertexRegionAffiliation(mi, vi);
204     Объявляет — ConstArrayView<std::uint16_t> indices = source->getVertexRegionIndices(mi, vi);
205     Вызывает setVertexRegionAffiliation(mi, vi, values.data(), static_cast<std::uint16_t>(values.size()))
206     Вызывает setVertexRegionIndices(mi, vi, indices.data(), static_cast<std::uint16_t>(indices.size()))
```

<a id="sym-66677"></a>

## raf::ExpectedValue::ExpectedValue

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/types/SerializationTypes.h, строка 22 · function

```
raf::ExpectedValue::ExpectedValue(const T & value)
```

AST · строки 22–25

```
22 Инициализирует — : expected{value}, got{}
24 Пустое тело функции.
```

<a id="sym-66678"></a>

## raf::ExpectedValue::load

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/types/SerializationTypes.h, строка 28 · function

```
void raf::ExpectedValue::load(Archive & archive)
```

Передаёт управление archive с аргументами got. Сам вызов записан как отдельная инструкция.

AST · строки 28–30

```
29 Вызывает archive(got)
```

<a id="sym-66679"></a>

## raf::ExpectedValue::save

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/types/SerializationTypes.h, строка 33 · function

```
void raf::ExpectedValue::save(Archive & archive)
```

Передаёт управление archive с аргументами expected. Сам вызов записан как отдельная инструкция.

AST · строки 33–35

```
34 Вызывает archive(expected)
```

<a id="sym-66680"></a>

## raf::ExpectedValue::matches

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/types/SerializationTypes.h, строка 37 · function

```
bool raf::ExpectedValue::matches() const
```

AST · строки 37–39

```
38 Возвращает (expected == got)
```

<a id="sym-66681"></a>

## raf::Signature::Signature

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/types/SerializationTypes.h, строка 48 · function

```
raf::Signature::Signature(SignatureValueType bytes)
```

AST · строки 48–50

```
48 Инициализирует — : value{bytes}
49 Пустое тело функции.
```

<a id="sym-66682"></a>

## raf::Signature::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/types/SerializationTypes.h, строка 53 · function

```
void raf::Signature::serialize(Archive & archive)
```

Передаёт управление archive с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 53–55

```
54 Вызывает archive(value)
```

<a id="sym-66683"></a>

## raf::Signature::matches

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/types/SerializationTypes.h, строка 57 · function

```
bool raf::Signature::matches() const
```

Возвращает результат value.matches без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–59

```
58 Возвращает value.matches()
```

<a id="sym-66684"></a>

## raf::Version::Version

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/types/SerializationTypes.h, строка 66 · function

```
raf::Version::Version(std::uint16_t generation_,std::uint16_t version_)
```

AST · строки 66–69

```
66 Инициализирует — : generation{generation_}, version{version_}
68 Пустое тело функции.
```

<a id="sym-66685"></a>

## raf::Version::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/types/SerializationTypes.h, строка 72 · function

```
void raf::Version::serialize(Archive & archive)
```

AST · строки 72–77

```
73 Вызывает archive.label("generation")
74 Вызывает archive(generation)
75 Вызывает archive.label("version")
76 Вызывает archive(version)
```

<a id="sym-66686"></a>

## raf::Version::supported

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/types/SerializationTypes.h, строка 79 · function

```
bool raf::Version::supported() const
```

AST · строки 79–82

```
80 Возвращает (generation == static_cast<std::uint16_t>(1)) && ((version == static_cast<std::uint16_t>(0)) || (version == static_cast<std::uint16_t>(1)))
```

<a id="sym-66687"></a>

## raf::Version::matches

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/raf/types/SerializationTypes.h, строка 84 · function

```
bool raf::Version::matches(std::uint16_t generation_,std::uint16_t version_) const
```

AST · строки 84–86

```
85 Возвращает (generation == generation_) && (version == version_)
```

<a id="sym-66688"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/GeneSplicerLib.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGeneSplicerLib,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-66689"></a>

## FGeneSplicerLib::StartupModule

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/GeneSplicerLib.h, строка 15 · prototype

```
void FGeneSplicerLib::StartupModule()
```

[Разбор связанной реализации](symbols-0065.md#sym-64816)

<a id="sym-66690"></a>

## FGeneSplicerLib::ShutdownModule

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/GeneSplicerLib.h, строка 16 · prototype

```
void FGeneSplicerLib::ShutdownModule()
```

[Разбор связанной реализации](symbols-0065.md#sym-64817)

<a id="sym-66691"></a>

## gs4::GeneSplicer::GeneSplicer

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/GeneSplicer.h, строка 23 · prototype

```
GSAPI gs4::GeneSplicer::GeneSplicer(CalculationType calculationType=CalculationType::SSE,MemoryResource * memRes=nullptr)
```

Комментарий исходника

```
@brief Constructor
@param calculationType
Determines which algorithm implementation is used for splicing
```

<a id="sym-66692"></a>

## gs4::GeneSplicer::~GeneSplicer

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/GeneSplicer.h, строка 25 · prototype

```
GSAPI gs4::GeneSplicer::~GeneSplicer()
```

Реализация для этой записи пока не установлена.

<a id="sym-66693"></a>

## gs4::GeneSplicer::GeneSplicer

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/GeneSplicer.h, строка 27 · prototype

```
gs4::GeneSplicer::GeneSplicer(const GeneSplicer &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-66694"></a>

## gs4::GeneSplicer::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/GeneSplicer.h, строка 28 · prototype

```
GeneSplicer & gs4::GeneSplicer::operator =(const GeneSplicer &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-66695"></a>

## gs4::GeneSplicer::GeneSplicer

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/GeneSplicer.h, строка 30 · prototype

```
GSAPI gs4::GeneSplicer::GeneSplicer(GeneSplicer && rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-66696"></a>

## gs4::GeneSplicer::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/GeneSplicer.h, строка 31 · prototype

```
GSAPI GeneSplicer & gs4::GeneSplicer::operator =(GeneSplicer && rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-66697"></a>

## gs4::GeneSplicer::splice

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/GeneSplicer.h, строка 39 · prototype

```
GSAPI void gs4::GeneSplicer::splice(const SpliceData * spliceData,GeneSplicerDNAReader * output)
```

Комментарий исходника

```
@brief Run all the individual splicers.
@param spliceData
Contains all the necessary input data that is used during splicing.
@param output
Output parameter - the DNA Reader that will contain the spliced DNA data.
```

<a id="sym-66698"></a>

## gs4::GeneSplicer::spliceNeutralMeshes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/GeneSplicer.h, строка 47 · prototype

```
GSAPI void gs4::GeneSplicer::spliceNeutralMeshes(const SpliceData * spliceData,GeneSplicerDNAReader * output)
```

Комментарий исходника

```
@brief Run only the neutral mesh splicer.
@param spliceData
Contains all the necessary input data that is used during splicing.
@param output
Output parameter - the DNA Reader that will contain the spliced DNA data.
```

<a id="sym-66699"></a>

## gs4::GeneSplicer::spliceBlendShapes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/GeneSplicer.h, строка 55 · prototype

```
GSAPI void gs4::GeneSplicer::spliceBlendShapes(const SpliceData * spliceData,GeneSplicerDNAReader * output)
```

Комментарий исходника

```
@brief Run only the blend shape splicer.
@param spliceData
Contains all the necessary input data that is used during splicing.
@param output
Output parameter - the DNA Reader that will contain the spliced DNA data.
```

<a id="sym-66700"></a>

## gs4::GeneSplicer::spliceNeutralJoints

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/GeneSplicer.h, строка 63 · prototype

```
GSAPI void gs4::GeneSplicer::spliceNeutralJoints(const SpliceData * spliceData,GeneSplicerDNAReader * output)
```

Комментарий исходника

```
@brief Run only the neutral joint splicer.
@param spliceData
Contains all the necessary input data that is used during splicing.
@param output
Output parameter - the DNA Reader that will contain the spliced DNA data.
```

<a id="sym-66701"></a>

## gs4::GeneSplicer::spliceJointBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/GeneSplicer.h, строка 71 · prototype

```
GSAPI void gs4::GeneSplicer::spliceJointBehavior(const SpliceData * spliceData,GeneSplicerDNAReader * output)
```

Комментарий исходника

```
@brief Run only the joint behavior splicer.
@param spliceData
Contains all the necessary input data that is used during splicing.
@param output
Output parameter - the DNA Reader that will contain the spliced DNA data.
```

<a id="sym-66702"></a>

## gs4::GeneSplicer::spliceSkinWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/GeneSplicer.h, строка 79 · prototype

```
GSAPI void gs4::GeneSplicer::spliceSkinWeights(const SpliceData * spliceData,GeneSplicerDNAReader * output)
```

Комментарий исходника

```
@brief Run only the skin weight splicer.
@param spliceData
Contains all the necessary input data that is used during splicing.
@param output
Output parameter - the DNA Reader that will contain the spliced DNA data.
```

<a id="sym-66703"></a>

## gs4::GeneSplicerDNAReader::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/GeneSplicerDNAReader.h, строка 30 · prototype

```
GeneSplicerDNAReader * gs4::GeneSplicerDNAReader::create(const dna::Reader * reader,MemoryResource * memRes=nullptr)
```

Комментарий исходника

```
@brief Factory method for the creation of GeneSplicerDNAReader
@param reader
The original DNA reader from which GeneSplicerDNAReader is initialized.
@note
During initialization, all the static data (data that is not generated during splicing)
is copied from the given source reader.
@param memRes
A custom memory resource to be used for allocations.
@note
If a custom memory resource is not given, a default allocation mechanism will be used.
@warning
User is responsible for releasing the returned pointer by calling destroy.
@see destroy
```

<a id="sym-66704"></a>

## gs4::GeneSplicerDNAReader::destroy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/GeneSplicerDNAReader.h, строка 37 · prototype

```
void gs4::GeneSplicerDNAReader::destroy(GeneSplicerDNAReader * instance)
```

[Разбор связанной реализации](symbols-0065.md#sym-64830)

Комментарий исходника

```
@brief Method for freeing a GeneSplicerDNAReader instance.
@param instance
Instance of GeneSplicerDNAReader to be freed.
@see create
```

<a id="sym-66705"></a>

## gs4::GeneSplicerDNAReader::~GeneSplicerDNAReader

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/GeneSplicerDNAReader.h, строка 40 · prototype

```
gs4::GeneSplicerDNAReader::~GeneSplicerDNAReader()
```

[Разбор связанной реализации](symbols-0065.md#sym-64828)

<a id="sym-66706"></a>

## gs4::GenePool::GenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 42 · prototype

```
GSAPI gs4::GenePool::GenePool(const dna::Reader * deltaArchetype,const dna::Reader ** dnas,std::uint16_t dnaCount,GenePoolMask mask=GenePoolMask::All,MemoryResource * memRes=nullptr)
```

Комментарий исходника

```
@brief Creates optimized structure for splicing that contains copy of all required data from DNAs
that will be used in splicing.
@param dnas
The DNA Readers that will participate in splicing.
@param deltaArchetype
The deltaArchetype DNA reader.
@note
All required data from pointers is copied to internal data structures, does not take over
ownership.
@param dnaCount
The number of DNA Readers, i.e. the length of the DNAs array.
@param mask
Used for loading only certain sections of GenePool.
@note
The number of DNAs set through this API, excluding deltaArchetype, directly impacts the number of splice weights
that must be set through PoolSpliceParams::setSpliceWeights
@see PoolSpliceParams::setSpliceWeights
```

<a id="sym-66707"></a>

## gs4::GenePool::GenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 62 · prototype

```
GSAPI gs4::GenePool::GenePool(BoundedIOStream * stream,GenePoolMask mask=GenePoolMask::All,MemoryResource * memRes=nullptr)
```

Комментарий исходника

```
@brief Creates optimized structure for splicing that contains copy of all required data from DNAs
that will be used in splicing.
@note
All required data from stream is copied to internal data structures, does not take over
ownership.
@param stream
Source stream from which data is going to be read.
@param mask
Used for loading only certain sections of GenePool.
@note
The number of DNAs in stream, excluding deltaArchetype, directly impacts the number of splice weights
that must be set through PoolSpliceParams::setSpliceWeights
@see PoolSpliceParams::setSpliceWeights
```

<a id="sym-66708"></a>

## gs4::GenePool::dump

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 71 · prototype

```
GSAPI void gs4::GenePool::dump(BoundedIOStream * stream,GenePoolMask mask=GenePoolMask::All)
```

Комментарий исходника

```
@brief Writes out GenePool to a stream.
@param stream
Destination stream to which data is going to be written.
@param mask
Used for dumping only certain sections of GenePool.
```

<a id="sym-66709"></a>

## gs4::GenePool::~GenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 73 · prototype

```
GSAPI gs4::GenePool::~GenePool()
```

Реализация для этой записи пока не установлена.

<a id="sym-66710"></a>

## gs4::GenePool::GenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 75 · prototype

```
gs4::GenePool::GenePool(const GenePool &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-66711"></a>

## gs4::GenePool::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 76 · prototype

```
GenePool & gs4::GenePool::operator =(const GenePool &)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-66712"></a>

## gs4::GenePool::GenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 78 · prototype

```
GSAPI gs4::GenePool::GenePool(GenePool && rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-66713"></a>

## gs4::GenePool::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 79 · prototype

```
GSAPI GenePool & gs4::GenePool::operator =(GenePool && rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-66714"></a>

## gs4::GenePool::getDNACount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 81 · prototype

```
GSAPI std::uint16_t gs4::GenePool::getDNACount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-66715"></a>

## gs4::GenePool::getDNAName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 90 · prototype

```
GSAPI StringView gs4::GenePool::getDNAName(std::uint16_t dnaIndex) const
```

Комментарий исходника

```
@param dnaIndex
A position in the zero-indexed array of DNA names.
@warning
The index must be less than the value returned by getDNACount.
@return View over the  name string.
@see getDNACount
```

<a id="sym-66716"></a>

## gs4::GenePool::getDNAGender

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 98 · prototype

```
GSAPI dna::Gender gs4::GenePool::getDNAGender(std::uint16_t dnaIndex) const
```

Комментарий исходника

```
@param dnaIndex
A position in the zero-indexed array of DNA genders.
@warning
The index must be less than the value returned by getDNACount.
@see getDNACount
```

<a id="sym-66717"></a>

## gs4::GenePool::getDNAAge

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 106 · prototype

```
GSAPI std::uint16_t gs4::GenePool::getDNAAge(std::uint16_t dnaIndex) const
```

Комментарий исходника

```
@param dnaIndex
A position in the zero-indexed array of DNA ages.
@warning
The index must be less than the value returned by getDNACount.
@see getDNACount
```

<a id="sym-66718"></a>

## gs4::GenePool::getMeshCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 108 · prototype

```
GSAPI std::uint16_t gs4::GenePool::getMeshCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-66719"></a>

## gs4::GenePool::getVertexPositionCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 117 · prototype

```
GSAPI std::uint32_t gs4::GenePool::getVertexPositionCount(std::uint16_t meshIndex) const
```

Комментарий исходника

```
@brief Number of vertex positions in the entire mesh.
@param meshIndex
A position in the zero-indexed array of meshes.
@warning
The index must be less than the value returned by getMeshCount.
@see getMeshCount
```

<a id="sym-66720"></a>

## gs4::GenePool::getDNAVertexPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 136 · prototype

```
GSAPI Vector3 gs4::GenePool::getDNAVertexPosition(std::uint16_t dnaIndex,std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

Комментарий исходника

```
@brief The vertex position of DNA.
@param dnaIndex
A position in the zero-indexed array of DNAs.
@warning
The index must be less than the value returned by getDNACount.
@see getDNACount
@param meshIndex
A mesh's position in the zero-indexed array of meshes.
@warning
meshIndex must be less than the value returned by getMeshCount.
@see getMeshCount
@param vertexIndex
The index of the vertex position in the zero-indexed array of vertex positions.
@warning
vertexIndex must be less than the value returned by getVertexPositionCount.
@see getVertexPositionCount
```

<a id="sym-66721"></a>

## gs4::GenePool::getArchetypeVertexPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 150 · prototype

```
GSAPI Vector3 gs4::GenePool::getArchetypeVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

Комментарий исходника

```
@brief The vertex position of archetype.
@param meshIndex
A mesh's position in the zero-indexed array of meshes.
@warning
meshIndex must be less than the value returned by getMeshCount.
@see getMeshCount
@param vertexIndex
The index of the vertex position in the zero-indexed array of vertex positions.
@warning
vertexIndex must be less than the value returned by getVertexPositionCount.
@see getVertexPositionCount
```

<a id="sym-66722"></a>

## gs4::GenePool::getJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 152 · prototype

```
GSAPI std::uint16_t gs4::GenePool::getJointCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-66723"></a>

## gs4::GenePool::getJointName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 161 · prototype

```
GSAPI StringView gs4::GenePool::getJointName(std::uint16_t jointIndex) const
```

Комментарий исходника

```
@brief Name of the requested joint.
@param jointIndex
A joint's position in the zero-indexed array of joints.
@warning
The index must be less than the value returned by getJointCount.
@see getJointCount
```

<a id="sym-66724"></a>

## gs4::GenePool::getDNANeutralJointWorldTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 175 · prototype

```
GSAPI Vector3 gs4::GenePool::getDNANeutralJointWorldTranslation(std::uint16_t dnaIndex,std::uint16_t jointIndex) const
```

Комментарий исходника

```
@brief Translation of DNA's joint in world space.
@param dnaIndex
A position in the zero-indexed array of DNAs.
@warning
The index must be less than the value returned by getDNACount.
@see getDNACount
@param jointIndex
A joint's position in the zero-indexed array of joints.
@warning
The index must be less than the value returned by getJointCount.
@see getJointCount
```

<a id="sym-66725"></a>

## gs4::GenePool::getArchetypeNeutralJointWorldTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 183 · prototype

```
GSAPI Vector3 gs4::GenePool::getArchetypeNeutralJointWorldTranslation(std::uint16_t jointIndex) const
```

Комментарий исходника

```
@brief Translation of archetype's joint in world space.
@param jointIndex
A name's position in the zero-indexed array of joint names.
@warning
The index must be less than the value returned by getJointCount.
```

<a id="sym-66726"></a>

## gs4::GenePool::getDNANeutralJointWorldRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 197 · prototype

```
GSAPI Vector3 gs4::GenePool::getDNANeutralJointWorldRotation(std::uint16_t dnaIndex,std::uint16_t jointIndex) const
```

Комментарий исходника

```
@brief Rotation of DNA's joint in world space.
@param dnaIndex
A position in the zero-indexed array of DNAs.
@warning
The index must be less than the value returned by getDNACount.
@see getDNACount
@param jointIndex
A joint's position in the zero-indexed array of joints.
@warning
The index must be less than the value returned by getJointCount.
@see getJointCount
```

<a id="sym-66727"></a>

## gs4::GenePool::getArchetypeNeutralJointWorldRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePool.h, строка 206 · prototype

```
GSAPI Vector3 gs4::GenePool::getArchetypeNeutralJointWorldRotation(std::uint16_t jointIndex) const
```

Комментарий исходника

```
@brief Rotation of archetype's joint in world space.
@param jointIndex
A joint's position in the zero-indexed array of joints.
@warning
The index must be less than the value returned by getJointCount.
@see getJointCount
```

<a id="sym-66728"></a>

## gs4::operator ~

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePoolMask.h, строка 20 · prototype

```
GSAPI GenePoolMask gs4::operator ~(GenePoolMask a)
```

Реализация для этой записи пока не установлена.

<a id="sym-66729"></a>

## gs4::operator |

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePoolMask.h, строка 21 · prototype

```
GSAPI GenePoolMask gs4::operator |(GenePoolMask a,GenePoolMask b)
```

Реализация для этой записи пока не установлена.

<a id="sym-66730"></a>

## gs4::operator &

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/GenePoolMask.h, строка 22 · prototype

```
GSAPI GenePoolMask gs4::operator &(GenePoolMask a,GenePoolMask b)
```

Реализация для этой записи пока не установлена.

<a id="sym-66731"></a>

## gs4::PoolSpliceParams::~PoolSpliceParams

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/PoolSpliceParams.h, строка 21 · prototype

```
gs4::PoolSpliceParams::~PoolSpliceParams()
```

[Разбор связанной реализации](symbols-0066.md#sym-65927)

<a id="sym-66732"></a>

## gs4::PoolSpliceParams::setDNAFilter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/PoolSpliceParams.h, строка 34 · prototype

```
void gs4::PoolSpliceParams::setDNAFilter(const std::uint16_t * dnaIndices,std::uint16_t count)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66733"></a>

## gs4::PoolSpliceParams::setMeshFilter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/PoolSpliceParams.h, строка 47 · prototype

```
void gs4::PoolSpliceParams::setMeshFilter(const std::uint16_t * meshIndices,std::uint16_t count)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66734"></a>

## gs4::PoolSpliceParams::clearFilters

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/PoolSpliceParams.h, строка 51 · prototype

```
void gs4::PoolSpliceParams::clearFilters()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66735"></a>

## gs4::PoolSpliceParams::setSpliceWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/PoolSpliceParams.h, строка 83 · prototype

```
void gs4::PoolSpliceParams::setSpliceWeights(std::uint16_t dnaStartIndex,const float * weights,std::uint32_t count)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66736"></a>

## gs4::PoolSpliceParams::setScale

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/PoolSpliceParams.h, строка 89 · prototype

```
void gs4::PoolSpliceParams::setScale(float scale)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66737"></a>

## gs4::PoolSpliceParams::getDNACount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/PoolSpliceParams.h, строка 91 · prototype

```
std::uint16_t gs4::PoolSpliceParams::getDNACount() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66738"></a>

## gs4::PoolSpliceParams::getRegionCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/PoolSpliceParams.h, строка 92 · prototype

```
std::uint16_t gs4::PoolSpliceParams::getRegionCount() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66739"></a>

## gs4::SpliceData::SpliceData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/SpliceData.h, строка 19 · prototype

```
GSAPI gs4::SpliceData::SpliceData(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-66740"></a>

## gs4::SpliceData::~SpliceData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/SpliceData.h, строка 20 · prototype

```
GSAPI gs4::SpliceData::~SpliceData()
```

Реализация для этой записи пока не установлена.

<a id="sym-66741"></a>

## gs4::SpliceData::SpliceData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/SpliceData.h, строка 22 · prototype

```
gs4::SpliceData::SpliceData(const SpliceData &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-66742"></a>

## gs4::SpliceData::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/SpliceData.h, строка 23 · prototype

```
SpliceData & gs4::SpliceData::operator =(const SpliceData &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-66743"></a>

## gs4::SpliceData::SpliceData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/SpliceData.h, строка 25 · prototype

```
GSAPI gs4::SpliceData::SpliceData(SpliceData && rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-66744"></a>

## gs4::SpliceData::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/SpliceData.h, строка 26 · prototype

```
GSAPI SpliceData & gs4::SpliceData::operator =(SpliceData && rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-66745"></a>

## gs4::SpliceData::registerGenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/SpliceData.h, строка 40 · prototype

```
GSAPI void gs4::SpliceData::registerGenePool(const char * name,const RegionAffiliationReader * raf,const GenePool * genePool)
```

Комментарий исходника

```
@brief Registers gene pool for splicing.
@param name
Null terminated string used as key to later access gene pool parameters
@param raf
Region affiliations associated with given pool.
@note
Region affiliations will be copied into SpliceData and will be held as long as gene pool is not destroyed.
@param genePool
Gene pool that holds dnas to be spliced.
@note
Gene pool will not be copied, and the user is responsible to maintain it's lifecycle.
```

<a id="sym-66746"></a>

## gs4::SpliceData::unregisterGenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/SpliceData.h, строка 46 · prototype

```
GSAPI void gs4::SpliceData::unregisterGenePool(const char * name)
```

Комментарий исходника

```
@brief Unregisters gene pool previously registered
@param name
Null terminated string, desired name of gene pool to unregister.
```

<a id="sym-66747"></a>

## gs4::SpliceData::getPoolParams

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/SpliceData.h, строка 54 · prototype

```
GSAPI PoolSpliceParams * gs4::SpliceData::getPoolParams(const char * name)
```

Комментарий исходника

```
@brief Access previously registered gene pools to set splicing parameters.
@param name
Null terminated string, desired name of gene pool to access.
@note
If name is not registered return value will be nullptr
```

<a id="sym-66748"></a>

## gs4::SpliceData::setBaseArchetype

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/splicedata/SpliceData.h, строка 66 · prototype

```
GSAPI void gs4::SpliceData::setBaseArchetype(const dna::Reader * baseArchetype)
```

Комментарий исходника

```
@brief Set the base Archetype DNA Reader.
@note
The baseArchetype DNA reader provides the neutral values that are used as base
onto which deltas will be added.
@param baseArchetype
The baseArchetype DNA reader.
@note
All data reqired from pointer is copied to internal data structures, does not take over
ownership.
```

<a id="sym-66749"></a>

## gs4::VersionInfo::getMajorVersion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/version/VersionInfo.h, строка 11 · prototype

```
int gs4::VersionInfo::getMajorVersion()
```

[Разбор связанной реализации](symbols-0067.md#sym-66574)

<a id="sym-66750"></a>

## gs4::VersionInfo::getMinorVersion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/version/VersionInfo.h, строка 12 · prototype

```
int gs4::VersionInfo::getMinorVersion()
```

[Разбор связанной реализации](symbols-0067.md#sym-66575)

<a id="sym-66751"></a>

## gs4::VersionInfo::getPatchVersion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/version/VersionInfo.h, строка 13 · prototype

```
int gs4::VersionInfo::getPatchVersion()
```

[Разбор связанной реализации](symbols-0067.md#sym-66576)

<a id="sym-66752"></a>

## gs4::VersionInfo::getVersionString

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/genesplicer/version/VersionInfo.h, строка 14 · prototype

```
StringView gs4::VersionInfo::getVersionString()
```

[Разбор связанной реализации](symbols-0067.md#sym-66577)

<a id="sym-66753"></a>

## raf::JointRegionAffiliationReader::~JointRegionAffiliationReader

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/JointRegionAffiliationReader.h, строка 18 · prototype

```
raf::JointRegionAffiliationReader::~JointRegionAffiliationReader()
```

[Разбор связанной реализации](symbols-0067.md#sym-66640)

<a id="sym-66754"></a>

## raf::JointRegionAffiliationReader::getJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/JointRegionAffiliationReader.h, строка 21 · prototype

```
std::uint16_t raf::JointRegionAffiliationReader::getJointCount() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66755"></a>

## raf::JointRegionAffiliationReader::getJointRegionIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/JointRegionAffiliationReader.h, строка 29 · prototype

```
ConstArrayView<std::uint16_t> raf::JointRegionAffiliationReader::getJointRegionIndices(std::uint16_t jointIndex) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66756"></a>

## raf::JointRegionAffiliationReader::getJointRegionAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/JointRegionAffiliationReader.h, строка 37 · prototype

```
ConstArrayView<float> raf::JointRegionAffiliationReader::getJointRegionAffiliation(std::uint16_t jointIndex) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66757"></a>

## raf::JointRegionAffiliationWriter::~JointRegionAffiliationWriter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/JointRegionAffiliationWriter.h, строка 16 · prototype

```
raf::JointRegionAffiliationWriter::~JointRegionAffiliationWriter()
```

[Разбор связанной реализации](symbols-0067.md#sym-66644)

<a id="sym-66758"></a>

## raf::JointRegionAffiliationWriter::setJointRegionIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/JointRegionAffiliationWriter.h, строка 28 · prototype

```
void raf::JointRegionAffiliationWriter::setJointRegionIndices(std::uint16_t jointIndex,const std::uint16_t * regionIndices,std::uint16_t count)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66759"></a>

## raf::JointRegionAffiliationWriter::setJointRegionAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/JointRegionAffiliationWriter.h, строка 38 · prototype

```
void raf::JointRegionAffiliationWriter::setJointRegionAffiliation(std::uint16_t jointIndex,const float * regionAffiliationValues,std::uint16_t count)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66760"></a>

## raf::JointRegionAffiliationWriter::clearJointAffiliations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/JointRegionAffiliationWriter.h, строка 44 · prototype

```
void raf::JointRegionAffiliationWriter::clearJointAffiliations()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66761"></a>

## raf::JointRegionAffiliationWriter::deleteJointAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/JointRegionAffiliationWriter.h, строка 50 · prototype

```
void raf::JointRegionAffiliationWriter::deleteJointAffiliation(std::uint16_t jointIndex)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66762"></a>

## raf::RegionAffiliationBinaryStreamReader::~RegionAffiliationBinaryStreamReader

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationBinaryStreamReader.h, строка 13 · prototype

```
raf::RegionAffiliationBinaryStreamReader::~RegionAffiliationBinaryStreamReader()
```

[Разбор связанной реализации](symbols-0067.md#sym-66611)

<a id="sym-66763"></a>

## raf::RegionAffiliationBinaryStreamReader::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationBinaryStreamReader.h, строка 28 · prototype

```
RegionAffiliationBinaryStreamReader * raf::RegionAffiliationBinaryStreamReader::create(BoundedIOStream * stream,MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0067.md#sym-66612)

Комментарий исходника

```
@brief Factory method for creation of RegionAffiliationBinaryStreamReader
@param stream
Stream from which data is going to be read.
@param memRes
A custom memory resource to be used for allocations.
@note
If a custom memory resource is not given, a default allocation mechanism will be used.
@warning
User is responsible for releasing the returned pointer by calling destroy.
@see destroy
```

<a id="sym-66764"></a>

## raf::RegionAffiliationBinaryStreamReader::destroy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationBinaryStreamReader.h, строка 35 · prototype

```
void raf::RegionAffiliationBinaryStreamReader::destroy(RegionAffiliationBinaryStreamReader * instance)
```

[Разбор связанной реализации](symbols-0067.md#sym-66613)

Комментарий исходника

```
@brief Method for freeing a RegionAffiliationBinaryStreamReader instance.
@param instance
Instance of RegionAffiliationBinaryStreamReader to be freed.
@see create
```

<a id="sym-66765"></a>

## raf::RegionAffiliationBinaryStreamWriter::~RegionAffiliationBinaryStreamWriter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationBinaryStreamWriter.h, строка 13 · prototype

```
raf::RegionAffiliationBinaryStreamWriter::~RegionAffiliationBinaryStreamWriter()
```

[Разбор связанной реализации](symbols-0067.md#sym-66618)

<a id="sym-66766"></a>

## raf::RegionAffiliationBinaryStreamWriter::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationBinaryStreamWriter.h, строка 28 · prototype

```
RegionAffiliationBinaryStreamWriter * raf::RegionAffiliationBinaryStreamWriter::create(BoundedIOStream * stream,MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0067.md#sym-66619)

Комментарий исходника

```
@brief Factory method for creation of RegionAffiliationBinaryStreamWriter
@param stream
Stream to which data is going to be written.
@param memRes
A custom memory resource to be used for allocations.
@note
If a custom memory resource is not given, a default allocation mechanism will be used.
@warning
User is responsible for releasing the returned pointer by calling destroy.
@see destroy
```

<a id="sym-66767"></a>

## raf::RegionAffiliationBinaryStreamWriter::destroy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationBinaryStreamWriter.h, строка 35 · prototype

```
void raf::RegionAffiliationBinaryStreamWriter::destroy(RegionAffiliationBinaryStreamWriter * instance)
```

[Разбор связанной реализации](symbols-0067.md#sym-66620)

Комментарий исходника

```
@brief Method for freeing a RigDefinitionBinaryStreamWriter instance.
@param instance
Instance of RigDefinitionBinaryStreamWriter to be freed.
@see create
```

<a id="sym-66768"></a>

## raf::RegionAffiliationJSONStreamReader::~RegionAffiliationJSONStreamReader

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationJSONStreamReader.h, строка 13 · prototype

```
raf::RegionAffiliationJSONStreamReader::~RegionAffiliationJSONStreamReader()
```

[Разбор связанной реализации](symbols-0067.md#sym-66625)

<a id="sym-66769"></a>

## raf::RegionAffiliationJSONStreamReader::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationJSONStreamReader.h, строка 28 · prototype

```
RegionAffiliationJSONStreamReader * raf::RegionAffiliationJSONStreamReader::create(BoundedIOStream * stream,MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0067.md#sym-66626)

Комментарий исходника

```
@brief Factory method for creation of RegionAffiliationJSONStreamReader
@param stream
Stream from which data is going to be read.
@param memRes
A custom memory resource to be used for allocations.
@note
If a custom memory resource is not given, a default allocation mechanism will be used.
@warning
User is responsible for releasing the returned pointer by calling destroy.
@see destroy
```

<a id="sym-66770"></a>

## raf::RegionAffiliationJSONStreamReader::destroy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationJSONStreamReader.h, строка 35 · prototype

```
void raf::RegionAffiliationJSONStreamReader::destroy(RegionAffiliationJSONStreamReader * instance)
```

[Разбор связанной реализации](symbols-0067.md#sym-66627)

Комментарий исходника

```
@brief Method for freeing a RegionAffiliationJSONStreamReader instance.
@param instance
Instance of RegionAffiliationJSONStreamReader to be freed.
@see create
```

<a id="sym-66771"></a>

## raf::RegionAffiliationJSONStreamWriter::~RegionAffiliationJSONStreamWriter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationJSONStreamWriter.h, строка 13 · prototype

```
raf::RegionAffiliationJSONStreamWriter::~RegionAffiliationJSONStreamWriter()
```

[Разбор связанной реализации](symbols-0067.md#sym-66632)

<a id="sym-66772"></a>

## raf::RegionAffiliationJSONStreamWriter::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationJSONStreamWriter.h, строка 30 · prototype

```
RegionAffiliationJSONStreamWriter * raf::RegionAffiliationJSONStreamWriter::create(BoundedIOStream * stream,std::uint32_t indentWidth=4u,MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0067.md#sym-66633)

Комментарий исходника

```
@brief Factory method for creation of RegionAffiliationJSONStreamWriter
@param stream
Stream to which data is going to be written.
@param indentWidth
Number of spaces to use for indentation.
@param memRes
A custom memory resource to be used for allocations.
@note
If a custom memory resource is not given, a default allocation mechanism will be used.
@warning
User is responsible for releasing the returned pointer by calling destroy.
@see destroy
```

<a id="sym-66773"></a>

## raf::RegionAffiliationJSONStreamWriter::destroy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationJSONStreamWriter.h, строка 39 · prototype

```
void raf::RegionAffiliationJSONStreamWriter::destroy(RegionAffiliationJSONStreamWriter * instance)
```

[Разбор связанной реализации](symbols-0067.md#sym-66634)

Комментарий исходника

```
@brief Method for freeing a RegionAffiliationJSONStreamWriter instance.
@param instance
Instance of RegionAffiliationJSONStreamWriter to be freed.
@see create
```

<a id="sym-66774"></a>

## raf::RegionAffiliationReader::~RegionAffiliationReader

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationReader.h, строка 18 · prototype

```
raf::RegionAffiliationReader::~RegionAffiliationReader()
```

[Разбор связанной реализации](symbols-0067.md#sym-66641)

<a id="sym-66775"></a>

## raf::RegionAffiliationReader::getRegionCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationReader.h, строка 21 · prototype

```
std::uint16_t raf::RegionAffiliationReader::getRegionCount() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66776"></a>

## raf::RegionAffiliationReader::getRegionName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationReader.h, строка 22 · prototype

```
StringView raf::RegionAffiliationReader::getRegionName(std::uint16_t regionIndex) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66777"></a>

## raf::RegionAffiliationStreamReader::~RegionAffiliationStreamReader

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationStreamReader.h, строка 18 · prototype

```
raf::RegionAffiliationStreamReader::~RegionAffiliationStreamReader()
```

[Разбор связанной реализации](symbols-0067.md#sym-66642)

<a id="sym-66778"></a>

## raf::RegionAffiliationStreamReader::read

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationStreamReader.h, строка 21 · prototype

```
void raf::RegionAffiliationStreamReader::read()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66779"></a>

## raf::RegionAffiliationStreamWriter::~RegionAffiliationStreamWriter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationStreamWriter.h, строка 16 · prototype

```
raf::RegionAffiliationStreamWriter::~RegionAffiliationStreamWriter()
```

[Разбор связанной реализации](symbols-0067.md#sym-66646)

<a id="sym-66780"></a>

## raf::RegionAffiliationStreamWriter::write

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationStreamWriter.h, строка 19 · prototype

```
void raf::RegionAffiliationStreamWriter::write()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66781"></a>

## raf::RegionAffiliationWriter::~RegionAffiliationWriter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationWriter.h, строка 20 · prototype

```
raf::RegionAffiliationWriter::~RegionAffiliationWriter()
```

[Разбор связанной реализации](symbols-0067.md#sym-66645)

<a id="sym-66782"></a>

## raf::RegionAffiliationWriter::clearRegionNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationWriter.h, строка 23 · prototype

```
void raf::RegionAffiliationWriter::clearRegionNames()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66783"></a>

## raf::RegionAffiliationWriter::setRegionName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationWriter.h, строка 24 · prototype

```
void raf::RegionAffiliationWriter::setRegionName(std::uint16_t regionIndex,const char * regionName)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66784"></a>

## raf::RegionAffiliationWriter::setFrom

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/RegionAffiliationWriter.h, строка 25 · prototype

```
void raf::RegionAffiliationWriter::setFrom(const RegionAffiliationReader * source)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66785"></a>

## raf::VertexRegionAffiliationReader::~VertexRegionAffiliationReader

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/VertexRegionAffiliationReader.h, строка 17 · prototype

```
raf::VertexRegionAffiliationReader::~VertexRegionAffiliationReader()
```

[Разбор связанной реализации](symbols-0067.md#sym-66639)

<a id="sym-66786"></a>

## raf::VertexRegionAffiliationReader::getMeshCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/VertexRegionAffiliationReader.h, строка 20 · prototype

```
std::uint16_t raf::VertexRegionAffiliationReader::getMeshCount() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66787"></a>

## raf::VertexRegionAffiliationReader::getVertexCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/VertexRegionAffiliationReader.h, строка 28 · prototype

```
std::uint32_t raf::VertexRegionAffiliationReader::getVertexCount(std::uint16_t meshIndex) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66788"></a>

## raf::VertexRegionAffiliationReader::getVertexRegionIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/VertexRegionAffiliationReader.h, строка 40 · prototype

```
raf::ConstArrayView<std::uint16_t> raf::VertexRegionAffiliationReader::getVertexRegionIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66789"></a>

## raf::VertexRegionAffiliationReader::getVertexRegionAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/VertexRegionAffiliationReader.h, строка 53 · prototype

```
raf::ConstArrayView<float> raf::VertexRegionAffiliationReader::getVertexRegionAffiliation(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66790"></a>

## raf::VertexRegionAffiliationWriter::~VertexRegionAffiliationWriter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/VertexRegionAffiliationWriter.h, строка 16 · prototype

```
raf::VertexRegionAffiliationWriter::~VertexRegionAffiliationWriter()
```

[Разбор связанной реализации](symbols-0067.md#sym-66643)

<a id="sym-66791"></a>

## raf::VertexRegionAffiliationWriter::setVertexRegionIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/VertexRegionAffiliationWriter.h, строка 33 · prototype

```
void raf::VertexRegionAffiliationWriter::setVertexRegionIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex,const std::uint16_t * regionIndices,std::uint16_t count)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66792"></a>

## raf::VertexRegionAffiliationWriter::setVertexRegionAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/VertexRegionAffiliationWriter.h, строка 51 · prototype

```
void raf::VertexRegionAffiliationWriter::setVertexRegionAffiliation(std::uint16_t meshIndex,std::uint32_t vertexIndex,const float * regionAffiliationValues,std::uint16_t count)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66793"></a>

## raf::VertexRegionAffiliationWriter::clearVertexAffiliations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/VertexRegionAffiliationWriter.h, строка 58 · prototype

```
void raf::VertexRegionAffiliationWriter::clearVertexAffiliations()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66794"></a>

## raf::VertexRegionAffiliationWriter::clearVertexAffiliations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/VertexRegionAffiliationWriter.h, строка 64 · prototype

```
void raf::VertexRegionAffiliationWriter::clearVertexAffiliations(std::uint16_t meshIndex)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66795"></a>

## raf::VertexRegionAffiliationWriter::deleteVertexAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Public/raf/VertexRegionAffiliationWriter.h, строка 72 · prototype

```
void raf::VertexRegionAffiliationWriter::deleteVertexAffiliation(std::uint16_t meshIndex,std::uint32_t vertexIndex)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-66796"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/GeneSplicerLibTest.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogGeneSplicerLibTest)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-66797"></a>

## FGeneSplicerLibTestPrinter::OnTestStart

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/GeneSplicerLibTestSuite.cpp, строка 12 · function

```
void FGeneSplicerLibTestPrinter::OnTestStart(const::testing::TestInfo & InTestInfo)
```

AST · строки 12–15

```
14 Вызывает UE_LOGF(LogGeneSplicerLibTest, Verbose, "Test %ls.%ls Starting", *FString(InTestInfo.test_suite_name()), *FString(InTestInfo.name()))
```

<a id="sym-66798"></a>

## FGeneSplicerLibTestPrinter::OnTestPartResult

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/GeneSplicerLibTestSuite.cpp, строка 17 · function

```
void FGeneSplicerLibTestPrinter::OnTestPartResult(const::testing::TestPartResult & InTestPartResult)
```

AST · строки 17–27

```
19 Если (InTestPartResult.failed())
21   Вызывает UE_LOGF(LogGeneSplicerLibTest, Error, "FAILED in %ls:%d\n%ls", *FString(InTestPartResult.file_name()), InTestPartResult.line_number(), *FString(InTestPartResult.summary()))
23 Иначе
25   Вызывает UE_LOGF(LogGeneSplicerLibTest, Verbose, "Succeeded in %ls:%d\n%ls", *FString(InTestPartResult.file_name()), InTestPartResult.line_number(), *FString(InTestPartResult.summary()))
```

<a id="sym-66799"></a>

## FGeneSplicerLibTestPrinter::OnTestEnd

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/GeneSplicerLibTestSuite.cpp, строка 29 · function

```
void FGeneSplicerLibTestPrinter::OnTestEnd(const::testing::TestInfo & InTestInfo)
```

AST · строки 29–32

```
31 Вызывает UE_LOGF(LogGeneSplicerLibTest, Verbose, "Test %ls.%ls Ending", *FString(InTestInfo.test_suite_name()), *FString(InTestInfo.name()))
```

<a id="sym-66800"></a>

## FGeneSplicerLibTestSuite::GetTests

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/GeneSplicerLibTestSuite.cpp, строка 37 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FGeneSplicerLibTestSuite,"GeneSplicerLib",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)void FGeneSplicerLibTestSuite::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 37–50

```
39 Вызывает ::testing::InitGoogleTest()
41 Объявляет — const ::testing::UnitTest* Instance = ::testing::UnitTest::GetInstance();
42 Цикл — for (int32 TestSuiteIndex = 0; TestSuiteIndex < Instance->total_test_suite_count(); ++TestSuiteIndex)
44   Объявляет — const ::testing::TestSuite* TestSuite = Instance->GetTestSuite(TestSuiteIndex);
45   Объявляет — const FString TestCaseName = FString::Format(TEXT("{0}"), { TestSuite->name() });
46   Вызывает OutBeautifiedNames.Add(TestCaseName)
49 Записывает в OutTestCommands значение OutBeautifiedNames
```

<a id="sym-66801"></a>

## FGeneSplicerLibTestSuite::RunTest

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/GeneSplicerLibTestSuite.cpp, строка 52 · function

```
bool FGeneSplicerLibTestSuite::RunTest(const FString & Parameters)
```

AST · строки 52–63

```
54 Объявляет — ::testing::TestEventListeners& Listeners = ::testing::UnitTest::GetInstance()->listeners();
56 Объявляет — FGeneSplicerLibTestPrinter TestPrinter;
57 Вызывает Listeners.Append(&TestPrinter)
59 Объявляет — const FString Filter = FString::Format(TEXT("{0}*"), { Parameters });
60 Объявляет — const TArray<ANSICHAR> TestFilter{ TCHAR_TO_ANSI(*Filter), Filter.Len() + 1 };
61 Записывает в ::testing::GTEST_FLAG(filter) значение TestFilter.GetData()
62 Возвращает (RUN_ALL_TESTS() == 0)
```

<a id="sym-66802"></a>

## gs4::assertVec3Near

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 23 · function

```
void gs4::assertVec3Near(Vec3 result,Vec3 expected,float threshold)
```

AST · строки 23–27

```
24 Вызывает ASSERT_NEAR(result.x, expected.x, threshold)
25 Вызывает ASSERT_NEAR(result.y, expected.y, threshold)
26 Вызывает ASSERT_NEAR(result.z, expected.z, threshold)
```

<a id="sym-66803"></a>

## gs4::assertNeutralMeshes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 29 · function

```
void gs4::assertNeutralMeshes(Reader * output,Reader * expected,float threshold)
```

AST · строки 29–39

```
30 Вызывает ASSERT_EQ(output->getMeshCount(), expected->getMeshCount())
31 Цикл — for (std::uint16_t meshIdx = 0u; meshIdx < expected->getMeshCount(); ++meshIdx)
32   Вызывает ASSERT_EQ(output->getVertexPositionCount(meshIdx), expected->getVertexPositionCount(meshIdx))
33   Цикл — for (std::uint32_t vertexIdx = 0u; vertexIdx < expected->getVertexPositionCount(meshIdx); ++vertexIdx)
34     Объявляет — Vec3 resultPosition = output->getVertexPosition(meshIdx, vertexIdx);
35     Объявляет — Vec3 expectedPosition = expected->getVertexPosition(meshIdx, vertexIdx);
36     Вызывает assertVec3Near(resultPosition, expectedPosition, threshold)
```

<a id="sym-66804"></a>

## gs4::assertNeutralMeshes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 41 · function

```
void gs4::assertNeutralMeshes(ConstArrayView<RawVector3Vector> neutralMeshes,Reader * expected)
```

AST · строки 41–58

```
42 Объявляет — std::uint16_t expectedMeshCount = expected->getMeshCount();
43 Объявляет — auto actualMeshCount = static_cast<std::uint16_t>(neutralMeshes.size());
44 Вызывает ASSERT_EQ(expectedMeshCount, actualMeshCount)
45 Цикл — for (std::uint16_t meshIdx = 0u; meshIdx < actualMeshCount; meshIdx++)
46   Объявляет — auto expectedVerticesXs = expected->getVertexPositionXs(meshIdx);
47   Объявляет — const auto& actualVerticesXs = neutralMeshes[meshIdx].xs;
48   Вызывает ASSERT_ELEMENTS_AND_SIZE_EQ(expectedVerticesXs, actualVerticesXs)
50   Объявляет — auto expectedVerticesYs = expected->getVertexPositionYs(meshIdx);
51   Объявляет — const auto& actualVerticesYs = neutralMeshes[meshIdx].ys;
52   Вызывает ASSERT_ELEMENTS_AND_SIZE_EQ(expectedVerticesYs, actualVerticesYs)
54   Объявляет — auto expectedVerticesZs = expected->getVertexPositionZs(meshIdx);
55   Объявляет — const auto& actualVerticesZs = neutralMeshes[meshIdx].zs;
56   Вызывает ASSERT_ELEMENTS_AND_SIZE_EQ(expectedVerticesZs, actualVerticesZs)
```

<a id="sym-66805"></a>

## gs4::assertNeutralMeshPoolData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 60 · function

```
void gs4::assertNeutralMeshPoolData(ConstArrayView<XYZTiledMatrix<16u>> actualData,const Vector<Matrix<XYZBlock<16u>>> & expectedData)
```

AST · строки 60–75

```
62 Вызывает ASSERT_EQ(actualData.size(), expectedData.size())
63 Цикл — for (std::uint16_t meshIndex = 0; meshIndex < expectedData.size(); meshIndex++)
64   Объявляет — const auto& mesh = actualData[meshIndex];
65   Объявляет — const auto& expectedMesh = expectedData[meshIndex];
66   Объявляет — std::size_t blockCount = mesh.rowCount();
67   Вызывает ASSERT_EQ(blockCount, expectedMesh.size())
69   Цикл — for (std::uint32_t blockIdx = 0u; blockIdx < blockCount; blockIdx++)
70     Цикл — for (std::size_t dnaIdx = 0u; dnaIdx < mesh[blockIdx].size(); dnaIdx++)
71       Вызывает ASSERT_EQ(mesh[blockIdx][dnaIdx], expectedMesh[blockIdx][dnaIdx])
```

<a id="sym-66806"></a>

## gs4::assertBlendShapeTargets

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 77 · function

```
void gs4::assertBlendShapeTargets(Reader * output,Reader * expected,float threshold)
```

AST · строки 77–96

```
78 Вызывает ASSERT_EQ(output->getMeshCount(), expected->getMeshCount())
79 Цикл — for (std::uint16_t meshIdx = 0u; meshIdx < expected->getMeshCount(); ++meshIdx)
80   Вызывает ASSERT_EQ(output->getBlendShapeTargetCount(meshIdx), expected->getBlendShapeTargetCount(meshIdx))
81   Цикл — for (std::uint16_t bsIdx = 0u; bsIdx < expected->getBlendShapeTargetCount(meshIdx); ++bsIdx)
82     Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaCount(meshIdx, bsIdx), expected->getBlendShapeTargetDeltaCount(meshIdx, bsIdx))
85     Объявляет — auto resultIndices = output->getBlendShapeTargetVertexIndices(meshIdx, bsIdx);
86     Объявляет — auto expectedIndices = expected->getBlendShapeTargetVertexIndices(meshIdx, bsIdx);
87     Вызывает ASSERT_EQ(resultIndices, expectedIndices)
89     Цикл — for (std::uint32_t deltaIdx = 0u; deltaIdx < expected->getBlendShapeTargetDeltaCount(meshIdx, bsIdx); ++deltaIdx)
90       Объявляет — Vec3 resultDelta = output->getBlendShapeTargetDelta(meshIdx, bsIdx, deltaIdx);
91       Объявляет — Vec3 expectedDelta = expected->getBlendShapeTargetDelta(meshIdx, bsIdx, deltaIdx);
92       Вызывает assertVec3Near(resultDelta, expectedDelta, threshold)
```

<a id="sym-66807"></a>

## gs4::assertBlendShapeTargets

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 98 · function

```
void gs4::assertBlendShapeTargets(const VariableWidthMatrix<RawBlendShapeTarget> & blendShapeTargets,Reader * expected)
```

AST · строки 98–121

```
99 Объявляет — std::uint16_t expectedMeshCount = expected->getMeshCount();
101 Вызывает ASSERT_EQ(blendShapeTargets.rowCount(), expectedMeshCount)
102 Цикл — for (std::uint16_t meshIndex = 0u; meshIndex < expectedMeshCount; meshIndex++)
103   Объявляет — auto mesh = blendShapeTargets[meshIndex];
105   Объявляет — std::uint16_t expectedBlendShapeCount = expected->getBlendShapeTargetCount(meshIndex);
106   Вызывает ASSERT_EQ(mesh.size(), expectedBlendShapeCount)
108   Цикл — for (std::uint16_t bsIdx = 0u; bsIdx < expectedBlendShapeCount; bsIdx++)
109     Объявляет — auto expectedIndices = expected->getBlendShapeTargetVertexIndices(meshIndex, bsIdx);
110     Вызывает ASSERT_ELEMENTS_AND_SIZE_EQ(mesh[bsIdx].vertexIndices, expectedIndices)
111     Объявляет — auto expectedXs = expected->getBlendShapeTargetDeltaXs(meshIndex, bsIdx);
112     Объявляет — auto expectedYs = expected->getBlendShapeTargetDeltaYs(meshIndex, bsIdx);
113     Объявляет — auto expectedZs = expected->getBlendShapeTargetDeltaZs(meshIndex, bsIdx);
115     Объявляет — const auto& actualDeltas = mesh[bsIdx].deltas;
116     Вызывает ASSERT_ELEMENTS_AND_SIZE_EQ(actualDeltas.xs, expectedXs)
117     Вызывает ASSERT_ELEMENTS_AND_SIZE_EQ(actualDeltas.ys, expectedYs)
118     Вызывает ASSERT_ELEMENTS_AND_SIZE_EQ(actualDeltas.zs, expectedZs)
```

<a id="sym-66808"></a>

## gs4::assertBlendShapePoolVertexIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 123 · function

```
void gs4::assertBlendShapePoolVertexIndices(ConstArrayView<VariableWidthMatrix<std::uint32_t>> indices,const Vector<Matrix<std::uint32_t>> & expectedIndices)
```

AST · строки 123–136

```
125 Вызывает ASSERT_EQ(indices.size(), expectedIndices.size())
126 Цикл — for (std::uint16_t meshIndex = 0u; meshIndex < indices.size(); meshIndex++)
127   Объявляет — const auto& mesh = indices[meshIndex];
128   Объявляет — const auto& expectedMesh = expectedIndices[meshIndex];
129   Объявляет — auto blendShapeCount = static_cast<std::uint16_t>(mesh.rowCount());
130   Вызывает ASSERT_EQ(blendShapeCount, expectedMesh.size())
132   Цикл — for (std::uint16_t bsIdx = 0u; bsIdx < blendShapeCount; bsIdx++)
133     Вызывает ASSERT_EQ(mesh[bsIdx], expectedMesh[bsIdx])
```

<a id="sym-66809"></a>

## gs4::assertBlendShapePoolDeltas

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 139 · function

```
void gs4::assertBlendShapePoolDeltas(const VariableWidthMatrix<AlignedVariableWidthMatrix<XYZBlock<BlockSize>>> & deltas,const Matrix<Matrix<XYZBlock<BlockSize>>> & expectedDeltas)
```

AST · строки 139–161

```
141 Вызывает ASSERT_EQ(deltas.rowCount(), expectedDeltas.size())
142 Цикл — for (std::uint16_t meshIndex = 0; meshIndex < expectedDeltas.size(); meshIndex++)
143   Объявляет — auto mesh = deltas[meshIndex];
144   Объявляет — const auto& expectedMesh = expectedDeltas[meshIndex];
145   Вызывает ASSERT_EQ(mesh.size(), expectedMesh.size())
147   Цикл — for (std::uint16_t bsIdx = 0u; bsIdx < mesh.size(); bsIdx++)
148     Объявляет — const auto& blendShape = mesh[bsIdx];
149     Объявляет — const auto& expectedBlendShape = expectedMesh[bsIdx];
150     Объявляет — auto blockCount = static_cast<std::uint16_t>(blendShape.rowCount());
152     Цикл — for (std::uint32_t blockIdx = 0u; blockIdx < blockCount; blockIdx++)
153       Цикл — for (std::size_t dnaIdx = 0u; dnaIdx < blendShape[blockIdx].size(); dnaIdx++)
154         Объявляет — const auto& dnaValues = blendShape[blockIdx][dnaIdx];
155         Объявляет — const auto& expectedDNAValues = expectedBlendShape[blockIdx][dnaIdx];
156         Вызывает ASSERT_EQ(dnaValues, expectedDNAValues)
```

<a id="sym-66810"></a>

## gs4::assertBlendShapePoolArchDeltas

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 164 · function

```
void gs4::assertBlendShapePoolArchDeltas(const Vector<AlignedVariableWidthMatrix<XYZBlock<BlockSize>>> & deltas,const Vector<Matrix<XYZBlock<BlockSize>>> & expectedDeltas)
```

AST · строки 164–185

```
166 Вызывает ASSERT_EQ(deltas.size(), expectedDeltas.size())
168 Цикл — for (std::uint16_t meshIndex = 0; meshIndex < expectedDeltas.size(); meshIndex++)
169   Объявляет — auto mesh = deltas[meshIndex];
170   Объявляет — const auto& expectedMesh = expectedDeltas[meshIndex];
171   Вызывает ASSERT_EQ(mesh.rowCount(), expectedMesh.size())
173   Цикл — for (std::uint16_t bsIdx = 0u; bsIdx < mesh.rowCount(); bsIdx++)
174     Объявляет — const auto& blendShape = mesh[bsIdx];
175     Объявляет — const auto& expectedBlendShape = expectedMesh[bsIdx];
176     Объявляет — auto blockCount = static_cast<std::uint16_t>(blendShape.size());
178     Цикл — for (std::uint32_t blockIdx = 0u; blockIdx < blockCount; blockIdx++)
179       Объявляет — const auto& archValues = blendShape[blockIdx];
180       Объявляет — const auto& expectedDNAValues = expectedBlendShape[blockIdx];
181       Вызывает ASSERT_EQ(archValues, expectedDNAValues)
```

<a id="sym-66811"></a>

## gs4::assertBlendShapePoolDNAIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 187 · function

```
void gs4::assertBlendShapePoolDNAIndices(const VariableWidthMatrix<VariableWidthMatrix<std::uint16_t>> & dnaIndices,const Matrix<Matrix<std::uint16_t>> & expectedDNAIndices)
```

AST · строки 187–210

```
189 Вызывает ASSERT_EQ(dnaIndices.rowCount(), expectedDNAIndices.size())
191 Цикл — for (std::uint16_t meshIndex = 0; meshIndex < expectedDNAIndices.size(); meshIndex++)
192   Объявляет — auto mesh = dnaIndices[meshIndex];
193   Объявляет — const auto& expectedMesh = expectedDNAIndices[meshIndex];
194   Вызывает ASSERT_EQ(mesh.size(), expectedMesh.size())
196   Цикл — for (std::uint16_t bsIdx = 0u; bsIdx < mesh.size(); bsIdx++)
197     Объявляет — const auto& blendShape = mesh[bsIdx];
198     Объявляет — const auto& expectedBlendShape = expectedMesh[bsIdx];
199     Объявляет — auto blockCount = static_cast<std::uint16_t>(blendShape.rowCount());
201     Цикл — for (std::uint32_t blockIdx = 0u; blockIdx < blockCount; blockIdx++)
202       Цикл — for (std::size_t dnaIdx = 0u; dnaIdx < blendShape[blockIdx].size(); dnaIdx++)
203         Объявляет — const auto& indices = blendShape[blockIdx][dnaIdx];
204         Объявляет — const auto& expectedIndices = expectedBlendShape[blockIdx][dnaIdx];
205         Вызывает ASSERT_EQ(indices, expectedIndices)
```

<a id="sym-66812"></a>

## gs4::assertNeutralJointTranslations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 212 · function

```
void gs4::assertNeutralJointTranslations(Reader * output,Reader * expected,float threshold)
```

AST · строки 212–219

```
213 Вызывает ASSERT_EQ(output->getJointCount(), expected->getJointCount())
214 Цикл — for (std::uint16_t jointIdx = 0u; jointIdx < expected->getJointCount(); ++jointIdx)
215   Объявляет — Vec3 resultOffset = output->getNeutralJointTranslation(jointIdx);
216   Объявляет — Vec3 expectedOffset = expected->getNeutralJointTranslation(jointIdx);
217   Вызывает assertVec3Near(resultOffset, expectedOffset, threshold)
```

<a id="sym-66813"></a>

## gs4::assertNeutralJointTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 221 · function

```
void gs4::assertNeutralJointTranslation(const RawVector3Vector & neutralJoints,Reader * expected)
```

AST · строки 221–230

```
222 Объявляет — auto expectedTranslationXs = expected->getNeutralJointTranslationXs();
223 Вызывает ASSERT_ELEMENTS_AND_SIZE_EQ(neutralJoints.xs, expectedTranslationXs)
225 Объявляет — auto expectedTranslationYs = expected->getNeutralJointTranslationYs();
226 Вызывает ASSERT_ELEMENTS_AND_SIZE_EQ(neutralJoints.ys, expectedTranslationYs)
228 Объявляет — auto expectedTranslationZs = expected->getNeutralJointTranslationZs();
229 Вызывает ASSERT_ELEMENTS_AND_SIZE_EQ(neutralJoints.zs, expectedTranslationZs)
```

<a id="sym-66814"></a>

## gs4::assertNeutralJoints

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 232 · function

```
void gs4::assertNeutralJoints(const RawVector3Vector & actual,Vector<Vector3> expected,float threshold)
```

AST · строки 232–239

```
233 Вызывает ASSERT_EQ(actual.size(), expected.size())
234 Цикл — for (std::size_t i = 0; i < actual.size(); i++)
235   Вызывает ASSERT_NEAR(actual.xs[i], expected[i].x, threshold)
236   Вызывает ASSERT_NEAR(actual.ys[i], expected[i].y, threshold)
237   Вызывает ASSERT_NEAR(actual.zs[i], expected[i].z, threshold)
```

<a id="sym-66815"></a>

## gs4::assertNeutralJointPool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 241 · function

```
void gs4::assertNeutralJointPool(const XYZTiledMatrix<16u> & actual,const Matrix<XYZBlock<16u>> & expected)
```

AST · строки 241–256

```
242 Объявляет — std::size_t blockCount = actual.rowCount();
243 Вызывает ASSERT_EQ(blockCount, expected.size())
245 Цикл — for (std::uint32_t blockIdx = 0u; blockIdx < blockCount; blockIdx++)
246   Цикл — for (std::size_t dnaIdx = 0u; dnaIdx < expected[blockIdx].size(); dnaIdx++)
247     Объявляет — const auto& actualBlock = actual[blockIdx][dnaIdx];
248     Объявляет — const auto& expectedBlock = expected[blockIdx][dnaIdx];
249     Цикл — for (std::size_t i = 0; i < 16; i++)
250       Вызывает ASSERT_NEAR(actualBlock.Xs[i], expectedBlock.Xs[i], 0.001)
251       Вызывает ASSERT_NEAR(actualBlock.Ys[i], expectedBlock.Ys[i], 0.001)
252       Вызывает ASSERT_NEAR(actualBlock.Zs[i], expectedBlock.Zs[i], 0.001)
```

<a id="sym-66816"></a>

## gs4::assertNeutralJointRotations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 258 · function

```
void gs4::assertNeutralJointRotations(Reader * output,Reader * expected,float threshold)
```

AST · строки 258–265

```
259 Вызывает ASSERT_EQ(output->getJointCount(), expected->getJointCount())
260 Цикл — for (std::uint16_t jointIdx = 0u; jointIdx < expected->getJointCount(); ++jointIdx)
261   Объявляет — Vec3 resultOffset = output->getNeutralJointRotation(jointIdx);
262   Объявляет — Vec3 expectedOffset = expected->getNeutralJointRotation(jointIdx);
263   Вызывает assertVec3Near(resultOffset, expectedOffset, threshold)
```

<a id="sym-66817"></a>

## gs4::assertNeutralJointRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 267 · function

```
void gs4::assertNeutralJointRotation(const RawVector3Vector & neutralJoints,Reader * expected)
```

AST · строки 267–276

```
268 Объявляет — auto expectedRotationXs = expected->getNeutralJointRotationXs();
269 Вызывает ASSERT_ELEMENTS_AND_SIZE_EQ(neutralJoints.xs, expectedRotationXs)
271 Объявляет — auto expectedRotationYs = expected->getNeutralJointRotationYs();
272 Вызывает ASSERT_ELEMENTS_AND_SIZE_EQ(neutralJoints.ys, expectedRotationYs)
274 Объявляет — auto expectedRotationZs = expected->getNeutralJointRotationZs();
275 Вызывает ASSERT_ELEMENTS_AND_SIZE_EQ(neutralJoints.zs, expectedRotationZs)
```

<a id="sym-66818"></a>

## gs4::assertJointBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 278 · function

```
void gs4::assertJointBehavior(Reader * output,Reader * expected,float threshold)
```

AST · строки 278–293

```
279 Вызывает ASSERT_EQ(output->getJointGroupCount(), expected->getJointGroupCount())
280 Цикл — for (std::uint16_t jointGroupIdx = 0u; jointGroupIdx < expected->getJointGroupCount(); ++jointGroupIdx)
281   Объявляет — auto resultOutputIndices = output->getJointGroupOutputIndices(jointGroupIdx);
282   Объявляет — auto expectedOutputIndices = expected->getJointGroupOutputIndices(jointGroupIdx);
283   Вызывает ASSERT_EQ(resultOutputIndices, expectedOutputIndices)
285   Объявляет — auto resultValues = output->getJointGroupValues(jointGroupIdx);
286   Объявляет — auto expectedValues = expected->getJointGroupValues(jointGroupIdx);
287   Вызывает ASSERT_ELEMENTS_NEAR(resultValues, expectedValues, expectedValues.size(), threshold)
289   Объявляет — auto resultLODs = output->getJointGroupLODs(jointGroupIdx);
290   Объявляет — auto expectedLODs = expected->getJointGroupLODs(jointGroupIdx);
291   Вызывает ASSERT_EQ(resultLODs, expectedLODs)
```

<a id="sym-66819"></a>

## gs4::assertJointBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 295 · function

```
void gs4::assertJointBehavior(ConstArrayView<RawJointGroup> jointGroups,Reader * expected)
```

AST · строки 295–315

```
296 Объявляет — std::uint16_t expectedJointGroupCount = expected->getJointGroupCount();
298 Вызывает ASSERT_EQ(jointGroups.size(), expectedJointGroupCount)
299 Цикл — for (std::uint16_t jointGroupIdx = 0u; jointGroupIdx < expectedJointGroupCount; jointGroupIdx++)
301   Объявляет — const auto& actualJointGroup = jointGroups[jointGroupIdx];
303   Объявляет — auto expectedInputIndices = expected->getJointGroupInputIndices(jointGroupIdx);
304   Вызывает ASSERT_ELEMENTS_AND_SIZE_EQ(expectedInputIndices, actualJointGroup.inputIndices)
306   Объявляет — auto expectedOutputIndices = expected->getJointGroupOutputIndices(jointGroupIdx);
307   Вызывает ASSERT_ELEMENTS_AND_SIZE_EQ(expectedOutputIndices, actualJointGroup.outputIndices)
309   Объявляет — auto expectedLODs = expected->getJointGroupLODs(jointGroupIdx);
310   Вызывает ASSERT_ELEMENTS_AND_SIZE_EQ(expectedLODs, actualJointGroup.lods)
312   Объявляет — auto expectedValues = expected->getJointGroupValues(jointGroupIdx);
313   Вызывает ASSERT_ELEMENTS_AND_SIZE_EQ(expectedValues, actualJointGroup.values)
```

<a id="sym-66820"></a>

## gs4::assertJointBehaviorPoolIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 317 · function

```
void gs4::assertJointBehaviorPoolIndices(const VariableWidthMatrix<std::uint16_t> & indices,const Matrix<std::uint16_t> & expectedIndices)
```

AST · строки 317–324

```
319 Объявляет — auto jointGroupCount = static_cast<std::uint16_t>(expectedIndices.size());
320 Вызывает ASSERT_EQ(indices.rowCount(), jointGroupCount)
321 Цикл — for (std::uint16_t jntGrpIdx = 0u; jntGrpIdx < jointGroupCount; jntGrpIdx++)
322   Вызывает ASSERT_EQ(indices[jntGrpIdx], expectedIndices[jntGrpIdx])
```

<a id="sym-66821"></a>

## gs4::assertJointBehaviorValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 326 · function

```
void gs4::assertJointBehaviorValues(ConstArrayView<SingleJointBehavior> actualJoints,const Vector<canonical::JBJoint> & expectedJoints)
```

AST · строки 326–346

```
328 Цикл — for (std::uint16_t jntOffset = 0u; jntOffset < expectedJoints.size(); jntOffset++)
329   Объявляет — const auto& joint = actualJoints[jntOffset];
330   Объявляет — const auto& expectedJoint = expectedJoints[jntOffset];
331   Объявляет — auto blockValues = joint.getValues();
332   Вызывает ASSERT_EQ(blockValues.size(), expectedJoint.blockValues.size())
334   Цикл — for (std::size_t outPos = 0; outPos < blockValues.size(); outPos++)
335     Объявляет — const auto& outPosValues = blockValues[outPos];
336     Объявляет — const auto& expectedOutPosValues = expectedJoint.blockValues[outPos];
337     Вызывает ASSERT_EQ(outPosValues.rowCount(), expectedOutPosValues.size())
339     Цикл — for (std::size_t vBlockIdx = 0u; vBlockIdx < outPosValues.rowCount(); vBlockIdx++)
340       Цикл — for (std::size_t dnaIdx = 0u; dnaIdx < outPosValues[vBlockIdx].size(); dnaIdx++)
341         Вызывает ASSERT_EQ(outPosValues[vBlockIdx][dnaIdx], expectedOutPosValues[vBlockIdx][dnaIdx])
```

<a id="sym-66822"></a>

## gs4::assertSkinWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 348 · function

```
void gs4::assertSkinWeights(Reader * output,Reader * expected,float threshold)
```

AST · строки 348–362

```
349 Вызывает ASSERT_EQ(output->getMeshCount(), expected->getMeshCount())
350 Цикл — for (std::uint16_t meshIdx = 0; meshIdx < expected->getMeshCount(); ++meshIdx)
351   Вызывает ASSERT_EQ(output->getVertexPositionCount(meshIdx), expected->getVertexPositionCount(meshIdx))
352   Цикл — for (std::uint32_t vertexIdx = 0; vertexIdx < expected->getVertexPositionCount(meshIdx); ++vertexIdx)
353     Объявляет — auto resultWeights = output->getSkinWeightsValues(meshIdx, vertexIdx);
354     Объявляет — auto expectedWeights = expected->getSkinWeightsValues(meshIdx, vertexIdx);
355     Вызывает ASSERT_ELEMENTS_NEAR(resultWeights, expectedWeights, expectedWeights.size(), threshold)
357     Объявляет — auto resultJointIndices = output->getSkinWeightsJointIndices(meshIdx, vertexIdx);
358     Объявляет — auto expectedJointIndices = expected->getSkinWeightsJointIndices(meshIdx, vertexIdx);
359     Вызывает ASSERT_EQ(resultJointIndices, expectedJointIndices)
```

<a id="sym-66823"></a>

## gs4::assertSkinWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 364 · function

```
void gs4::assertSkinWeights(ConstArrayView<Vector<RawVertexSkinWeights>> skinWeights,Reader * expected)
```

AST · строки 364–384

```
365 Объявляет — std::uint16_t expectedMeshCount = expected->getMeshCount();
366 Объявляет — auto actualMeshCount = static_cast<std::uint16_t>(skinWeights.size());
367 Вызывает ASSERT_EQ(actualMeshCount, expectedMeshCount)
369 Цикл — for (std::uint16_t meshIdx = 0u; meshIdx < actualMeshCount; meshIdx++)
370   Объявляет — std::uint32_t expectedSkinWeightCount = expected->getSkinWeightsCount(meshIdx);
371   Объявляет — auto actualSkinWeightCount = static_cast<std::uint32_t>(skinWeights[meshIdx].size());
372   Вызывает ASSERT_EQ(actualSkinWeightCount, expectedSkinWeightCount)
374   Цикл — for (std::uint32_t vertexIdx = 0u; vertexIdx < expectedSkinWeightCount; vertexIdx++)
375     Объявляет — auto expectedValues = expected->getSkinWeightsValues(meshIdx, vertexIdx);
376     Объявляет — const auto& actualValues = skinWeights[meshIdx][vertexIdx].weights;
377     Вызывает ASSERT_ELEMENTS_AND_SIZE_EQ(actualValues, expectedValues)
379     Объявляет — auto expectedJointIndices = expected->getSkinWeightsJointIndices(meshIdx, vertexIdx);
380     Объявляет — const auto& actualJointIndices = skinWeights[meshIdx][vertexIdx].jointIndices;
381     Вызывает ASSERT_ELEMENTS_AND_SIZE_EQ(actualJointIndices, expectedJointIndices)
```

<a id="sym-66824"></a>

## gs4::assertSkinWeightPoolJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 386 · function

```
void gs4::assertSkinWeightPoolJointIndices(ConstArrayView<VariableWidthMatrix<std::uint16_t>> indices,const Vector<Matrix<std::uint16_t>> & expectedIndices)
```

AST · строки 386–400

```
388 Вызывает ASSERT_EQ(indices.size(), expectedIndices.size())
390 Цикл — for (std::uint32_t meshIndex = 0u; meshIndex < indices.size(); meshIndex++)
391   Объявляет — const auto& mesh = indices[meshIndex];
392   Объявляет — const auto& expectedMesh = expectedIndices[meshIndex];
393   Объявляет — const auto vertexCount = mesh.rowCount();
394   Вызывает ASSERT_EQ(vertexCount, expectedMesh.size())
396   Цикл — for (std::uint16_t vtxIdx = 0u; vtxIdx < vertexCount; vtxIdx++)
397     Вызывает ASSERT_EQ(mesh[vtxIdx], expectedMesh[vtxIdx])
```

<a id="sym-66825"></a>

## gs4::assertSkinWeightPoolValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 402 · function

```
void gs4::assertSkinWeightPoolValues(const VariableWidthMatrix<TiledMatrix2D<16u>> & weights,const Matrix<Matrix<VBlock<16u>>> & expectedWeights)
```

AST · строки 402–428

```
404 Вызывает ASSERT_EQ(weights.rowCount(), expectedWeights.size())
406 Цикл — for (std::uint16_t meshIndex = 0; meshIndex < weights.rowCount(); meshIndex++)
407   Объявляет — auto mesh = weights[meshIndex];
408   Объявляет — const auto& expectedMesh = expectedWeights[meshIndex];
409   Объявляет — auto blockCount = static_cast<std::uint32_t>(mesh.size());
410   Вызывает ASSERT_EQ(blockCount, expectedMesh.size())
412   Цикл — for (std::uint32_t blockIdx = 0u; blockIdx < blockCount; blockIdx++)
413     Объявляет — const auto& dnaBlock = mesh[blockIdx];
414     Объявляет — const auto& expectedDNABlock = expectedMesh[blockIdx];
416     Цикл — for (std::size_t dnaIdx = 0u; dnaIdx < expectedDNABlock.size(); dnaIdx++)
417       Объявляет — auto dnaValues = dnaBlock[dnaIdx];
418       Объявляет — const auto& expectedDNAValues = expectedDNABlock[dnaIdx];
419       Вызывает ASSERT_EQ(dnaValues.size(), expectedDNAValues.size())
420       Объявляет — auto jntPosCount = static_cast<std::uint16_t>(dnaValues.size());
422       Цикл — for (std::uint32_t jntPos = 0u; jntPos < jntPosCount; jntPos++)
423         Вызывает ASSERT_EQ(dnaValues[jntPos], expectedDNAValues[jntPos])
```

<a id="sym-66826"></a>

## gs4::assertRawGenes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/Assertions.h, строка 430 · function

```
void gs4::assertRawGenes(const RawGenes & rawGenes,Reader * expected)
```

AST · строки 430–447

```
431 Вызывает ASSERT_EQ(expected->getMeshCount(), rawGenes.getMeshCount())
432 Цикл — for (std::uint16_t meshIdx = 0u; meshIdx < rawGenes.getMeshCount(); meshIdx++)
433   Вызывает ASSERT_EQ(expected->getVertexPositionCount(meshIdx), rawGenes.getVertexCount(meshIdx))
434   Вызывает ASSERT_EQ(expected->getSkinWeightsCount(meshIdx), rawGenes.getSkinWeightsCount(meshIdx))
436 Вызывает ASSERT_EQ(expected->getJointCount(), rawGenes.getJointCount())
437 Вызывает assertNeutralMeshes(rawGenes.getNeutralMeshes(), expected)
438 Вызывает assertBlendShapeTargets(rawGenes.getBlendShapeTargets(), expected)
439 Вызывает assertSkinWeights(rawGenes.getSkinWeights(), expected)
440 Вызывает assertNeutralJoints(rawGenes.getNeutralJoints(JointAttribute::Translation), canonical::expectedRawGenesNeutralJointTranslations, 0.0001f)
443 Вызывает assertNeutralJoints(rawGenes.getNeutralJoints(JointAttribute::Rotation), canonical::expectedRawGenesNeutralJointRotations, 0.0001f)
446 Вызывает assertJointBehavior(rawGenes.getJointGroups(), expected)
```

<a id="sym-66827"></a>

## gs4::FixtureReader::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 30 · function

```
FixtureReader * gs4::FixtureReader::create(std::uint16_t dnaIndex)
```

AST · строки 30–32

```
31 Возвращает new FixtureReader(dnaIndex)
```

<a id="sym-66828"></a>

## gs4::FixtureReader::destroy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 34 · function

```
void gs4::FixtureReader::destroy(FixtureReader * instance)
```

AST · строки 34–36

```
35 Операция — delete instance
```

<a id="sym-66829"></a>

## gs4::FixtureReader::FixtureReader

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 38 · function

```
gs4::FixtureReader::FixtureReader(std::uint16_t dnaIndex_)
```

AST · строки 38–40

```
38 Инициализирует — : dnaIndex{dnaIndex_}
39 Пустое тело функции.
```

<a id="sym-66830"></a>

## gs4::FixtureReader::getName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 42 · function

```
StringView gs4::FixtureReader::getName() const
```

AST · строки 42–44

```
43 Возвращает {"Character", 9ul}
```

<a id="sym-66831"></a>

## gs4::FixtureReader::getPSDCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 46 · function

```
std::uint16_t gs4::FixtureReader::getPSDCount() const
```

AST · строки 46–48

```
47 Возвращает canonical::psdCount
```

<a id="sym-66832"></a>

## gs4::FixtureReader::getMeshCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 50 · function

```
std::uint16_t gs4::FixtureReader::getMeshCount() const
```

AST · строки 50–52

```
51 Возвращает canonical::meshCount
```

<a id="sym-66833"></a>

## gs4::FixtureReader::getJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 54 · function

```
std::uint16_t gs4::FixtureReader::getJointCount() const
```

AST · строки 54–56

```
55 Возвращает canonical::jointCount
```

<a id="sym-66834"></a>

## gs4::FixtureReader::getMeshName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 58 · function

```
StringView gs4::FixtureReader::getMeshName(std::uint16_t meshIndex) const
```

AST · строки 58–60

```
59 Возвращает {"testMesh", 8ul}
```

<a id="sym-66835"></a>

## gs4::FixtureReader::getJointName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 62 · function

```
StringView gs4::FixtureReader::getJointName(std::uint16_t jointIndex) const
```

AST · строки 62–64

```
63 Возвращает {"testJoint", 9ul}
```

<a id="sym-66836"></a>

## gs4::FixtureReader::getBlendShapeChannelName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 66 · function

```
StringView gs4::FixtureReader::getBlendShapeChannelName(std::uint16_t channelIndex) const
```

AST · строки 66–68

```
67 Возвращает {"testBlendShape", 14ul}
```

<a id="sym-66837"></a>

## gs4::FixtureReader::getNeutralJointTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 70 · function

```
Vector3 gs4::FixtureReader::getNeutralJointTranslation(std::uint16_t index) const
```

AST · строки 70–74

```
71 Возвращает {canonical::neutralJointTranslations[dnaIndex][0ul][index], canonical::neutralJointTranslations[dnaIndex][1ul][index], canonical::neutralJointTranslations[dnaIndex][2ul][index]}
```

<a id="sym-66838"></a>

## gs4::FixtureReader::getNeutralJointTranslationXs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 76 · function

```
ConstArrayView<float> gs4::FixtureReader::getNeutralJointTranslationXs() const
```

AST · строки 76–78

```
77 Возвращает ConstArrayView<float>{canonical::neutralJointTranslations[dnaIndex][0ul]}
```

<a id="sym-66839"></a>

## gs4::FixtureReader::getNeutralJointTranslationYs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 80 · function

```
ConstArrayView<float> gs4::FixtureReader::getNeutralJointTranslationYs() const
```

AST · строки 80–82

```
81 Возвращает ConstArrayView<float>{canonical::neutralJointTranslations[dnaIndex][1ul]}
```

<a id="sym-66840"></a>

## gs4::FixtureReader::getNeutralJointTranslationZs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 84 · function

```
ConstArrayView<float> gs4::FixtureReader::getNeutralJointTranslationZs() const
```

AST · строки 84–86

```
85 Возвращает ConstArrayView<float>{canonical::neutralJointTranslations[dnaIndex][2ul]}
```

<a id="sym-66841"></a>

## gs4::FixtureReader::getNeutralJointRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 88 · function

```
Vector3 gs4::FixtureReader::getNeutralJointRotation(std::uint16_t index) const
```

AST · строки 88–92

```
89 Возвращает {canonical::neutralJointRotations[dnaIndex][0ul][index], canonical::neutralJointRotations[dnaIndex][1ul][index], canonical::neutralJointRotations[dnaIndex][2ul][index]}
```

<a id="sym-66842"></a>

## gs4::FixtureReader::getNeutralJointRotationXs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 94 · function

```
ConstArrayView<float> gs4::FixtureReader::getNeutralJointRotationXs() const
```

AST · строки 94–96

```
95 Возвращает ConstArrayView<float>{canonical::neutralJointRotations[dnaIndex][0ul]}
```

<a id="sym-66843"></a>

## gs4::FixtureReader::getNeutralJointRotationYs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 98 · function

```
ConstArrayView<float> gs4::FixtureReader::getNeutralJointRotationYs() const
```

AST · строки 98–100

```
99 Возвращает ConstArrayView<float>{canonical::neutralJointRotations[dnaIndex][1ul]}
```

<a id="sym-66844"></a>

## gs4::FixtureReader::getNeutralJointRotationZs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 102 · function

```
ConstArrayView<float> gs4::FixtureReader::getNeutralJointRotationZs() const
```

AST · строки 102–104

```
103 Возвращает ConstArrayView<float>{canonical::neutralJointRotations[dnaIndex][2ul]}
```

<a id="sym-66845"></a>

## gs4::FixtureReader::getVertexPositionCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 106 · function

```
std::uint32_t gs4::FixtureReader::getVertexPositionCount(std::uint16_t meshIndex) const
```

AST · строки 106–108

```
107 Возвращает static_cast<std::uint32_t>(canonical::neutralMeshes[dnaIndex][meshIndex][0].size())
```

<a id="sym-66846"></a>

## gs4::FixtureReader::getVertexPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 110 · function

```
dna::Position gs4::FixtureReader::getVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 110–114

```
111 Возвращает {canonical::neutralMeshes[dnaIndex][meshIndex][0ul][vertexIndex], canonical::neutralMeshes[dnaIndex][meshIndex][1ul][vertexIndex], canonical::neutralMeshes[dnaIndex][meshIndex][2ul][vertexIndex]}
```

<a id="sym-66847"></a>

## gs4::FixtureReader::getVertexPositionXs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 116 · function

```
ConstArrayView<float> gs4::FixtureReader::getVertexPositionXs(std::uint16_t meshIndex) const
```

AST · строки 116–118

```
117 Возвращает ConstArrayView<float>{canonical::neutralMeshes[dnaIndex][meshIndex][0ul]}
```

<a id="sym-66848"></a>

## gs4::FixtureReader::getVertexPositionYs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 120 · function

```
ConstArrayView<float> gs4::FixtureReader::getVertexPositionYs(std::uint16_t meshIndex) const
```

AST · строки 120–122

```
121 Возвращает ConstArrayView<float>{canonical::neutralMeshes[dnaIndex][meshIndex][1ul]}
```

<a id="sym-66849"></a>

## gs4::FixtureReader::getVertexPositionZs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 124 · function

```
ConstArrayView<float> gs4::FixtureReader::getVertexPositionZs(std::uint16_t meshIndex) const
```

AST · строки 124–126

```
125 Возвращает ConstArrayView<float>{canonical::neutralMeshes[dnaIndex][meshIndex][2ul]}
```

<a id="sym-66850"></a>

## gs4::FixtureReader::getVertexNormalCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 128 · function

```
std::uint32_t gs4::FixtureReader::getVertexNormalCount(std::uint16_t meshIndex) const
```

AST · строки 128–130

```
129 Возвращает static_cast<std::uint32_t>(canonical::neutralMeshes[dnaIndex][meshIndex][0].size())
```

<a id="sym-66851"></a>

## gs4::FixtureReader::getVertexNormal

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 132 · function

```
dna::Normal gs4::FixtureReader::getVertexNormal(std::uint16_t meshIndex,std::uint32_t normalIndex) const
```

AST · строки 132–136

```
133 Возвращает {canonical::neutralMeshes[dnaIndex][meshIndex][0ul][normalIndex], canonical::neutralMeshes[dnaIndex][meshIndex][1ul][normalIndex], canonical::neutralMeshes[dnaIndex][meshIndex][2ul][normalIndex]}
```

<a id="sym-66852"></a>

## gs4::FixtureReader::getVertexNormalXs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 138 · function

```
ConstArrayView<float> gs4::FixtureReader::getVertexNormalXs(std::uint16_t meshIndex) const
```

AST · строки 138–140

```
139 Возвращает ConstArrayView<float>{canonical::neutralMeshes[dnaIndex][meshIndex][0ul]}
```

<a id="sym-66853"></a>

## gs4::FixtureReader::getVertexNormalYs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 142 · function

```
ConstArrayView<float> gs4::FixtureReader::getVertexNormalYs(std::uint16_t meshIndex) const
```

AST · строки 142–144

```
143 Возвращает ConstArrayView<float>{canonical::neutralMeshes[dnaIndex][meshIndex][1ul]}
```

<a id="sym-66854"></a>

## gs4::FixtureReader::getVertexNormalZs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 146 · function

```
ConstArrayView<float> gs4::FixtureReader::getVertexNormalZs(std::uint16_t meshIndex) const
```

AST · строки 146–148

```
147 Возвращает ConstArrayView<float>{canonical::neutralMeshes[dnaIndex][meshIndex][2ul]}
```

<a id="sym-66855"></a>

## gs4::FixtureReader::getSkinWeightsValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 150 · function

```
ConstArrayView<float> gs4::FixtureReader::getSkinWeightsValues(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 150–152

```
151 Возвращает ConstArrayView<float>{canonical::skinWeightsValues[dnaIndex][meshIndex][vertexIndex]}
```

<a id="sym-66856"></a>

## gs4::FixtureReader::getSkinWeightsJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 154 · function

```
ConstArrayView<std::uint16_t> gs4::FixtureReader::getSkinWeightsJointIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 154–156

```
155 Возвращает ConstArrayView<std::uint16_t>{canonical::skinWeightsJointIndices[dnaIndex][meshIndex][vertexIndex]}
```

<a id="sym-66857"></a>

## gs4::FixtureReader::getSkinWeightsCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 158 · function

```
std::uint32_t gs4::FixtureReader::getSkinWeightsCount(std::uint16_t meshIndex) const
```

AST · строки 158–160

```
159 Возвращает static_cast<std::uint32_t>(canonical::skinWeightsValues[dnaIndex][meshIndex].size())
```

<a id="sym-66858"></a>

## gs4::FixtureReader::getMaximumInfluencePerVertex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 162 · function

```
std::uint16_t gs4::FixtureReader::getMaximumInfluencePerVertex(std::uint16_t meshIndex) const
```

AST · строки 162–164

```
163 Возвращает 2ul
```

<a id="sym-66859"></a>

## gs4::FixtureReader::getJointGroupCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 166 · function

```
std::uint16_t gs4::FixtureReader::getJointGroupCount() const
```

AST · строки 166–168

```
167 Возвращает canonical::regionCount
```

<a id="sym-66860"></a>

## gs4::FixtureReader::getJointGroupLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 170 · function

```
ConstArrayView<std::uint16_t> gs4::FixtureReader::getJointGroupLODs(std::uint16_t jointGroupIndex) const
```

AST · строки 170–172

```
171 Возвращает ConstArrayView<std::uint16_t>{canonical::jointGroupLODs[dnaIndex][jointGroupIndex]}
```

<a id="sym-66861"></a>

## gs4::FixtureReader::getJointGroupInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 174 · function

```
ConstArrayView<std::uint16_t> gs4::FixtureReader::getJointGroupInputIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 174–176

```
175 Возвращает ConstArrayView<std::uint16_t>{canonical::jointGroupInputIndices[jointGroupIndex]}
```

<a id="sym-66862"></a>

## gs4::FixtureReader::getJointGroupOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 178 · function

```
ConstArrayView<std::uint16_t> gs4::FixtureReader::getJointGroupOutputIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 178–180

```
179 Возвращает ConstArrayView<std::uint16_t>{canonical::jointGroupOutputIndices[dnaIndex][jointGroupIndex]}
```

<a id="sym-66863"></a>

## gs4::FixtureReader::getJointGroupValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 182 · function

```
ConstArrayView<float> gs4::FixtureReader::getJointGroupValues(std::uint16_t jointGroupIndex) const
```

AST · строки 182–184

```
183 Возвращает ConstArrayView<float>{canonical::jointGroupValues[dnaIndex][jointGroupIndex]}
```

<a id="sym-66864"></a>

## gs4::FixtureReader::getJointGroupJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 186 · function

```
ConstArrayView<std::uint16_t> gs4::FixtureReader::getJointGroupJointIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 186–188

```
187 Возвращает ConstArrayView<std::uint16_t>{canonical::jointGroupJointIndices[dnaIndex][jointGroupIndex]}
```

<a id="sym-66865"></a>

## gs4::FixtureReader::getBlendShapeChannelCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 190 · function

```
std::uint16_t gs4::FixtureReader::getBlendShapeChannelCount() const
```

AST · строки 190–192

```
191 Возвращает canonical::blendShapeCount
```

<a id="sym-66866"></a>

## gs4::FixtureReader::getBlendShapeTargetCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 194 · function

```
std::uint16_t gs4::FixtureReader::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

AST · строки 194–196

```
195 Возвращает canonical::blendShapeCount
```

<a id="sym-66867"></a>

## gs4::FixtureReader::getBlendShapeTargetDeltaCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 198 · function

```
std::uint32_t gs4::FixtureReader::getBlendShapeTargetDeltaCount(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 198–200

```
199 Возвращает static_cast<std::uint32_t>(canonical::blendShapeTargetDeltas[dnaIndex][blendShapeTargetIndex][0ul].size())
```

<a id="sym-66868"></a>

## gs4::FixtureReader::getBlendShapeTargetDelta

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 202 · function

```
dna::Delta gs4::FixtureReader::getBlendShapeTargetDelta(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint32_t deltaIndex) const
```

AST · строки 202–207

```
205 Объявляет — const auto& deltas = canonical::blendShapeTargetDeltas[dnaIndex][blendShapeTargetIndex];
206 Возвращает {deltas[0ul][deltaIndex], deltas[1ul][deltaIndex], deltas[2ul][deltaIndex]}
```

<a id="sym-66869"></a>

## gs4::FixtureReader::getBlendShapeTargetDeltaXs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 209 · function

```
ConstArrayView<float> gs4::FixtureReader::getBlendShapeTargetDeltaXs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 209–212

```
211 Возвращает ConstArrayView<float>{canonical::blendShapeTargetDeltas[dnaIndex][blendShapeTargetIndex][0ul]}
```

<a id="sym-66870"></a>

## gs4::FixtureReader::getBlendShapeTargetDeltaYs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 214 · function

```
ConstArrayView<float> gs4::FixtureReader::getBlendShapeTargetDeltaYs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 214–217

```
216 Возвращает ConstArrayView<float>{canonical::blendShapeTargetDeltas[dnaIndex][blendShapeTargetIndex][1ul]}
```

<a id="sym-66871"></a>

## gs4::FixtureReader::getBlendShapeTargetDeltaZs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 219 · function

```
ConstArrayView<float> gs4::FixtureReader::getBlendShapeTargetDeltaZs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 219–222

```
221 Возвращает ConstArrayView<float>{canonical::blendShapeTargetDeltas[dnaIndex][blendShapeTargetIndex][2ul]}
```

<a id="sym-66872"></a>

## gs4::FixtureReader::getBlendShapeTargetVertexIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 224 · function

```
ConstArrayView<std::uint32_t> gs4::FixtureReader::getBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 224–227

```
226 Возвращает ConstArrayView<std::uint32_t>{canonical::blendShapeTargetVertexIndices[dnaIndex][blendShapeTargetIndex]}
```

<a id="sym-66873"></a>

## gs4::FixtureReader::getMLTypeCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 229 · function

```
std::uint16_t gs4::FixtureReader::getMLTypeCount() const
```

AST · строки 229–231

```
230 Возвращает {}
```

<a id="sym-66874"></a>

## gs4::FixtureReader::getMLOperationSetCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 233 · function

```
std::uint16_t gs4::FixtureReader::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

AST · строки 233–235

```
234 Возвращает {}
```

<a id="sym-66875"></a>

## gs4::FixtureReader::getMLOperationCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 237 · function

```
std::uint16_t gs4::FixtureReader::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

AST · строки 237–239

```
238 Возвращает {}
```

<a id="sym-66876"></a>

## gs4::FixtureReader::getMLOperationType

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 241 · function

```
dna::MachineLearnedBehaviorOperationType gs4::FixtureReader::getMLOperationType(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

AST · строки 241–245

```
244 Возвращает {}
```

<a id="sym-66877"></a>

## gs4::FixtureReader::getMLOperationParameters

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 247 · function

```
ConstArrayView<std::uint32_t> gs4::FixtureReader::getMLOperationParameters(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

AST · строки 247–251

```
250 Возвращает {}
```

<a id="sym-66878"></a>

## gs4::FixtureReader::getMLOperationDependencyOperationSetIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 253 · function

```
ConstArrayView<std::uint16_t> gs4::FixtureReader::getMLOperationDependencyOperationSetIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

AST · строки 253–257

```
256 Возвращает {}
```

<a id="sym-66879"></a>

## gs4::FixtureReader::getMLOperationDependencyOperationIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 259 · function

```
ConstArrayView<std::uint16_t> gs4::FixtureReader::getMLOperationDependencyOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

AST · строки 259–263

```
262 Возвращает {}
```

<a id="sym-66880"></a>

## gs4::FixtureReader::getMLOperationIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 265 · function

```
std::uint16_t gs4::FixtureReader::getMLOperationIndexListCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

AST · строки 265–267

```
266 Возвращает {}
```

<a id="sym-66881"></a>

## gs4::FixtureReader::getMLOperationIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 269 · function

```
ConstArrayView<std::uint16_t> gs4::FixtureReader::getMLOperationIndicesForLOD(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t lod) const
```

AST · строки 269–273

```
272 Возвращает {}
```

<a id="sym-66882"></a>

## gs4::FixtureReader::getMLJointsInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 275 · function

```
ConstArrayView<std::uint16_t> gs4::FixtureReader::getMLJointsInputIndices() const
```

AST · строки 275–277

```
276 Возвращает {}
```

<a id="sym-66883"></a>

## gs4::FixtureReader::getMLJointsOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 279 · function

```
ConstArrayView<std::uint16_t> gs4::FixtureReader::getMLJointsOutputIndices() const
```

AST · строки 279–281

```
280 Возвращает {}
```

<a id="sym-66884"></a>

## gs4::FixtureReader::getMLJointsParameterKeys

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 283 · function

```
ConstArrayView<std::uint16_t> gs4::FixtureReader::getMLJointsParameterKeys() const
```

AST · строки 283–285

```
284 Возвращает {}
```

<a id="sym-66885"></a>

## gs4::FixtureReader::getMLJointsParameterValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/FixtureReader.h, строка 287 · function

```
ConstArrayView<std::uint16_t> gs4::FixtureReader::getMLJointsParameterValues() const
```

AST · строки 287–289

```
288 Возвращает {}
```

<a id="sym-66886"></a>

## dna::MockedReader::getFileFormatGeneration

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 23 · function

```
std::uint16_t dna::MockedReader::getFileFormatGeneration() const
```

AST · строки 23–25

```
24 Возвращает static_cast<std::uint16_t>(2)
```

<a id="sym-66887"></a>

## dna::MockedReader::getFileFormatVersion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 27 · function

```
std::uint16_t dna::MockedReader::getFileFormatVersion() const
```

AST · строки 27–29

```
28 Возвращает static_cast<std::uint16_t>(1)
```

<a id="sym-66888"></a>

## dna::MockedReader::getName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 32 · function

```
StringView dna::MockedReader::getName() const
```

AST · строки 32–34

```
33 Возвращает {}
```

<a id="sym-66889"></a>

## dna::MockedReader::getArchetype

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 36 · function

```
Archetype dna::MockedReader::getArchetype() const
```

AST · строки 36–38

```
37 Возвращает {}
```

<a id="sym-66890"></a>

## dna::MockedReader::getGender

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 40 · function

```
Gender dna::MockedReader::getGender() const
```

AST · строки 40–42

```
41 Возвращает {}
```

<a id="sym-66891"></a>

## dna::MockedReader::getAge

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 44 · function

```
std::uint16_t dna::MockedReader::getAge() const
```

AST · строки 44–46

```
45 Возвращает {}
```

<a id="sym-66892"></a>

## dna::MockedReader::getMetaDataCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 48 · function

```
std::uint32_t dna::MockedReader::getMetaDataCount() const
```

AST · строки 48–50

```
49 Возвращает {}
```

<a id="sym-66893"></a>

## dna::MockedReader::getMetaDataKey

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 52 · function

```
StringView dna::MockedReader::getMetaDataKey(std::uint32_t index) const
```

AST · строки 52–54

```
53 Возвращает {}
```

<a id="sym-66894"></a>

## dna::MockedReader::getMetaDataValue

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 56 · function

```
StringView dna::MockedReader::getMetaDataValue(const char * key) const
```

AST · строки 56–58

```
57 Возвращает {}
```

<a id="sym-66895"></a>

## dna::MockedReader::getTranslationUnit

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 60 · function

```
TranslationUnit dna::MockedReader::getTranslationUnit() const
```

AST · строки 60–62

```
61 Возвращает {}
```

<a id="sym-66896"></a>

## dna::MockedReader::getRotationUnit

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 64 · function

```
RotationUnit dna::MockedReader::getRotationUnit() const
```

AST · строки 64–66

```
65 Возвращает {}
```

<a id="sym-66897"></a>

## dna::MockedReader::getCoordinateSystem

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 68 · function

```
CoordinateSystem dna::MockedReader::getCoordinateSystem() const
```

AST · строки 68–70

```
69 Возвращает {}
```

<a id="sym-66898"></a>

## dna::MockedReader::getRotationSequence

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 72 · function

```
RotationSequence dna::MockedReader::getRotationSequence() const
```

AST · строки 72–74

```
73 Возвращает {}
```

<a id="sym-66899"></a>

## dna::MockedReader::getRotationSign

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 76 · function

```
RotationSign dna::MockedReader::getRotationSign() const
```

AST · строки 76–78

```
77 Возвращает {RotationDirection::positive, RotationDirection::positive, RotationDirection::positive}
```

<a id="sym-66900"></a>

## dna::MockedReader::getFaceWindingOrder

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 80 · function

```
FaceWindingOrder dna::MockedReader::getFaceWindingOrder() const
```

AST · строки 80–82

```
81 Возвращает {}
```

<a id="sym-66901"></a>

## dna::MockedReader::getLODCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 84 · function

```
std::uint16_t dna::MockedReader::getLODCount() const
```

AST · строки 84–86

```
85 Возвращает {}
```

<a id="sym-66902"></a>

## dna::MockedReader::getDBMaxLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 88 · function

```
std::uint16_t dna::MockedReader::getDBMaxLOD() const
```

AST · строки 88–90

```
89 Возвращает {}
```

<a id="sym-66903"></a>

## dna::MockedReader::getDBComplexity

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 92 · function

```
StringView dna::MockedReader::getDBComplexity() const
```

AST · строки 92–94

```
93 Возвращает {}
```

<a id="sym-66904"></a>

## dna::MockedReader::getDBName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 96 · function

```
StringView dna::MockedReader::getDBName() const
```

AST · строки 96–98

```
97 Возвращает {}
```

<a id="sym-66905"></a>

## dna::MockedReader::getGUIControlCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 101 · function

```
std::uint16_t dna::MockedReader::getGUIControlCount() const
```

AST · строки 101–103

```
102 Возвращает {}
```

<a id="sym-66906"></a>

## dna::MockedReader::getGUIControlName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 105 · function

```
StringView dna::MockedReader::getGUIControlName(std::uint16_t index) const
```

AST · строки 105–107

```
106 Возвращает {}
```

<a id="sym-66907"></a>

## dna::MockedReader::getRawControlCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 109 · function

```
std::uint16_t dna::MockedReader::getRawControlCount() const
```

AST · строки 109–111

```
110 Возвращает {}
```

<a id="sym-66908"></a>

## dna::MockedReader::getRawControlName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 113 · function

```
StringView dna::MockedReader::getRawControlName(std::uint16_t index) const
```

AST · строки 113–115

```
114 Возвращает {}
```

<a id="sym-66909"></a>

## dna::MockedReader::getJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 117 · function

```
std::uint16_t dna::MockedReader::getJointCount() const
```

AST · строки 117–119

```
118 Возвращает static_cast<std::uint16_t>(3u)
```

<a id="sym-66910"></a>

## dna::MockedReader::getJointName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 121 · function

```
StringView dna::MockedReader::getJointName(std::uint16_t index) const
```

AST · строки 121–123

```
122 Возвращает {}
```

<a id="sym-66911"></a>

## dna::MockedReader::getJointIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 125 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getJointIndicesForLOD(std::uint16_t lod) const
```

AST · строки 125–127

```
126 Возвращает {}
```

<a id="sym-66912"></a>

## dna::MockedReader::getJointParentIndex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 129 · function

```
std::uint16_t dna::MockedReader::getJointParentIndex(std::uint16_t index) const
```

AST · строки 129–134

```
130 Если (index == 0)
131   Возвращает 0u
133 Возвращает static_cast<std::uint16_t>(index - 1u)
```

<a id="sym-66913"></a>

## dna::MockedReader::getBlendShapeChannelCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 136 · function

```
std::uint16_t dna::MockedReader::getBlendShapeChannelCount() const
```

AST · строки 136–138

```
137 Возвращает {}
```

<a id="sym-66914"></a>

## dna::MockedReader::getBlendShapeChannelName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 140 · function

```
StringView dna::MockedReader::getBlendShapeChannelName(std::uint16_t index) const
```

AST · строки 140–142

```
141 Возвращает {}
```

<a id="sym-66915"></a>

## dna::MockedReader::getBlendShapeChannelIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 144 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getBlendShapeChannelIndicesForLOD(std::uint16_t lod) const
```

AST · строки 144–146

```
145 Возвращает {}
```

<a id="sym-66916"></a>

## dna::MockedReader::getAnimatedMapCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 148 · function

```
std::uint16_t dna::MockedReader::getAnimatedMapCount() const
```

AST · строки 148–150

```
149 Возвращает {}
```

<a id="sym-66917"></a>

## dna::MockedReader::getAnimatedMapIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 152 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getAnimatedMapIndicesForLOD(std::uint16_t lod) const
```

AST · строки 152–154

```
153 Возвращает {}
```

<a id="sym-66918"></a>

## dna::MockedReader::getAnimatedMapName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 156 · function

```
StringView dna::MockedReader::getAnimatedMapName(std::uint16_t index) const
```

AST · строки 156–158

```
157 Возвращает {}
```

<a id="sym-66919"></a>

## dna::MockedReader::getMeshCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 160 · function

```
std::uint16_t dna::MockedReader::getMeshCount() const
```

AST · строки 160–162

```
161 Возвращает {}
```

<a id="sym-66920"></a>

## dna::MockedReader::getMeshName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 164 · function

```
StringView dna::MockedReader::getMeshName(std::uint16_t index) const
```

AST · строки 164–166

```
165 Возвращает {}
```

<a id="sym-66921"></a>

## dna::MockedReader::getMeshBlendShapeChannelMappingCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 168 · function

```
std::uint16_t dna::MockedReader::getMeshBlendShapeChannelMappingCount() const
```

AST · строки 168–170

```
169 Возвращает {}
```

<a id="sym-66922"></a>

## dna::MockedReader::getMeshBlendShapeChannelMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 172 · function

```
MeshBlendShapeChannelMapping dna::MockedReader::getMeshBlendShapeChannelMapping(std::uint16_t index) const
```

AST · строки 172–174

```
173 Возвращает {}
```

<a id="sym-66923"></a>

## dna::MockedReader::getMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 176 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getMeshBlendShapeChannelMappingIndicesForLOD(std::uint16_t lod) const
```

AST · строки 176–178

```
177 Возвращает {}
```

<a id="sym-66924"></a>

## dna::MockedReader::getMeshIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 180 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getMeshIndicesForLOD(std::uint16_t lod) const
```

AST · строки 180–182

```
181 Возвращает {}
```

<a id="sym-66925"></a>

## dna::MockedReader::getNeutralJointTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 184 · function

```
Vector3 dna::MockedReader::getNeutralJointTranslation(std::uint16_t index) const
```

AST · строки 184–186

```
185 Возвращает {}
```

<a id="sym-66926"></a>

## dna::MockedReader::getNeutralJointTranslationXs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 188 · function

```
ConstArrayView<float> dna::MockedReader::getNeutralJointTranslationXs() const
```

AST · строки 188–190

```
189 Возвращает {}
```

<a id="sym-66927"></a>

## dna::MockedReader::getNeutralJointTranslationYs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 192 · function

```
ConstArrayView<float> dna::MockedReader::getNeutralJointTranslationYs() const
```

AST · строки 192–194

```
193 Возвращает {}
```

<a id="sym-66928"></a>

## dna::MockedReader::getNeutralJointTranslationZs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 196 · function

```
ConstArrayView<float> dna::MockedReader::getNeutralJointTranslationZs() const
```

AST · строки 196–198

```
197 Возвращает {}
```

<a id="sym-66929"></a>

## dna::MockedReader::getNeutralJointRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 200 · function

```
Vector3 dna::MockedReader::getNeutralJointRotation(std::uint16_t index) const
```

AST · строки 200–202

```
201 Возвращает {}
```

<a id="sym-66930"></a>

## dna::MockedReader::getNeutralJointRotationXs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 204 · function

```
ConstArrayView<float> dna::MockedReader::getNeutralJointRotationXs() const
```

AST · строки 204–206

```
205 Возвращает {}
```

<a id="sym-66931"></a>

## dna::MockedReader::getNeutralJointRotationYs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 208 · function

```
ConstArrayView<float> dna::MockedReader::getNeutralJointRotationYs() const
```

AST · строки 208–210

```
209 Возвращает {}
```

<a id="sym-66932"></a>

## dna::MockedReader::getNeutralJointRotationZs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 212 · function

```
ConstArrayView<float> dna::MockedReader::getNeutralJointRotationZs() const
```

AST · строки 212–214

```
213 Возвращает {}
```

<a id="sym-66933"></a>

## dna::MockedReader::getGUIToRawInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 217 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getGUIToRawInputIndices() const
```

AST · строки 217–219

```
218 Возвращает {}
```

<a id="sym-66934"></a>

## dna::MockedReader::getGUIToRawOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 221 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getGUIToRawOutputIndices() const
```

AST · строки 221–223

```
222 Возвращает {}
```

<a id="sym-66935"></a>

## dna::MockedReader::getGUIToRawFromValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 225 · function

```
ConstArrayView<float> dna::MockedReader::getGUIToRawFromValues() const
```

AST · строки 225–227

```
226 Возвращает {}
```

<a id="sym-66936"></a>

## dna::MockedReader::getGUIToRawToValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 229 · function

```
ConstArrayView<float> dna::MockedReader::getGUIToRawToValues() const
```

AST · строки 229–231

```
230 Возвращает {}
```

<a id="sym-66937"></a>

## dna::MockedReader::getGUIToRawSlopeValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 233 · function

```
ConstArrayView<float> dna::MockedReader::getGUIToRawSlopeValues() const
```

AST · строки 233–235

```
234 Возвращает {}
```

<a id="sym-66938"></a>

## dna::MockedReader::getGUIToRawCutValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 237 · function

```
ConstArrayView<float> dna::MockedReader::getGUIToRawCutValues() const
```

AST · строки 237–239

```
238 Возвращает {}
```

<a id="sym-66939"></a>

## dna::MockedReader::getPSDCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 241 · function

```
std::uint16_t dna::MockedReader::getPSDCount() const
```

AST · строки 241–243

```
242 Возвращает {}
```

<a id="sym-66940"></a>

## dna::MockedReader::getPSDRowIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 245 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getPSDRowIndices() const
```

AST · строки 245–247

```
246 Возвращает {}
```

<a id="sym-66941"></a>

## dna::MockedReader::getPSDColumnIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 249 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getPSDColumnIndices() const
```

AST · строки 249–251

```
250 Возвращает {}
```

<a id="sym-66942"></a>

## dna::MockedReader::getPSDValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 253 · function

```
ConstArrayView<float> dna::MockedReader::getPSDValues() const
```

AST · строки 253–255

```
254 Возвращает {}
```

<a id="sym-66943"></a>

## dna::MockedReader::getJointVariableAttributeIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 257 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getJointVariableAttributeIndices(std::uint16_t lod) const
```

AST · строки 257–259

```
258 Возвращает {}
```

<a id="sym-66944"></a>

## dna::MockedReader::getJointRowCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 261 · function

```
std::uint16_t dna::MockedReader::getJointRowCount() const
```

AST · строки 261–263

```
262 Возвращает {}
```

<a id="sym-66945"></a>

## dna::MockedReader::getJointColumnCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 265 · function

```
std::uint16_t dna::MockedReader::getJointColumnCount() const
```

AST · строки 265–267

```
266 Возвращает {}
```

<a id="sym-66946"></a>

## dna::MockedReader::getJointGroupCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 269 · function

```
std::uint16_t dna::MockedReader::getJointGroupCount() const
```

AST · строки 269–271

```
270 Возвращает {}
```

<a id="sym-66947"></a>

## dna::MockedReader::getJointGroupLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 273 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getJointGroupLODs(std::uint16_t jointGroupIndex) const
```

AST · строки 273–275

```
274 Возвращает {}
```

<a id="sym-66948"></a>

## dna::MockedReader::getJointGroupInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 277 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getJointGroupInputIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 277–279

```
278 Возвращает {}
```

<a id="sym-66949"></a>

## dna::MockedReader::getJointGroupOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 281 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getJointGroupOutputIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 281–283

```
282 Возвращает {}
```

<a id="sym-66950"></a>

## dna::MockedReader::getJointGroupValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 285 · function

```
ConstArrayView<float> dna::MockedReader::getJointGroupValues(std::uint16_t jointGroupIndex) const
```

AST · строки 285–287

```
286 Возвращает {}
```

<a id="sym-66951"></a>

## dna::MockedReader::getJointGroupJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 289 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getJointGroupJointIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 289–291

```
290 Возвращает {}
```

<a id="sym-66952"></a>

## dna::MockedReader::getBlendShapeChannelLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 293 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getBlendShapeChannelLODs() const
```

AST · строки 293–295

```
294 Возвращает {}
```

<a id="sym-66953"></a>

## dna::MockedReader::getBlendShapeChannelInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 297 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getBlendShapeChannelInputIndices() const
```

AST · строки 297–299

```
298 Возвращает {}
```

<a id="sym-66954"></a>

## dna::MockedReader::getBlendShapeChannelOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 301 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getBlendShapeChannelOutputIndices() const
```

AST · строки 301–303

```
302 Возвращает {}
```

<a id="sym-66955"></a>

## dna::MockedReader::getAnimatedMapLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 305 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getAnimatedMapLODs() const
```

AST · строки 305–307

```
306 Возвращает {}
```

<a id="sym-66956"></a>

## dna::MockedReader::getAnimatedMapInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 309 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getAnimatedMapInputIndices() const
```

AST · строки 309–311

```
310 Возвращает {}
```

<a id="sym-66957"></a>

## dna::MockedReader::getAnimatedMapOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 313 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getAnimatedMapOutputIndices() const
```

AST · строки 313–315

```
314 Возвращает {}
```

<a id="sym-66958"></a>

## dna::MockedReader::getAnimatedMapFromValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 317 · function

```
ConstArrayView<float> dna::MockedReader::getAnimatedMapFromValues() const
```

AST · строки 317–319

```
318 Возвращает {}
```

<a id="sym-66959"></a>

## dna::MockedReader::getAnimatedMapToValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 321 · function

```
ConstArrayView<float> dna::MockedReader::getAnimatedMapToValues() const
```

AST · строки 321–323

```
322 Возвращает {}
```

<a id="sym-66960"></a>

## dna::MockedReader::getAnimatedMapSlopeValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 325 · function

```
ConstArrayView<float> dna::MockedReader::getAnimatedMapSlopeValues() const
```

AST · строки 325–327

```
326 Возвращает {}
```

<a id="sym-66961"></a>

## dna::MockedReader::getAnimatedMapCutValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 329 · function

```
ConstArrayView<float> dna::MockedReader::getAnimatedMapCutValues() const
```

AST · строки 329–331

```
330 Возвращает {}
```

<a id="sym-66962"></a>

## dna::MockedReader::getVertexPositionCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 334 · function

```
std::uint32_t dna::MockedReader::getVertexPositionCount(std::uint16_t meshIndex) const
```

AST · строки 334–336

```
335 Возвращает {}
```

<a id="sym-66963"></a>

## dna::MockedReader::getVertexPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 338 · function

```
Position dna::MockedReader::getVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 338–340

```
339 Возвращает {}
```

<a id="sym-66964"></a>

## dna::MockedReader::getVertexPositionXs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 342 · function

```
ConstArrayView<float> dna::MockedReader::getVertexPositionXs(std::uint16_t meshIndex) const
```

AST · строки 342–344

```
343 Возвращает {}
```

<a id="sym-66965"></a>

## dna::MockedReader::getVertexPositionYs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 346 · function

```
ConstArrayView<float> dna::MockedReader::getVertexPositionYs(std::uint16_t meshIndex) const
```

AST · строки 346–348

```
347 Возвращает {}
```

<a id="sym-66966"></a>

## dna::MockedReader::getVertexPositionZs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 350 · function

```
ConstArrayView<float> dna::MockedReader::getVertexPositionZs(std::uint16_t meshIndex) const
```

AST · строки 350–352

```
351 Возвращает {}
```

<a id="sym-66967"></a>

## dna::MockedReader::getVertexTextureCoordinateCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 354 · function

```
std::uint32_t dna::MockedReader::getVertexTextureCoordinateCount(std::uint16_t meshIndex) const
```

AST · строки 354–356

```
355 Возвращает {}
```

<a id="sym-66968"></a>

## dna::MockedReader::getVertexTextureCoordinate

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 358 · function

```
TextureCoordinate dna::MockedReader::getVertexTextureCoordinate(std::uint16_t meshIndex,std::uint32_t textureCoordinateIndex) const
```

AST · строки 358–360

```
359 Возвращает {}
```

<a id="sym-66969"></a>

## dna::MockedReader::getVertexTextureCoordinateUs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 362 · function

```
ConstArrayView<float> dna::MockedReader::getVertexTextureCoordinateUs(std::uint16_t meshIndex) const
```

AST · строки 362–364

```
363 Возвращает {}
```

<a id="sym-66970"></a>

## dna::MockedReader::getVertexTextureCoordinateVs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 366 · function

```
ConstArrayView<float> dna::MockedReader::getVertexTextureCoordinateVs(std::uint16_t meshIndex) const
```

AST · строки 366–368

```
367 Возвращает {}
```

<a id="sym-66971"></a>

## dna::MockedReader::getVertexNormalCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 370 · function

```
std::uint32_t dna::MockedReader::getVertexNormalCount(std::uint16_t meshIndex) const
```

AST · строки 370–372

```
371 Возвращает {}
```

<a id="sym-66972"></a>

## dna::MockedReader::getVertexNormal

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 374 · function

```
Normal dna::MockedReader::getVertexNormal(std::uint16_t meshIndex,std::uint32_t normalIndex) const
```

AST · строки 374–376

```
375 Возвращает {}
```

<a id="sym-66973"></a>

## dna::MockedReader::getVertexNormalXs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 378 · function

```
ConstArrayView<float> dna::MockedReader::getVertexNormalXs(std::uint16_t meshIndex) const
```

AST · строки 378–380

```
379 Возвращает {}
```

<a id="sym-66974"></a>

## dna::MockedReader::getVertexNormalYs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 382 · function

```
ConstArrayView<float> dna::MockedReader::getVertexNormalYs(std::uint16_t meshIndex) const
```

AST · строки 382–384

```
383 Возвращает {}
```

<a id="sym-66975"></a>

## dna::MockedReader::getVertexNormalZs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 386 · function

```
ConstArrayView<float> dna::MockedReader::getVertexNormalZs(std::uint16_t meshIndex) const
```

AST · строки 386–388

```
387 Возвращает {}
```

<a id="sym-66976"></a>

## dna::MockedReader::getFaceCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 390 · function

```
std::uint32_t dna::MockedReader::getFaceCount(std::uint16_t meshIndex) const
```

AST · строки 390–392

```
391 Возвращает {}
```

<a id="sym-66977"></a>

## dna::MockedReader::getFaceVertexLayoutIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 394 · function

```
ArrayView<const std::uint32_t> dna::MockedReader::getFaceVertexLayoutIndices(std::uint16_t meshIndex,std::uint32_t faceIndex) const
```

AST · строки 394–396

```
395 Возвращает {}
```

<a id="sym-66978"></a>

## dna::MockedReader::getVertexLayoutCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 398 · function

```
std::uint32_t dna::MockedReader::getVertexLayoutCount(std::uint16_t meshIndex) const
```

AST · строки 398–400

```
399 Возвращает {}
```

<a id="sym-66979"></a>

## dna::MockedReader::getVertexLayout

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 402 · function

```
VertexLayout dna::MockedReader::getVertexLayout(std::uint16_t meshIndex,std::uint32_t layoutIndex) const
```

AST · строки 402–404

```
403 Возвращает {}
```

<a id="sym-66980"></a>

## dna::MockedReader::getVertexLayoutPositionIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 406 · function

```
ArrayView<const std::uint32_t> dna::MockedReader::getVertexLayoutPositionIndices(std::uint16_t meshIndex) const
```

AST · строки 406–408

```
407 Возвращает {}
```

<a id="sym-66981"></a>

## dna::MockedReader::getVertexLayoutTextureCoordinateIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 410 · function

```
ArrayView<const std::uint32_t> dna::MockedReader::getVertexLayoutTextureCoordinateIndices(std::uint16_t meshIndex) const
```

AST · строки 410–412

```
411 Возвращает {}
```

<a id="sym-66982"></a>

## dna::MockedReader::getVertexLayoutNormalIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 414 · function

```
ArrayView<const std::uint32_t> dna::MockedReader::getVertexLayoutNormalIndices(std::uint16_t meshIndex) const
```

AST · строки 414–416

```
415 Возвращает {}
```

<a id="sym-66983"></a>

## dna::MockedReader::getMaximumInfluencePerVertex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 418 · function

```
std::uint16_t dna::MockedReader::getMaximumInfluencePerVertex(std::uint16_t meshIndex) const
```

AST · строки 418–420

```
419 Возвращает {}
```

<a id="sym-66984"></a>

## dna::MockedReader::getSkinWeightsValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 422 · function

```
ConstArrayView<float> dna::MockedReader::getSkinWeightsValues(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 422–424

```
423 Возвращает {}
```

<a id="sym-66985"></a>

## dna::MockedReader::getSkinWeightsJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 426 · function

```
ArrayView<const std::uint16_t> dna::MockedReader::getSkinWeightsJointIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 426–428

```
427 Возвращает {}
```

<a id="sym-66986"></a>

## dna::MockedReader::getBlendShapeTargetCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 430 · function

```
std::uint16_t dna::MockedReader::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

AST · строки 430–432

```
431 Возвращает {}
```

<a id="sym-66987"></a>

## dna::MockedReader::getBlendShapeChannelIndex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 434 · function

```
std::uint16_t dna::MockedReader::getBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 434–436

```
435 Возвращает {}
```

<a id="sym-66988"></a>

## dna::MockedReader::getBlendShapeTargetDeltaCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 438 · function

```
std::uint32_t dna::MockedReader::getBlendShapeTargetDeltaCount(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 438–440

```
439 Возвращает {}
```

<a id="sym-66989"></a>

## dna::MockedReader::getBlendShapeTargetDelta

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 442 · function

```
Delta dna::MockedReader::getBlendShapeTargetDelta(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint32_t deltaIndex) const
```

AST · строки 442–446

```
445 Возвращает {}
```

<a id="sym-66990"></a>

## dna::MockedReader::getBlendShapeTargetDeltaXs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 448 · function

```
ConstArrayView<float> dna::MockedReader::getBlendShapeTargetDeltaXs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 448–451

```
450 Возвращает {}
```

<a id="sym-66991"></a>

## dna::MockedReader::getBlendShapeTargetDeltaYs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 453 · function

```
ConstArrayView<float> dna::MockedReader::getBlendShapeTargetDeltaYs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 453–456

```
455 Возвращает {}
```

<a id="sym-66992"></a>

## dna::MockedReader::getBlendShapeTargetDeltaZs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 458 · function

```
ConstArrayView<float> dna::MockedReader::getBlendShapeTargetDeltaZs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 458–461

```
460 Возвращает {}
```

<a id="sym-66993"></a>

## dna::MockedReader::getBlendShapeTargetVertexIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 463 · function

```
ArrayView<const std::uint32_t> dna::MockedReader::getBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 463–466

```
465 Возвращает {}
```

<a id="sym-66994"></a>

## dna::MockedReader::getJointIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 468 · function

```
std::uint16_t dna::MockedReader::getJointIndexListCount() const
```

AST · строки 468–470

```
469 Возвращает {}
```

<a id="sym-66995"></a>

## dna::MockedReader::getBlendShapeChannelIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 472 · function

```
std::uint16_t dna::MockedReader::getBlendShapeChannelIndexListCount() const
```

AST · строки 472–474

```
473 Возвращает {}
```

<a id="sym-66996"></a>

## dna::MockedReader::getAnimatedMapIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 476 · function

```
std::uint16_t dna::MockedReader::getAnimatedMapIndexListCount() const
```

AST · строки 476–478

```
477 Возвращает {}
```

<a id="sym-66997"></a>

## dna::MockedReader::getMeshIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 480 · function

```
std::uint16_t dna::MockedReader::getMeshIndexListCount() const
```

AST · строки 480–482

```
481 Возвращает {}
```

<a id="sym-66998"></a>

## dna::MockedReader::getMLControlCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 485 · function

```
std::uint16_t dna::MockedReader::getMLControlCount() const
```

AST · строки 485–487

```
486 Возвращает {}
```

<a id="sym-66999"></a>

## dna::MockedReader::getMLControlName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 489 · function

```
StringView dna::MockedReader::getMLControlName(std::uint16_t index) const
```

AST · строки 489–491

```
490 Возвращает {}
```

<a id="sym-67000"></a>

## dna::MockedReader::getNeuralNetworkCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/Private/gstests/MockedReader.h, строка 493 · function

```
std::uint16_t dna::MockedReader::getNeuralNetworkCount() const
```

AST · строки 493–495

```
494 Возвращает {}
```

