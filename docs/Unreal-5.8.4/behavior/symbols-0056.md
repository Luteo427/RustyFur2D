# Записи 55001–56000

[По модулям](README.md) · [Предыдущий том](symbols-0055.md) · [Следующий том](symbols-0057.md)

<a id="sym-55001"></a>

## __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getMeshCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 43 · function

```
std::uint16_t __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getMeshCount() const
```

AST · строки 43–45

```
44 Возвращает static_cast<std::uint16_t>(meshNames.size())
```

<a id="sym-55002"></a>

## __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getMeshName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 47 · function

```
dnac::StringView __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getMeshName(std::uint16_t index) const
```

AST · строки 47–49

```
48 Возвращает dnac::StringView{meshNames[index]}
```

<a id="sym-55003"></a>

## __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getBlendShapeChannelCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 51 · function

```
std::uint16_t __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getBlendShapeChannelCount() const
```

AST · строки 51–53

```
52 Возвращает static_cast<std::uint16_t>(blendShapeNames.size())
```

<a id="sym-55004"></a>

## __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getBlendShapeChannelName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 55 · function

```
dnac::StringView __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getBlendShapeChannelName(std::uint16_t index) const
```

AST · строки 55–57

```
56 Возвращает dnac::StringView{blendShapeNames[index]}
```

<a id="sym-55005"></a>

## __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getBlendShapeTargetCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 59 · function

```
std::uint16_t __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

AST · строки 59–64

```
60 Если (meshIndex < getMeshCount())
61   Возвращает static_cast<std::uint16_t>(bsChannelIndices[meshIndex].size())
63 Возвращает {}
```

<a id="sym-55006"></a>

## __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getBlendShapeChannelIndex

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 66 · function

```
std::uint16_t __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 66–73

```
67 Если (meshIndex < getMeshCount())
68   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
69     Возвращает bsChannelIndices[meshIndex][blendShapeTargetIndex]
72 Возвращает {}
```

<a id="sym-55007"></a>

## __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getBlendShapeTargetDeltaCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 75 · function

```
std::uint32_t __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getBlendShapeTargetDeltaCount(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 75–82

```
76 Если (meshIndex < getMeshCount())
77   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
78     Возвращает static_cast<std::uint32_t>(bsTargetDeltas[meshIndex][blendShapeTargetIndex].size())
81 Возвращает {}
```

<a id="sym-55008"></a>

## __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getBlendShapeTargetDelta

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 84 · function

```
dnac::Vector3 __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getBlendShapeTargetDelta(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint32_t deltaIndex) const
```

AST · строки 84–97

```
87 Если (meshIndex < getMeshCount())
88   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
89     Если (deltaIndex < getBlendShapeTargetDeltaCount(meshIndex, blendShapeTargetIndex))
90       Возвращает dnac::Vector3{bsTargetDeltas[meshIndex][blendShapeTargetIndex].xs[deltaIndex], bsTargetDeltas[meshIndex][blendShapeTargetIndex].ys[deltaIndex], bsTargetDeltas[meshIndex][blendShapeTargetIndex].zs[deltaIndex]}
96 Возвращает {}
```

<a id="sym-55009"></a>

## __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getBlendShapeTargetDeltaXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 99 · function

```
dnac::ConstArrayView<float> __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getBlendShapeTargetDeltaXs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 99–107

```
101 Если (meshIndex < getMeshCount())
102   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
103     Возвращает dnac::ConstArrayView<float>{bsTargetDeltas[meshIndex][blendShapeTargetIndex].xs}
106 Возвращает {}
```

<a id="sym-55010"></a>

## __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getBlendShapeTargetDeltaYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 109 · function

```
dnac::ConstArrayView<float> __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getBlendShapeTargetDeltaYs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 109–117

```
111 Если (meshIndex < getMeshCount())
112   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
113     Возвращает dnac::ConstArrayView<float>{bsTargetDeltas[meshIndex][blendShapeTargetIndex].ys}
116 Возвращает {}
```

<a id="sym-55011"></a>

## __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getBlendShapeTargetDeltaZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 119 · function

```
dnac::ConstArrayView<float> __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getBlendShapeTargetDeltaZs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 119–127

```
121 Если (meshIndex < getMeshCount())
122   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
123     Возвращает dnac::ConstArrayView<float>{bsTargetDeltas[meshIndex][blendShapeTargetIndex].zs}
126 Возвращает {}
```

<a id="sym-55012"></a>

## __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getBlendShapeTargetVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 129 · function

```
dnac::ConstArrayView<std::uint32_t> __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 129–137

```
131 Если (meshIndex < getMeshCount())
132   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
133     Возвращает dnac::ConstArrayView<std::uint32_t>{bsTargetVertexIndices[meshIndex][blendShapeTargetIndex]}
136 Возвращает {}
```

<a id="sym-55013"></a>

## __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getVertexPositionCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 139 · function

```
std::uint32_t __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::getVertexPositionCount(std::uint16_t meshIndex) const
```

AST · строки 139–144

```
140 Если (meshIndex < getMeshCount())
141   Возвращает vertexCounts[meshIndex]
143 Возвращает {}
```

<a id="sym-55014"></a>

## __anon5ebae8ef0111::SetBlendShapeTargetDeltasCommandTest::SetUp

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 160 · function

```
void __anon5ebae8ef0111::SetBlendShapeTargetDeltasCommandTest::SetUp()
```

AST · строки 160–170

```
161 Объявляет — sc::StatusProvider provider{};
162 Вызывает provider.reset()
163 Вызывает ASSERT_TRUE(dnac::Status::isOk())
164 Записывает в meshIndex значение 0u
165 Записывает в blendShapeTargetIndex значение 0u
166 Объявляет — SetBlendShapeTargetDeltasDNAReader fixtures;
167 Записывает в output значение dnac::makeScoped<dnac::DNACalibDNAReader>(&fixtures)
168 Записывает в deltas значение {{0.0f, 0.0f, 0.0f}, {1.0f, 1.0f, 1.0f}, {2.0f, 2.0f, 2.0f}}
169 Записывает в vertexIndices значение {0u, 1u, 2u}
```

<a id="sym-55015"></a>

## __anon5ebae8ef0111::SetBlendShapeTargetDeltasCommandTest::TearDown

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 172 · function

```
void __anon5ebae8ef0111::SetBlendShapeTargetDeltasCommandTest::TearDown()
```

AST · строки 172–173

```
172 Пустое тело функции.
```

<a id="sym-55016"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 185 · function

```
TEST_F(SetBlendShapeTargetDeltasCommandTest,InterpolateDeltas)
```

AST · строки 185–250

```
187 Объявляет — dnac::SetBlendShapeTargetDeltasCommand setCmd(meshIndex, blendShapeTargetIndex, dnac::ConstArrayView<dnac::Vector3>{deltas}, dnac::ConstArrayView<std::uint32_t>{vertexIndices}, dnac::VectorOperation::Interpolate);
192 Вызывает setCmd.run(output.get())
194 Объявляет — const dnac::Vector<float> expectedOnEmpty = {1.0f, 2.0f};
195 Объявляет — const dnac::Vector<std::uint32_t> expectedVtxIndicesOnEmpty = {1u, 2u};
197 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
198 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
199 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
200 Вызывает ASSERT_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex).size(), expectedVtxIndicesOnEmpty.size())
202 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
205 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
208 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
211 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex), expectedVtxIndicesOnEmpty, expectedVtxIndicesOnEmpty.size())
215 Объявляет — dnac::Vector<dnac::Vector3> deltasOther = {{1.0f, 1.0f, 1.0f}, {2.0f, 2.0f, 2.0f}, {3.0f, 3.0f, 3.0f}};
216 Объявляет — dnac::Vector<float> masks = {0.5f, 0.5f, 0.5f};
218 Объявляет — dnac::SetBlendShapeTargetDeltasCommand interpolateCmd(meshIndex, blendShapeTargetIndex, dnac::ConstArrayView<dnac::Vector3>{deltasOther}, dnac::ConstArrayView<std::uint32_t>{vertexIndices}, dnac::ConstArrayView<float>{masks}, dnac::VectorOperation::Interpolate);
224 Вызывает interpolateCmd.run(output.get())
226 Объявляет — const dnac::Vector<float> expectedOnNonEmpty = {0.5f, 1.5f, 2.5f};
227 Объявляет — const dnac::Vector<std::uint32_t> expectedVtxIndicesOnNonEmpty = {0u, 1u, 2u};
229 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
230 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
231 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
232 Вызывает ASSERT_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex).size(), expectedVtxIndicesOnNonEmpty.size())
234 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size(), 0.0001f)
238 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size(), 0.0001f)
242 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size(), 0.0001f)
246 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex), expectedVtxIndicesOnNonEmpty, expectedVtxIndicesOnNonEmpty.size())
249 Вызывает ASSERT_TRUE(dnac::Status::isOk())
```

<a id="sym-55017"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 252 · function

```
TEST_F(SetBlendShapeTargetDeltasCommandTest,AddDeltas)
```

AST · строки 252–305

```
254 Объявляет — dnac::SetBlendShapeTargetDeltasCommand cmd(meshIndex, blendShapeTargetIndex, dnac::ConstArrayView<dnac::Vector3>{deltas}, dnac::ConstArrayView<std::uint32_t>{vertexIndices}, dnac::VectorOperation::Add);
259 Вызывает cmd.run(output.get())
261 Объявляет — const dnac::Vector<float> expectedOnEmpty = {1.0f, 2.0f};
262 Объявляет — const dnac::Vector<std::uint32_t> expectedVtxIndicesOnEmpty = {1u, 2u};
264 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
265 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
266 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
267 Вызывает ASSERT_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex).size(), expectedVtxIndicesOnEmpty.size())
269 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
272 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
275 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
278 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex), expectedVtxIndicesOnEmpty, expectedVtxIndicesOnEmpty.size())
283 Вызывает cmd.run(output.get())
285 Объявляет — const dnac::Vector<float> expectedOnNonEmpty = {2.0f, 4.0f};
287 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
288 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
289 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
290 Вызывает ASSERT_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex).size(), expectedVtxIndicesOnEmpty.size())
292 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size())
295 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size())
298 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size())
301 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex), expectedVtxIndicesOnEmpty, expectedVtxIndicesOnEmpty.size())
304 Вызывает ASSERT_TRUE(dnac::Status::isOk())
```

<a id="sym-55018"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 307 · function

```
TEST_F(SetBlendShapeTargetDeltasCommandTest,SubtractDeltas)
```

AST · строки 307–358

```
309 Объявляет — dnac::SetBlendShapeTargetDeltasCommand cmd(meshIndex, blendShapeTargetIndex, dnac::ConstArrayView<dnac::Vector3>{deltas}, dnac::ConstArrayView<std::uint32_t>{vertexIndices}, dnac::VectorOperation::Subtract);
314 Вызывает cmd.run(output.get())
316 Объявляет — const dnac::Vector<float> expectedOnEmpty = {-1.0f, -2.0f};
317 Объявляет — const dnac::Vector<std::uint32_t> expectedVtxIndicesOnEmpty = {1u, 2u};
318 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
319 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
320 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
321 Вызывает ASSERT_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex).size(), expectedVtxIndicesOnEmpty.size())
323 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
326 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
329 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
332 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex), expectedVtxIndicesOnEmpty, expectedVtxIndicesOnEmpty.size())
337 Вызывает cmd.run(output.get())
339 Объявляет — const dnac::Vector<float> expectedOnNonEmpty = {-2.0f, -4.0f};
340 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
341 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
342 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
343 Вызывает ASSERT_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex).size(), expectedVtxIndicesOnEmpty.size())
345 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size())
348 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size())
351 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size())
354 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex), expectedVtxIndicesOnEmpty, expectedVtxIndicesOnEmpty.size())
357 Вызывает ASSERT_TRUE(dnac::Status::isOk())
```

<a id="sym-55019"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 360 · function

```
TEST_F(SetBlendShapeTargetDeltasCommandTest,MultiplyDeltas)
```

AST · строки 360–416

```
362 Объявляет — dnac::SetBlendShapeTargetDeltasCommand cmd(meshIndex, blendShapeTargetIndex, dnac::ConstArrayView<dnac::Vector3>{deltas}, dnac::ConstArrayView<std::uint32_t>{vertexIndices}, dnac::VectorOperation::Interpolate);
367 Вызывает cmd.run(output.get())
369 Объявляет — const dnac::Vector<float> expectedOnEmpty = {1.0f, 2.0f};
370 Объявляет — const dnac::Vector<std::uint32_t> expectedVtxIndicesOnEmpty = {1u, 2u};
371 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
372 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
373 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
374 Вызывает ASSERT_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex).size(), expectedVtxIndicesOnEmpty.size())
376 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
379 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
382 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
385 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex), expectedVtxIndicesOnEmpty, expectedVtxIndicesOnEmpty.size())
389 Объявляет — dnac::Vector<dnac::Vector3> deltasOther = {{2.0f, 2.0f, 2.0f}, {4.0f, 4.0f, 4.0f}, {6.0f, 6.0f, 6.0f}};
391 Объявляет — dnac::SetBlendShapeTargetDeltasCommand mulCmd(meshIndex, blendShapeTargetIndex, dnac::ConstArrayView<dnac::Vector3>{deltasOther}, dnac::ConstArrayView<std::uint32_t>{vertexIndices}, dnac::VectorOperation::Multiply);
396 Вызывает mulCmd.run(output.get())
397 Объявляет — const dnac::Vector<float> expectedOnNonEmpty = {4.0f, 12.0f};
398 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
399 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
400 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
401 Вызывает ASSERT_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex).size(), expectedVtxIndicesOnEmpty.size())
403 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size())
406 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size())
409 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size())
412 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex), expectedVtxIndicesOnEmpty, expectedVtxIndicesOnEmpty.size())
415 Вызывает ASSERT_TRUE(dnac::Status::isOk())
```

<a id="sym-55020"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 418 · function

```
TEST_F(SetBlendShapeTargetDeltasCommandTest,OverwriteDeltas)
```

AST · строки 418–469

```
420 Объявляет — dnac::SetBlendShapeTargetDeltasCommand cmd(meshIndex, blendShapeTargetIndex, dnac::ConstArrayView<dnac::Vector3>{deltas}, dnac::ConstArrayView<std::uint32_t>{vertexIndices}, dnac::VectorOperation::Interpolate);
425 Вызывает cmd.run(output.get())
427 Объявляет — const dnac::Vector<float> expected = {1.0f, 2.0f};
428 Объявляет — const dnac::Vector<std::uint32_t> expectedVtxIndices = {1u, 2u};
429 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex).size(), expected.size())
430 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex).size(), expected.size())
431 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex).size(), expected.size())
432 Вызывает ASSERT_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex).size(), expectedVtxIndices.size())
433 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex), expected, expected.size())
434 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex), expected, expected.size())
435 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex), expected, expected.size())
436 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex), expectedVtxIndices, expectedVtxIndices.size())
440 Объявляет — dnac::Vector<dnac::Vector3> deltasOther = {{1.0f, 1.0f, 1.0f}, {2.0f, 2.0f, 2.0f}, {3.0f, 3.0f, 3.0f}};
442 Объявляет — dnac::SetBlendShapeTargetDeltasCommand overwriteCmd(meshIndex, blendShapeTargetIndex, dnac::ConstArrayView<dnac::Vector3>{deltasOther}, dnac::ConstArrayView<std::uint32_t>{vertexIndices}, dnac::VectorOperation::Interpolate);
447 Вызывает overwriteCmd.run(output.get())
449 Объявляет — const dnac::Vector<float> expectedOnNonEmpty = {1.0f, 2.0f, 3.0f};
450 Объявляет — const dnac::Vector<std::uint32_t> expectedVtxIndicesOnNonEmpty = {0u, 1u, 2u};
451 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
452 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
453 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
454 Вызывает ASSERT_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex).size(), expectedVtxIndicesOnNonEmpty.size())
456 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size())
459 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size())
462 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size())
465 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex), expectedVtxIndicesOnNonEmpty, expectedVtxIndicesOnNonEmpty.size())
468 Вызывает ASSERT_TRUE(dnac::Status::isOk())
```

<a id="sym-55021"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 471 · function

```
TEST_F(SetBlendShapeTargetDeltasCommandTest,SetFewerDeltas)
```

AST · строки 471–536

```
473 Объявляет — dnac::SetBlendShapeTargetDeltasCommand setCmd(meshIndex, blendShapeTargetIndex, dnac::ConstArrayView<dnac::Vector3>{deltas}, dnac::ConstArrayView<std::uint32_t>{vertexIndices}, dnac::VectorOperation::Interpolate);
478 Вызывает setCmd.run(output.get())
480 Объявляет — const dnac::Vector<float> expectedOnEmpty = {1.0f, 2.0f};
481 Объявляет — const dnac::Vector<std::uint32_t> expectedVtxIndicesOnEmpty = {1u, 2u};
482 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
483 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
484 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
485 Вызывает ASSERT_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex).size(), expectedVtxIndicesOnEmpty.size())
487 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
490 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
493 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
496 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex), expectedVtxIndicesOnEmpty, expectedVtxIndicesOnEmpty.size())
500 Объявляет — dnac::Vector<dnac::Vector3> deltasOther = {{1.0f, 1.0f, 1.0f}, {2.0f, 2.0f, 2.0f}};
501 Объявляет — dnac::Vector<std::uint32_t> vertexIndicesOther = {0u, 2u};
502 Объявляет — dnac::Vector<float> masks = {1.0f, 1.0f};
505 Объявляет — dnac::SetBlendShapeTargetDeltasCommand interpolateCmd(meshIndex, blendShapeTargetIndex, dnac::ConstArrayView<dnac::Vector3>{deltasOther}, dnac::ConstArrayView<std::uint32_t>{vertexIndicesOther}, dnac::ConstArrayView<float>{masks}, dnac::VectorOperation::Interpolate);
511 Вызывает interpolateCmd.run(output.get())
513 Объявляет — const dnac::Vector<float> expectedOnNonEmpty = {1.0f, 1.0f, 2.0f};
514 Объявляет — const dnac::Vector<float> expectedVtxIndicesOnNonEmpty = {0u, 1u, 2u};
515 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
516 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
517 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
518 Вызывает ASSERT_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex).size(), expectedVtxIndicesOnNonEmpty.size())
520 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size(), 0.0001f)
524 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size(), 0.0001f)
528 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size(), 0.0001f)
532 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex), expectedVtxIndicesOnNonEmpty, expectedVtxIndicesOnNonEmpty.size())
535 Вызывает ASSERT_TRUE(dnac::Status::isOk())
```

<a id="sym-55022"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 538 · function

```
TEST_F(SetBlendShapeTargetDeltasCommandTest,NonAscendingVertexIndices)
```

AST · строки 538–592

```
540 Объявляет — dnac::SetBlendShapeTargetDeltasCommand cmd(meshIndex, blendShapeTargetIndex, dnac::ConstArrayView<dnac::Vector3>{deltas}, dnac::ConstArrayView<std::uint32_t>{vertexIndices}, dnac::VectorOperation::Add);
545 Вызывает cmd.run(output.get())
546 Объявляет — const dnac::Vector<float> expectedOnEmpty = {1.0f, 2.0f};
547 Объявляет — const dnac::Vector<std::uint32_t> expectedVtxIndicesOnEmpty = {1u, 2u};
548 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
549 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
550 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
551 Вызывает ASSERT_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex).size(), expectedVtxIndicesOnEmpty.size())
553 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
556 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
559 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
562 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex), expectedVtxIndicesOnEmpty, expectedVtxIndicesOnEmpty.size())
566 Записывает в vertexIndices значение {7u, 2u, 0u, 1u}
567 Записывает в deltas значение {{3.0f, 3.0f, 3.0f}, {0.0f, 0.0f, 0.0f}, {1.0f, 1.0f, 1.0f}, {-1.0f, -1.0f, -1.0f}}
568 Вызывает cmd.setVertexIndices(dnac::ConstArrayView<std::uint32_t>{vertexIndices})
569 Вызывает cmd.setDeltas(dnac::ConstArrayView<dnac::Vector3>{deltas})
571 Вызывает cmd.run(output.get())
572 Объявляет — const dnac::Vector<float> expectedOnNonEmpty = {1.0f, 2.0f, 3.0f};
573 Объявляет — const dnac::Vector<std::uint32_t> expectedVtxIndicesOnNonEmpty = {0u, 2u, 7u};
574 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
575 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
576 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
577 Вызывает ASSERT_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex).size(), expectedVtxIndicesOnNonEmpty.size())
579 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size())
582 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size())
585 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size())
588 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex), expectedVtxIndicesOnNonEmpty, expectedVtxIndicesOnNonEmpty.size())
591 Вызывает ASSERT_TRUE(dnac::Status::isOk())
```

<a id="sym-55023"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 594 · function

```
TEST_F(SetBlendShapeTargetDeltasCommandTest,EmptyVertexIndices)
```

AST · строки 594–650

```
596 Объявляет — dnac::SetBlendShapeTargetDeltasCommand cmd(meshIndex, blendShapeTargetIndex, dnac::ConstArrayView<dnac::Vector3>{deltas}, dnac::ConstArrayView<std::uint32_t>{vertexIndices}, dnac::VectorOperation::Interpolate);
601 Вызывает cmd.run(output.get())
603 Объявляет — const dnac::Vector<float> expectedOnEmpty = {1.0f, 2.0f};
604 Объявляет — const dnac::Vector<std::uint32_t> expectedVtxIndicesOnEmpty = {1u, 2u};
605 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
606 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
607 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
608 Вызывает ASSERT_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex).size(), expectedVtxIndicesOnEmpty.size())
610 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
613 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
616 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
619 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex), expectedVtxIndicesOnEmpty, expectedVtxIndicesOnEmpty.size())
623 Объявляет — dnac::Vector<dnac::Vector3> deltasOther = {{4.0f, 4.0f, 4.0f}, {6.0f, 6.0f, 6.0f}};
625 Объявляет — dnac::SetBlendShapeTargetDeltasCommand mulCmd(meshIndex, blendShapeTargetIndex, dnac::ConstArrayView<dnac::Vector3>{deltasOther}, dnac::ConstArrayView<std::uint32_t>{}, dnac::VectorOperation::Multiply);
630 Вызывает mulCmd.run(output.get())
631 Объявляет — const dnac::Vector<float> expectedOnNonEmpty = {4.0f, 12.0f};
632 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
633 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
634 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex).size(), expectedOnNonEmpty.size())
635 Вызывает ASSERT_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex).size(), expectedVtxIndicesOnEmpty.size())
637 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size())
640 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size())
643 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex), expectedOnNonEmpty, expectedOnNonEmpty.size())
646 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex), expectedVtxIndicesOnEmpty, expectedVtxIndicesOnEmpty.size())
649 Вызывает ASSERT_TRUE(dnac::Status::isOk())
```

<a id="sym-55024"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 652 · function

```
TEST_F(SetBlendShapeTargetDeltasCommandTest,SetDeltasForAllVertices)
```

AST · строки 652–692

```
653 Записывает в deltas значение {{1.0f, 1.0f, 1.0f}, {2.0f, 2.0f, 2.0f}, {3.0f, 3.0f, 3.0f}, {4.0f, 4.0f, 4.0f}, {5.0f, 5.0f, 5.0f}, {6.0f, 6.0f, 6.0f}, {7.0f, 7.0f, 7.0f}, {8.0f, 8.0f, 8.0f}, {9.0f, 9.0f, 9.0f}, {10.0f, 10.0f, 10.0f}}
663 Записывает в vertexIndices значение {0u, 1u, 2u, 3u, 4u, 5u, 6u, 7u, 8u, 9u}
665 Объявляет — dnac::SetBlendShapeTargetDeltasCommand cmd(meshIndex, blendShapeTargetIndex, dnac::ConstArrayView<dnac::Vector3>{deltas}, dnac::ConstArrayView<std::uint32_t>{vertexIndices}, dnac::VectorOperation::Interpolate);
670 Вызывает cmd.run(output.get())
672 Объявляет — const dnac::Vector<float> expectedOnEmpty = {1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f, 9.0f, 10.0f};
673 Объявляет — const dnac::Vector<std::uint32_t> expectedVtxIndicesOnEmpty = {0u, 1u, 2u, 3u, 4u, 5u, 6u, 7u, 8u, 9u};
674 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
675 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
676 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex).size(), expectedOnEmpty.size())
677 Вызывает ASSERT_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex).size(), expectedVtxIndicesOnEmpty.size())
679 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
682 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
685 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex), expectedOnEmpty, expectedOnEmpty.size())
688 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex), expectedVtxIndicesOnEmpty, expectedVtxIndicesOnEmpty.size())
691 Вызывает ASSERT_TRUE(dnac::Status::isOk())
```

<a id="sym-55025"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 694 · function

```
TEST_F(SetBlendShapeTargetDeltasCommandTest,VertexIndexOutOfBounds)
```

AST · строки 694–709

```
696 Объявляет — dnac::SetBlendShapeTargetDeltasCommand cmd(meshIndex, blendShapeTargetIndex, dnac::ConstArrayView<dnac::Vector3>{deltas}, dnac::ConstArrayView<std::uint32_t>{vertexIndices}, dnac::VectorOperation::Add);
701 Записывает в vertexIndices значение {0u, 1u, 10u}
702 Записывает в deltas значение {{3.0f, 3.0f, 3.0f}, {1.0f, 1.0f, 1.0f}, {-1.0f, -1.0f, -1.0f}}
703 Вызывает cmd.setVertexIndices(dnac::ConstArrayView<std::uint32_t>{vertexIndices})
704 Вызывает cmd.setDeltas(dnac::ConstArrayView<dnac::Vector3>{deltas})
705 Вызывает cmd.run(output.get())
706 Объявляет — const auto error = dnac::Status::get();
707 Вызывает ASSERT_EQ(error, dnac::SetBlendShapeTargetDeltasCommand::VertexIndicesOutOfBoundsError)
708 Вызывает ASSERT_STREQ(error.message, "Vertex index (10) is out of bounds. Vertex count is (10).")
```

<a id="sym-55026"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 711 · function

```
TEST_F(SetBlendShapeTargetDeltasCommandTest,NoVertexIndicesSet)
```

AST · строки 711–724

```
713 Объявляет — dnac::SetBlendShapeTargetDeltasCommand cmd;
714 Вызывает cmd.setMeshIndex(meshIndex)
715 Вызывает cmd.setBlendShapeTargetIndex(blendShapeTargetIndex)
716 Вызывает cmd.setDeltas(dnac::ConstArrayView<dnac::Vector3>{deltas})
717 Вызывает cmd.setOperation(dnac::VectorOperation::Add)
718 Вызывает cmd.run(output.get())
719 Объявляет — const auto error = dnac::Status::get();
720 Вызывает ASSERT_EQ(error, dnac::SetBlendShapeTargetDeltasCommand::NoVertexIndicesSetError)
721 Вызывает ASSERT_STREQ(error.message, "No vertex indices set. Current vertex indices in DNA will not be used, as their number (0) differs from the " "number of set deltas (3).")
```

<a id="sym-55027"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 726 · function

```
TEST_F(SetBlendShapeTargetDeltasCommandTest,DeltasVertexIndicesCountMismatch)
```

AST · строки 726–741

```
728 Объявляет — dnac::SetBlendShapeTargetDeltasCommand cmd(meshIndex, blendShapeTargetIndex, dnac::ConstArrayView<dnac::Vector3>{deltas}, dnac::ConstArrayView<std::uint32_t>{vertexIndices}, dnac::VectorOperation::Add);
733 Записывает в vertexIndices значение {0u, 1u}
734 Записывает в deltas значение {{3.0f, 3.0f, 3.0f}, {1.0f, 1.0f, 1.0f}, {-1.0f, -1.0f, -1.0f}}
735 Вызывает cmd.setVertexIndices(dnac::ConstArrayView<std::uint32_t>{vertexIndices})
736 Вызывает cmd.setDeltas(dnac::ConstArrayView<dnac::Vector3>{deltas})
737 Вызывает cmd.run(output.get())
738 Объявляет — const auto error = dnac::Status::get();
739 Вызывает ASSERT_EQ(error, dnac::SetBlendShapeTargetDeltasCommand::DeltasVertexIndicesCountMismatch)
740 Вызывает ASSERT_STREQ(error.message, "Number of set deltas (3) differs from number of set vertex indices (2).")
```

<a id="sym-55028"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 743 · function

```
TEST_F(SetBlendShapeTargetDeltasCommandTest,DeltasMasksCountMismatch)
```

AST · строки 743–760

```
745 Объявляет — dnac::SetBlendShapeTargetDeltasCommand cmd(meshIndex, blendShapeTargetIndex, dnac::ConstArrayView<dnac::Vector3>{deltas}, dnac::ConstArrayView<std::uint32_t>{vertexIndices}, dnac::VectorOperation::Add);
750 Записывает в vertexIndices значение {0u, 1u, 2u}
751 Записывает в deltas значение {{3.0f, 3.0f, 3.0f}, {1.0f, 1.0f, 1.0f}, {-1.0f, -1.0f, -1.0f}}
752 Объявляет — dnac::Vector<float> masks = {0.5f, 0.5f, 0.5f, 0.7f};
753 Вызывает cmd.setVertexIndices(dnac::ConstArrayView<std::uint32_t>{vertexIndices})
754 Вызывает cmd.setDeltas(dnac::ConstArrayView<dnac::Vector3>{deltas})
755 Вызывает cmd.setMasks(dnac::ConstArrayView<float>{masks})
756 Вызывает cmd.run(output.get())
757 Объявляет — const auto error = dnac::Status::get();
758 Вызывает ASSERT_EQ(error, dnac::SetBlendShapeTargetDeltasCommand::DeltasMasksCountMismatch)
759 Вызывает ASSERT_STREQ(error.message, "Number of set deltas (3) differs from number of set masks (4).")
```

<a id="sym-55029"></a>

## __anona1fe96c70111::LODsDNAReader::LODsDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetLODsCommand.cpp, строка 16 · function

```
__anona1fe96c70111::LODsDNAReader::LODsDNAReader(std::uint16_t lodCount_)
```

AST · строки 16–18

```
16 Инициализирует — : lodCount{lodCount_}
17 Пустое тело функции.
```

<a id="sym-55030"></a>

## __anona1fe96c70111::LODsDNAReader::getLODCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetLODsCommand.cpp, строка 20 · function

```
std::uint16_t __anona1fe96c70111::LODsDNAReader::getLODCount() const
```

AST · строки 20–22

```
21 Возвращает lodCount
```

<a id="sym-55031"></a>

## __anona1fe96c70111::SetLODsCommandTest::SetUp

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetLODsCommand.cpp, строка 30 · function

```
void __anona1fe96c70111::SetLODsCommandTest::SetUp()
```

AST · строки 30–33

```
31 Объявляет — LODsDNAReader fixtures{8u};
32 Записывает в output значение dnac::makeScoped<dnac::DNACalibDNAReader>(&fixtures)
```

<a id="sym-55032"></a>

## __anona1fe96c70111::SetLODsCommandTest::TearDown

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetLODsCommand.cpp, строка 35 · function

```
void __anona1fe96c70111::SetLODsCommandTest::TearDown()
```

AST · строки 35–36

```
35 Пустое тело функции.
```

<a id="sym-55033"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetLODsCommand.cpp, строка 44 · function

```
TEST_F(SetLODsCommandTest,SetLOD0)
```

AST · строки 44–50

```
45 Объявляет — std::uint16_t lod = 0u;
46 Объявляет — dnac::SetLODsCommand cmd(dnac::ConstArrayView<std::uint16_t>{&lod, 1u});
47 Вызывает cmd.run(output.get())
49 Вызывает ASSERT_EQ(output->getLODCount(), 1u)
```

<a id="sym-55034"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetLODsCommand.cpp, строка 52 · function

```
TEST_F(SetLODsCommandTest,SetLOD1)
```

AST · строки 52–58

```
53 Объявляет — std::uint16_t lod = 1u;
54 Объявляет — dnac::SetLODsCommand cmd(dnac::ConstArrayView<std::uint16_t>{&lod, 1u});
55 Вызывает cmd.run(output.get())
57 Вызывает ASSERT_EQ(output->getLODCount(), 1u)
```

<a id="sym-55035"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetLODsCommand.cpp, строка 60 · function

```
TEST_F(SetLODsCommandTest,SetLOD4)
```

AST · строки 60–66

```
61 Объявляет — std::uint16_t lod = 4u;
62 Объявляет — dnac::SetLODsCommand cmd(dnac::ConstArrayView<std::uint16_t>{&lod, 1u});
63 Вызывает cmd.run(output.get())
65 Вызывает ASSERT_EQ(output->getLODCount(), 1u)
```

<a id="sym-55036"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetLODsCommand.cpp, строка 68 · function

```
TEST_F(SetLODsCommandTest,SetLOD13)
```

AST · строки 68–74

```
69 Объявляет — std::array<std::uint16_t, 2> lods = {1u, 3u};
70 Объявляет — dnac::SetLODsCommand cmd(dnac::ConstArrayView<std::uint16_t>{lods});
71 Вызывает cmd.run(output.get())
73 Вызывает ASSERT_EQ(output->getLODCount(), 2u)
```

<a id="sym-55037"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetLODsCommand.cpp, строка 76 · function

```
TEST_F(SetLODsCommandTest,SetLOD03)
```

AST · строки 76–82

```
77 Объявляет — std::array<std::uint16_t, 2> lods = {0u, 3u};
78 Объявляет — dnac::SetLODsCommand cmd(dnac::ConstArrayView<std::uint16_t>{lods});
79 Вызывает cmd.run(output.get())
81 Вызывает ASSERT_EQ(output->getLODCount(), 2u)
```

<a id="sym-55038"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetLODsCommand.cpp, строка 84 · function

```
TEST_F(SetLODsCommandTest,SetLOD26)
```

AST · строки 84–90

```
85 Объявляет — std::array<std::uint16_t, 2> lods = {2u, 6u};
86 Объявляет — dnac::SetLODsCommand cmd(dnac::ConstArrayView<std::uint16_t>{lods});
87 Вызывает cmd.run(output.get())
89 Вызывает ASSERT_EQ(output->getLODCount(), 2u)
```

<a id="sym-55039"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetLODsCommand.cpp, строка 92 · function

```
TEST_F(SetLODsCommandTest,SetLOD246)
```

AST · строки 92–98

```
93 Объявляет — std::array<std::uint16_t, 3> lods = {2u, 4u, 6u};
94 Объявляет — dnac::SetLODsCommand cmd(dnac::ConstArrayView<std::uint16_t>{lods});
95 Вызывает cmd.run(output.get())
97 Вызывает ASSERT_EQ(output->getLODCount(), 3u)
```

<a id="sym-55040"></a>

## __anon63163c250111::SkinWeightsDNAReader::SkinWeightsDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetSkinWeightsCommand.cpp, строка 16 · function

```
__anon63163c250111::SkinWeightsDNAReader::SkinWeightsDNAReader(dnac::MemoryResource * memRes=nullptr)
```

AST · строки 16–31

```
16 Инициализирует — : skinWeightsValues{memRes}, skinWeightsJointIndices{memRes}
20 Вызывает skinWeightsJointIndices.resize(4u)
21 Вызывает skinWeightsJointIndices[0].assign({0, 1, 2})
22 Вызывает skinWeightsJointIndices[1].assign({0, 1})
23 Вызывает skinWeightsJointIndices[2].assign({1, 2})
24 Вызывает skinWeightsJointIndices[3].assign({1})
26 Вызывает skinWeightsValues.resize(4u)
27 Вызывает skinWeightsValues[0].assign({0.1f, 0.7f, 0.2f})
28 Вызывает skinWeightsValues[1].assign({0.2f, 0.8f})
29 Вызывает skinWeightsValues[2].assign({0.4f, 0.6f})
30 Вызывает skinWeightsValues[3].assign({1.0f})
```

<a id="sym-55041"></a>

## __anon63163c250111::SkinWeightsDNAReader::getLODCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetSkinWeightsCommand.cpp, строка 33 · function

```
std::uint16_t __anon63163c250111::SkinWeightsDNAReader::getLODCount() const
```

AST · строки 33–35

```
34 Возвращает 1
```

<a id="sym-55042"></a>

## __anon63163c250111::SkinWeightsDNAReader::getMeshCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetSkinWeightsCommand.cpp, строка 37 · function

```
std::uint16_t __anon63163c250111::SkinWeightsDNAReader::getMeshCount() const
```

AST · строки 37–39

```
38 Возвращает 1
```

<a id="sym-55043"></a>

## __anon63163c250111::SkinWeightsDNAReader::getMeshName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetSkinWeightsCommand.cpp, строка 41 · function

```
dnac::StringView __anon63163c250111::SkinWeightsDNAReader::getMeshName(std::uint16_t) const
```

AST · строки 41–43

```
42 Возвращает dnac::StringView{"M", 1ul}
```

<a id="sym-55044"></a>

## __anon63163c250111::SkinWeightsDNAReader::getSkinWeightsCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetSkinWeightsCommand.cpp, строка 45 · function

```
std::uint32_t __anon63163c250111::SkinWeightsDNAReader::getSkinWeightsCount(std::uint16_t) const
```

AST · строки 45–47

```
46 Возвращает static_cast<std::uint32_t>(skinWeightsJointIndices.size())
```

<a id="sym-55045"></a>

## __anon63163c250111::SkinWeightsDNAReader::getSkinWeightsValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetSkinWeightsCommand.cpp, строка 49 · function

```
dnac::ConstArrayView<float> __anon63163c250111::SkinWeightsDNAReader::getSkinWeightsValues(std::uint16_t,std::uint32_t vertexIndex) const
```

AST · строки 49–51

```
50 Возвращает dnac::ConstArrayView<float>{skinWeightsValues[vertexIndex]}
```

<a id="sym-55046"></a>

## __anon63163c250111::SkinWeightsDNAReader::getSkinWeightsJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetSkinWeightsCommand.cpp, строка 53 · function

```
dnac::ConstArrayView<std::uint16_t> __anon63163c250111::SkinWeightsDNAReader::getSkinWeightsJointIndices(std::uint16_t,std::uint32_t vertexIndex) const
```

AST · строки 53–56

```
55 Возвращает dnac::ConstArrayView<std::uint16_t>{skinWeightsJointIndices[vertexIndex]}
```

<a id="sym-55047"></a>

## __anon63163c250111::SetSkinWeightsCommandTest::SetUp

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetSkinWeightsCommand.cpp, строка 65 · function

```
void __anon63163c250111::SetSkinWeightsCommandTest::SetUp()
```

AST · строки 65–68

```
66 Объявляет — SkinWeightsDNAReader fixtures;
67 Записывает в output значение dnac::makeScoped<dnac::DNACalibDNAReader>(&fixtures)
```

<a id="sym-55048"></a>

## __anon63163c250111::SetSkinWeightsCommandTest::TearDown

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetSkinWeightsCommand.cpp, строка 70 · function

```
void __anon63163c250111::SetSkinWeightsCommandTest::TearDown()
```

AST · строки 70–71

```
70 Пустое тело функции.
```

<a id="sym-55049"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetSkinWeightsCommand.cpp, строка 79 · function

```
TEST_F(SetSkinWeightsCommandTest,UpdateSkinWeights)
```

AST · строки 79–117

```
80 Объявляет — static const float weights[] = {0.5f, 0.5f};
81 Объявляет — static const std::uint16_t jointIndices[] = {3, 4};
82 Объявляет — dnac::SetSkinWeightsCommand cmd(0u, 0u, dnac::ConstArrayView<float>{weights, 2ul}, dnac::ConstArrayView<std::uint16_t>{jointIndices, 2ul});
86 Вызывает cmd.run(output.get())
88 Вызывает ASSERT_EQ(output->getSkinWeightsCount(0), 4u)
90 Объявляет — static const std::uint16_t expectedSWJointIndices0[] = {3, 4};
91 Объявляет — static const std::uint16_t expectedSWJointIndices1[] = {0, 1};
92 Объявляет — static const std::uint16_t expectedSWJointIndices2[] = {1, 2};
93 Объявляет — static const std::uint16_t expectedSWJointIndices3[] = {1};
95 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 0), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices0, 2ul}), 2ul)
98 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 1), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices1, 2ul}), 2ul)
101 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 2), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices2, 2ul}), 2ul)
104 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 3), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices3, 1ul}), 1ul)
108 Объявляет — static const float expectedSWValues0[] = {0.5f, 0.5f};
109 Объявляет — static const float expectedSWValues1[] = {0.2f, 0.8f};
110 Объявляет — static const float expectedSWValues2[] = {0.4f, 0.6f};
111 Объявляет — static const float expectedSWValues3[] = {1.0f};
113 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 0), (dnac::ConstArrayView<float>{expectedSWValues0, 2ul}), 2ul, 0.0001f)
114 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 1), (dnac::ConstArrayView<float>{expectedSWValues1, 2ul}), 2ul, 0.0001f)
115 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 2), (dnac::ConstArrayView<float>{expectedSWValues2, 2ul}), 2ul, 0.0001f)
116 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 3), (dnac::ConstArrayView<float>{expectedSWValues3, 1ul}), 1ul, 0.0001f)
```

<a id="sym-55050"></a>

## __anon44fe439b0111::SetVertexPositionsCommandTest::SetUp

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetVertexPositionsCommand.cpp, строка 13 · function

```
void __anon44fe439b0111::SetVertexPositionsCommandTest::SetUp()
```

AST · строки 13–20

```
14 Объявляет — sc::StatusProvider provider{};
15 Вызывает provider.reset()
16 Вызывает ASSERT_TRUE(dnac::Status::isOk())
17 Записывает в meshIndex значение 0u
18 Записывает в output значение dnac::makeScoped<dnac::DNACalibDNAReader>()
19 Записывает в positions значение {{0.0f, 0.0f, 0.0f}, {1.0f, 1.0f, 1.0f}, {2.0f, 2.0f, 2.0f}}
```

<a id="sym-55051"></a>

## __anon44fe439b0111::SetVertexPositionsCommandTest::TearDown

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetVertexPositionsCommand.cpp, строка 22 · function

```
void __anon44fe439b0111::SetVertexPositionsCommandTest::TearDown()
```

AST · строки 22–23

```
22 Пустое тело функции.
```

<a id="sym-55052"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetVertexPositionsCommand.cpp, строка 33 · function

```
TEST_F(SetVertexPositionsCommandTest,InterpolatePositions)
```

AST · строки 33–59

```
35 Объявляет — dnac::SetVertexPositionsCommand setCmd(meshIndex, dnac::ConstArrayView<dnac::Vector3>{positions}, dnac::VectorOperation::Interpolate);
38 Вызывает setCmd.run(output.get())
40 Объявляет — const float expectedOnEmpty[] = {0.0f, 1.0f, 2.0f};
41 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionXs(meshIndex), expectedOnEmpty, positions.size())
42 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionYs(meshIndex), expectedOnEmpty, positions.size())
43 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionZs(meshIndex), expectedOnEmpty, positions.size())
45 Объявляет — dnac::Vector<dnac::Vector3> positionsOther{{1.0f, 1.0f, 1.0f}, {2.0f, 2.0f, 2.0f}, {3.0f, 3.0f, 3.0f}};
46 Объявляет — dnac::Vector<float> masks{0.5f, 0.5f, 0.5f};
48 Объявляет — dnac::SetVertexPositionsCommand interpolateCmd(meshIndex, dnac::ConstArrayView<dnac::Vector3>{positionsOther}, dnac::ConstArrayView<float>{masks}, dnac::VectorOperation::Interpolate);
52 Вызывает interpolateCmd.run(output.get())
54 Объявляет — const dnac::Vector<float> expectedOnNonEmpty{0.5f, 1.5f, 2.5f};
55 Вызывает ASSERT_ELEMENTS_NEAR(output->getVertexPositionXs(meshIndex), expectedOnNonEmpty, positions.size(), 0.0001f)
56 Вызывает ASSERT_ELEMENTS_NEAR(output->getVertexPositionYs(meshIndex), expectedOnNonEmpty, positions.size(), 0.0001f)
57 Вызывает ASSERT_ELEMENTS_NEAR(output->getVertexPositionZs(meshIndex), expectedOnNonEmpty, positions.size(), 0.0001f)
58 Вызывает ASSERT_TRUE(dnac::Status::isOk())
```

<a id="sym-55053"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetVertexPositionsCommand.cpp, строка 61 · function

```
TEST_F(SetVertexPositionsCommandTest,AddPositions)
```

AST · строки 61–79

```
63 Объявляет — dnac::SetVertexPositionsCommand cmd(meshIndex, dnac::ConstArrayView<dnac::Vector3>{positions}, dnac::VectorOperation::Add);
64 Вызывает cmd.run(output.get())
66 Объявляет — const float expectedOnEmpty[] = {0.0f, 1.0f, 2.0f};
67 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionXs(meshIndex), expectedOnEmpty, positions.size())
68 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionYs(meshIndex), expectedOnEmpty, positions.size())
69 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionZs(meshIndex), expectedOnEmpty, positions.size())
72 Вызывает cmd.run(output.get())
74 Объявляет — const float expectedOnNonEmpty[] = {0.0f, 2.0f, 4.0f};
75 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionXs(meshIndex), expectedOnNonEmpty, positions.size())
76 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionYs(meshIndex), expectedOnNonEmpty, positions.size())
77 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionZs(meshIndex), expectedOnNonEmpty, positions.size())
78 Вызывает ASSERT_TRUE(dnac::Status::isOk())
```

<a id="sym-55054"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetVertexPositionsCommand.cpp, строка 81 · function

```
TEST_F(SetVertexPositionsCommandTest,SubtractPositions)
```

AST · строки 81–101

```
83 Объявляет — dnac::SetVertexPositionsCommand cmd(meshIndex, dnac::ConstArrayView<dnac::Vector3>{positions}, dnac::VectorOperation::Subtract);
86 Вызывает cmd.run(output.get())
88 Объявляет — const float expectedOnEmpty[] = {0.0f, -1.0f, -2.0f};
89 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionXs(meshIndex), expectedOnEmpty, positions.size())
90 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionYs(meshIndex), expectedOnEmpty, positions.size())
91 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionZs(meshIndex), expectedOnEmpty, positions.size())
94 Вызывает cmd.run(output.get())
96 Объявляет — const float expectedOnNonEmpty[] = {0.0f, -2.0f, -4.0f};
97 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionXs(meshIndex), expectedOnNonEmpty, positions.size())
98 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionYs(meshIndex), expectedOnNonEmpty, positions.size())
99 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionZs(meshIndex), expectedOnNonEmpty, positions.size())
100 Вызывает ASSERT_TRUE(dnac::Status::isOk())
```

<a id="sym-55055"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetVertexPositionsCommand.cpp, строка 103 · function

```
TEST_F(SetVertexPositionsCommandTest,MultiplyPositions)
```

AST · строки 103–126

```
105 Объявляет — dnac::SetVertexPositionsCommand cmd(meshIndex, dnac::ConstArrayView<dnac::Vector3>{positions}, dnac::VectorOperation::Interpolate);
108 Вызывает cmd.run(output.get())
110 Объявляет — const float expectedOnEmpty[] = {0.0f, 1.0f, 2.0f};
111 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionXs(meshIndex), expectedOnEmpty, positions.size())
112 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionYs(meshIndex), expectedOnEmpty, positions.size())
113 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionZs(meshIndex), expectedOnEmpty, positions.size())
115 Объявляет — dnac::Vector<dnac::Vector3> positionsOther{{2.0f, 2.0f, 2.0f}, {4.0f, 4.0f, 4.0f}, {6.0f, 6.0f, 6.0f}};
117 Объявляет — dnac::SetVertexPositionsCommand mulCmd(meshIndex, dnac::ConstArrayView<dnac::Vector3>{positionsOther}, dnac::VectorOperation::Multiply);
120 Вызывает mulCmd.run(output.get())
121 Объявляет — const float expectedOnNonEmpty[] = {0.0f, 4.0f, 12.0f};
122 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionXs(meshIndex), expectedOnNonEmpty, positions.size())
123 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionYs(meshIndex), expectedOnNonEmpty, positions.size())
124 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionZs(meshIndex), expectedOnNonEmpty, positions.size())
125 Вызывает ASSERT_TRUE(dnac::Status::isOk())
```

<a id="sym-55056"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetVertexPositionsCommand.cpp, строка 128 · function

```
TEST_F(SetVertexPositionsCommandTest,OverwritePositions)
```

AST · строки 128–152

```
130 Объявляет — dnac::SetVertexPositionsCommand cmd(meshIndex, dnac::ConstArrayView<dnac::Vector3>{positions}, dnac::VectorOperation::Interpolate);
133 Вызывает cmd.run(output.get())
135 Объявляет — const float expected[] = {0.0f, 1.0f, 2.0f};
136 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionXs(meshIndex), expected, positions.size())
137 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionYs(meshIndex), expected, positions.size())
138 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionZs(meshIndex), expected, positions.size())
140 Объявляет — dnac::Vector<dnac::Vector3> positionsOther{{1.0f, 1.0f, 1.0f}, {2.0f, 2.0f, 2.0f}, {3.0f, 3.0f, 3.0f}};
142 Объявляет — dnac::SetVertexPositionsCommand overwriteCmd(meshIndex, dnac::ConstArrayView<dnac::Vector3>{positionsOther}, dnac::VectorOperation::Interpolate);
145 Вызывает overwriteCmd.run(output.get())
147 Объявляет — const dnac::Vector<float> expectedOnNonEmpty{1.0f, 2.0f, 3.0f};
148 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionXs(meshIndex), expectedOnNonEmpty, positions.size())
149 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionYs(meshIndex), expectedOnNonEmpty, positions.size())
150 Вызывает ASSERT_ELEMENTS_EQ(output->getVertexPositionZs(meshIndex), expectedOnNonEmpty, positions.size())
151 Вызывает ASSERT_TRUE(dnac::Status::isOk())
```

<a id="sym-55057"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetVertexPositionsCommand.cpp, строка 154 · function

```
TEST_F(SetVertexPositionsCommandTest,PositionsMasksCountMismatch)
```

AST · строки 154–166

```
156 Объявляет — dnac::Vector<float> masks{0.5f, 0.5f};
158 Объявляет — dnac::SetVertexPositionsCommand cmd(meshIndex, dnac::ConstArrayView<dnac::Vector3>{positions}, dnac::ConstArrayView<float>{masks}, dnac::VectorOperation::Interpolate);
162 Вызывает cmd.run(output.get())
163 Объявляет — const auto error = dnac::Status::get();
164 Вызывает ASSERT_EQ(error, dnac::SetVertexPositionsCommand::PositionsMasksCountMismatch)
165 Вызывает ASSERT_STREQ(error.message, "Number of set positions (3) differs from number of set masks (2).")
```

<a id="sym-55058"></a>

## __anon6f12e6170111::TranslatableDNAReader::TranslatableDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestTranslateCommand.cpp, строка 17 · function

```
__anon6f12e6170111::TranslatableDNAReader::TranslatableDNAReader(dnac::MemoryResource * memRes=nullptr)
```

AST · строки 17–35

```
17 Инициализирует — : neutralJointTranslations{memRes}, vertexPositions{memRes}
21 Записывает в jointHierarchy значение {0, 0}
22 Объявляет — float jxs[] = {1.0f, 2.5f};
23 Объявляет — float jys[] = {3.0f, 4.5f};
24 Объявляет — float jzs[] = {4.0f, 8.0f};
25 Вызывает neutralJointTranslations.xs.assign(jxs, jxs + 2ul)
26 Вызывает neutralJointTranslations.ys.assign(jys, jys + 2ul)
27 Вызывает neutralJointTranslations.zs.assign(jzs, jzs + 2ul)
29 Объявляет — float vxs[] = {4.0f, 12.0f, 23.5f, -4.0f, 2.0f};
30 Объявляет — float vys[] = {1.0f, 2.0f, 3.0f, 4.0f, 5.0f};
31 Объявляет — float vzs[] = {11.0f, -5.5f, 22.0f, 3.0f, 6.1f};
32 Вызывает vertexPositions.xs.assign(vxs, vxs + 5ul)
33 Вызывает vertexPositions.ys.assign(vys, vys + 5ul)
34 Вызывает vertexPositions.zs.assign(vzs, vzs + 5ul)
```

<a id="sym-55059"></a>

## __anon6f12e6170111::TranslatableDNAReader::getJointParentIndex

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestTranslateCommand.cpp, строка 37 · function

```
std::uint16_t __anon6f12e6170111::TranslatableDNAReader::getJointParentIndex(std::uint16_t index) const
```

Возвращает результат индексирования jointHierarchy значением index. Проверка допустимости индекса внутри оператора [] зависит от типа jointHierarchy.

AST · строки 37–39

```
38 Возвращает jointHierarchy[index]
```

<a id="sym-55060"></a>

## __anon6f12e6170111::TranslatableDNAReader::getJointCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestTranslateCommand.cpp, строка 41 · function

```
std::uint16_t __anon6f12e6170111::TranslatableDNAReader::getJointCount() const
```

AST · строки 41–43

```
42 Возвращает static_cast<std::uint16_t>(jointHierarchy.size())
```

<a id="sym-55061"></a>

## __anon6f12e6170111::TranslatableDNAReader::getJointName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestTranslateCommand.cpp, строка 45 · function

```
dnac::StringView __anon6f12e6170111::TranslatableDNAReader::getJointName(std::uint16_t) const
```

AST · строки 45–47

```
46 Возвращает dnac::StringView{"A", 1ul}
```

<a id="sym-55062"></a>

## __anon6f12e6170111::TranslatableDNAReader::getMeshCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestTranslateCommand.cpp, строка 49 · function

```
std::uint16_t __anon6f12e6170111::TranslatableDNAReader::getMeshCount() const
```

AST · строки 49–51

```
50 Возвращает 1
```

<a id="sym-55063"></a>

## __anon6f12e6170111::TranslatableDNAReader::getMeshName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestTranslateCommand.cpp, строка 53 · function

```
dnac::StringView __anon6f12e6170111::TranslatableDNAReader::getMeshName(std::uint16_t) const
```

AST · строки 53–55

```
54 Возвращает dnac::StringView{"M", 1ul}
```

<a id="sym-55064"></a>

## __anon6f12e6170111::TranslatableDNAReader::getNeutralJointTranslation

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestTranslateCommand.cpp, строка 57 · function

```
dnac::Vector3 __anon6f12e6170111::TranslatableDNAReader::getNeutralJointTranslation(std::uint16_t index) const
```

AST · строки 57–61

```
58 Возвращает dnac::Vector3{neutralJointTranslations.xs[index], neutralJointTranslations.ys[index], neutralJointTranslations.zs[index]}
```

<a id="sym-55065"></a>

## __anon6f12e6170111::TranslatableDNAReader::getNeutralJointTranslationXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestTranslateCommand.cpp, строка 63 · function

```
dnac::ConstArrayView<float> __anon6f12e6170111::TranslatableDNAReader::getNeutralJointTranslationXs() const
```

AST · строки 63–65

```
64 Возвращает dnac::ConstArrayView<float>{neutralJointTranslations.xs}
```

<a id="sym-55066"></a>

## __anon6f12e6170111::TranslatableDNAReader::getNeutralJointTranslationYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestTranslateCommand.cpp, строка 67 · function

```
dnac::ConstArrayView<float> __anon6f12e6170111::TranslatableDNAReader::getNeutralJointTranslationYs() const
```

AST · строки 67–69

```
68 Возвращает dnac::ConstArrayView<float>{neutralJointTranslations.ys}
```

<a id="sym-55067"></a>

## __anon6f12e6170111::TranslatableDNAReader::getNeutralJointTranslationZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestTranslateCommand.cpp, строка 71 · function

```
dnac::ConstArrayView<float> __anon6f12e6170111::TranslatableDNAReader::getNeutralJointTranslationZs() const
```

AST · строки 71–73

```
72 Возвращает dnac::ConstArrayView<float>{neutralJointTranslations.zs}
```

<a id="sym-55068"></a>

## __anon6f12e6170111::TranslatableDNAReader::getVertexPositionCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestTranslateCommand.cpp, строка 75 · function

```
std::uint32_t __anon6f12e6170111::TranslatableDNAReader::getVertexPositionCount(std::uint16_t) const
```

AST · строки 75–77

```
76 Возвращает static_cast<std::uint32_t>(vertexPositions.size())
```

<a id="sym-55069"></a>

## __anon6f12e6170111::TranslatableDNAReader::getVertexPosition

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestTranslateCommand.cpp, строка 79 · function

```
dnac::Vector3 __anon6f12e6170111::TranslatableDNAReader::getVertexPosition(std::uint16_t,std::uint32_t vertexIndex) const
```

AST · строки 79–81

```
80 Возвращает dnac::Vector3{vertexPositions.xs[vertexIndex], vertexPositions.ys[vertexIndex], vertexPositions.zs[vertexIndex]}
```

<a id="sym-55070"></a>

## __anon6f12e6170111::TranslatableDNAReader::getVertexPositionXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestTranslateCommand.cpp, строка 83 · function

```
dnac::ConstArrayView<float> __anon6f12e6170111::TranslatableDNAReader::getVertexPositionXs(std::uint16_t) const
```

AST · строки 83–85

```
84 Возвращает dnac::ConstArrayView<float>{vertexPositions.xs}
```

<a id="sym-55071"></a>

## __anon6f12e6170111::TranslatableDNAReader::getVertexPositionYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestTranslateCommand.cpp, строка 87 · function

```
dnac::ConstArrayView<float> __anon6f12e6170111::TranslatableDNAReader::getVertexPositionYs(std::uint16_t) const
```

AST · строки 87–89

```
88 Возвращает dnac::ConstArrayView<float>{vertexPositions.ys}
```

<a id="sym-55072"></a>

## __anon6f12e6170111::TranslatableDNAReader::getVertexPositionZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestTranslateCommand.cpp, строка 91 · function

```
dnac::ConstArrayView<float> __anon6f12e6170111::TranslatableDNAReader::getVertexPositionZs(std::uint16_t) const
```

AST · строки 91–93

```
92 Возвращает dnac::ConstArrayView<float>{vertexPositions.zs}
```

<a id="sym-55073"></a>

## __anon6f12e6170111::TranslateCommandTest::SetUp

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestTranslateCommand.cpp, строка 103 · function

```
void __anon6f12e6170111::TranslateCommandTest::SetUp()
```

AST · строки 103–121

```
104 Объявляет — TranslatableDNAReader fixtures;
105 Записывает в output значение dnac::makeScoped<dnac::DNACalibDNAReader>(&fixtures)
106 Записывает в delta значение {1.0f, 2.0f, 3.0f}
108 Объявляет — float jxs[] = {2.0f, 2.5f};
109 Объявляет — float jys[] = {5.0f, 4.5f};
110 Объявляет — float jzs[] = {7.0f, 8.0f};
111 Вызывает expectedNeutralJointTranslationXs.assign(jxs, jxs + 2ul)
112 Вызывает expectedNeutralJointTranslationYs.assign(jys, jys + 2ul)
113 Вызывает expectedNeutralJointTranslationZs.assign(jzs, jzs + 2ul)
115 Объявляет — float vxs[] = {5.0f, 13.0f, 24.5f, -3.0f, 3.0f};
116 Объявляет — float vys[] = {3.0f, 4.0f, 5.0f, 6.0f, 7.0f};
117 Объявляет — float vzs[] = {14.0f, -2.5f, 25.0f, 6.0f, 9.1f};
118 Вызывает expectedVertexPositionXs.assign(vxs, vxs + 5ul)
119 Вызывает expectedVertexPositionYs.assign(vys, vys + 5ul)
120 Вызывает expectedVertexPositionZs.assign(vzs, vzs + 5ul)
```

<a id="sym-55074"></a>

## __anon6f12e6170111::TranslateCommandTest::TearDown

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestTranslateCommand.cpp, строка 123 · function

```
void __anon6f12e6170111::TranslateCommandTest::TearDown()
```

AST · строки 123–124

```
123 Пустое тело функции.
```

<a id="sym-55075"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestTranslateCommand.cpp, строка 141 · function

```
TEST_F(TranslateCommandTest,AddDelta)
```

AST · строки 141–161

```
142 Объявляет — dnac::TranslateCommand cmd(delta);
143 Вызывает cmd.run(output.get())
145 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointTranslationXs(), expectedNeutralJointTranslationXs, expectedNeutralJointTranslationXs.size(), 0.0001)
149 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointTranslationYs(), expectedNeutralJointTranslationYs, expectedNeutralJointTranslationYs.size(), 0.0001)
153 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointTranslationZs(), expectedNeutralJointTranslationZs, expectedNeutralJointTranslationZs.size(), 0.0001)
158 Вызывает ASSERT_ELEMENTS_NEAR(output->getVertexPositionXs(0), expectedVertexPositionXs, expectedVertexPositionXs.size(), 0.0001)
159 Вызывает ASSERT_ELEMENTS_NEAR(output->getVertexPositionYs(0), expectedVertexPositionYs, expectedVertexPositionYs.size(), 0.0001)
160 Вызывает ASSERT_ELEMENTS_NEAR(output->getVertexPositionZs(0), expectedVertexPositionZs, expectedVertexPositionZs.size(), 0.0001)
```

<a id="sym-55076"></a>

## __anon38c72bec0111::BoundingBoxTest::SetUp

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/types/TestBoundingBox.cpp, строка 14 · function

```
void __anon38c72bec0111::BoundingBoxTest::SetUp()
```

AST · строки 14–22

```
15 Записывает в figureA значение {tdm::fvec2{-34.2f, 15.0f}, tdm::fvec2{0.0f, 0.0f}, tdm::fvec2{16.2f, -2.0f}, tdm::fvec2{11.0f, 3.0f}, tdm::fvec2{10.0f, -30.0f}}
21 Записывает в figureB значение {tdm::fvec2{1.0f, 0.0f}, tdm::fvec2{0.0f, 1.0f}, tdm::fvec2{-1.0f, 0.0f}, tdm::fvec2{0.0f, -1.0f}}
```

<a id="sym-55077"></a>

## __anon38c72bec0111::BoundingBoxTest::TearDown

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/types/TestBoundingBox.cpp, строка 24 · function

```
void __anon38c72bec0111::BoundingBoxTest::TearDown()
```

AST · строки 24–25

```
24 Пустое тело функции.
```

<a id="sym-55078"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/types/TestBoundingBox.cpp, строка 34 · function

```
TEST_F(BoundingBoxTest,Constructor)
```

AST · строки 34–46

```
35 Объявляет — dnac::BoundingBox aBB{figureA, 0.00001f};
36 Вызывает ASSERT_NEAR(aBB.getMin()[0], -34.2f, 0.0001f)
37 Вызывает ASSERT_NEAR(aBB.getMin()[1], -30.0f, 0.0001f)
38 Вызывает ASSERT_NEAR(aBB.getMax()[0], 16.2f, 0.0001f)
39 Вызывает ASSERT_NEAR(aBB.getMax()[1], 15.0f, 0.0001f)
41 Объявляет — dnac::BoundingBox bBB{figureB, 0.00001f};
42 Вызывает ASSERT_NEAR(bBB.getMin()[0], -1.0f, 0.0001f)
43 Вызывает ASSERT_NEAR(bBB.getMin()[1], -1.0f, 0.0001f)
44 Вызывает ASSERT_NEAR(bBB.getMax()[0], 1.0f, 0.0001f)
45 Вызывает ASSERT_NEAR(bBB.getMax()[1], 1.0f, 0.0001f)
```

<a id="sym-55079"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/types/TestBoundingBox.cpp, строка 48 · function

```
TEST_F(BoundingBoxTest,Contains)
```

AST · строки 48–58

```
49 Объявляет — dnac::BoundingBox aBB{figureA};
50 Вызывает ASSERT_TRUE(aBB.contains({-34.200001f, 15.00001f}))
51 Вызывает ASSERT_FALSE(aBB.contains({-35.2f, 2.0f}))
52 Вызывает ASSERT_TRUE(aBB.contains({1.0f, 1.0f}))
54 Объявляет — dnac::BoundingBox bBB{figureB};
55 Вызывает ASSERT_TRUE(bBB.contains({-1.0f, -1.0f}))
56 Вызывает ASSERT_FALSE(bBB.contains({0.0f, 2.0f}))
57 Вызывает ASSERT_TRUE(bBB.contains({0.0f, 0.0f}))
```

<a id="sym-55080"></a>

## __anonccffa8230111::TriangleTest::SetUp

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/types/TestTriangle.cpp, строка 12 · function

```
void __anonccffa8230111::TriangleTest::SetUp()
```

AST · строки 12–23

```
13 Записывает в verticesA значение {tdm::fvec2{1.5f, 10.0f}, tdm::fvec2{3.0f, 5.0f}, tdm::fvec2{-5.0f, -2.0f}}
15 Записывает в verticesB значение {tdm::fvec2{12.5f, 13.5f}, tdm::fvec2{20.0f, 0.0f}, tdm::fvec2{0.0f, 0.0f}}
17 Записывает в point0 значение {0.0f, 4.0f}
18 Записывает в point1 значение {4.0f, 0.0f}
19 Записывает в expectedBarycentricAPoint0 значение {0.2574f, 0.4158f, 0.3267f}
20 Записывает в expectedBarycentricAPoint1 значение {-0.9306f, 1.8811f, 0.0495f}
21 Записывает в expectedBarycentricBPoint0 значение {0.2962f, -0.1851f, 0.8888f}
22 Записывает в expectedBarycentricBPoint1 значение {0.0f, 0.2f, 0.8f}
```

<a id="sym-55081"></a>

## __anonccffa8230111::TriangleTest::TearDown

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/types/TestTriangle.cpp, строка 25 · function

```
void __anonccffa8230111::TriangleTest::TearDown()
```

AST · строки 25–26

```
25 Пустое тело функции.
```

<a id="sym-55082"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/types/TestTriangle.cpp, строка 41 · function

```
TEST_F(TriangleTest,Constructor)
```

AST с фрагментами · строки 41–51

```
42 Объявляет — dnac::Triangle triangleA{verticesA};
43 Вызывает ASSERT_ELEMENTS_NEAR(triangleA.A(), verticesA[0], 2u, 0.0001f)
44 Вызывает ASSERT_ELEMENTS_NEAR(triangleA.B(), verticesA[1], 2u, 0.0001f)
45 Вызывает ASSERT_ELEMENTS_NEAR(triangleA.C(), verticesA[2], 2u, 0.0001f)
47 Объявляет — dnac::Triangle triangleB{verticesB};
48 Вызывает ASSERT_ELEMENTS_NEAR(triangleB.A(), verticesB[0], 2u, 0.0001f)
49 Вызывает ASSERT_ELEMENTS_NEAR(triangleB.B(), verticesB[1], 2u, 0.0001f)
50 Вызывает ASSERT_ELEMENTS_NEAR(triangleB.C(), verticesB[2], 2u, 0.0001f)
```

<a id="sym-55083"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/types/TestTriangle.cpp, строка 53 · function

```
TEST_F(TriangleTest,GetBarycentricCoords)
```

AST · строки 53–64

```
54 Объявляет — dnac::Triangle triangleA{verticesA};
55 Вызывает ASSERT_ELEMENTS_NEAR(triangleA.getBarycentricCoords(point0), expectedBarycentricAPoint0, 3u, 0.0001f)
56 Вызывает ASSERT_ELEMENTS_NEAR(triangleA.getBarycentricCoords(point1), expectedBarycentricAPoint1, 3u, 0.0001f)
58 Объявляет — tdm::fvec3 expectedBarycentricVertexA{1.0f, 0.0f, 0.0f};
59 Вызывает ASSERT_ELEMENTS_NEAR(triangleA.getBarycentricCoords(verticesA[0]), expectedBarycentricVertexA, 3u, 0.0001f)
61 Объявляет — dnac::Triangle triangleB{verticesB};
62 Вызывает ASSERT_ELEMENTS_NEAR(triangleB.getBarycentricCoords(point0), expectedBarycentricBPoint0, 3u, 0.0001f)
63 Вызывает ASSERT_ELEMENTS_NEAR(triangleB.getBarycentricCoords(point1), expectedBarycentricBPoint1, 3u, 0.0001f)
```

<a id="sym-55084"></a>

## __anonde82b4ba0111::UVBarycentricMappingTest::SetUp

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/types/TestUVBarycentricMapping.cpp, строка 12 · function

```
void __anonde82b4ba0111::UVBarycentricMappingTest::SetUp()
```

AST · строки 12–41

```
13 Записывает в Us значение {1.5f, 3.0f, -5.0f, 12.5f, 20.0f, 0.0f}
14 Записывает в Vs значение {10.0f, 5.0f, -2.0f, 13.5f, 0.0f, 0.0f}
15 Записывает в textureCoordinateUVIndices значение {0u, 1u, 2u, 3u, 4u, 5u}
16 Записывает в vertexPositionIndices значение {1u, 0u, 3u, 4u, 2u, 5u}
18 Записывает в expectedTriangle0VertexPositionIndices значение {1u, 0u, 3u}
19 Записывает в expectedTriangle1VertexPositionIndices значение {4u, 2u, 5u}
21 Объявляет — const float alpha = dnac::BoundingBox::defaultAlpha;
22 Записывает в expectedBoundingBox0Min значение tdm::fvec2{-5.0f, -2.0f} - alpha
23 Записывает в expectedBoundingBox0Max значение tdm::fvec2{3.0f, 10.0f} + alpha
24 Записывает в expectedBoundingBox1Min значение tdm::fvec2{0.0f, 0.0f} - alpha
25 Записывает в expectedBoundingBox1Max значение tdm::fvec2{20.0f, 13.5f} + alpha
27 Записывает в point0 значение {0.0f, 4.0f}
28 Записывает в point1 значение {4.0f, 1.0f}
29 Записывает в expectedBarycentricPoint0 значение {0.2574f, 0.4158f, 0.3267f}
30 Записывает в expectedBarycentricPoint1 значение {0.0740f, 0.1537f, 0.7722f}
31 Записывает в expectedBarycentricPoint2 значение {0.0f, 0.0f, 0.0f}
33 Записывает в faces значение {std::array<std::uint32_t, 3>{0u, 1u, 2u}, std::array<std::uint32_t, 3>{3u, 4u, 5u}}
35 Записывает в faceGetter значение [this](std::uint32_t faceIndex) { if (faceIndex == 0u) { return dnac::ConstArrayView<uint32_t>{faces[0]}; } return dnac::ConstArrayView<uint32_t>{faces[1]}; }
```

<a id="sym-55085"></a>

## __anonde82b4ba0111::UVBarycentricMappingTest::SetUp::__anonde82b4ba0202

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/types/TestUVBarycentricMapping.cpp, строка 35 · function

```
__anonde82b4ba0111::UVBarycentricMappingTest::SetUp::__anonde82b4ba0202(std::uint32_t faceIndex)
```

Лямбда AST · строки 35–40

```
35 Захват лямбды — [this]
36 Если (faceIndex == 0u)
37   Возвращает dnac::ConstArrayView<uint32_t>{faces[0]}
39 Возвращает dnac::ConstArrayView<uint32_t>{faces[1]}
```

<a id="sym-55086"></a>

## __anonde82b4ba0111::UVBarycentricMappingTest::TearDown

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/types/TestUVBarycentricMapping.cpp, строка 43 · function

```
void __anonde82b4ba0111::UVBarycentricMappingTest::TearDown()
```

AST · строки 43–44

```
43 Пустое тело функции.
```

<a id="sym-55087"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/types/TestUVBarycentricMapping.cpp, строка 72 · function

```
TEST_F(UVBarycentricMappingTest,Constructor)
```

AST · строки 72–102

```
73 Объявляет — dnac::UVBarycentricMapping mapping{faceGetter, dnac::ConstArrayView<std::uint32_t>{vertexPositionIndices}, dnac::ConstArrayView<std::uint32_t>{textureCoordinateUVIndices}, dnac::ConstArrayView<float>{Us}, dnac::ConstArrayView<float>{Vs}, faceCount, nullptr};
80 Объявляет — auto triangle = mapping.getTriangle(0);
81 Вызывает ASSERT_EQ(triangle.A(), tdm::fvec2(Us[0], Vs[0]))
82 Вызывает ASSERT_EQ(triangle.B(), tdm::fvec2(Us[1], Vs[1]))
83 Вызывает ASSERT_EQ(triangle.C(), tdm::fvec2(Us[2], Vs[2]))
85 Объявляет — auto vertexPositions = mapping.getTrianglePositionIndices(0);
86 Вызывает ASSERT_ELEMENTS_EQ(vertexPositions, expectedTriangle0VertexPositionIndices, 3u)
88 Записывает в triangle значение mapping.getTriangle(1)
89 Вызывает ASSERT_EQ(triangle.A(), tdm::fvec2(Us[3], Vs[3]))
90 Вызывает ASSERT_EQ(triangle.B(), tdm::fvec2(Us[4], Vs[4]))
91 Вызывает ASSERT_EQ(triangle.C(), tdm::fvec2(Us[5], Vs[5]))
93 Записывает в vertexPositions значение mapping.getTrianglePositionIndices(1)
94 Вызывает ASSERT_ELEMENTS_EQ(vertexPositions, expectedTriangle1VertexPositionIndices, 3u)
96 Объявляет — auto boundingBoxes = mapping.getBoundingBoxes();
97 Вызывает ASSERT_EQ(boundingBoxes[0].getMin(), expectedBoundingBox0Min)
98 Вызывает ASSERT_EQ(boundingBoxes[0].getMax(), expectedBoundingBox0Max)
100 Вызывает ASSERT_EQ(boundingBoxes[1].getMin(), expectedBoundingBox1Min)
101 Вызывает ASSERT_EQ(boundingBoxes[1].getMax(), expectedBoundingBox1Max)
```

<a id="sym-55088"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/types/TestUVBarycentricMapping.cpp, строка 104 · function

```
TEST_F(UVBarycentricMappingTest,GetBarycentric)
```

AST · строки 104–136

```
105 Объявляет — dnac::UVBarycentricMapping mapping{faceGetter, dnac::ConstArrayView<std::uint32_t>{vertexPositionIndices}, dnac::ConstArrayView<std::uint32_t>{textureCoordinateUVIndices}, dnac::ConstArrayView<float>{Us}, dnac::ConstArrayView<float>{Vs}, faceCount, nullptr};
113 Объявляет — auto barycentricPositionIndicesPair = mapping.getBarycentric(point0);
115 Объявляет — auto barycentric = std::get<0>(barycentricPositionIndicesPair);
116 Вызывает ASSERT_ELEMENTS_NEAR(barycentric, expectedBarycentricPoint0, 3u, 0.0001f)
118 Объявляет — auto vertexPositions = std::get<1>(barycentricPositionIndicesPair);
119 Вызывает ASSERT_ELEMENTS_EQ(vertexPositions, expectedTriangle0VertexPositionIndices, 3u)
121 Записывает в barycentricPositionIndicesPair значение mapping.getBarycentric(point1)
123 Записывает в barycentric значение std::get<0>(barycentricPositionIndicesPair)
124 Вызывает ASSERT_ELEMENTS_NEAR(barycentric, expectedBarycentricPoint1, 3u, 0.0001f)
126 Записывает в vertexPositions значение std::get<1>(barycentricPositionIndicesPair)
127 Вызывает ASSERT_ELEMENTS_EQ(vertexPositions, expectedTriangle1VertexPositionIndices, 3u)
129 Записывает в barycentricPositionIndicesPair значение mapping.getBarycentric(tdm::fvec2{50.0f, 50.0f})
131 Записывает в barycentric значение std::get<0>(barycentricPositionIndicesPair)
132 Вызывает ASSERT_ELEMENTS_NEAR(barycentric, expectedBarycentricPoint2, 3u, 0.0001f)
134 Записывает в vertexPositions значение std::get<1>(barycentricPositionIndicesPair)
135 Вызывает ASSERT_EQ(vertexPositions.size(), 0u)
```

<a id="sym-55089"></a>

## getTransformationMatrix

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/utils/TestAlgorithm.cpp, строка 8 · function

```
tdm::fmat4 getTransformationMatrix(const tdm::fvec3 & translation,const tdm::frad3 & rotation,const tdm::fvec3 & scale={1.0f, 1.0f, 1.0f})
```

AST · строки 8–13

```
11 Объявляет — const auto rotSigns = tdm::rot_sign{tdm::rot_dir::positive, tdm::rot_dir::positive, tdm::rot_dir::positive};
12 Возвращает tdm::scale(scale) * tdm::rotate(rotation, tdm::rot_seq::xyz, rotSigns) * tdm::translate(translation)
```

<a id="sym-55090"></a>

## TEST

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/utils/TestAlgorithm.cpp, строка 15 · function

```
TEST(TestAlgorithm,ExtractTranslationMatrix)
```

AST · строки 15–26

```
16 Объявляет — using namespace tdm::ang_literals;
17 Объявляет — tdm::fvec3 t{1.5f, 0.6f, -0.2f};
18 Объявляет — auto transform = getTransformationMatrix(t, {1.0_frad, -2.0_frad, 3.5_frad});
19 Объявляет — auto tActual = dnac::extractTranslationMatrix(transform);
20 Объявляет — auto tExpected = tdm::translate(t);
21 Цикл — for (auto i = 0u; i < tActual.rows(); i++)
22   Цикл — for (auto j = 0u; j < tActual.columns(); j++)
23     Вызывает ASSERT_NEAR(tActual[i][j], tExpected[i][j], 0.0001f)
```

<a id="sym-55091"></a>

## TEST

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/utils/TestAlgorithm.cpp, строка 28 · function

```
TEST(TestAlgorithm,ExtractRotationMatrix)
```

AST · строки 28–40

```
29 Объявляет — using namespace tdm::ang_literals;
30 Объявляет — const auto rotSigns = tdm::rot_sign{tdm::rot_dir::positive, tdm::rot_dir::positive, tdm::rot_dir::positive};
31 Объявляет — tdm::frad3 r{1.5_frad, 0.6_frad, -0.2_frad};
32 Объявляет — auto transform = getTransformationMatrix({1.0f, -2.0f, 3.5f}, r);
33 Объявляет — auto rActual = dnac::extractRotationMatrix(transform);
34 Объявляет — auto rExpected = tdm::rotate(r[0], r[1], r[2], tdm::rot_seq::xyz, rotSigns);
35 Цикл — for (auto i = 0u; i < rActual.rows(); i++)
36   Цикл — for (auto j = 0u; j < rActual.columns(); j++)
37     Вызывает ASSERT_NEAR(rActual[i][j], rExpected[i][j], 0.0001f)
```

<a id="sym-55092"></a>

## TEST

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/utils/TestAlgorithm.cpp, строка 42 · function

```
TEST(TestAlgorithm,ExtractRotationVector)
```

AST · строки 42–51

```
43 Объявляет — using namespace tdm::ang_literals;
44 Объявляет — const auto rotSigns = tdm::rot_sign{tdm::rot_dir::positive, tdm::rot_dir::positive, tdm::rot_dir::positive};
45 Объявляет — tdm::frad3 r{0.5_frad, 0.6_frad, 0.2_frad};
46 Объявляет — auto transform = tdm::rotate(r[0], r[1], r[2], tdm::rot_seq::xyz, rotSigns);
47 Объявляет — auto rActual = dnac::extractRotationVector(transform);
48 Цикл — for (std::size_t i = 0u; i < 3u; i++)
49   Вызывает ASSERT_NEAR(r[i].value, rActual[i].value, 0.0001f)
```

<a id="sym-55093"></a>

## TEST

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/utils/TestAlgorithm.cpp, строка 53 · function

```
TEST(TestAlgorithm,ExtractRotationVectorEdgeCase)
```

AST · строки 53–62

```
54 Объявляет — using namespace tdm::ang_literals;
55 Объявляет — tdm::frad3 r{tdm::frad{60.0_fdeg}, tdm::frad{90.0_fdeg}, tdm::frad{0.0_fdeg}};
56 Объявляет — const auto rotSigns = tdm::rot_sign{tdm::rot_dir::positive, tdm::rot_dir::positive, tdm::rot_dir::positive};
57 Объявляет — auto transform = tdm::rotate(r[0], r[1], r[2], tdm::rot_seq::xyz, rotSigns);
58 Объявляет — auto rActual = dnac::extractRotationVector(transform);
59 Цикл — for (std::size_t i = 0u; i < 3u; i++)
60   Вызывает ASSERT_NEAR(r[i].value, rActual[i].value, 0.0001f)
```

<a id="sym-55094"></a>

## TEST

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/utils/TestAlgorithm.cpp, строка 64 · function

```
TEST(TestAlgorithm,ExtractTranslationVector)
```

AST · строки 64–72

```
65 Объявляет — using namespace tdm::ang_literals;
66 Объявляет — tdm::fvec3 t{0.1f, -0.6f, 1.2f};
67 Объявляет — auto transform = getTransformationMatrix(t, tdm::frad3{1.0_frad, -2.0_frad, 3.5_frad});
68 Объявляет — auto tActual = dnac::extractTranslationVector(transform);
69 Цикл — for (std::size_t i = 0u; i < 3u; i++)
70   Вызывает ASSERT_NEAR(t[i], tActual[i], 0.0001f)
```

<a id="sym-55095"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Public/DNACalibLibTest.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDNACalibLibTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-55096"></a>

## FDNACalibCalculateMeshLowerLODsCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCalculateMeshLowerLODsCommand.cpp, строка 14 · function

```
FDNACalibCalculateMeshLowerLODsCommand::Impl::Impl()
```

AST · строки 14–16

```
14 Инициализирует — : Command{new dnac::CalculateMeshLowerLODsCommand{FMemoryResource::Instance()}}
15 Пустое тело функции.
```

<a id="sym-55097"></a>

## FDNACalibCalculateMeshLowerLODsCommand::Impl::SetMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCalculateMeshLowerLODsCommand.cpp, строка 18 · function

```
void FDNACalibCalculateMeshLowerLODsCommand::Impl::SetMeshIndex(uint16 MeshIndex)
```

Передаёт управление Command->setMeshIndex с аргументами MeshIndex. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Command->setMeshIndex(MeshIndex)
```

<a id="sym-55098"></a>

## FDNACalibCalculateMeshLowerLODsCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCalculateMeshLowerLODsCommand.cpp, строка 23 · function

```
void FDNACalibCalculateMeshLowerLODsCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 23–26

```
25 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55099"></a>

## FDNACalibCalculateMeshLowerLODsCommand::FDNACalibCalculateMeshLowerLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCalculateMeshLowerLODsCommand.cpp, строка 32 · function

```
FDNACalibCalculateMeshLowerLODsCommand::FDNACalibCalculateMeshLowerLODsCommand()
```

AST · строки 32–35

```
32 Инициализирует — : ImplPtr{new Impl{}}
34 Пустое тело функции.
```

<a id="sym-55100"></a>

## FDNACalibCalculateMeshLowerLODsCommand::FDNACalibCalculateMeshLowerLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCalculateMeshLowerLODsCommand.cpp, строка 37 · function

```
FDNACalibCalculateMeshLowerLODsCommand::FDNACalibCalculateMeshLowerLODsCommand(uint16 MeshIndex)
```

AST · строки 37–41

```
37 Инициализирует — : ImplPtr{new Impl{}}
40 Вызывает ImplPtr->SetMeshIndex(MeshIndex)
```

<a id="sym-55101"></a>

## FDNACalibCalculateMeshLowerLODsCommand::~FDNACalibCalculateMeshLowerLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCalculateMeshLowerLODsCommand.cpp, строка 43 · prototype

```
FDNACalibCalculateMeshLowerLODsCommand::~FDNACalibCalculateMeshLowerLODsCommand()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55102"></a>

## FDNACalibCalculateMeshLowerLODsCommand::FDNACalibCalculateMeshLowerLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCalculateMeshLowerLODsCommand.cpp, строка 44 · prototype

```
FDNACalibCalculateMeshLowerLODsCommand::FDNACalibCalculateMeshLowerLODsCommand(FDNACalibCalculateMeshLowerLODsCommand &&)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55103"></a>

## FDNACalibCalculateMeshLowerLODsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCalculateMeshLowerLODsCommand.cpp, строка 45 · prototype

```
FDNACalibCalculateMeshLowerLODsCommand & FDNACalibCalculateMeshLowerLODsCommand::operator =(FDNACalibCalculateMeshLowerLODsCommand &&)
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55104"></a>

## FDNACalibCalculateMeshLowerLODsCommand::SetMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCalculateMeshLowerLODsCommand.cpp, строка 47 · function

```
void FDNACalibCalculateMeshLowerLODsCommand::SetMeshIndex(uint16 MeshIndex)
```

Передаёт управление ImplPtr->SetMeshIndex с аргументами MeshIndex. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает ImplPtr->SetMeshIndex(MeshIndex)
```

<a id="sym-55105"></a>

## FDNACalibCalculateMeshLowerLODsCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCalculateMeshLowerLODsCommand.cpp, строка 52 · function

```
void FDNACalibCalculateMeshLowerLODsCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55106"></a>

## FDNACalibClearBlendShapesCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibClearBlendShapesCommand.cpp, строка 14 · function

```
FDNACalibClearBlendShapesCommand::Impl::Impl()
```

AST · строки 14–16

```
14 Инициализирует — : Command{new dnac::ClearBlendShapesCommand{FMemoryResource::Instance()}}
15 Пустое тело функции.
```

<a id="sym-55107"></a>

## FDNACalibClearBlendShapesCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibClearBlendShapesCommand.cpp, строка 18 · function

```
void FDNACalibClearBlendShapesCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 18–21

```
20 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55108"></a>

## FDNACalibClearBlendShapesCommand::FDNACalibClearBlendShapesCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibClearBlendShapesCommand.cpp, строка 27 · function

```
FDNACalibClearBlendShapesCommand::FDNACalibClearBlendShapesCommand()
```

AST · строки 27–30

```
27 Инициализирует — : ImplPtr{new Impl{}}
29 Пустое тело функции.
```

<a id="sym-55109"></a>

## FDNACalibClearBlendShapesCommand::~FDNACalibClearBlendShapesCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibClearBlendShapesCommand.cpp, строка 32 · prototype

```
FDNACalibClearBlendShapesCommand::~FDNACalibClearBlendShapesCommand()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55110"></a>

## FDNACalibClearBlendShapesCommand::FDNACalibClearBlendShapesCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibClearBlendShapesCommand.cpp, строка 33 · prototype

```
FDNACalibClearBlendShapesCommand::FDNACalibClearBlendShapesCommand(FDNACalibClearBlendShapesCommand &&)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55111"></a>

## FDNACalibClearBlendShapesCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibClearBlendShapesCommand.cpp, строка 34 · prototype

```
FDNACalibClearBlendShapesCommand & FDNACalibClearBlendShapesCommand::operator =(FDNACalibClearBlendShapesCommand &&)
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55112"></a>

## FDNACalibClearBlendShapesCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibClearBlendShapesCommand.cpp, строка 36 · function

```
void FDNACalibClearBlendShapesCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55113"></a>

## FDNACalibCommandSequence::Impl::Add

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCommandSequence.cpp, строка 11 · function

```
void FDNACalibCommandSequence::Impl::Add(IDNACalibCommand * Command)
```

Передаёт управление Commands.Add с аргументами Command. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает Commands.Add(Command)
```

<a id="sym-55114"></a>

## FDNACalibCommandSequence::Impl::Remove

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCommandSequence.cpp, строка 16 · function

```
void FDNACalibCommandSequence::Impl::Remove(IDNACalibCommand * Command)
```

Передаёт управление Commands.Remove с аргументами Command. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает Commands.Remove(Command)
```

<a id="sym-55115"></a>

## FDNACalibCommandSequence::Impl::Contains

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCommandSequence.cpp, строка 21 · function

```
bool FDNACalibCommandSequence::Impl::Contains(IDNACalibCommand * Command) const
```

Возвращает результат Commands.Contains с аргументами Command. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает Commands.Contains(Command)
```

<a id="sym-55116"></a>

## FDNACalibCommandSequence::Impl::Size

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCommandSequence.cpp, строка 26 · function

```
size_t FDNACalibCommandSequence::Impl::Size() const
```

AST · строки 26–29

```
28 Возвращает static_cast<size_t>(Commands.Num())
```

<a id="sym-55117"></a>

## FDNACalibCommandSequence::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCommandSequence.cpp, строка 31 · function

```
void FDNACalibCommandSequence::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 31–37

```
33 Перебор — for (auto Cmd : Commands)
35   Вызывает Cmd->Run(Output)
```

<a id="sym-55118"></a>

## FDNACalibCommandSequence::FDNACalibCommandSequence

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCommandSequence.cpp, строка 43 · function

```
FDNACalibCommandSequence::FDNACalibCommandSequence()
```

AST · строки 43–45

```
43 Инициализирует — : ImplPtr{new Impl{}}
44 Пустое тело функции.
```

<a id="sym-55119"></a>

## FDNACalibCommandSequence::~FDNACalibCommandSequence

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCommandSequence.cpp, строка 47 · prototype

```
FDNACalibCommandSequence::~FDNACalibCommandSequence()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55120"></a>

## FDNACalibCommandSequence::FDNACalibCommandSequence

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCommandSequence.cpp, строка 48 · prototype

```
FDNACalibCommandSequence::FDNACalibCommandSequence(FDNACalibCommandSequence &&)
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55121"></a>

## FDNACalibCommandSequence::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCommandSequence.cpp, строка 49 · prototype

```
FDNACalibCommandSequence & FDNACalibCommandSequence::operator =(FDNACalibCommandSequence &&)
```

Явное объявление · строки 49–49

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55122"></a>

## FDNACalibCommandSequence::Add

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCommandSequence.cpp, строка 51 · function

```
void FDNACalibCommandSequence::Add(IDNACalibCommand * Command)
```

Передаёт управление ImplPtr->Add с аргументами Command. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает ImplPtr->Add(Command)
```

<a id="sym-55123"></a>

## FDNACalibCommandSequence::Add

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCommandSequence.cpp, строка 56 · function

```
void FDNACalibCommandSequence::Add(TArrayView<IDNACalibCommand> Commands)
```

AST · строки 56–62

```
58 Перебор — for (auto& Cmd : Commands)
60   Вызывает ImplPtr->Add(&Cmd)
```

<a id="sym-55124"></a>

## FDNACalibCommandSequence::Remove

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCommandSequence.cpp, строка 64 · function

```
void FDNACalibCommandSequence::Remove(IDNACalibCommand * Command)
```

Передаёт управление ImplPtr->Remove с аргументами Command. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает ImplPtr->Remove(Command)
```

<a id="sym-55125"></a>

## FDNACalibCommandSequence::Remove

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCommandSequence.cpp, строка 69 · function

```
void FDNACalibCommandSequence::Remove(TArrayView<IDNACalibCommand> Commands)
```

AST · строки 69–75

```
71 Перебор — for (auto& Cmd : Commands)
73   Вызывает ImplPtr->Remove(&Cmd)
```

<a id="sym-55126"></a>

## FDNACalibCommandSequence::Contains

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCommandSequence.cpp, строка 77 · function

```
bool FDNACalibCommandSequence::Contains(IDNACalibCommand * Command) const
```

Возвращает результат ImplPtr->Contains с аргументами Command. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает ImplPtr->Contains(Command)
```

<a id="sym-55127"></a>

## FDNACalibCommandSequence::Size

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCommandSequence.cpp, строка 82 · function

```
size_t FDNACalibCommandSequence::Size() const
```

Возвращает результат ImplPtr->Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает ImplPtr->Size()
```

<a id="sym-55128"></a>

## FDNACalibCommandSequence::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibCommandSequence.cpp, строка 87 · function

```
void FDNACalibCommandSequence::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55129"></a>

## FDNACalibComputeVertexPositionDeltasCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibComputeVertexPositionDeltasCommand.cpp, строка 17 · function

```
FDNACalibComputeVertexPositionDeltasCommand::Impl::Impl()
```

AST · строки 17–19

```
17 Инициализирует — : Command{new dnac::SetVertexPositionsCommand{FMemoryResource::Instance()}}
18 Пустое тело функции.
```

<a id="sym-55130"></a>

## FDNACalibComputeVertexPositionDeltasCommand::Impl::SetReaderA

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibComputeVertexPositionDeltasCommand.cpp, строка 21 · function

```
void FDNACalibComputeVertexPositionDeltasCommand::Impl::SetReaderA(IDNAReader * Reader)
```

Выполняет присваивание ReaderA из Reader. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в ReaderA значение Reader
```

<a id="sym-55131"></a>

## FDNACalibComputeVertexPositionDeltasCommand::Impl::SetReaderB

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibComputeVertexPositionDeltasCommand.cpp, строка 26 · function

```
void FDNACalibComputeVertexPositionDeltasCommand::Impl::SetReaderB(IDNAReader * Reader)
```

Выполняет присваивание ReaderB из Reader. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в ReaderB значение Reader
```

<a id="sym-55132"></a>

## FDNACalibComputeVertexPositionDeltasCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibComputeVertexPositionDeltasCommand.cpp, строка 31 · function

```
void FDNACalibComputeVertexPositionDeltasCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 31–56

```
33 Цикл — for (uint16 MeshIndexPlusOne = ReaderA->GetMeshCount(); MeshIndexPlusOne > 0u; --MeshIndexPlusOne)
35   Объявляет — const auto MeshIndex = static_cast<uint16>(MeshIndexPlusOne - 1u);
36   Если (ReaderB != Output)
38     Объявляет — const auto RawReaderB = ReaderB->Unwrap();
39     Объявляет — const auto BXs = RawReaderB->getVertexPositionXs(MeshIndex);
40     Объявляет — const auto BYs = RawReaderB->getVertexPositionYs(MeshIndex);
41     Объявляет — const auto BZs = RawReaderB->getVertexPositionZs(MeshIndex);
42     Вызывает Command->setMeshIndex(MeshIndex)
43     Вызывает Command->setPositions(BXs, BYs, BZs)
44     Вызывает Command->setOperation(dnac::VectorOperation::Interpolate)
45     Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
47   Объявляет — const auto RawReaderA = ReaderA->Unwrap();
48   Объявляет — const auto AXs = RawReaderA->getVertexPositionXs(MeshIndex);
49   Объявляет — const auto AYs = RawReaderA->getVertexPositionYs(MeshIndex);
50   Объявляет — const auto AZs = RawReaderA->getVertexPositionZs(MeshIndex);
51   Вызывает Command->setMeshIndex(MeshIndex)
52   Вызывает Command->setPositions(AXs, AYs, AZs)
53   Вызывает Command->setOperation(dnac::VectorOperation::Subtract)
54   Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55133"></a>

## FDNACalibComputeVertexPositionDeltasCommand::FDNACalibComputeVertexPositionDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibComputeVertexPositionDeltasCommand.cpp, строка 64 · function

```
FDNACalibComputeVertexPositionDeltasCommand::FDNACalibComputeVertexPositionDeltasCommand()
```

AST · строки 64–67

```
64 Инициализирует — : ImplPtr{new Impl{}}
66 Пустое тело функции.
```

<a id="sym-55134"></a>

## FDNACalibComputeVertexPositionDeltasCommand::FDNACalibComputeVertexPositionDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibComputeVertexPositionDeltasCommand.cpp, строка 69 · function

```
FDNACalibComputeVertexPositionDeltasCommand::FDNACalibComputeVertexPositionDeltasCommand(IDNAReader * ReaderA,IDNAReader * ReaderB)
```

AST · строки 69–74

```
69 Инициализирует — : ImplPtr{new Impl{}}
72 Вызывает ImplPtr->SetReaderA(ReaderA)
73 Вызывает ImplPtr->SetReaderB(ReaderB)
```

<a id="sym-55135"></a>

## FDNACalibComputeVertexPositionDeltasCommand::~FDNACalibComputeVertexPositionDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibComputeVertexPositionDeltasCommand.cpp, строка 76 · prototype

```
FDNACalibComputeVertexPositionDeltasCommand::~FDNACalibComputeVertexPositionDeltasCommand()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55136"></a>

## FDNACalibComputeVertexPositionDeltasCommand::FDNACalibComputeVertexPositionDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibComputeVertexPositionDeltasCommand.cpp, строка 77 · prototype

```
FDNACalibComputeVertexPositionDeltasCommand::FDNACalibComputeVertexPositionDeltasCommand(FDNACalibComputeVertexPositionDeltasCommand &&)
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55137"></a>

## FDNACalibComputeVertexPositionDeltasCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibComputeVertexPositionDeltasCommand.cpp, строка 78 · prototype

```
FDNACalibComputeVertexPositionDeltasCommand & FDNACalibComputeVertexPositionDeltasCommand::operator =(FDNACalibComputeVertexPositionDeltasCommand &&)
```

Явное объявление · строки 78–78

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55138"></a>

## FDNACalibComputeVertexPositionDeltasCommand::SetReaderA

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibComputeVertexPositionDeltasCommand.cpp, строка 80 · function

```
void FDNACalibComputeVertexPositionDeltasCommand::SetReaderA(IDNAReader * Reader)
```

Передаёт управление ImplPtr->SetReaderA с аргументами Reader. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает ImplPtr->SetReaderA(Reader)
```

<a id="sym-55139"></a>

## FDNACalibComputeVertexPositionDeltasCommand::SetReaderB

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibComputeVertexPositionDeltasCommand.cpp, строка 85 · function

```
void FDNACalibComputeVertexPositionDeltasCommand::SetReaderB(IDNAReader * Reader)
```

Передаёт управление ImplPtr->SetReaderB с аргументами Reader. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает ImplPtr->SetReaderB(Reader)
```

<a id="sym-55140"></a>

## FDNACalibComputeVertexPositionDeltasCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibComputeVertexPositionDeltasCommand.cpp, строка 90 · function

```
void FDNACalibComputeVertexPositionDeltasCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55141"></a>

## FDNACalibConditionalCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibConditionalCommand.cpp, строка 13 · function

```
FDNACalibConditionalCommand::Impl::Impl()
```

AST · строки 13–17

```
13 Инициализирует — : Command{nullptr}, Condition{}
16 Пустое тело функции.
```

<a id="sym-55142"></a>

## FDNACalibConditionalCommand::Impl::SetCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibConditionalCommand.cpp, строка 19 · function

```
void FDNACalibConditionalCommand::Impl::SetCommand(IDNACalibCommand * NewCommand)
```

Выполняет присваивание Command из NewCommand. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в Command значение NewCommand
```

<a id="sym-55143"></a>

## FDNACalibConditionalCommand::Impl::SetCondition

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibConditionalCommand.cpp, строка 24 · function

```
void FDNACalibConditionalCommand::Impl::SetCondition(TCondition NewCondition)
```

Выполняет присваивание Condition из NewCondition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в Condition значение NewCondition
```

<a id="sym-55144"></a>

## FDNACalibConditionalCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibConditionalCommand.cpp, строка 29 · function

```
void FDNACalibConditionalCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 29–35

```
31 Если (Command && Condition && Condition(Command, Output))
33   Вызывает Command->Run(Output)
```

<a id="sym-55145"></a>

## FDNACalibConditionalCommand::FDNACalibConditionalCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibConditionalCommand.cpp, строка 42 · function

```
FDNACalibConditionalCommand::FDNACalibConditionalCommand()
```

AST · строки 42–45

```
42 Инициализирует — : ImplPtr{new Impl{}}
44 Пустое тело функции.
```

<a id="sym-55146"></a>

## FDNACalibConditionalCommand::FDNACalibConditionalCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibConditionalCommand.cpp, строка 47 · function

```
FDNACalibConditionalCommand::FDNACalibConditionalCommand(IDNACalibCommand * Command,TCondition Condition)
```

AST · строки 47–52

```
47 Инициализирует — : ImplPtr{new Impl{}}
50 Вызывает ImplPtr->SetCommand(Command)
51 Вызывает ImplPtr->SetCondition(Condition)
```

<a id="sym-55147"></a>

## FDNACalibConditionalCommand::~FDNACalibConditionalCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibConditionalCommand.cpp, строка 54 · prototype

```
FDNACalibConditionalCommand::~FDNACalibConditionalCommand()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55148"></a>

## FDNACalibConditionalCommand::FDNACalibConditionalCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibConditionalCommand.cpp, строка 55 · prototype

```
FDNACalibConditionalCommand::FDNACalibConditionalCommand(FDNACalibConditionalCommand &&)
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55149"></a>

## FDNACalibConditionalCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibConditionalCommand.cpp, строка 56 · prototype

```
FDNACalibConditionalCommand & FDNACalibConditionalCommand::operator =(FDNACalibConditionalCommand &&)
```

Явное объявление · строки 56–56

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55150"></a>

## FDNACalibConditionalCommand::SetCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibConditionalCommand.cpp, строка 58 · function

```
void FDNACalibConditionalCommand::SetCommand(IDNACalibCommand * Command)
```

Передаёт управление ImplPtr->SetCommand с аргументами Command. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает ImplPtr->SetCommand(Command)
```

<a id="sym-55151"></a>

## FDNACalibConditionalCommand::SetCondition

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibConditionalCommand.cpp, строка 63 · function

```
void FDNACalibConditionalCommand::SetCondition(TCondition Condition)
```

Передаёт управление ImplPtr->SetCondition с аргументами Condition. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает ImplPtr->SetCondition(Condition)
```

<a id="sym-55152"></a>

## FDNACalibConditionalCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibConditionalCommand.cpp, строка 68 · function

```
void FDNACalibConditionalCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55153"></a>

## FDNACalibPruneBlendShapeTargetsCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibPruneBlendShapeTargetsCommand.cpp, строка 14 · function

```
FDNACalibPruneBlendShapeTargetsCommand::Impl::Impl()
```

AST · строки 14–16

```
14 Инициализирует — : Command{new dnac::PruneBlendShapeTargetsCommand{FMemoryResource::Instance()}}
15 Пустое тело функции.
```

<a id="sym-55154"></a>

## FDNACalibPruneBlendShapeTargetsCommand::Impl::SetThreshold

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibPruneBlendShapeTargetsCommand.cpp, строка 18 · function

```
void FDNACalibPruneBlendShapeTargetsCommand::Impl::SetThreshold(float Threshold)
```

Передаёт управление Command->setThreshold с аргументами Threshold. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Command->setThreshold(Threshold)
```

<a id="sym-55155"></a>

## FDNACalibPruneBlendShapeTargetsCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibPruneBlendShapeTargetsCommand.cpp, строка 23 · function

```
void FDNACalibPruneBlendShapeTargetsCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 23–26

```
25 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55156"></a>

## FDNACalibPruneBlendShapeTargetsCommand::FDNACalibPruneBlendShapeTargetsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibPruneBlendShapeTargetsCommand.cpp, строка 32 · function

```
FDNACalibPruneBlendShapeTargetsCommand::FDNACalibPruneBlendShapeTargetsCommand()
```

AST · строки 32–35

```
32 Инициализирует — : ImplPtr{new Impl{}}
34 Пустое тело функции.
```

<a id="sym-55157"></a>

## FDNACalibPruneBlendShapeTargetsCommand::FDNACalibPruneBlendShapeTargetsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibPruneBlendShapeTargetsCommand.cpp, строка 37 · function

```
FDNACalibPruneBlendShapeTargetsCommand::FDNACalibPruneBlendShapeTargetsCommand(float Threshold)
```

AST · строки 37–41

```
37 Инициализирует — : ImplPtr{new Impl{}}
40 Вызывает ImplPtr->SetThreshold(Threshold)
```

<a id="sym-55158"></a>

## FDNACalibPruneBlendShapeTargetsCommand::~FDNACalibPruneBlendShapeTargetsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibPruneBlendShapeTargetsCommand.cpp, строка 43 · prototype

```
FDNACalibPruneBlendShapeTargetsCommand::~FDNACalibPruneBlendShapeTargetsCommand()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55159"></a>

## FDNACalibPruneBlendShapeTargetsCommand::FDNACalibPruneBlendShapeTargetsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibPruneBlendShapeTargetsCommand.cpp, строка 44 · prototype

```
FDNACalibPruneBlendShapeTargetsCommand::FDNACalibPruneBlendShapeTargetsCommand(FDNACalibPruneBlendShapeTargetsCommand &&)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55160"></a>

## FDNACalibPruneBlendShapeTargetsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibPruneBlendShapeTargetsCommand.cpp, строка 45 · prototype

```
FDNACalibPruneBlendShapeTargetsCommand & FDNACalibPruneBlendShapeTargetsCommand::operator =(FDNACalibPruneBlendShapeTargetsCommand &&)
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55161"></a>

## FDNACalibPruneBlendShapeTargetsCommand::SetThreshold

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibPruneBlendShapeTargetsCommand.cpp, строка 47 · function

```
void FDNACalibPruneBlendShapeTargetsCommand::SetThreshold(float Threshold)
```

Передаёт управление ImplPtr->SetThreshold с аргументами Threshold. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает ImplPtr->SetThreshold(Threshold)
```

<a id="sym-55162"></a>

## FDNACalibPruneBlendShapeTargetsCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibPruneBlendShapeTargetsCommand.cpp, строка 52 · function

```
void FDNACalibPruneBlendShapeTargetsCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55163"></a>

## FDNACalibRemoveAnimatedMapCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveAnimatedMapCommand.cpp, строка 15 · function

```
FDNACalibRemoveAnimatedMapCommand::Impl::Impl()
```

AST · строки 15–17

```
15 Инициализирует — : Command{new dnac::RemoveAnimatedMapCommand{FMemoryResource::Instance()}}
16 Пустое тело функции.
```

<a id="sym-55164"></a>

## FDNACalibRemoveAnimatedMapCommand::Impl::SetAnimatedMapIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveAnimatedMapCommand.cpp, строка 19 · function

```
void FDNACalibRemoveAnimatedMapCommand::Impl::SetAnimatedMapIndex(uint16 AnimatedMapIndex)
```

Передаёт управление Command->setAnimatedMapIndex с аргументами AnimatedMapIndex. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Command->setAnimatedMapIndex(AnimatedMapIndex)
```

<a id="sym-55165"></a>

## FDNACalibRemoveAnimatedMapCommand::Impl::SetAnimatedMapIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveAnimatedMapCommand.cpp, строка 24 · function

```
void FDNACalibRemoveAnimatedMapCommand::Impl::SetAnimatedMapIndices(TArrayView<uint16> AnimatedMapIndices)
```

AST · строки 24–27

```
26 Вызывает Command->setAnimatedMapIndices(ViewOf(AnimatedMapIndices))
```

<a id="sym-55166"></a>

## FDNACalibRemoveAnimatedMapCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveAnimatedMapCommand.cpp, строка 29 · function

```
void FDNACalibRemoveAnimatedMapCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 29–32

```
31 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55167"></a>

## FDNACalibRemoveAnimatedMapCommand::FDNACalibRemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveAnimatedMapCommand.cpp, строка 38 · function

```
FDNACalibRemoveAnimatedMapCommand::FDNACalibRemoveAnimatedMapCommand()
```

AST · строки 38–41

```
38 Инициализирует — : ImplPtr{new Impl{}}
40 Пустое тело функции.
```

<a id="sym-55168"></a>

## FDNACalibRemoveAnimatedMapCommand::FDNACalibRemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveAnimatedMapCommand.cpp, строка 43 · function

```
FDNACalibRemoveAnimatedMapCommand::FDNACalibRemoveAnimatedMapCommand(uint16 AnimatedMapIndex)
```

AST · строки 43–47

```
43 Инициализирует — : ImplPtr{new Impl{}}
46 Вызывает ImplPtr->SetAnimatedMapIndex(AnimatedMapIndex)
```

<a id="sym-55169"></a>

## FDNACalibRemoveAnimatedMapCommand::FDNACalibRemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveAnimatedMapCommand.cpp, строка 49 · function

```
FDNACalibRemoveAnimatedMapCommand::FDNACalibRemoveAnimatedMapCommand(TArrayView<uint16> AnimatedMapIndices)
```

AST · строки 49–53

```
49 Инициализирует — : ImplPtr{new Impl{}}
52 Вызывает ImplPtr->SetAnimatedMapIndices(AnimatedMapIndices)
```

<a id="sym-55170"></a>

## FDNACalibRemoveAnimatedMapCommand::~FDNACalibRemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveAnimatedMapCommand.cpp, строка 55 · prototype

```
FDNACalibRemoveAnimatedMapCommand::~FDNACalibRemoveAnimatedMapCommand()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55171"></a>

## FDNACalibRemoveAnimatedMapCommand::FDNACalibRemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveAnimatedMapCommand.cpp, строка 56 · prototype

```
FDNACalibRemoveAnimatedMapCommand::FDNACalibRemoveAnimatedMapCommand(FDNACalibRemoveAnimatedMapCommand &&)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55172"></a>

## FDNACalibRemoveAnimatedMapCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveAnimatedMapCommand.cpp, строка 57 · prototype

```
FDNACalibRemoveAnimatedMapCommand & FDNACalibRemoveAnimatedMapCommand::operator =(FDNACalibRemoveAnimatedMapCommand &&)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55173"></a>

## FDNACalibRemoveAnimatedMapCommand::SetAnimatedMapIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveAnimatedMapCommand.cpp, строка 59 · function

```
void FDNACalibRemoveAnimatedMapCommand::SetAnimatedMapIndex(uint16 AnimatedMapIndex)
```

Передаёт управление ImplPtr->SetAnimatedMapIndex с аргументами AnimatedMapIndex. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает ImplPtr->SetAnimatedMapIndex(AnimatedMapIndex)
```

<a id="sym-55174"></a>

## FDNACalibRemoveAnimatedMapCommand::SetAnimatedMapIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveAnimatedMapCommand.cpp, строка 64 · function

```
void FDNACalibRemoveAnimatedMapCommand::SetAnimatedMapIndices(TArrayView<uint16> AnimatedMapIndices)
```

Передаёт управление ImplPtr->SetAnimatedMapIndices с аргументами AnimatedMapIndices. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает ImplPtr->SetAnimatedMapIndices(AnimatedMapIndices)
```

<a id="sym-55175"></a>

## FDNACalibRemoveAnimatedMapCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveAnimatedMapCommand.cpp, строка 69 · function

```
void FDNACalibRemoveAnimatedMapCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55176"></a>

## FDNACalibRemoveBlendShapeCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveBlendShapeCommand.cpp, строка 15 · function

```
FDNACalibRemoveBlendShapeCommand::Impl::Impl()
```

AST · строки 15–17

```
15 Инициализирует — : Command{new dnac::RemoveBlendShapeCommand{FMemoryResource::Instance()}}
16 Пустое тело функции.
```

<a id="sym-55177"></a>

## FDNACalibRemoveBlendShapeCommand::Impl::SetBlendShapeIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveBlendShapeCommand.cpp, строка 19 · function

```
void FDNACalibRemoveBlendShapeCommand::Impl::SetBlendShapeIndex(uint16 BlendShapeIndex)
```

Передаёт управление Command->setBlendShapeIndex с аргументами BlendShapeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Command->setBlendShapeIndex(BlendShapeIndex)
```

<a id="sym-55178"></a>

## FDNACalibRemoveBlendShapeCommand::Impl::SetBlendShapeIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveBlendShapeCommand.cpp, строка 24 · function

```
void FDNACalibRemoveBlendShapeCommand::Impl::SetBlendShapeIndices(TArrayView<uint16> BlendShapeIndices)
```

AST · строки 24–27

```
26 Вызывает Command->setBlendShapeIndices(ViewOf(BlendShapeIndices))
```

<a id="sym-55179"></a>

## FDNACalibRemoveBlendShapeCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveBlendShapeCommand.cpp, строка 29 · function

```
void FDNACalibRemoveBlendShapeCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 29–32

```
31 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55180"></a>

## FDNACalibRemoveBlendShapeCommand::FDNACalibRemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveBlendShapeCommand.cpp, строка 38 · function

```
FDNACalibRemoveBlendShapeCommand::FDNACalibRemoveBlendShapeCommand()
```

AST · строки 38–41

```
38 Инициализирует — : ImplPtr{new Impl{}}
40 Пустое тело функции.
```

<a id="sym-55181"></a>

## FDNACalibRemoveBlendShapeCommand::FDNACalibRemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveBlendShapeCommand.cpp, строка 43 · function

```
FDNACalibRemoveBlendShapeCommand::FDNACalibRemoveBlendShapeCommand(uint16 BlendShapeIndex)
```

AST · строки 43–47

```
43 Инициализирует — : ImplPtr{new Impl{}}
46 Вызывает ImplPtr->SetBlendShapeIndex(BlendShapeIndex)
```

<a id="sym-55182"></a>

## FDNACalibRemoveBlendShapeCommand::FDNACalibRemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveBlendShapeCommand.cpp, строка 49 · function

```
FDNACalibRemoveBlendShapeCommand::FDNACalibRemoveBlendShapeCommand(TArrayView<uint16> BlendShapeIndices)
```

AST · строки 49–53

```
49 Инициализирует — : ImplPtr{new Impl{}}
52 Вызывает ImplPtr->SetBlendShapeIndices(BlendShapeIndices)
```

<a id="sym-55183"></a>

## FDNACalibRemoveBlendShapeCommand::~FDNACalibRemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveBlendShapeCommand.cpp, строка 55 · prototype

```
FDNACalibRemoveBlendShapeCommand::~FDNACalibRemoveBlendShapeCommand()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55184"></a>

## FDNACalibRemoveBlendShapeCommand::FDNACalibRemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveBlendShapeCommand.cpp, строка 56 · prototype

```
FDNACalibRemoveBlendShapeCommand::FDNACalibRemoveBlendShapeCommand(FDNACalibRemoveBlendShapeCommand &&)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55185"></a>

## FDNACalibRemoveBlendShapeCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveBlendShapeCommand.cpp, строка 57 · prototype

```
FDNACalibRemoveBlendShapeCommand & FDNACalibRemoveBlendShapeCommand::operator =(FDNACalibRemoveBlendShapeCommand &&)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55186"></a>

## FDNACalibRemoveBlendShapeCommand::SetBlendShapeIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveBlendShapeCommand.cpp, строка 59 · function

```
void FDNACalibRemoveBlendShapeCommand::SetBlendShapeIndex(uint16 BlendShapeIndex)
```

Передаёт управление ImplPtr->SetBlendShapeIndex с аргументами BlendShapeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает ImplPtr->SetBlendShapeIndex(BlendShapeIndex)
```

<a id="sym-55187"></a>

## FDNACalibRemoveBlendShapeCommand::SetBlendShapeIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveBlendShapeCommand.cpp, строка 64 · function

```
void FDNACalibRemoveBlendShapeCommand::SetBlendShapeIndices(TArrayView<uint16> BlendShapeIndices)
```

Передаёт управление ImplPtr->SetBlendShapeIndices с аргументами BlendShapeIndices. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает ImplPtr->SetBlendShapeIndices(BlendShapeIndices)
```

<a id="sym-55188"></a>

## FDNACalibRemoveBlendShapeCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveBlendShapeCommand.cpp, строка 69 · function

```
void FDNACalibRemoveBlendShapeCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55189"></a>

## FDNACalibRemoveJointAnimationCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointAnimationCommand.cpp, строка 15 · function

```
FDNACalibRemoveJointAnimationCommand::Impl::Impl()
```

AST · строки 15–17

```
15 Инициализирует — : Command{new dnac::RemoveJointAnimationCommand{FMemoryResource::Instance()}}
16 Пустое тело функции.
```

<a id="sym-55190"></a>

## FDNACalibRemoveJointAnimationCommand::Impl::SetJointIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointAnimationCommand.cpp, строка 19 · function

```
void FDNACalibRemoveJointAnimationCommand::Impl::SetJointIndex(uint16 JointIndex)
```

Передаёт управление Command->setJointIndex с аргументами JointIndex. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Command->setJointIndex(JointIndex)
```

<a id="sym-55191"></a>

## FDNACalibRemoveJointAnimationCommand::Impl::SetJointIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointAnimationCommand.cpp, строка 24 · function

```
void FDNACalibRemoveJointAnimationCommand::Impl::SetJointIndices(TArrayView<uint16> JointIndices)
```

AST · строки 24–27

```
26 Вызывает Command->setJointIndices(ViewOf(JointIndices))
```

<a id="sym-55192"></a>

## FDNACalibRemoveJointAnimationCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointAnimationCommand.cpp, строка 29 · function

```
void FDNACalibRemoveJointAnimationCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 29–32

```
31 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55193"></a>

## FDNACalibRemoveJointAnimationCommand::FDNACalibRemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointAnimationCommand.cpp, строка 38 · function

```
FDNACalibRemoveJointAnimationCommand::FDNACalibRemoveJointAnimationCommand()
```

AST · строки 38–41

```
38 Инициализирует — : ImplPtr{new Impl{}}
40 Пустое тело функции.
```

<a id="sym-55194"></a>

## FDNACalibRemoveJointAnimationCommand::FDNACalibRemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointAnimationCommand.cpp, строка 43 · function

```
FDNACalibRemoveJointAnimationCommand::FDNACalibRemoveJointAnimationCommand(uint16 JointIndex)
```

AST · строки 43–47

```
43 Инициализирует — : ImplPtr{new Impl{}}
46 Вызывает ImplPtr->SetJointIndex(JointIndex)
```

<a id="sym-55195"></a>

## FDNACalibRemoveJointAnimationCommand::FDNACalibRemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointAnimationCommand.cpp, строка 49 · function

```
FDNACalibRemoveJointAnimationCommand::FDNACalibRemoveJointAnimationCommand(TArrayView<uint16> JointIndices)
```

AST · строки 49–53

```
49 Инициализирует — : ImplPtr{new Impl{}}
52 Вызывает ImplPtr->SetJointIndices(JointIndices)
```

<a id="sym-55196"></a>

## FDNACalibRemoveJointAnimationCommand::~FDNACalibRemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointAnimationCommand.cpp, строка 55 · prototype

```
FDNACalibRemoveJointAnimationCommand::~FDNACalibRemoveJointAnimationCommand()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55197"></a>

## FDNACalibRemoveJointAnimationCommand::FDNACalibRemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointAnimationCommand.cpp, строка 56 · prototype

```
FDNACalibRemoveJointAnimationCommand::FDNACalibRemoveJointAnimationCommand(FDNACalibRemoveJointAnimationCommand &&)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55198"></a>

## FDNACalibRemoveJointAnimationCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointAnimationCommand.cpp, строка 57 · prototype

```
FDNACalibRemoveJointAnimationCommand & FDNACalibRemoveJointAnimationCommand::operator =(FDNACalibRemoveJointAnimationCommand &&)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55199"></a>

## FDNACalibRemoveJointAnimationCommand::SetJointIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointAnimationCommand.cpp, строка 59 · function

```
void FDNACalibRemoveJointAnimationCommand::SetJointIndex(uint16 JointIndex)
```

Передаёт управление ImplPtr->SetJointIndex с аргументами JointIndex. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает ImplPtr->SetJointIndex(JointIndex)
```

<a id="sym-55200"></a>

## FDNACalibRemoveJointAnimationCommand::SetJointIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointAnimationCommand.cpp, строка 64 · function

```
void FDNACalibRemoveJointAnimationCommand::SetJointIndices(TArrayView<uint16> JointIndices)
```

Передаёт управление ImplPtr->SetJointIndices с аргументами JointIndices. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает ImplPtr->SetJointIndices(JointIndices)
```

<a id="sym-55201"></a>

## FDNACalibRemoveJointAnimationCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointAnimationCommand.cpp, строка 69 · function

```
void FDNACalibRemoveJointAnimationCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55202"></a>

## FDNACalibRemoveJointCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointCommand.cpp, строка 15 · function

```
FDNACalibRemoveJointCommand::Impl::Impl()
```

AST · строки 15–17

```
15 Инициализирует — : Command{new dnac::RemoveJointCommand{FMemoryResource::Instance()}}
16 Пустое тело функции.
```

<a id="sym-55203"></a>

## FDNACalibRemoveJointCommand::Impl::SetJointIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointCommand.cpp, строка 19 · function

```
void FDNACalibRemoveJointCommand::Impl::SetJointIndex(uint16 JointIndex)
```

Передаёт управление Command->setJointIndex с аргументами JointIndex. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Command->setJointIndex(JointIndex)
```

<a id="sym-55204"></a>

## FDNACalibRemoveJointCommand::Impl::SetJointIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointCommand.cpp, строка 24 · function

```
void FDNACalibRemoveJointCommand::Impl::SetJointIndices(TArrayView<uint16> JointIndices)
```

AST · строки 24–27

```
26 Вызывает Command->setJointIndices(ViewOf(JointIndices))
```

<a id="sym-55205"></a>

## FDNACalibRemoveJointCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointCommand.cpp, строка 29 · function

```
void FDNACalibRemoveJointCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 29–32

```
31 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55206"></a>

## FDNACalibRemoveJointCommand::FDNACalibRemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointCommand.cpp, строка 38 · function

```
FDNACalibRemoveJointCommand::FDNACalibRemoveJointCommand()
```

AST · строки 38–41

```
38 Инициализирует — : ImplPtr{new Impl{}}
40 Пустое тело функции.
```

<a id="sym-55207"></a>

## FDNACalibRemoveJointCommand::FDNACalibRemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointCommand.cpp, строка 43 · function

```
FDNACalibRemoveJointCommand::FDNACalibRemoveJointCommand(uint16 JointIndex)
```

AST · строки 43–47

```
43 Инициализирует — : ImplPtr{new Impl{}}
46 Вызывает ImplPtr->SetJointIndex(JointIndex)
```

<a id="sym-55208"></a>

## FDNACalibRemoveJointCommand::FDNACalibRemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointCommand.cpp, строка 49 · function

```
FDNACalibRemoveJointCommand::FDNACalibRemoveJointCommand(TArrayView<uint16> JointIndices)
```

AST · строки 49–53

```
49 Инициализирует — : ImplPtr{new Impl{}}
52 Вызывает ImplPtr->SetJointIndices(JointIndices)
```

<a id="sym-55209"></a>

## FDNACalibRemoveJointCommand::~FDNACalibRemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointCommand.cpp, строка 55 · prototype

```
FDNACalibRemoveJointCommand::~FDNACalibRemoveJointCommand()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55210"></a>

## FDNACalibRemoveJointCommand::FDNACalibRemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointCommand.cpp, строка 56 · prototype

```
FDNACalibRemoveJointCommand::FDNACalibRemoveJointCommand(FDNACalibRemoveJointCommand &&)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55211"></a>

## FDNACalibRemoveJointCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointCommand.cpp, строка 57 · prototype

```
FDNACalibRemoveJointCommand & FDNACalibRemoveJointCommand::operator =(FDNACalibRemoveJointCommand &&)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55212"></a>

## FDNACalibRemoveJointCommand::SetJointIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointCommand.cpp, строка 59 · function

```
void FDNACalibRemoveJointCommand::SetJointIndex(uint16 JointIndex)
```

Передаёт управление ImplPtr->SetJointIndex с аргументами JointIndex. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает ImplPtr->SetJointIndex(JointIndex)
```

<a id="sym-55213"></a>

## FDNACalibRemoveJointCommand::SetJointIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointCommand.cpp, строка 64 · function

```
void FDNACalibRemoveJointCommand::SetJointIndices(TArrayView<uint16> JointIndices)
```

Передаёт управление ImplPtr->SetJointIndices с аргументами JointIndices. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает ImplPtr->SetJointIndices(JointIndices)
```

<a id="sym-55214"></a>

## FDNACalibRemoveJointCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveJointCommand.cpp, строка 69 · function

```
void FDNACalibRemoveJointCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55215"></a>

## FDNACalibRemoveMeshCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveMeshCommand.cpp, строка 15 · function

```
FDNACalibRemoveMeshCommand::Impl::Impl()
```

AST · строки 15–17

```
15 Инициализирует — : Command{new dnac::RemoveMeshCommand{FMemoryResource::Instance()}}
16 Пустое тело функции.
```

<a id="sym-55216"></a>

## FDNACalibRemoveMeshCommand::Impl::SetMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveMeshCommand.cpp, строка 19 · function

```
void FDNACalibRemoveMeshCommand::Impl::SetMeshIndex(uint16 MeshIndex)
```

Передаёт управление Command->setMeshIndex с аргументами MeshIndex. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Command->setMeshIndex(MeshIndex)
```

<a id="sym-55217"></a>

## FDNACalibRemoveMeshCommand::Impl::SetMeshIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveMeshCommand.cpp, строка 24 · function

```
void FDNACalibRemoveMeshCommand::Impl::SetMeshIndices(TArrayView<uint16> MeshIndices)
```

AST · строки 24–27

```
26 Вызывает Command->setMeshIndices(ViewOf(MeshIndices))
```

<a id="sym-55218"></a>

## FDNACalibRemoveMeshCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveMeshCommand.cpp, строка 29 · function

```
void FDNACalibRemoveMeshCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 29–32

```
31 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55219"></a>

## FDNACalibRemoveMeshCommand::FDNACalibRemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveMeshCommand.cpp, строка 38 · function

```
FDNACalibRemoveMeshCommand::FDNACalibRemoveMeshCommand()
```

AST · строки 38–41

```
38 Инициализирует — : ImplPtr{new Impl{}}
40 Пустое тело функции.
```

<a id="sym-55220"></a>

## FDNACalibRemoveMeshCommand::FDNACalibRemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveMeshCommand.cpp, строка 43 · function

```
FDNACalibRemoveMeshCommand::FDNACalibRemoveMeshCommand(uint16 MeshIndex)
```

AST · строки 43–47

```
43 Инициализирует — : ImplPtr{new Impl{}}
46 Вызывает ImplPtr->SetMeshIndex(MeshIndex)
```

<a id="sym-55221"></a>

## FDNACalibRemoveMeshCommand::FDNACalibRemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveMeshCommand.cpp, строка 49 · function

```
FDNACalibRemoveMeshCommand::FDNACalibRemoveMeshCommand(TArrayView<uint16> MeshIndices)
```

AST · строки 49–53

```
49 Инициализирует — : ImplPtr{new Impl{}}
52 Вызывает ImplPtr->SetMeshIndices(MeshIndices)
```

<a id="sym-55222"></a>

## FDNACalibRemoveMeshCommand::~FDNACalibRemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveMeshCommand.cpp, строка 55 · prototype

```
FDNACalibRemoveMeshCommand::~FDNACalibRemoveMeshCommand()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55223"></a>

## FDNACalibRemoveMeshCommand::FDNACalibRemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveMeshCommand.cpp, строка 56 · prototype

```
FDNACalibRemoveMeshCommand::FDNACalibRemoveMeshCommand(FDNACalibRemoveMeshCommand &&)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55224"></a>

## FDNACalibRemoveMeshCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveMeshCommand.cpp, строка 57 · prototype

```
FDNACalibRemoveMeshCommand & FDNACalibRemoveMeshCommand::operator =(FDNACalibRemoveMeshCommand &&)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55225"></a>

## FDNACalibRemoveMeshCommand::SetMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveMeshCommand.cpp, строка 59 · function

```
void FDNACalibRemoveMeshCommand::SetMeshIndex(uint16 MeshIndex)
```

Передаёт управление ImplPtr->SetMeshIndex с аргументами MeshIndex. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает ImplPtr->SetMeshIndex(MeshIndex)
```

<a id="sym-55226"></a>

## FDNACalibRemoveMeshCommand::SetMeshIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveMeshCommand.cpp, строка 64 · function

```
void FDNACalibRemoveMeshCommand::SetMeshIndices(TArrayView<uint16> MeshIndices)
```

Передаёт управление ImplPtr->SetMeshIndices с аргументами MeshIndices. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает ImplPtr->SetMeshIndices(MeshIndices)
```

<a id="sym-55227"></a>

## FDNACalibRemoveMeshCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRemoveMeshCommand.cpp, строка 69 · function

```
void FDNACalibRemoveMeshCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55228"></a>

## FDNACalibRenameAnimatedMapCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameAnimatedMapCommand.cpp, строка 14 · function

```
FDNACalibRenameAnimatedMapCommand::Impl::Impl()
```

AST · строки 14–16

```
14 Инициализирует — : Command{new dnac::RenameAnimatedMapCommand{FMemoryResource::Instance()}}
15 Пустое тело функции.
```

<a id="sym-55229"></a>

## FDNACalibRenameAnimatedMapCommand::Impl::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameAnimatedMapCommand.cpp, строка 18 · function

```
void FDNACalibRenameAnimatedMapCommand::Impl::SetName(uint16 AnimatedMapIndex,const FString & NewName)
```

AST · строки 18–21

```
20 Вызывает Command->setName(AnimatedMapIndex, TCHAR_TO_ANSI(*NewName))
```

<a id="sym-55230"></a>

## FDNACalibRenameAnimatedMapCommand::Impl::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameAnimatedMapCommand.cpp, строка 23 · function

```
void FDNACalibRenameAnimatedMapCommand::Impl::SetName(const FString & OldName,const FString & NewName)
```

AST · строки 23–26

```
25 Вызывает Command->setName(TCHAR_TO_ANSI(*OldName), TCHAR_TO_ANSI(*NewName))
```

<a id="sym-55231"></a>

## FDNACalibRenameAnimatedMapCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameAnimatedMapCommand.cpp, строка 28 · function

```
void FDNACalibRenameAnimatedMapCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 28–31

```
30 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55232"></a>

## FDNACalibRenameAnimatedMapCommand::FDNACalibRenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameAnimatedMapCommand.cpp, строка 37 · function

```
FDNACalibRenameAnimatedMapCommand::FDNACalibRenameAnimatedMapCommand()
```

AST · строки 37–40

```
37 Инициализирует — : ImplPtr{new Impl{}}
39 Пустое тело функции.
```

<a id="sym-55233"></a>

## FDNACalibRenameAnimatedMapCommand::FDNACalibRenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameAnimatedMapCommand.cpp, строка 42 · function

```
FDNACalibRenameAnimatedMapCommand::FDNACalibRenameAnimatedMapCommand(uint16 AnimatedMapIndex,const FString & NewName)
```

AST · строки 42–46

```
42 Инициализирует — : ImplPtr{new Impl{}}
45 Вызывает ImplPtr->SetName(AnimatedMapIndex, NewName)
```

<a id="sym-55234"></a>

## FDNACalibRenameAnimatedMapCommand::FDNACalibRenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameAnimatedMapCommand.cpp, строка 48 · function

```
FDNACalibRenameAnimatedMapCommand::FDNACalibRenameAnimatedMapCommand(const FString & OldName,const FString & NewName)
```

AST · строки 48–52

```
48 Инициализирует — : ImplPtr{new Impl{}}
51 Вызывает ImplPtr->SetName(OldName, NewName)
```

<a id="sym-55235"></a>

## FDNACalibRenameAnimatedMapCommand::~FDNACalibRenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameAnimatedMapCommand.cpp, строка 54 · prototype

```
FDNACalibRenameAnimatedMapCommand::~FDNACalibRenameAnimatedMapCommand()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55236"></a>

## FDNACalibRenameAnimatedMapCommand::FDNACalibRenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameAnimatedMapCommand.cpp, строка 55 · prototype

```
FDNACalibRenameAnimatedMapCommand::FDNACalibRenameAnimatedMapCommand(FDNACalibRenameAnimatedMapCommand &&)
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55237"></a>

## FDNACalibRenameAnimatedMapCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameAnimatedMapCommand.cpp, строка 56 · prototype

```
FDNACalibRenameAnimatedMapCommand & FDNACalibRenameAnimatedMapCommand::operator =(FDNACalibRenameAnimatedMapCommand &&)
```

Явное объявление · строки 56–56

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55238"></a>

## FDNACalibRenameAnimatedMapCommand::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameAnimatedMapCommand.cpp, строка 58 · function

```
void FDNACalibRenameAnimatedMapCommand::SetName(uint16 AnimatedMapIndex,const FString & NewName)
```

Передаёт управление ImplPtr->SetName с аргументами AnimatedMapIndex, NewName. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает ImplPtr->SetName(AnimatedMapIndex, NewName)
```

<a id="sym-55239"></a>

## FDNACalibRenameAnimatedMapCommand::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameAnimatedMapCommand.cpp, строка 63 · function

```
void FDNACalibRenameAnimatedMapCommand::SetName(const FString & OldName,const FString & NewName)
```

Передаёт управление ImplPtr->SetName с аргументами OldName, NewName. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает ImplPtr->SetName(OldName, NewName)
```

<a id="sym-55240"></a>

## FDNACalibRenameAnimatedMapCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameAnimatedMapCommand.cpp, строка 68 · function

```
void FDNACalibRenameAnimatedMapCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55241"></a>

## FDNACalibRenameBlendShapeCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameBlendShapeCommand.cpp, строка 14 · function

```
FDNACalibRenameBlendShapeCommand::Impl::Impl()
```

AST · строки 14–16

```
14 Инициализирует — : Command{new dnac::RenameBlendShapeCommand{FMemoryResource::Instance()}}
15 Пустое тело функции.
```

<a id="sym-55242"></a>

## FDNACalibRenameBlendShapeCommand::Impl::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameBlendShapeCommand.cpp, строка 18 · function

```
void FDNACalibRenameBlendShapeCommand::Impl::SetName(uint16 BlendShapeIndex,const FString & NewName)
```

AST · строки 18–21

```
20 Вызывает Command->setName(BlendShapeIndex, TCHAR_TO_ANSI(*NewName))
```

<a id="sym-55243"></a>

## FDNACalibRenameBlendShapeCommand::Impl::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameBlendShapeCommand.cpp, строка 23 · function

```
void FDNACalibRenameBlendShapeCommand::Impl::SetName(const FString & OldName,const FString & NewName)
```

AST · строки 23–26

```
25 Вызывает Command->setName(TCHAR_TO_ANSI(*OldName), TCHAR_TO_ANSI(*NewName))
```

<a id="sym-55244"></a>

## FDNACalibRenameBlendShapeCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameBlendShapeCommand.cpp, строка 28 · function

```
void FDNACalibRenameBlendShapeCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 28–31

```
30 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55245"></a>

## FDNACalibRenameBlendShapeCommand::FDNACalibRenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameBlendShapeCommand.cpp, строка 37 · function

```
FDNACalibRenameBlendShapeCommand::FDNACalibRenameBlendShapeCommand()
```

AST · строки 37–40

```
37 Инициализирует — : ImplPtr{new Impl{}}
39 Пустое тело функции.
```

<a id="sym-55246"></a>

## FDNACalibRenameBlendShapeCommand::FDNACalibRenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameBlendShapeCommand.cpp, строка 42 · function

```
FDNACalibRenameBlendShapeCommand::FDNACalibRenameBlendShapeCommand(uint16 BlendShapeIndex,const FString & NewName)
```

AST · строки 42–46

```
42 Инициализирует — : ImplPtr{new Impl{}}
45 Вызывает ImplPtr->SetName(BlendShapeIndex, NewName)
```

<a id="sym-55247"></a>

## FDNACalibRenameBlendShapeCommand::FDNACalibRenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameBlendShapeCommand.cpp, строка 48 · function

```
FDNACalibRenameBlendShapeCommand::FDNACalibRenameBlendShapeCommand(const FString & OldName,const FString & NewName)
```

AST · строки 48–52

```
48 Инициализирует — : ImplPtr{new Impl{}}
51 Вызывает ImplPtr->SetName(OldName, NewName)
```

<a id="sym-55248"></a>

## FDNACalibRenameBlendShapeCommand::~FDNACalibRenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameBlendShapeCommand.cpp, строка 54 · prototype

```
FDNACalibRenameBlendShapeCommand::~FDNACalibRenameBlendShapeCommand()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55249"></a>

## FDNACalibRenameBlendShapeCommand::FDNACalibRenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameBlendShapeCommand.cpp, строка 55 · prototype

```
FDNACalibRenameBlendShapeCommand::FDNACalibRenameBlendShapeCommand(FDNACalibRenameBlendShapeCommand &&)
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55250"></a>

## FDNACalibRenameBlendShapeCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameBlendShapeCommand.cpp, строка 56 · prototype

```
FDNACalibRenameBlendShapeCommand & FDNACalibRenameBlendShapeCommand::operator =(FDNACalibRenameBlendShapeCommand &&)
```

Явное объявление · строки 56–56

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55251"></a>

## FDNACalibRenameBlendShapeCommand::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameBlendShapeCommand.cpp, строка 58 · function

```
void FDNACalibRenameBlendShapeCommand::SetName(uint16 BlendShapeIndex,const FString & NewName)
```

Передаёт управление ImplPtr->SetName с аргументами BlendShapeIndex, NewName. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает ImplPtr->SetName(BlendShapeIndex, NewName)
```

<a id="sym-55252"></a>

## FDNACalibRenameBlendShapeCommand::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameBlendShapeCommand.cpp, строка 63 · function

```
void FDNACalibRenameBlendShapeCommand::SetName(const FString & OldName,const FString & NewName)
```

Передаёт управление ImplPtr->SetName с аргументами OldName, NewName. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает ImplPtr->SetName(OldName, NewName)
```

<a id="sym-55253"></a>

## FDNACalibRenameBlendShapeCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameBlendShapeCommand.cpp, строка 68 · function

```
void FDNACalibRenameBlendShapeCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55254"></a>

## FDNACalibRenameJointCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameJointCommand.cpp, строка 14 · function

```
FDNACalibRenameJointCommand::Impl::Impl()
```

AST · строки 14–16

```
14 Инициализирует — : Command{new dnac::RenameJointCommand{FMemoryResource::Instance()}}
15 Пустое тело функции.
```

<a id="sym-55255"></a>

## FDNACalibRenameJointCommand::Impl::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameJointCommand.cpp, строка 18 · function

```
void FDNACalibRenameJointCommand::Impl::SetName(uint16 JointIndex,const FString & NewName)
```

AST · строки 18–21

```
20 Вызывает Command->setName(JointIndex, TCHAR_TO_ANSI(*NewName))
```

<a id="sym-55256"></a>

## FDNACalibRenameJointCommand::Impl::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameJointCommand.cpp, строка 23 · function

```
void FDNACalibRenameJointCommand::Impl::SetName(const FString & OldName,const FString & NewName)
```

AST · строки 23–26

```
25 Вызывает Command->setName(TCHAR_TO_ANSI(*OldName), TCHAR_TO_ANSI(*NewName))
```

<a id="sym-55257"></a>

## FDNACalibRenameJointCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameJointCommand.cpp, строка 28 · function

```
void FDNACalibRenameJointCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 28–31

```
30 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55258"></a>

## FDNACalibRenameJointCommand::FDNACalibRenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameJointCommand.cpp, строка 37 · function

```
FDNACalibRenameJointCommand::FDNACalibRenameJointCommand()
```

AST · строки 37–40

```
37 Инициализирует — : ImplPtr{new Impl{}}
39 Пустое тело функции.
```

<a id="sym-55259"></a>

## FDNACalibRenameJointCommand::FDNACalibRenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameJointCommand.cpp, строка 42 · function

```
FDNACalibRenameJointCommand::FDNACalibRenameJointCommand(uint16 JointIndex,const FString & NewName)
```

AST · строки 42–46

```
42 Инициализирует — : ImplPtr{new Impl{}}
45 Вызывает ImplPtr->SetName(JointIndex, NewName)
```

<a id="sym-55260"></a>

## FDNACalibRenameJointCommand::FDNACalibRenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameJointCommand.cpp, строка 48 · function

```
FDNACalibRenameJointCommand::FDNACalibRenameJointCommand(const FString & OldName,const FString & NewName)
```

AST · строки 48–52

```
48 Инициализирует — : ImplPtr{new Impl{}}
51 Вызывает ImplPtr->SetName(OldName, NewName)
```

<a id="sym-55261"></a>

## FDNACalibRenameJointCommand::~FDNACalibRenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameJointCommand.cpp, строка 54 · prototype

```
FDNACalibRenameJointCommand::~FDNACalibRenameJointCommand()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55262"></a>

## FDNACalibRenameJointCommand::FDNACalibRenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameJointCommand.cpp, строка 55 · prototype

```
FDNACalibRenameJointCommand::FDNACalibRenameJointCommand(FDNACalibRenameJointCommand &&)
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55263"></a>

## FDNACalibRenameJointCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameJointCommand.cpp, строка 56 · prototype

```
FDNACalibRenameJointCommand & FDNACalibRenameJointCommand::operator =(FDNACalibRenameJointCommand &&)
```

Явное объявление · строки 56–56

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55264"></a>

## FDNACalibRenameJointCommand::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameJointCommand.cpp, строка 58 · function

```
void FDNACalibRenameJointCommand::SetName(uint16 JointIndex,const FString & NewName)
```

Передаёт управление ImplPtr->SetName с аргументами JointIndex, NewName. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает ImplPtr->SetName(JointIndex, NewName)
```

<a id="sym-55265"></a>

## FDNACalibRenameJointCommand::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameJointCommand.cpp, строка 63 · function

```
void FDNACalibRenameJointCommand::SetName(const FString & OldName,const FString & NewName)
```

Передаёт управление ImplPtr->SetName с аргументами OldName, NewName. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает ImplPtr->SetName(OldName, NewName)
```

<a id="sym-55266"></a>

## FDNACalibRenameJointCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameJointCommand.cpp, строка 68 · function

```
void FDNACalibRenameJointCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55267"></a>

## FDNACalibRenameMeshCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameMeshCommand.cpp, строка 14 · function

```
FDNACalibRenameMeshCommand::Impl::Impl()
```

AST · строки 14–16

```
14 Инициализирует — : Command{new dnac::RenameMeshCommand{FMemoryResource::Instance()}}
15 Пустое тело функции.
```

<a id="sym-55268"></a>

## FDNACalibRenameMeshCommand::Impl::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameMeshCommand.cpp, строка 18 · function

```
void FDNACalibRenameMeshCommand::Impl::SetName(uint16 MeshIndex,const FString & NewName)
```

AST · строки 18–21

```
20 Вызывает Command->setName(MeshIndex, TCHAR_TO_ANSI(*NewName))
```

<a id="sym-55269"></a>

## FDNACalibRenameMeshCommand::Impl::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameMeshCommand.cpp, строка 23 · function

```
void FDNACalibRenameMeshCommand::Impl::SetName(const FString & OldName,const FString & NewName)
```

AST · строки 23–26

```
25 Вызывает Command->setName(TCHAR_TO_ANSI(*OldName), TCHAR_TO_ANSI(*NewName))
```

<a id="sym-55270"></a>

## FDNACalibRenameMeshCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameMeshCommand.cpp, строка 28 · function

```
void FDNACalibRenameMeshCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 28–31

```
30 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55271"></a>

## FDNACalibRenameMeshCommand::FDNACalibRenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameMeshCommand.cpp, строка 37 · function

```
FDNACalibRenameMeshCommand::FDNACalibRenameMeshCommand()
```

AST · строки 37–40

```
37 Инициализирует — : ImplPtr{new Impl{}}
39 Пустое тело функции.
```

<a id="sym-55272"></a>

## FDNACalibRenameMeshCommand::FDNACalibRenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameMeshCommand.cpp, строка 42 · function

```
FDNACalibRenameMeshCommand::FDNACalibRenameMeshCommand(uint16 MeshIndex,const FString & NewName)
```

AST · строки 42–46

```
42 Инициализирует — : ImplPtr{new Impl{}}
45 Вызывает ImplPtr->SetName(MeshIndex, NewName)
```

<a id="sym-55273"></a>

## FDNACalibRenameMeshCommand::FDNACalibRenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameMeshCommand.cpp, строка 48 · function

```
FDNACalibRenameMeshCommand::FDNACalibRenameMeshCommand(const FString & OldName,const FString & NewName)
```

AST · строки 48–52

```
48 Инициализирует — : ImplPtr{new Impl{}}
51 Вызывает ImplPtr->SetName(OldName, NewName)
```

<a id="sym-55274"></a>

## FDNACalibRenameMeshCommand::~FDNACalibRenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameMeshCommand.cpp, строка 54 · prototype

```
FDNACalibRenameMeshCommand::~FDNACalibRenameMeshCommand()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55275"></a>

## FDNACalibRenameMeshCommand::FDNACalibRenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameMeshCommand.cpp, строка 55 · prototype

```
FDNACalibRenameMeshCommand::FDNACalibRenameMeshCommand(FDNACalibRenameMeshCommand &&)
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55276"></a>

## FDNACalibRenameMeshCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameMeshCommand.cpp, строка 56 · prototype

```
FDNACalibRenameMeshCommand & FDNACalibRenameMeshCommand::operator =(FDNACalibRenameMeshCommand &&)
```

Явное объявление · строки 56–56

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55277"></a>

## FDNACalibRenameMeshCommand::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameMeshCommand.cpp, строка 58 · function

```
void FDNACalibRenameMeshCommand::SetName(uint16 MeshIndex,const FString & NewName)
```

Передаёт управление ImplPtr->SetName с аргументами MeshIndex, NewName. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает ImplPtr->SetName(MeshIndex, NewName)
```

<a id="sym-55278"></a>

## FDNACalibRenameMeshCommand::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameMeshCommand.cpp, строка 63 · function

```
void FDNACalibRenameMeshCommand::SetName(const FString & OldName,const FString & NewName)
```

Передаёт управление ImplPtr->SetName с аргументами OldName, NewName. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает ImplPtr->SetName(OldName, NewName)
```

<a id="sym-55279"></a>

## FDNACalibRenameMeshCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRenameMeshCommand.cpp, строка 68 · function

```
void FDNACalibRenameMeshCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55280"></a>

## FDNACalibRotateCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRotateCommand.cpp, строка 16 · function

```
FDNACalibRotateCommand::Impl::Impl()
```

AST · строки 16–18

```
16 Инициализирует — : Command{new dnac::RotateCommand{FMemoryResource::Instance()}}
17 Пустое тело функции.
```

<a id="sym-55281"></a>

## FDNACalibRotateCommand::Impl::SetRotation

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRotateCommand.cpp, строка 20 · function

```
void FDNACalibRotateCommand::Impl::SetRotation(FVector Degrees)
```

AST · строки 20–23

```
22 Вызывает Command->setRotation(dnac::Vector3{static_cast<float>(Degrees.X), static_cast<float>(Degrees.Y), static_cast<float>(Degrees.Z)})
```

<a id="sym-55282"></a>

## FDNACalibRotateCommand::Impl::SetOrigin

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRotateCommand.cpp, строка 25 · function

```
void FDNACalibRotateCommand::Impl::SetOrigin(FVector Origin)
```

AST · строки 25–28

```
27 Вызывает Command->setOrigin(dnac::Vector3{static_cast<float>(Origin.X), static_cast<float>(Origin.Y), static_cast<float>(Origin.Z)})
```

<a id="sym-55283"></a>

## FDNACalibRotateCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRotateCommand.cpp, строка 30 · function

```
void FDNACalibRotateCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 30–33

```
32 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55284"></a>

## FDNACalibRotateCommand::FDNACalibRotateCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRotateCommand.cpp, строка 39 · function

```
FDNACalibRotateCommand::FDNACalibRotateCommand()
```

AST · строки 39–42

```
39 Инициализирует — : ImplPtr{new Impl{}}
41 Пустое тело функции.
```

<a id="sym-55285"></a>

## FDNACalibRotateCommand::FDNACalibRotateCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRotateCommand.cpp, строка 44 · function

```
FDNACalibRotateCommand::FDNACalibRotateCommand(FVector Degrees,FVector Origin)
```

AST · строки 44–49

```
44 Инициализирует — : ImplPtr{new Impl{}}
47 Вызывает ImplPtr->SetRotation(Degrees)
48 Вызывает ImplPtr->SetOrigin(Origin)
```

<a id="sym-55286"></a>

## FDNACalibRotateCommand::~FDNACalibRotateCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRotateCommand.cpp, строка 51 · prototype

```
FDNACalibRotateCommand::~FDNACalibRotateCommand()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55287"></a>

## FDNACalibRotateCommand::FDNACalibRotateCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRotateCommand.cpp, строка 52 · prototype

```
FDNACalibRotateCommand::FDNACalibRotateCommand(FDNACalibRotateCommand &&)
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55288"></a>

## FDNACalibRotateCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRotateCommand.cpp, строка 53 · prototype

```
FDNACalibRotateCommand & FDNACalibRotateCommand::operator =(FDNACalibRotateCommand &&)
```

Явное объявление · строки 53–53

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55289"></a>

## FDNACalibRotateCommand::SetRotation

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRotateCommand.cpp, строка 55 · function

```
void FDNACalibRotateCommand::SetRotation(FVector Degrees)
```

Передаёт управление ImplPtr->SetRotation с аргументами Degrees. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает ImplPtr->SetRotation(Degrees)
```

<a id="sym-55290"></a>

## FDNACalibRotateCommand::SetOrigin

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRotateCommand.cpp, строка 60 · function

```
void FDNACalibRotateCommand::SetOrigin(FVector Origin)
```

Передаёт управление ImplPtr->SetOrigin с аргументами Origin. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает ImplPtr->SetOrigin(Origin)
```

<a id="sym-55291"></a>

## FDNACalibRotateCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibRotateCommand.cpp, строка 65 · function

```
void FDNACalibRotateCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55292"></a>

## FDNACalibScaleCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibScaleCommand.cpp, строка 16 · function

```
FDNACalibScaleCommand::Impl::Impl()
```

AST · строки 16–18

```
16 Инициализирует — : Command{new dnac::ScaleCommand{FMemoryResource::Instance()}}
17 Пустое тело функции.
```

<a id="sym-55293"></a>

## FDNACalibScaleCommand::Impl::SetScale

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibScaleCommand.cpp, строка 20 · function

```
void FDNACalibScaleCommand::Impl::SetScale(float Scale)
```

Передаёт управление Command->setScale с аргументами Scale. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Command->setScale(Scale)
```

<a id="sym-55294"></a>

## FDNACalibScaleCommand::Impl::SetOrigin

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibScaleCommand.cpp, строка 25 · function

```
void FDNACalibScaleCommand::Impl::SetOrigin(FVector Origin)
```

AST · строки 25–28

```
27 Вызывает Command->setOrigin(dnac::Vector3{static_cast<float>(Origin.X), static_cast<float>(Origin.Y), static_cast<float>(Origin.Z)})
```

<a id="sym-55295"></a>

## FDNACalibScaleCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibScaleCommand.cpp, строка 30 · function

```
void FDNACalibScaleCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 30–33

```
32 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55296"></a>

## FDNACalibScaleCommand::FDNACalibScaleCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibScaleCommand.cpp, строка 39 · function

```
FDNACalibScaleCommand::FDNACalibScaleCommand()
```

AST · строки 39–42

```
39 Инициализирует — : ImplPtr{new Impl{}}
41 Пустое тело функции.
```

<a id="sym-55297"></a>

## FDNACalibScaleCommand::FDNACalibScaleCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibScaleCommand.cpp, строка 44 · function

```
FDNACalibScaleCommand::FDNACalibScaleCommand(float Scale,FVector Origin)
```

AST · строки 44–49

```
44 Инициализирует — : ImplPtr{new Impl{}}
47 Вызывает ImplPtr->SetScale(Scale)
48 Вызывает ImplPtr->SetOrigin(Origin)
```

<a id="sym-55298"></a>

## FDNACalibScaleCommand::~FDNACalibScaleCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibScaleCommand.cpp, строка 51 · prototype

```
FDNACalibScaleCommand::~FDNACalibScaleCommand()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55299"></a>

## FDNACalibScaleCommand::FDNACalibScaleCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibScaleCommand.cpp, строка 52 · prototype

```
FDNACalibScaleCommand::FDNACalibScaleCommand(FDNACalibScaleCommand &&)
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55300"></a>

## FDNACalibScaleCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibScaleCommand.cpp, строка 53 · prototype

```
FDNACalibScaleCommand & FDNACalibScaleCommand::operator =(FDNACalibScaleCommand &&)
```

Явное объявление · строки 53–53

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55301"></a>

## FDNACalibScaleCommand::SetScale

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibScaleCommand.cpp, строка 55 · function

```
void FDNACalibScaleCommand::SetScale(float Scale)
```

Передаёт управление ImplPtr->SetScale с аргументами Scale. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает ImplPtr->SetScale(Scale)
```

<a id="sym-55302"></a>

## FDNACalibScaleCommand::SetOrigin

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibScaleCommand.cpp, строка 60 · function

```
void FDNACalibScaleCommand::SetOrigin(FVector Origin)
```

Передаёт управление ImplPtr->SetOrigin с аргументами Origin. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает ImplPtr->SetOrigin(Origin)
```

<a id="sym-55303"></a>

## FDNACalibScaleCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibScaleCommand.cpp, строка 65 · function

```
void FDNACalibScaleCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55304"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 16 · function

```
FDNACalibSetBlendShapeTargetDeltasCommand::Impl::Impl()
```

AST · строки 16–18

```
16 Инициализирует — : Command{new dnac::SetBlendShapeTargetDeltasCommand{FMemoryResource::Instance()}}
17 Пустое тело функции.
```

<a id="sym-55305"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::Impl::SetMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 20 · function

```
void FDNACalibSetBlendShapeTargetDeltasCommand::Impl::SetMeshIndex(uint16 MeshIndex)
```

Передаёт управление Command->setMeshIndex с аргументами MeshIndex. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Command->setMeshIndex(MeshIndex)
```

<a id="sym-55306"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::Impl::SetBlendShapeTargetIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 25 · function

```
void FDNACalibSetBlendShapeTargetDeltasCommand::Impl::SetBlendShapeTargetIndex(uint16 BlendShapeTargetIndex)
```

Передаёт управление Command->setBlendShapeTargetIndex с аргументами BlendShapeTargetIndex. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Command->setBlendShapeTargetIndex(BlendShapeTargetIndex)
```

<a id="sym-55307"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::Impl::SetDeltas

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 30 · function

```
void FDNACalibSetBlendShapeTargetDeltasCommand::Impl::SetDeltas(TArrayView<const FVector> Deltas)
```

AST · строки 30–34

```
32 Вызывает UnpackedDeltas.Assign(Deltas)
33 Вызывает Command->setDeltas(ViewOf(UnpackedDeltas.Xs), ViewOf(UnpackedDeltas.Ys), ViewOf(UnpackedDeltas.Zs))
```

<a id="sym-55308"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::Impl::SetDeltas

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 36 · function

```
void FDNACalibSetBlendShapeTargetDeltasCommand::Impl::SetDeltas(TArrayView<const float> DXs,TArrayView<const float> DYs,TArrayView<const float> DZs)
```

AST · строки 36–39

```
38 Вызывает Command->setDeltas(ViewOf(DXs), ViewOf(DYs), ViewOf(DZs))
```

<a id="sym-55309"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::Impl::SetVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 41 · function

```
void FDNACalibSetBlendShapeTargetDeltasCommand::Impl::SetVertexIndices(TArrayView<const uint32> VertexIndices)
```

AST · строки 41–44

```
43 Вызывает Command->setVertexIndices(ViewOf(VertexIndices))
```

<a id="sym-55310"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::Impl::SetMasks

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 46 · function

```
void FDNACalibSetBlendShapeTargetDeltasCommand::Impl::SetMasks(TArrayView<const float> Masks)
```

AST · строки 46–49

```
48 Вызывает Command->setMasks(ViewOf(Masks))
```

<a id="sym-55311"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::Impl::SetOperation

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 51 · function

```
void FDNACalibSetBlendShapeTargetDeltasCommand::Impl::SetOperation(EDNACalibVectorOperation Operation)
```

AST · строки 51–54

```
53 Вызывает Command->setOperation(static_cast<dnac::VectorOperation>(Operation))
```

<a id="sym-55312"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 56 · function

```
void FDNACalibSetBlendShapeTargetDeltasCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 56–59

```
58 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55313"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 66 · function

```
FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand()
```

AST · строки 66–69

```
66 Инициализирует — : ImplPtr{new Impl{}}
68 Пустое тело функции.
```

<a id="sym-55314"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 71 · function

```
FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand(uint16 MeshIndex,uint16 BlendShapeTargetIndex,TArrayView<const FVector> Deltas,TArrayView<const uint32> VertexIndices,EDNACalibVectorOperation Operation)
```

AST · строки 71–79

```
71 Инициализирует — : ImplPtr{new Impl{}}
74 Вызывает ImplPtr->SetMeshIndex(MeshIndex)
75 Вызывает ImplPtr->SetBlendShapeTargetIndex(BlendShapeTargetIndex)
76 Вызывает ImplPtr->SetDeltas(Deltas)
77 Вызывает ImplPtr->SetVertexIndices(VertexIndices)
78 Вызывает ImplPtr->SetOperation(Operation)
```

<a id="sym-55315"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 81 · function

```
FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand(uint16 MeshIndex,uint16 BlendShapeTargetIndex,TArrayView<const float> DXs,TArrayView<const float> DYs,TArrayView<const float> DZs,TArrayView<const uint32> VertexIndices,EDNACalibVectorOperation Operation)
```

AST · строки 81–89

```
81 Инициализирует — : ImplPtr{new Impl{}}
84 Вызывает ImplPtr->SetMeshIndex(MeshIndex)
85 Вызывает ImplPtr->SetBlendShapeTargetIndex(BlendShapeTargetIndex)
86 Вызывает ImplPtr->SetDeltas(DXs, DYs, DZs)
87 Вызывает ImplPtr->SetVertexIndices(VertexIndices)
88 Вызывает ImplPtr->SetOperation(Operation)
```

<a id="sym-55316"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 91 · function

```
FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand(uint16 MeshIndex,uint16 BlendShapeTargetIndex,TArrayView<const FVector> Deltas,TArrayView<const uint32> VertexIndices,TArrayView<const float> Masks,EDNACalibVectorOperation Operation)
```

AST · строки 91–100

```
91 Инициализирует — : ImplPtr{new Impl{}}
94 Вызывает ImplPtr->SetMeshIndex(MeshIndex)
95 Вызывает ImplPtr->SetBlendShapeTargetIndex(BlendShapeTargetIndex)
96 Вызывает ImplPtr->SetDeltas(Deltas)
97 Вызывает ImplPtr->SetVertexIndices(VertexIndices)
98 Вызывает ImplPtr->SetMasks(Masks)
99 Вызывает ImplPtr->SetOperation(Operation)
```

<a id="sym-55317"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 102 · function

```
FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand(uint16 MeshIndex,uint16 BlendShapeTargetIndex,TArrayView<const float> DXs,TArrayView<const float> DYs,TArrayView<const float> DZs,TArrayView<const uint32> VertexIndices,TArrayView<const float> Masks,EDNACalibVectorOperation Operation)
```

AST · строки 102–111

```
102 Инициализирует — : ImplPtr{new Impl{}}
105 Вызывает ImplPtr->SetMeshIndex(MeshIndex)
106 Вызывает ImplPtr->SetBlendShapeTargetIndex(BlendShapeTargetIndex)
107 Вызывает ImplPtr->SetDeltas(DXs, DYs, DZs)
108 Вызывает ImplPtr->SetVertexIndices(VertexIndices)
109 Вызывает ImplPtr->SetMasks(Masks)
110 Вызывает ImplPtr->SetOperation(Operation)
```

<a id="sym-55318"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::~FDNACalibSetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 113 · prototype

```
FDNACalibSetBlendShapeTargetDeltasCommand::~FDNACalibSetBlendShapeTargetDeltasCommand()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55319"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 114 · prototype

```
FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand(FDNACalibSetBlendShapeTargetDeltasCommand &&)
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55320"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 115 · prototype

```
FDNACalibSetBlendShapeTargetDeltasCommand & FDNACalibSetBlendShapeTargetDeltasCommand::operator =(FDNACalibSetBlendShapeTargetDeltasCommand &&)
```

Явное объявление · строки 115–115

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55321"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::SetMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 117 · function

```
void FDNACalibSetBlendShapeTargetDeltasCommand::SetMeshIndex(uint16 MeshIndex)
```

Передаёт управление ImplPtr->SetMeshIndex с аргументами MeshIndex. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает ImplPtr->SetMeshIndex(MeshIndex)
```

<a id="sym-55322"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::SetBlendShapeTargetIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 122 · function

```
void FDNACalibSetBlendShapeTargetDeltasCommand::SetBlendShapeTargetIndex(uint16 BlendShapeTargetIndex)
```

Передаёт управление ImplPtr->SetBlendShapeTargetIndex с аргументами BlendShapeTargetIndex. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает ImplPtr->SetBlendShapeTargetIndex(BlendShapeTargetIndex)
```

<a id="sym-55323"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::SetDeltas

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 127 · function

```
void FDNACalibSetBlendShapeTargetDeltasCommand::SetDeltas(TArrayView<const FVector> Deltas)
```

Передаёт управление ImplPtr->SetDeltas с аргументами Deltas. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает ImplPtr->SetDeltas(Deltas)
```

<a id="sym-55324"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::SetDeltas

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 132 · function

```
void FDNACalibSetBlendShapeTargetDeltasCommand::SetDeltas(TArrayView<const float> DXs,TArrayView<const float> DYs,TArrayView<const float> DZs)
```

Передаёт управление ImplPtr->SetDeltas с аргументами DXs, DYs, DZs. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает ImplPtr->SetDeltas(DXs, DYs, DZs)
```

<a id="sym-55325"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::SetVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 137 · function

```
void FDNACalibSetBlendShapeTargetDeltasCommand::SetVertexIndices(TArrayView<const uint32> VertexIndices)
```

Передаёт управление ImplPtr->SetVertexIndices с аргументами VertexIndices. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает ImplPtr->SetVertexIndices(VertexIndices)
```

<a id="sym-55326"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::SetMasks

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 142 · function

```
void FDNACalibSetBlendShapeTargetDeltasCommand::SetMasks(TArrayView<const float> Masks)
```

Передаёт управление ImplPtr->SetMasks с аргументами Masks. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает ImplPtr->SetMasks(Masks)
```

<a id="sym-55327"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::SetOperation

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 147 · function

```
void FDNACalibSetBlendShapeTargetDeltasCommand::SetOperation(EDNACalibVectorOperation Operation)
```

Передаёт управление ImplPtr->SetOperation с аргументами Operation. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает ImplPtr->SetOperation(Operation)
```

<a id="sym-55328"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetBlendShapeTargetDeltasCommand.cpp, строка 152 · function

```
void FDNACalibSetBlendShapeTargetDeltasCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55329"></a>

## FDNACalibSetLODsCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetLODsCommand.cpp, строка 16 · function

```
FDNACalibSetLODsCommand::Impl::Impl()
```

AST · строки 16–18

```
16 Инициализирует — : Command{new dnac::SetLODsCommand{FMemoryResource::Instance()}}
17 Пустое тело функции.
```

<a id="sym-55330"></a>

## FDNACalibSetLODsCommand::Impl::SetLODs

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetLODsCommand.cpp, строка 20 · function

```
void FDNACalibSetLODsCommand::Impl::SetLODs(TArrayView<const uint16> LODs)
```

AST · строки 20–23

```
22 Вызывает Command->setLODs(ViewOf(LODs))
```

<a id="sym-55331"></a>

## FDNACalibSetLODsCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetLODsCommand.cpp, строка 25 · function

```
void FDNACalibSetLODsCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 25–28

```
27 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55332"></a>

## FDNACalibSetLODsCommand::FDNACalibSetLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetLODsCommand.cpp, строка 34 · function

```
FDNACalibSetLODsCommand::FDNACalibSetLODsCommand()
```

AST · строки 34–37

```
34 Инициализирует — : ImplPtr{new Impl{}}
36 Пустое тело функции.
```

<a id="sym-55333"></a>

## FDNACalibSetLODsCommand::FDNACalibSetLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetLODsCommand.cpp, строка 39 · function

```
FDNACalibSetLODsCommand::FDNACalibSetLODsCommand(TArrayView<const uint16> LODs)
```

AST · строки 39–43

```
39 Инициализирует — : ImplPtr{new Impl{}}
42 Вызывает ImplPtr->SetLODs(LODs)
```

<a id="sym-55334"></a>

## FDNACalibSetLODsCommand::~FDNACalibSetLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetLODsCommand.cpp, строка 45 · prototype

```
FDNACalibSetLODsCommand::~FDNACalibSetLODsCommand()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55335"></a>

## FDNACalibSetLODsCommand::FDNACalibSetLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetLODsCommand.cpp, строка 46 · prototype

```
FDNACalibSetLODsCommand::FDNACalibSetLODsCommand(FDNACalibSetLODsCommand &&)
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55336"></a>

## FDNACalibSetLODsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetLODsCommand.cpp, строка 47 · prototype

```
FDNACalibSetLODsCommand & FDNACalibSetLODsCommand::operator =(FDNACalibSetLODsCommand &&)
```

Явное объявление · строки 47–47

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55337"></a>

## FDNACalibSetLODsCommand::SetLODs

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetLODsCommand.cpp, строка 49 · function

```
void FDNACalibSetLODsCommand::SetLODs(TArrayView<const uint16> LODs)
```

Передаёт управление ImplPtr->SetLODs с аргументами LODs. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает ImplPtr->SetLODs(LODs)
```

<a id="sym-55338"></a>

## FDNACalibSetLODsCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetLODsCommand.cpp, строка 54 · function

```
void FDNACalibSetLODsCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55339"></a>

## FDNACalibSetNeutralJointRotationsCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointRotationsCommand.cpp, строка 16 · function

```
FDNACalibSetNeutralJointRotationsCommand::Impl::Impl()
```

AST · строки 16–18

```
16 Инициализирует — : Command{new dnac::SetNeutralJointRotationsCommand{FMemoryResource::Instance()}}
17 Пустое тело функции.
```

<a id="sym-55340"></a>

## FDNACalibSetNeutralJointRotationsCommand::Impl::SetRotations

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointRotationsCommand.cpp, строка 20 · function

```
void FDNACalibSetNeutralJointRotationsCommand::Impl::SetRotations(TArrayView<const FVector> Rotations)
```

AST · строки 20–31

```
22 Вызывает UnpackedRotations.Empty()
23 Вызывает UnpackedRotations.Reserve(Rotations.Num())
24 Перебор — for (const auto& Vec : Rotations)
26   Вызывает UnpackedRotations.Xs.Add(Vec.X)
27   Вызывает UnpackedRotations.Ys.Add(Vec.Y)
28   Вызывает UnpackedRotations.Zs.Add(Vec.Z)
30 Вызывает Command->setRotations(ViewOf(UnpackedRotations.Xs), ViewOf(UnpackedRotations.Ys), ViewOf(UnpackedRotations.Zs))
```

<a id="sym-55341"></a>

## FDNACalibSetNeutralJointRotationsCommand::Impl::SetRotations

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointRotationsCommand.cpp, строка 33 · function

```
void FDNACalibSetNeutralJointRotationsCommand::Impl::SetRotations(TArrayView<const float> Xs,TArrayView<const float> Ys,TArrayView<const float> Zs)
```

AST · строки 33–37

```
35 Вызывает check(Xs.Num() == Ys.Num() && Ys.Num() == Zs.Num())
36 Вызывает Command->setRotations(ViewOf(Xs), ViewOf(Ys), ViewOf(Zs))
```

<a id="sym-55342"></a>

## FDNACalibSetNeutralJointRotationsCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointRotationsCommand.cpp, строка 39 · function

```
void FDNACalibSetNeutralJointRotationsCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 39–42

```
41 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55343"></a>

## FDNACalibSetNeutralJointRotationsCommand::FDNACalibSetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointRotationsCommand.cpp, строка 49 · function

```
FDNACalibSetNeutralJointRotationsCommand::FDNACalibSetNeutralJointRotationsCommand()
```

AST · строки 49–52

```
49 Инициализирует — : ImplPtr{new Impl{}}
51 Пустое тело функции.
```

<a id="sym-55344"></a>

## FDNACalibSetNeutralJointRotationsCommand::FDNACalibSetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointRotationsCommand.cpp, строка 54 · function

```
FDNACalibSetNeutralJointRotationsCommand::FDNACalibSetNeutralJointRotationsCommand(TArrayView<const FVector> Rotations)
```

AST · строки 54–58

```
54 Инициализирует — : ImplPtr{new Impl{}}
57 Вызывает ImplPtr->SetRotations(Rotations)
```

<a id="sym-55345"></a>

## FDNACalibSetNeutralJointRotationsCommand::FDNACalibSetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointRotationsCommand.cpp, строка 60 · function

```
FDNACalibSetNeutralJointRotationsCommand::FDNACalibSetNeutralJointRotationsCommand(TArrayView<const float> Xs,TArrayView<const float> Ys,TArrayView<const float> Zs)
```

AST · строки 60–64

```
60 Инициализирует — : ImplPtr{new Impl{}}
63 Вызывает ImplPtr->SetRotations(Xs, Ys, Zs)
```

<a id="sym-55346"></a>

## FDNACalibSetNeutralJointRotationsCommand::~FDNACalibSetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointRotationsCommand.cpp, строка 66 · prototype

```
FDNACalibSetNeutralJointRotationsCommand::~FDNACalibSetNeutralJointRotationsCommand()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55347"></a>

## FDNACalibSetNeutralJointRotationsCommand::FDNACalibSetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointRotationsCommand.cpp, строка 67 · prototype

```
FDNACalibSetNeutralJointRotationsCommand::FDNACalibSetNeutralJointRotationsCommand(FDNACalibSetNeutralJointRotationsCommand &&)
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55348"></a>

## FDNACalibSetNeutralJointRotationsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointRotationsCommand.cpp, строка 68 · prototype

```
FDNACalibSetNeutralJointRotationsCommand & FDNACalibSetNeutralJointRotationsCommand::operator =(FDNACalibSetNeutralJointRotationsCommand &&)
```

Явное объявление · строки 68–68

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55349"></a>

## FDNACalibSetNeutralJointRotationsCommand::SetRotations

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointRotationsCommand.cpp, строка 70 · function

```
void FDNACalibSetNeutralJointRotationsCommand::SetRotations(TArrayView<const FVector> Rotations)
```

Передаёт управление ImplPtr->SetRotations с аргументами Rotations. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает ImplPtr->SetRotations(Rotations)
```

<a id="sym-55350"></a>

## FDNACalibSetNeutralJointRotationsCommand::SetRotations

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointRotationsCommand.cpp, строка 75 · function

```
void FDNACalibSetNeutralJointRotationsCommand::SetRotations(TArrayView<const float> Xs,TArrayView<const float> Ys,TArrayView<const float> Zs)
```

Передаёт управление ImplPtr->SetRotations с аргументами Xs, Ys, Zs. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает ImplPtr->SetRotations(Xs, Ys, Zs)
```

<a id="sym-55351"></a>

## FDNACalibSetNeutralJointRotationsCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointRotationsCommand.cpp, строка 80 · function

```
void FDNACalibSetNeutralJointRotationsCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55352"></a>

## FDNACalibSetNeutralJointTranslationsCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointTranslationsCommand.cpp, строка 16 · function

```
FDNACalibSetNeutralJointTranslationsCommand::Impl::Impl()
```

AST · строки 16–18

```
16 Инициализирует — : Command{new dnac::SetNeutralJointTranslationsCommand{FMemoryResource::Instance()}}
17 Пустое тело функции.
```

<a id="sym-55353"></a>

## FDNACalibSetNeutralJointTranslationsCommand::Impl::SetTranslations

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointTranslationsCommand.cpp, строка 20 · function

```
void FDNACalibSetNeutralJointTranslationsCommand::Impl::SetTranslations(TArrayView<const FVector> Translations)
```

AST · строки 20–31

```
22 Вызывает UnpackedTranslations.Empty()
23 Вызывает UnpackedTranslations.Reserve(Translations.Num())
24 Перебор — for (const auto& Vec : Translations)
26   Вызывает UnpackedTranslations.Xs.Add(Vec.X)
27   Вызывает UnpackedTranslations.Ys.Add(Vec.Y)
28   Вызывает UnpackedTranslations.Zs.Add(Vec.Z)
30 Вызывает Command->setTranslations(ViewOf(UnpackedTranslations.Xs), ViewOf(UnpackedTranslations.Ys), ViewOf(UnpackedTranslations.Zs))
```

<a id="sym-55354"></a>

## FDNACalibSetNeutralJointTranslationsCommand::Impl::SetTranslations

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointTranslationsCommand.cpp, строка 33 · function

```
void FDNACalibSetNeutralJointTranslationsCommand::Impl::SetTranslations(TArrayView<const float> Xs,TArrayView<const float> Ys,TArrayView<const float> Zs)
```

AST · строки 33–37

```
35 Вызывает check(Xs.Num() == Ys.Num() && Ys.Num() == Zs.Num())
36 Вызывает Command->setTranslations(ViewOf(Xs), ViewOf(Ys), ViewOf(Zs))
```

<a id="sym-55355"></a>

## FDNACalibSetNeutralJointTranslationsCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointTranslationsCommand.cpp, строка 39 · function

```
void FDNACalibSetNeutralJointTranslationsCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 39–42

```
41 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55356"></a>

## FDNACalibSetNeutralJointTranslationsCommand::FDNACalibSetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointTranslationsCommand.cpp, строка 49 · function

```
FDNACalibSetNeutralJointTranslationsCommand::FDNACalibSetNeutralJointTranslationsCommand()
```

AST · строки 49–52

```
49 Инициализирует — : ImplPtr{new Impl{}}
51 Пустое тело функции.
```

<a id="sym-55357"></a>

## FDNACalibSetNeutralJointTranslationsCommand::FDNACalibSetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointTranslationsCommand.cpp, строка 54 · function

```
FDNACalibSetNeutralJointTranslationsCommand::FDNACalibSetNeutralJointTranslationsCommand(TArrayView<const FVector> Translations)
```

AST · строки 54–58

```
54 Инициализирует — : ImplPtr{new Impl{}}
57 Вызывает ImplPtr->SetTranslations(Translations)
```

<a id="sym-55358"></a>

## FDNACalibSetNeutralJointTranslationsCommand::FDNACalibSetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointTranslationsCommand.cpp, строка 60 · function

```
FDNACalibSetNeutralJointTranslationsCommand::FDNACalibSetNeutralJointTranslationsCommand(TArrayView<const float> Xs,TArrayView<const float> Ys,TArrayView<const float> Zs)
```

AST · строки 60–64

```
60 Инициализирует — : ImplPtr{new Impl{}}
63 Вызывает ImplPtr->SetTranslations(Xs, Ys, Zs)
```

<a id="sym-55359"></a>

## FDNACalibSetNeutralJointTranslationsCommand::~FDNACalibSetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointTranslationsCommand.cpp, строка 66 · prototype

```
FDNACalibSetNeutralJointTranslationsCommand::~FDNACalibSetNeutralJointTranslationsCommand()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55360"></a>

## FDNACalibSetNeutralJointTranslationsCommand::FDNACalibSetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointTranslationsCommand.cpp, строка 67 · prototype

```
FDNACalibSetNeutralJointTranslationsCommand::FDNACalibSetNeutralJointTranslationsCommand(FDNACalibSetNeutralJointTranslationsCommand &&)
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55361"></a>

## FDNACalibSetNeutralJointTranslationsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointTranslationsCommand.cpp, строка 68 · prototype

```
FDNACalibSetNeutralJointTranslationsCommand & FDNACalibSetNeutralJointTranslationsCommand::operator =(FDNACalibSetNeutralJointTranslationsCommand &&)
```

Явное объявление · строки 68–68

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55362"></a>

## FDNACalibSetNeutralJointTranslationsCommand::SetTranslations

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointTranslationsCommand.cpp, строка 70 · function

```
void FDNACalibSetNeutralJointTranslationsCommand::SetTranslations(TArrayView<const FVector> Translations)
```

Передаёт управление ImplPtr->SetTranslations с аргументами Translations. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает ImplPtr->SetTranslations(Translations)
```

<a id="sym-55363"></a>

## FDNACalibSetNeutralJointTranslationsCommand::SetTranslations

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointTranslationsCommand.cpp, строка 75 · function

```
void FDNACalibSetNeutralJointTranslationsCommand::SetTranslations(TArrayView<const float> Xs,TArrayView<const float> Ys,TArrayView<const float> Zs)
```

Передаёт управление ImplPtr->SetTranslations с аргументами Xs, Ys, Zs. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает ImplPtr->SetTranslations(Xs, Ys, Zs)
```

<a id="sym-55364"></a>

## FDNACalibSetNeutralJointTranslationsCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetNeutralJointTranslationsCommand.cpp, строка 80 · function

```
void FDNACalibSetNeutralJointTranslationsCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55365"></a>

## FDNACalibSetSkinWeightsCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetSkinWeightsCommand.cpp, строка 16 · function

```
FDNACalibSetSkinWeightsCommand::Impl::Impl()
```

AST · строки 16–18

```
16 Инициализирует — : Command{new dnac::SetSkinWeightsCommand{FMemoryResource::Instance()}}
17 Пустое тело функции.
```

<a id="sym-55366"></a>

## FDNACalibSetSkinWeightsCommand::Impl::SetMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetSkinWeightsCommand.cpp, строка 20 · function

```
void FDNACalibSetSkinWeightsCommand::Impl::SetMeshIndex(uint16 MeshIndex)
```

Передаёт управление Command->setMeshIndex с аргументами MeshIndex. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Command->setMeshIndex(MeshIndex)
```

<a id="sym-55367"></a>

## FDNACalibSetSkinWeightsCommand::Impl::SetVertexIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetSkinWeightsCommand.cpp, строка 25 · function

```
void FDNACalibSetSkinWeightsCommand::Impl::SetVertexIndex(uint32 VertexIndex)
```

Передаёт управление Command->setVertexIndex с аргументами VertexIndex. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Command->setVertexIndex(VertexIndex)
```

<a id="sym-55368"></a>

## FDNACalibSetSkinWeightsCommand::Impl::SetWeights

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetSkinWeightsCommand.cpp, строка 30 · function

```
void FDNACalibSetSkinWeightsCommand::Impl::SetWeights(TArrayView<const float> Weights)
```

AST · строки 30–33

```
32 Вызывает Command->setWeights(ViewOf(Weights))
```

<a id="sym-55369"></a>

## FDNACalibSetSkinWeightsCommand::Impl::SetJointIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetSkinWeightsCommand.cpp, строка 35 · function

```
void FDNACalibSetSkinWeightsCommand::Impl::SetJointIndices(TArrayView<const uint16> JointIndices)
```

AST · строки 35–38

```
37 Вызывает Command->setJointIndices(ViewOf(JointIndices))
```

<a id="sym-55370"></a>

## FDNACalibSetSkinWeightsCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetSkinWeightsCommand.cpp, строка 40 · function

```
void FDNACalibSetSkinWeightsCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 40–43

```
42 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55371"></a>

## FDNACalibSetSkinWeightsCommand::FDNACalibSetSkinWeightsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetSkinWeightsCommand.cpp, строка 49 · function

```
FDNACalibSetSkinWeightsCommand::FDNACalibSetSkinWeightsCommand()
```

AST · строки 49–52

```
49 Инициализирует — : ImplPtr{new Impl{}}
51 Пустое тело функции.
```

<a id="sym-55372"></a>

## FDNACalibSetSkinWeightsCommand::FDNACalibSetSkinWeightsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetSkinWeightsCommand.cpp, строка 54 · function

```
FDNACalibSetSkinWeightsCommand::FDNACalibSetSkinWeightsCommand(uint16 MeshIndex,uint32 VertexIndex,TArrayView<const float> Weights,TArrayView<const uint16> JointIndices)
```

AST · строки 54–61

```
54 Инициализирует — : ImplPtr{new Impl{}}
57 Вызывает ImplPtr->SetMeshIndex(MeshIndex)
58 Вызывает ImplPtr->SetVertexIndex(VertexIndex)
59 Вызывает ImplPtr->SetWeights(Weights)
60 Вызывает ImplPtr->SetJointIndices(JointIndices)
```

<a id="sym-55373"></a>

## FDNACalibSetSkinWeightsCommand::~FDNACalibSetSkinWeightsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetSkinWeightsCommand.cpp, строка 63 · prototype

```
FDNACalibSetSkinWeightsCommand::~FDNACalibSetSkinWeightsCommand()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55374"></a>

## FDNACalibSetSkinWeightsCommand::FDNACalibSetSkinWeightsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetSkinWeightsCommand.cpp, строка 64 · prototype

```
FDNACalibSetSkinWeightsCommand::FDNACalibSetSkinWeightsCommand(FDNACalibSetSkinWeightsCommand &&)
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55375"></a>

## FDNACalibSetSkinWeightsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetSkinWeightsCommand.cpp, строка 65 · prototype

```
FDNACalibSetSkinWeightsCommand & FDNACalibSetSkinWeightsCommand::operator =(FDNACalibSetSkinWeightsCommand &&)
```

Явное объявление · строки 65–65

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55376"></a>

## FDNACalibSetSkinWeightsCommand::SetMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetSkinWeightsCommand.cpp, строка 67 · function

```
void FDNACalibSetSkinWeightsCommand::SetMeshIndex(uint16 MeshIndex)
```

Передаёт управление ImplPtr->SetMeshIndex с аргументами MeshIndex. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает ImplPtr->SetMeshIndex(MeshIndex)
```

<a id="sym-55377"></a>

## FDNACalibSetSkinWeightsCommand::SetVertexIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetSkinWeightsCommand.cpp, строка 72 · function

```
void FDNACalibSetSkinWeightsCommand::SetVertexIndex(uint32 VertexIndex)
```

Передаёт управление ImplPtr->SetVertexIndex с аргументами VertexIndex. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает ImplPtr->SetVertexIndex(VertexIndex)
```

<a id="sym-55378"></a>

## FDNACalibSetSkinWeightsCommand::SetWeights

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetSkinWeightsCommand.cpp, строка 77 · function

```
void FDNACalibSetSkinWeightsCommand::SetWeights(TArrayView<const float> Weights)
```

Передаёт управление ImplPtr->SetWeights с аргументами Weights. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает ImplPtr->SetWeights(Weights)
```

<a id="sym-55379"></a>

## FDNACalibSetSkinWeightsCommand::SetJointIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetSkinWeightsCommand.cpp, строка 82 · function

```
void FDNACalibSetSkinWeightsCommand::SetJointIndices(TArrayView<const uint16> JointIndices)
```

Передаёт управление ImplPtr->SetJointIndices с аргументами JointIndices. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает ImplPtr->SetJointIndices(JointIndices)
```

<a id="sym-55380"></a>

## FDNACalibSetSkinWeightsCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetSkinWeightsCommand.cpp, строка 87 · function

```
void FDNACalibSetSkinWeightsCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55381"></a>

## FDNACalibSetVertexPositionsCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 16 · function

```
FDNACalibSetVertexPositionsCommand::Impl::Impl()
```

AST · строки 16–18

```
16 Инициализирует — : Command{new dnac::SetVertexPositionsCommand{FMemoryResource::Instance()}}
17 Пустое тело функции.
```

<a id="sym-55382"></a>

## FDNACalibSetVertexPositionsCommand::Impl::SetMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 20 · function

```
void FDNACalibSetVertexPositionsCommand::Impl::SetMeshIndex(uint16 MeshIndex)
```

Передаёт управление Command->setMeshIndex с аргументами MeshIndex. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Command->setMeshIndex(MeshIndex)
```

<a id="sym-55383"></a>

## FDNACalibSetVertexPositionsCommand::Impl::SetPositions

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 25 · function

```
void FDNACalibSetVertexPositionsCommand::Impl::SetPositions(TArrayView<const FVector> Positions)
```

AST · строки 25–29

```
27 Вызывает UnpackedPositions.Assign(Positions)
28 Вызывает Command->setPositions(ViewOf(UnpackedPositions.Xs), ViewOf(UnpackedPositions.Ys), ViewOf(UnpackedPositions.Zs))
```

<a id="sym-55384"></a>

## FDNACalibSetVertexPositionsCommand::Impl::SetPositions

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 31 · function

```
void FDNACalibSetVertexPositionsCommand::Impl::SetPositions(TArrayView<const float> Xs,TArrayView<const float> Ys,TArrayView<const float> Zs)
```

AST · строки 31–34

```
33 Вызывает Command->setPositions(ViewOf(Xs), ViewOf(Ys), ViewOf(Zs))
```

<a id="sym-55385"></a>

## FDNACalibSetVertexPositionsCommand::Impl::SetMasks

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 36 · function

```
void FDNACalibSetVertexPositionsCommand::Impl::SetMasks(TArrayView<const float> Masks)
```

AST · строки 36–39

```
38 Вызывает Command->setMasks(ViewOf(Masks))
```

<a id="sym-55386"></a>

## FDNACalibSetVertexPositionsCommand::Impl::SetOperation

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 41 · function

```
void FDNACalibSetVertexPositionsCommand::Impl::SetOperation(EDNACalibVectorOperation Operation)
```

AST · строки 41–44

```
43 Вызывает Command->setOperation(static_cast<dnac::VectorOperation>(Operation))
```

<a id="sym-55387"></a>

## FDNACalibSetVertexPositionsCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 46 · function

```
void FDNACalibSetVertexPositionsCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 46–49

```
48 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55388"></a>

## FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 56 · function

```
FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand()
```

AST · строки 56–59

```
56 Инициализирует — : ImplPtr{new Impl{}}
58 Пустое тело функции.
```

<a id="sym-55389"></a>

## FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 61 · function

```
FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand(uint16 MeshIndex,TArrayView<const FVector> Positions,EDNACalibVectorOperation Operation)
```

AST · строки 61–67

```
61 Инициализирует — : ImplPtr{new Impl{}}
64 Вызывает ImplPtr->SetMeshIndex(MeshIndex)
65 Вызывает ImplPtr->SetPositions(Positions)
66 Вызывает ImplPtr->SetOperation(Operation)
```

<a id="sym-55390"></a>

## FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 69 · function

```
FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand(uint16 MeshIndex,TArrayView<const float> Xs,TArrayView<const float> Ys,TArrayView<const float> Zs,EDNACalibVectorOperation Operation)
```

AST · строки 69–75

```
69 Инициализирует — : ImplPtr{new Impl{}}
72 Вызывает ImplPtr->SetMeshIndex(MeshIndex)
73 Вызывает ImplPtr->SetPositions(Xs, Ys, Zs)
74 Вызывает ImplPtr->SetOperation(Operation)
```

<a id="sym-55391"></a>

## FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 77 · function

```
FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand(uint16 MeshIndex,TArrayView<const FVector> Positions,TArrayView<const float> Masks,EDNACalibVectorOperation Operation)
```

AST · строки 77–84

```
77 Инициализирует — : ImplPtr{new Impl{}}
80 Вызывает ImplPtr->SetMeshIndex(MeshIndex)
81 Вызывает ImplPtr->SetPositions(Positions)
82 Вызывает ImplPtr->SetMasks(Masks)
83 Вызывает ImplPtr->SetOperation(Operation)
```

<a id="sym-55392"></a>

## FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 86 · function

```
FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand(uint16 MeshIndex,TArrayView<const float> Xs,TArrayView<const float> Ys,TArrayView<const float> Zs,TArrayView<const float> Masks,EDNACalibVectorOperation Operation)
```

AST · строки 86–93

```
86 Инициализирует — : ImplPtr{new Impl{}}
89 Вызывает ImplPtr->SetMeshIndex(MeshIndex)
90 Вызывает ImplPtr->SetPositions(Xs, Ys, Zs)
91 Вызывает ImplPtr->SetMasks(Masks)
92 Вызывает ImplPtr->SetOperation(Operation)
```

<a id="sym-55393"></a>

## FDNACalibSetVertexPositionsCommand::~FDNACalibSetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 95 · prototype

```
FDNACalibSetVertexPositionsCommand::~FDNACalibSetVertexPositionsCommand()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55394"></a>

## FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 96 · prototype

```
FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand(FDNACalibSetVertexPositionsCommand &&)
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55395"></a>

## FDNACalibSetVertexPositionsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 97 · prototype

```
FDNACalibSetVertexPositionsCommand & FDNACalibSetVertexPositionsCommand::operator =(FDNACalibSetVertexPositionsCommand &&)
```

Явное объявление · строки 97–97

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55396"></a>

## FDNACalibSetVertexPositionsCommand::SetMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 99 · function

```
void FDNACalibSetVertexPositionsCommand::SetMeshIndex(uint16 MeshIndex)
```

Передаёт управление ImplPtr->SetMeshIndex с аргументами MeshIndex. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает ImplPtr->SetMeshIndex(MeshIndex)
```

<a id="sym-55397"></a>

## FDNACalibSetVertexPositionsCommand::SetPositions

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 104 · function

```
void FDNACalibSetVertexPositionsCommand::SetPositions(TArrayView<const FVector> Positions)
```

Передаёт управление ImplPtr->SetPositions с аргументами Positions. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает ImplPtr->SetPositions(Positions)
```

<a id="sym-55398"></a>

## FDNACalibSetVertexPositionsCommand::SetPositions

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 109 · function

```
void FDNACalibSetVertexPositionsCommand::SetPositions(TArrayView<const float> Xs,TArrayView<const float> Ys,TArrayView<const float> Zs)
```

Передаёт управление ImplPtr->SetPositions с аргументами Xs, Ys, Zs. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает ImplPtr->SetPositions(Xs, Ys, Zs)
```

<a id="sym-55399"></a>

## FDNACalibSetVertexPositionsCommand::SetMasks

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 114 · function

```
void FDNACalibSetVertexPositionsCommand::SetMasks(TArrayView<const float> Masks)
```

Передаёт управление ImplPtr->SetMasks с аргументами Masks. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает ImplPtr->SetMasks(Masks)
```

<a id="sym-55400"></a>

## FDNACalibSetVertexPositionsCommand::SetOperation

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 119 · function

```
void FDNACalibSetVertexPositionsCommand::SetOperation(EDNACalibVectorOperation Operation)
```

Передаёт управление ImplPtr->SetOperation с аргументами Operation. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает ImplPtr->SetOperation(Operation)
```

<a id="sym-55401"></a>

## FDNACalibSetVertexPositionsCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibSetVertexPositionsCommand.cpp, строка 124 · function

```
void FDNACalibSetVertexPositionsCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55402"></a>

## FDNACalibTranslateCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibTranslateCommand.cpp, строка 16 · function

```
FDNACalibTranslateCommand::Impl::Impl()
```

AST · строки 16–18

```
16 Инициализирует — : Command{new dnac::TranslateCommand{FMemoryResource::Instance()}}
17 Пустое тело функции.
```

<a id="sym-55403"></a>

## FDNACalibTranslateCommand::Impl::SetTranslation

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibTranslateCommand.cpp, строка 20 · function

```
void FDNACalibTranslateCommand::Impl::SetTranslation(FVector Translation)
```

AST · строки 20–23

```
22 Вызывает Command->setTranslation(dnac::Vector3{static_cast<float>(Translation.X), static_cast<float>(Translation.Y), static_cast<float>(Translation.Z)})
```

<a id="sym-55404"></a>

## FDNACalibTranslateCommand::Impl::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibTranslateCommand.cpp, строка 25 · function

```
void FDNACalibTranslateCommand::Impl::Run(FDNACalibDNAReader * Output)
```

AST · строки 25–28

```
27 Вызывает Command->run(static_cast<dnac::DNACalibDNAReader*>(Output->Unwrap()))
```

<a id="sym-55405"></a>

## FDNACalibTranslateCommand::FDNACalibTranslateCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibTranslateCommand.cpp, строка 34 · function

```
FDNACalibTranslateCommand::FDNACalibTranslateCommand()
```

AST · строки 34–37

```
34 Инициализирует — : ImplPtr{new Impl{}}
36 Пустое тело функции.
```

<a id="sym-55406"></a>

## FDNACalibTranslateCommand::FDNACalibTranslateCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibTranslateCommand.cpp, строка 39 · function

```
FDNACalibTranslateCommand::FDNACalibTranslateCommand(FVector Translation)
```

AST · строки 39–43

```
39 Инициализирует — : ImplPtr{new Impl{}}
42 Вызывает ImplPtr->SetTranslation(Translation)
```

<a id="sym-55407"></a>

## FDNACalibTranslateCommand::~FDNACalibTranslateCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibTranslateCommand.cpp, строка 45 · prototype

```
FDNACalibTranslateCommand::~FDNACalibTranslateCommand()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55408"></a>

## FDNACalibTranslateCommand::FDNACalibTranslateCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibTranslateCommand.cpp, строка 46 · prototype

```
FDNACalibTranslateCommand::FDNACalibTranslateCommand(FDNACalibTranslateCommand &&)
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55409"></a>

## FDNACalibTranslateCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibTranslateCommand.cpp, строка 47 · prototype

```
FDNACalibTranslateCommand & FDNACalibTranslateCommand::operator =(FDNACalibTranslateCommand &&)
```

Явное объявление · строки 47–47

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-55410"></a>

## FDNACalibTranslateCommand::SetTranslation

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibTranslateCommand.cpp, строка 49 · function

```
void FDNACalibTranslateCommand::SetTranslation(FVector Translation)
```

Передаёт управление ImplPtr->SetTranslation с аргументами Translation. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает ImplPtr->SetTranslation(Translation)
```

<a id="sym-55411"></a>

## FDNACalibTranslateCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/Commands/DNACalibTranslateCommand.cpp, строка 54 · function

```
void FDNACalibTranslateCommand::Run(FDNACalibDNAReader * Output)
```

Передаёт управление ImplPtr->Run с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает ImplPtr->Run(Output)
```

<a id="sym-55412"></a>

## FDNACalibDNAReader::FDNACalibDNAReader

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 10 · function

```
FDNACalibDNAReader::FDNACalibDNAReader(IDNAReader * Source)
```

AST · строки 10–13

```
10 Инициализирует — : ReaderPtr{new FDNAReader<dnac::DNACalibDNAReader>{dnac::DNACalibDNAReader::create(Source->Unwrap(), FMemoryResource::Instance()), Source->GetConfig()}}
12 Пустое тело функции.
```

<a id="sym-55413"></a>

## FDNACalibDNAReader::Unwrap

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 15 · function

```
dna::Reader * FDNACalibDNAReader::Unwrap() const
```

Возвращает результат ReaderPtr->Unwrap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает ReaderPtr->Unwrap()
```

<a id="sym-55414"></a>

## FDNACalibDNAReader::GetFileFormatGeneration

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 21 · function

```
uint16 FDNACalibDNAReader::GetFileFormatGeneration() const
```

Возвращает результат ReaderPtr->GetFileFormatGeneration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает ReaderPtr->GetFileFormatGeneration()
```

<a id="sym-55415"></a>

## FDNACalibDNAReader::GetFileFormatVersion

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 26 · function

```
uint16 FDNACalibDNAReader::GetFileFormatVersion() const
```

Возвращает результат ReaderPtr->GetFileFormatVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает ReaderPtr->GetFileFormatVersion()
```

<a id="sym-55416"></a>

## FDNACalibDNAReader::GetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 33 · function

```
FString FDNACalibDNAReader::GetName() const
```

Возвращает результат ReaderPtr->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает ReaderPtr->GetName()
```

<a id="sym-55417"></a>

## FDNACalibDNAReader::GetArchetype

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 38 · function

```
EArchetype FDNACalibDNAReader::GetArchetype() const
```

Возвращает результат ReaderPtr->GetArchetype без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает ReaderPtr->GetArchetype()
```

<a id="sym-55418"></a>

## FDNACalibDNAReader::GetGender

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 43 · function

```
EGender FDNACalibDNAReader::GetGender() const
```

Возвращает результат ReaderPtr->GetGender без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает ReaderPtr->GetGender()
```

<a id="sym-55419"></a>

## FDNACalibDNAReader::GetAge

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 48 · function

```
uint16 FDNACalibDNAReader::GetAge() const
```

Возвращает результат ReaderPtr->GetAge без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает ReaderPtr->GetAge()
```

<a id="sym-55420"></a>

## FDNACalibDNAReader::GetMetaDataCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 53 · function

```
uint32 FDNACalibDNAReader::GetMetaDataCount() const
```

Возвращает результат ReaderPtr->GetMetaDataCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает ReaderPtr->GetMetaDataCount()
```

<a id="sym-55421"></a>

## FDNACalibDNAReader::GetMetaDataKey

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 58 · function

```
FString FDNACalibDNAReader::GetMetaDataKey(uint32 Index) const
```

Возвращает результат ReaderPtr->GetMetaDataKey с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает ReaderPtr->GetMetaDataKey(Index)
```

<a id="sym-55422"></a>

## FDNACalibDNAReader::GetMetaDataValue

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 63 · function

```
FString FDNACalibDNAReader::GetMetaDataValue(const FString & Key) const
```

Возвращает результат ReaderPtr->GetMetaDataValue с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает ReaderPtr->GetMetaDataValue(Key)
```

<a id="sym-55423"></a>

## FDNACalibDNAReader::GetTranslationUnit

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 68 · function

```
ETranslationUnit FDNACalibDNAReader::GetTranslationUnit() const
```

Возвращает результат ReaderPtr->GetTranslationUnit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает ReaderPtr->GetTranslationUnit()
```

<a id="sym-55424"></a>

## FDNACalibDNAReader::GetRotationUnit

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 73 · function

```
ERotationUnit FDNACalibDNAReader::GetRotationUnit() const
```

Возвращает результат ReaderPtr->GetRotationUnit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает ReaderPtr->GetRotationUnit()
```

<a id="sym-55425"></a>

## FDNACalibDNAReader::GetCoordinateSystem

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 78 · function

```
FCoordinateSystem FDNACalibDNAReader::GetCoordinateSystem() const
```

Возвращает результат ReaderPtr->GetCoordinateSystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает ReaderPtr->GetCoordinateSystem()
```

<a id="sym-55426"></a>

## FDNACalibDNAReader::GetRotationSequence

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 83 · function

```
ERotationSequence FDNACalibDNAReader::GetRotationSequence() const
```

Возвращает результат ReaderPtr->GetRotationSequence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает ReaderPtr->GetRotationSequence()
```

<a id="sym-55427"></a>

## FDNACalibDNAReader::GetRotationSign

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 88 · function

```
FRotationSign FDNACalibDNAReader::GetRotationSign() const
```

Возвращает результат ReaderPtr->GetRotationSign без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает ReaderPtr->GetRotationSign()
```

<a id="sym-55428"></a>

## FDNACalibDNAReader::GetFaceWindingOrder

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 93 · function

```
EFaceWindingOrder FDNACalibDNAReader::GetFaceWindingOrder() const
```

Возвращает результат ReaderPtr->GetFaceWindingOrder без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает ReaderPtr->GetFaceWindingOrder()
```

<a id="sym-55429"></a>

## FDNACalibDNAReader::GetLODCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 98 · function

```
uint16 FDNACalibDNAReader::GetLODCount() const
```

Возвращает результат ReaderPtr->GetLODCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает ReaderPtr->GetLODCount()
```

<a id="sym-55430"></a>

## FDNACalibDNAReader::GetDBMaxLOD

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 103 · function

```
uint16 FDNACalibDNAReader::GetDBMaxLOD() const
```

Возвращает результат ReaderPtr->GetDBMaxLOD без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает ReaderPtr->GetDBMaxLOD()
```

<a id="sym-55431"></a>

## FDNACalibDNAReader::GetDBComplexity

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 108 · function

```
FString FDNACalibDNAReader::GetDBComplexity() const
```

Возвращает результат ReaderPtr->GetDBComplexity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает ReaderPtr->GetDBComplexity()
```

<a id="sym-55432"></a>

## FDNACalibDNAReader::GetDBName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 113 · function

```
FString FDNACalibDNAReader::GetDBName() const
```

Возвращает результат ReaderPtr->GetDBName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает ReaderPtr->GetDBName()
```

<a id="sym-55433"></a>

## FDNACalibDNAReader::GetGUIControlCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 120 · function

```
uint16 FDNACalibDNAReader::GetGUIControlCount() const
```

Возвращает результат ReaderPtr->GetGUIControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает ReaderPtr->GetGUIControlCount()
```

<a id="sym-55434"></a>

## FDNACalibDNAReader::GetGUIControlName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 125 · function

```
FString FDNACalibDNAReader::GetGUIControlName(uint16 Index) const
```

Возвращает результат ReaderPtr->GetGUIControlName с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает ReaderPtr->GetGUIControlName(Index)
```

<a id="sym-55435"></a>

## FDNACalibDNAReader::GetRawControlCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 130 · function

```
uint16 FDNACalibDNAReader::GetRawControlCount() const
```

Возвращает результат ReaderPtr->GetRawControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает ReaderPtr->GetRawControlCount()
```

<a id="sym-55436"></a>

## FDNACalibDNAReader::GetRawControlName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 135 · function

```
FString FDNACalibDNAReader::GetRawControlName(uint16 Index) const
```

Возвращает результат ReaderPtr->GetRawControlName с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает ReaderPtr->GetRawControlName(Index)
```

<a id="sym-55437"></a>

## FDNACalibDNAReader::GetJointCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 140 · function

```
uint16 FDNACalibDNAReader::GetJointCount() const
```

Возвращает результат ReaderPtr->GetJointCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает ReaderPtr->GetJointCount()
```

<a id="sym-55438"></a>

## FDNACalibDNAReader::GetJointName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 145 · function

```
FString FDNACalibDNAReader::GetJointName(uint16 Index) const
```

Возвращает результат ReaderPtr->GetJointName с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает ReaderPtr->GetJointName(Index)
```

<a id="sym-55439"></a>

## FDNACalibDNAReader::GetJointIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 150 · function

```
uint16 FDNACalibDNAReader::GetJointIndexListCount() const
```

Возвращает результат ReaderPtr->GetJointIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает ReaderPtr->GetJointIndexListCount()
```

<a id="sym-55440"></a>

## FDNACalibDNAReader::GetJointIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 155 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetJointIndicesForLOD(uint16 LOD) const
```

Возвращает результат ReaderPtr->GetJointIndicesForLOD с аргументами LOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает ReaderPtr->GetJointIndicesForLOD(LOD)
```

<a id="sym-55441"></a>

## FDNACalibDNAReader::GetBlendShapeChannelCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 160 · function

```
uint16 FDNACalibDNAReader::GetBlendShapeChannelCount() const
```

Возвращает результат ReaderPtr->GetBlendShapeChannelCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает ReaderPtr->GetBlendShapeChannelCount()
```

<a id="sym-55442"></a>

## FDNACalibDNAReader::GetBlendShapeChannelName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 165 · function

```
FString FDNACalibDNAReader::GetBlendShapeChannelName(uint16 Index) const
```

Возвращает результат ReaderPtr->GetBlendShapeChannelName с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает ReaderPtr->GetBlendShapeChannelName(Index)
```

<a id="sym-55443"></a>

## FDNACalibDNAReader::GetBlendShapeChannelIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 170 · function

```
uint16 FDNACalibDNAReader::GetBlendShapeChannelIndexListCount() const
```

Возвращает результат ReaderPtr->GetBlendShapeChannelIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает ReaderPtr->GetBlendShapeChannelIndexListCount()
```

<a id="sym-55444"></a>

## FDNACalibDNAReader::GetBlendShapeChannelIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 175 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetBlendShapeChannelIndicesForLOD(uint16 LOD) const
```

Возвращает результат ReaderPtr->GetBlendShapeChannelIndicesForLOD с аргументами LOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает ReaderPtr->GetBlendShapeChannelIndicesForLOD(LOD)
```

<a id="sym-55445"></a>

## FDNACalibDNAReader::GetAnimatedMapCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 180 · function

```
uint16 FDNACalibDNAReader::GetAnimatedMapCount() const
```

Возвращает результат ReaderPtr->GetAnimatedMapCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает ReaderPtr->GetAnimatedMapCount()
```

<a id="sym-55446"></a>

## FDNACalibDNAReader::GetAnimatedMapName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 185 · function

```
FString FDNACalibDNAReader::GetAnimatedMapName(uint16 Index) const
```

Возвращает результат ReaderPtr->GetAnimatedMapName с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает ReaderPtr->GetAnimatedMapName(Index)
```

<a id="sym-55447"></a>

## FDNACalibDNAReader::GetAnimatedMapIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 190 · function

```
uint16 FDNACalibDNAReader::GetAnimatedMapIndexListCount() const
```

Возвращает результат ReaderPtr->GetAnimatedMapIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает ReaderPtr->GetAnimatedMapIndexListCount()
```

<a id="sym-55448"></a>

## FDNACalibDNAReader::GetAnimatedMapIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 195 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetAnimatedMapIndicesForLOD(uint16 LOD) const
```

Возвращает результат ReaderPtr->GetAnimatedMapIndicesForLOD с аргументами LOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает ReaderPtr->GetAnimatedMapIndicesForLOD(LOD)
```

<a id="sym-55449"></a>

## FDNACalibDNAReader::GetMeshCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 200 · function

```
uint16 FDNACalibDNAReader::GetMeshCount() const
```

Возвращает результат ReaderPtr->GetMeshCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает ReaderPtr->GetMeshCount()
```

<a id="sym-55450"></a>

## FDNACalibDNAReader::GetMeshName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 205 · function

```
FString FDNACalibDNAReader::GetMeshName(uint16 Index) const
```

Возвращает результат ReaderPtr->GetMeshName с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает ReaderPtr->GetMeshName(Index)
```

<a id="sym-55451"></a>

## FDNACalibDNAReader::GetMeshIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 210 · function

```
uint16 FDNACalibDNAReader::GetMeshIndexListCount() const
```

Возвращает результат ReaderPtr->GetMeshIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает ReaderPtr->GetMeshIndexListCount()
```

<a id="sym-55452"></a>

## FDNACalibDNAReader::GetMeshIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 215 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetMeshIndicesForLOD(uint16 LOD) const
```

Возвращает результат ReaderPtr->GetMeshIndicesForLOD с аргументами LOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает ReaderPtr->GetMeshIndicesForLOD(LOD)
```

<a id="sym-55453"></a>

## FDNACalibDNAReader::GetMeshBlendShapeChannelMappingCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 220 · function

```
uint16 FDNACalibDNAReader::GetMeshBlendShapeChannelMappingCount() const
```

Возвращает результат ReaderPtr->GetMeshBlendShapeChannelMappingCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает ReaderPtr->GetMeshBlendShapeChannelMappingCount()
```

<a id="sym-55454"></a>

## FDNACalibDNAReader::GetMeshBlendShapeChannelMapping

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 225 · function

```
FMeshBlendShapeChannelMapping FDNACalibDNAReader::GetMeshBlendShapeChannelMapping(uint16 Index) const
```

Возвращает результат ReaderPtr->GetMeshBlendShapeChannelMapping с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает ReaderPtr->GetMeshBlendShapeChannelMapping(Index)
```

<a id="sym-55455"></a>

## FDNACalibDNAReader::GetMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 230 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetMeshBlendShapeChannelMappingIndicesForLOD(uint16 LOD) const
```

Возвращает результат ReaderPtr->GetMeshBlendShapeChannelMappingIndicesForLOD с аргументами LOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает ReaderPtr->GetMeshBlendShapeChannelMappingIndicesForLOD(LOD)
```

<a id="sym-55456"></a>

## FDNACalibDNAReader::GetNeutralJointTranslation

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 235 · function

```
FVector FDNACalibDNAReader::GetNeutralJointTranslation(uint16 Index) const
```

Возвращает результат ReaderPtr->GetNeutralJointTranslation с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает ReaderPtr->GetNeutralJointTranslation(Index)
```

<a id="sym-55457"></a>

## FDNACalibDNAReader::GetNeutralJointRotation

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 240 · function

```
FVector FDNACalibDNAReader::GetNeutralJointRotation(uint16 Index) const
```

Возвращает результат ReaderPtr->GetNeutralJointRotation с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает ReaderPtr->GetNeutralJointRotation(Index)
```

<a id="sym-55458"></a>

## FDNACalibDNAReader::GetJointParentIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 245 · function

```
uint16 FDNACalibDNAReader::GetJointParentIndex(uint16 Index) const
```

Возвращает результат ReaderPtr->GetJointParentIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает ReaderPtr->GetJointParentIndex(Index)
```

<a id="sym-55459"></a>

## FDNACalibDNAReader::GetGUIToRawInputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 252 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetGUIToRawInputIndices() const
```

Возвращает результат ReaderPtr->GetGUIToRawInputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает ReaderPtr->GetGUIToRawInputIndices()
```

<a id="sym-55460"></a>

## FDNACalibDNAReader::GetGUIToRawOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 257 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetGUIToRawOutputIndices() const
```

Возвращает результат ReaderPtr->GetGUIToRawOutputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает ReaderPtr->GetGUIToRawOutputIndices()
```

<a id="sym-55461"></a>

## FDNACalibDNAReader::GetGUIToRawFromValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 262 · function

```
TArrayView<const float> FDNACalibDNAReader::GetGUIToRawFromValues() const
```

Возвращает результат ReaderPtr->GetGUIToRawFromValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает ReaderPtr->GetGUIToRawFromValues()
```

<a id="sym-55462"></a>

## FDNACalibDNAReader::GetGUIToRawToValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 267 · function

```
TArrayView<const float> FDNACalibDNAReader::GetGUIToRawToValues() const
```

Возвращает результат ReaderPtr->GetGUIToRawToValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает ReaderPtr->GetGUIToRawToValues()
```

<a id="sym-55463"></a>

## FDNACalibDNAReader::GetGUIToRawSlopeValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 272 · function

```
TArrayView<const float> FDNACalibDNAReader::GetGUIToRawSlopeValues() const
```

Возвращает результат ReaderPtr->GetGUIToRawSlopeValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает ReaderPtr->GetGUIToRawSlopeValues()
```

<a id="sym-55464"></a>

## FDNACalibDNAReader::GetGUIToRawCutValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 277 · function

```
TArrayView<const float> FDNACalibDNAReader::GetGUIToRawCutValues() const
```

Возвращает результат ReaderPtr->GetGUIToRawCutValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает ReaderPtr->GetGUIToRawCutValues()
```

<a id="sym-55465"></a>

## FDNACalibDNAReader::GetPSDCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 282 · function

```
uint16 FDNACalibDNAReader::GetPSDCount() const
```

Возвращает результат ReaderPtr->GetPSDCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает ReaderPtr->GetPSDCount()
```

<a id="sym-55466"></a>

## FDNACalibDNAReader::GetPSDRowIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 287 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetPSDRowIndices() const
```

Возвращает результат ReaderPtr->GetPSDRowIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает ReaderPtr->GetPSDRowIndices()
```

<a id="sym-55467"></a>

## FDNACalibDNAReader::GetPSDColumnIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 292 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetPSDColumnIndices() const
```

Возвращает результат ReaderPtr->GetPSDColumnIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает ReaderPtr->GetPSDColumnIndices()
```

<a id="sym-55468"></a>

## FDNACalibDNAReader::GetPSDValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 297 · function

```
TArrayView<const float> FDNACalibDNAReader::GetPSDValues() const
```

Возвращает результат ReaderPtr->GetPSDValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает ReaderPtr->GetPSDValues()
```

<a id="sym-55469"></a>

## FDNACalibDNAReader::GetJointRowCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 302 · function

```
uint16 FDNACalibDNAReader::GetJointRowCount() const
```

Возвращает результат ReaderPtr->GetJointRowCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает ReaderPtr->GetJointRowCount()
```

<a id="sym-55470"></a>

## FDNACalibDNAReader::GetJointColumnCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 307 · function

```
uint16 FDNACalibDNAReader::GetJointColumnCount() const
```

Возвращает результат ReaderPtr->GetJointColumnCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает ReaderPtr->GetJointColumnCount()
```

<a id="sym-55471"></a>

## FDNACalibDNAReader::GetJointGroupJointIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 312 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetJointGroupJointIndices(uint16 JointGroupIndex) const
```

Возвращает результат ReaderPtr->GetJointGroupJointIndices с аргументами JointGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает ReaderPtr->GetJointGroupJointIndices(JointGroupIndex)
```

<a id="sym-55472"></a>

## FDNACalibDNAReader::GetJointVariableAttributeIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 317 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetJointVariableAttributeIndices(uint16 LOD) const
```

Возвращает результат ReaderPtr->GetJointVariableAttributeIndices с аргументами LOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает ReaderPtr->GetJointVariableAttributeIndices(LOD)
```

<a id="sym-55473"></a>

## FDNACalibDNAReader::GetJointGroupCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 322 · function

```
uint16 FDNACalibDNAReader::GetJointGroupCount() const
```

Возвращает результат ReaderPtr->GetJointGroupCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–325

```
324 Возвращает ReaderPtr->GetJointGroupCount()
```

<a id="sym-55474"></a>

## FDNACalibDNAReader::GetJointGroupLODs

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 327 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetJointGroupLODs(uint16 JointGroupIndex) const
```

Возвращает результат ReaderPtr->GetJointGroupLODs с аргументами JointGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает ReaderPtr->GetJointGroupLODs(JointGroupIndex)
```

<a id="sym-55475"></a>

## FDNACalibDNAReader::GetJointGroupInputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 332 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetJointGroupInputIndices(uint16 JointGroupIndex) const
```

Возвращает результат ReaderPtr->GetJointGroupInputIndices с аргументами JointGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает ReaderPtr->GetJointGroupInputIndices(JointGroupIndex)
```

<a id="sym-55476"></a>

## FDNACalibDNAReader::GetJointGroupOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 337 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetJointGroupOutputIndices(uint16 JointGroupIndex) const
```

Возвращает результат ReaderPtr->GetJointGroupOutputIndices с аргументами JointGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает ReaderPtr->GetJointGroupOutputIndices(JointGroupIndex)
```

<a id="sym-55477"></a>

## FDNACalibDNAReader::GetJointGroupValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 342 · function

```
TArrayView<const float> FDNACalibDNAReader::GetJointGroupValues(uint16 JointGroupIndex) const
```

Возвращает результат ReaderPtr->GetJointGroupValues с аргументами JointGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает ReaderPtr->GetJointGroupValues(JointGroupIndex)
```

<a id="sym-55478"></a>

## FDNACalibDNAReader::GetBlendShapeChannelLODs

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 347 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetBlendShapeChannelLODs() const
```

Возвращает результат ReaderPtr->GetBlendShapeChannelLODs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает ReaderPtr->GetBlendShapeChannelLODs()
```

<a id="sym-55479"></a>

## FDNACalibDNAReader::GetBlendShapeChannelInputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 352 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetBlendShapeChannelInputIndices() const
```

Возвращает результат ReaderPtr->GetBlendShapeChannelInputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает ReaderPtr->GetBlendShapeChannelInputIndices()
```

<a id="sym-55480"></a>

## FDNACalibDNAReader::GetBlendShapeChannelOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 357 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetBlendShapeChannelOutputIndices() const
```

Возвращает результат ReaderPtr->GetBlendShapeChannelOutputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает ReaderPtr->GetBlendShapeChannelOutputIndices()
```

<a id="sym-55481"></a>

## FDNACalibDNAReader::GetAnimatedMapLODs

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 362 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetAnimatedMapLODs() const
```

Возвращает результат ReaderPtr->GetAnimatedMapLODs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–365

```
364 Возвращает ReaderPtr->GetAnimatedMapLODs()
```

<a id="sym-55482"></a>

## FDNACalibDNAReader::GetAnimatedMapInputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 367 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetAnimatedMapInputIndices() const
```

Возвращает результат ReaderPtr->GetAnimatedMapInputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–370

```
369 Возвращает ReaderPtr->GetAnimatedMapInputIndices()
```

<a id="sym-55483"></a>

## FDNACalibDNAReader::GetAnimatedMapOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 372 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetAnimatedMapOutputIndices() const
```

Возвращает результат ReaderPtr->GetAnimatedMapOutputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–375

```
374 Возвращает ReaderPtr->GetAnimatedMapOutputIndices()
```

<a id="sym-55484"></a>

## FDNACalibDNAReader::GetAnimatedMapFromValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 377 · function

```
TArrayView<const float> FDNACalibDNAReader::GetAnimatedMapFromValues() const
```

Возвращает результат ReaderPtr->GetAnimatedMapFromValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает ReaderPtr->GetAnimatedMapFromValues()
```

<a id="sym-55485"></a>

## FDNACalibDNAReader::GetAnimatedMapToValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 382 · function

```
TArrayView<const float> FDNACalibDNAReader::GetAnimatedMapToValues() const
```

Возвращает результат ReaderPtr->GetAnimatedMapToValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает ReaderPtr->GetAnimatedMapToValues()
```

<a id="sym-55486"></a>

## FDNACalibDNAReader::GetAnimatedMapSlopeValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 387 · function

```
TArrayView<const float> FDNACalibDNAReader::GetAnimatedMapSlopeValues() const
```

Возвращает результат ReaderPtr->GetAnimatedMapSlopeValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–390

```
389 Возвращает ReaderPtr->GetAnimatedMapSlopeValues()
```

<a id="sym-55487"></a>

## FDNACalibDNAReader::GetAnimatedMapCutValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 392 · function

```
TArrayView<const float> FDNACalibDNAReader::GetAnimatedMapCutValues() const
```

Возвращает результат ReaderPtr->GetAnimatedMapCutValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает ReaderPtr->GetAnimatedMapCutValues()
```

<a id="sym-55488"></a>

## FDNACalibDNAReader::GetVertexPositionCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 398 · function

```
uint32 FDNACalibDNAReader::GetVertexPositionCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->GetVertexPositionCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает ReaderPtr->GetVertexPositionCount(MeshIndex)
```

<a id="sym-55489"></a>

## FDNACalibDNAReader::GetVertexPosition

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 403 · function

```
FVector FDNACalibDNAReader::GetVertexPosition(uint16 MeshIndex,uint32 PositionIndex) const
```

Возвращает результат ReaderPtr->GetVertexPosition с аргументами MeshIndex, PositionIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает ReaderPtr->GetVertexPosition(MeshIndex, PositionIndex)
```

<a id="sym-55490"></a>

## FDNACalibDNAReader::GetVertexPositionXs

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 408 · function

```
TArrayView<const float> FDNACalibDNAReader::GetVertexPositionXs(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->GetVertexPositionXs с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–411

```
410 Возвращает ReaderPtr->GetVertexPositionXs(MeshIndex)
```

<a id="sym-55491"></a>

## FDNACalibDNAReader::GetVertexPositionYs

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 413 · function

```
TArrayView<const float> FDNACalibDNAReader::GetVertexPositionYs(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->GetVertexPositionYs с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает ReaderPtr->GetVertexPositionYs(MeshIndex)
```

<a id="sym-55492"></a>

## FDNACalibDNAReader::GetVertexPositionZs

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 418 · function

```
TArrayView<const float> FDNACalibDNAReader::GetVertexPositionZs(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->GetVertexPositionZs с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–421

```
420 Возвращает ReaderPtr->GetVertexPositionZs(MeshIndex)
```

<a id="sym-55493"></a>

## FDNACalibDNAReader::GetVertexTextureCoordinateCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 423 · function

```
uint32 FDNACalibDNAReader::GetVertexTextureCoordinateCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->GetVertexTextureCoordinateCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–426

```
425 Возвращает ReaderPtr->GetVertexTextureCoordinateCount(MeshIndex)
```

<a id="sym-55494"></a>

## FDNACalibDNAReader::GetVertexTextureCoordinate

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 428 · function

```
FTextureCoordinate FDNACalibDNAReader::GetVertexTextureCoordinate(uint16 MeshIndex,uint32 TextureCoordinateIndex) const
```

Возвращает результат ReaderPtr->GetVertexTextureCoordinate с аргументами MeshIndex, TextureCoordinateIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–431

```
430 Возвращает ReaderPtr->GetVertexTextureCoordinate(MeshIndex, TextureCoordinateIndex)
```

<a id="sym-55495"></a>

## FDNACalibDNAReader::GetVertexNormalCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 433 · function

```
uint32 FDNACalibDNAReader::GetVertexNormalCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->GetVertexNormalCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает ReaderPtr->GetVertexNormalCount(MeshIndex)
```

<a id="sym-55496"></a>

## FDNACalibDNAReader::GetVertexNormal

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 438 · function

```
FVector FDNACalibDNAReader::GetVertexNormal(uint16 MeshIndex,uint32 NormalIndex) const
```

Возвращает результат ReaderPtr->GetVertexNormal с аргументами MeshIndex, NormalIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–441

```
440 Возвращает ReaderPtr->GetVertexNormal(MeshIndex, NormalIndex)
```

<a id="sym-55497"></a>

## FDNACalibDNAReader::GetVertexLayoutCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 443 · function

```
uint32 FDNACalibDNAReader::GetVertexLayoutCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->GetVertexLayoutCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–446

```
445 Возвращает ReaderPtr->GetVertexLayoutCount(MeshIndex)
```

<a id="sym-55498"></a>

## FDNACalibDNAReader::GetVertexLayout

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 448 · function

```
FVertexLayout FDNACalibDNAReader::GetVertexLayout(uint16 MeshIndex,uint32 VertexIndex) const
```

Возвращает результат ReaderPtr->GetVertexLayout с аргументами MeshIndex, VertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–451

```
450 Возвращает ReaderPtr->GetVertexLayout(MeshIndex, VertexIndex)
```

<a id="sym-55499"></a>

## FDNACalibDNAReader::GetFaceCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 453 · function

```
uint32 FDNACalibDNAReader::GetFaceCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->GetFaceCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает ReaderPtr->GetFaceCount(MeshIndex)
```

<a id="sym-55500"></a>

## FDNACalibDNAReader::GetFaceVertexLayoutIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 458 · function

```
TArrayView<const uint32> FDNACalibDNAReader::GetFaceVertexLayoutIndices(uint16 MeshIndex,uint32 FaceIndex) const
```

Возвращает результат ReaderPtr->GetFaceVertexLayoutIndices с аргументами MeshIndex, FaceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–461

```
460 Возвращает ReaderPtr->GetFaceVertexLayoutIndices(MeshIndex, FaceIndex)
```

<a id="sym-55501"></a>

## FDNACalibDNAReader::GetMaximumInfluencePerVertex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 463 · function

```
uint16 FDNACalibDNAReader::GetMaximumInfluencePerVertex(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->GetMaximumInfluencePerVertex с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–466

```
465 Возвращает ReaderPtr->GetMaximumInfluencePerVertex(MeshIndex)
```

<a id="sym-55502"></a>

## FDNACalibDNAReader::GetSkinWeightsCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 468 · function

```
uint32 FDNACalibDNAReader::GetSkinWeightsCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->GetSkinWeightsCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–471

```
470 Возвращает ReaderPtr->GetSkinWeightsCount(MeshIndex)
```

<a id="sym-55503"></a>

## FDNACalibDNAReader::GetSkinWeightsValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 473 · function

```
TArrayView<const float> FDNACalibDNAReader::GetSkinWeightsValues(uint16 MeshIndex,uint32 VertexIndex) const
```

Возвращает результат ReaderPtr->GetSkinWeightsValues с аргументами MeshIndex, VertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–476

```
475 Возвращает ReaderPtr->GetSkinWeightsValues(MeshIndex, VertexIndex)
```

<a id="sym-55504"></a>

## FDNACalibDNAReader::GetSkinWeightsJointIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 478 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetSkinWeightsJointIndices(uint16 MeshIndex,uint32 VertexIndex) const
```

Возвращает результат ReaderPtr->GetSkinWeightsJointIndices с аргументами MeshIndex, VertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–481

```
480 Возвращает ReaderPtr->GetSkinWeightsJointIndices(MeshIndex, VertexIndex)
```

<a id="sym-55505"></a>

## FDNACalibDNAReader::GetBlendShapeTargetCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 483 · function

```
uint16 FDNACalibDNAReader::GetBlendShapeTargetCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->GetBlendShapeTargetCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–486

```
485 Возвращает ReaderPtr->GetBlendShapeTargetCount(MeshIndex)
```

<a id="sym-55506"></a>

## FDNACalibDNAReader::GetBlendShapeChannelIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 488 · function

```
uint16 FDNACalibDNAReader::GetBlendShapeChannelIndex(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

Возвращает результат ReaderPtr->GetBlendShapeChannelIndex с аргументами MeshIndex, BlendShapeTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 488–491

```
490 Возвращает ReaderPtr->GetBlendShapeChannelIndex(MeshIndex, BlendShapeTargetIndex)
```

<a id="sym-55507"></a>

## FDNACalibDNAReader::GetBlendShapeTargetDeltaCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 493 · function

```
uint32 FDNACalibDNAReader::GetBlendShapeTargetDeltaCount(uint16 MeshIndex,uint16 BlendShapeIndex) const
```

Возвращает результат ReaderPtr->GetBlendShapeTargetDeltaCount с аргументами MeshIndex, BlendShapeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–496

```
495 Возвращает ReaderPtr->GetBlendShapeTargetDeltaCount(MeshIndex, BlendShapeIndex)
```

<a id="sym-55508"></a>

## FDNACalibDNAReader::GetBlendShapeTargetDelta

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 498 · function

```
FVector FDNACalibDNAReader::GetBlendShapeTargetDelta(uint16 MeshIndex,uint16 BlendShapeIndex,uint32 DeltaIndex) const
```

Возвращает результат ReaderPtr->GetBlendShapeTargetDelta с аргументами MeshIndex, BlendShapeIndex, DeltaIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–501

```
500 Возвращает ReaderPtr->GetBlendShapeTargetDelta(MeshIndex, BlendShapeIndex, DeltaIndex)
```

<a id="sym-55509"></a>

## FDNACalibDNAReader::GetBlendShapeTargetDeltaXs

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 503 · function

```
TArrayView<const float> FDNACalibDNAReader::GetBlendShapeTargetDeltaXs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

Возвращает результат ReaderPtr->GetBlendShapeTargetDeltaXs с аргументами MeshIndex, BlendShapeTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–506

```
505 Возвращает ReaderPtr->GetBlendShapeTargetDeltaXs(MeshIndex, BlendShapeTargetIndex)
```

<a id="sym-55510"></a>

## FDNACalibDNAReader::GetBlendShapeTargetDeltaYs

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 508 · function

```
TArrayView<const float> FDNACalibDNAReader::GetBlendShapeTargetDeltaYs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

Возвращает результат ReaderPtr->GetBlendShapeTargetDeltaYs с аргументами MeshIndex, BlendShapeTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–511

```
510 Возвращает ReaderPtr->GetBlendShapeTargetDeltaYs(MeshIndex, BlendShapeTargetIndex)
```

<a id="sym-55511"></a>

## FDNACalibDNAReader::GetBlendShapeTargetDeltaZs

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 513 · function

```
TArrayView<const float> FDNACalibDNAReader::GetBlendShapeTargetDeltaZs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

Возвращает результат ReaderPtr->GetBlendShapeTargetDeltaZs с аргументами MeshIndex, BlendShapeTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–516

```
515 Возвращает ReaderPtr->GetBlendShapeTargetDeltaZs(MeshIndex, BlendShapeTargetIndex)
```

<a id="sym-55512"></a>

## FDNACalibDNAReader::GetBlendShapeTargetVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 518 · function

```
TArrayView<const uint32> FDNACalibDNAReader::GetBlendShapeTargetVertexIndices(uint16 MeshIndex,uint16 BlendShapeIndex) const
```

Возвращает результат ReaderPtr->GetBlendShapeTargetVertexIndices с аргументами MeshIndex, BlendShapeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–521

```
520 Возвращает ReaderPtr->GetBlendShapeTargetVertexIndices(MeshIndex, BlendShapeIndex)
```

<a id="sym-55513"></a>

## FDNACalibDNAReader::GetMLControlCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 524 · function

```
uint16 FDNACalibDNAReader::GetMLControlCount() const
```

Возвращает результат ReaderPtr->GetMLControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–527

```
526 Возвращает ReaderPtr->GetMLControlCount()
```

<a id="sym-55514"></a>

## FDNACalibDNAReader::GetMLControlName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 529 · function

```
FString FDNACalibDNAReader::GetMLControlName(uint16 Index) const
```

Возвращает результат ReaderPtr->GetMLControlName с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–532

```
531 Возвращает ReaderPtr->GetMLControlName(Index)
```

<a id="sym-55515"></a>

## FDNACalibDNAReader::GetNeuralNetworkCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 534 · function

```
uint16 FDNACalibDNAReader::GetNeuralNetworkCount() const
```

Возвращает результат ReaderPtr->GetNeuralNetworkCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–537

```
536 Возвращает ReaderPtr->GetNeuralNetworkCount()
```

<a id="sym-55516"></a>

## FDNACalibDNAReader::GetNeuralNetworkIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 539 · function

```
uint16 FDNACalibDNAReader::GetNeuralNetworkIndexListCount() const
```

Возвращает результат ReaderPtr->GetNeuralNetworkIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–542

```
541 Возвращает ReaderPtr->GetNeuralNetworkIndexListCount()
```

<a id="sym-55517"></a>

## FDNACalibDNAReader::GetNeuralNetworkIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 544 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetNeuralNetworkIndicesForLOD(uint16 LOD) const
```

Возвращает результат ReaderPtr->GetNeuralNetworkIndicesForLOD с аргументами LOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–547

```
546 Возвращает ReaderPtr->GetNeuralNetworkIndicesForLOD(LOD)
```

<a id="sym-55518"></a>

## FDNACalibDNAReader::GetMeshRegionCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 549 · function

```
uint16 FDNACalibDNAReader::GetMeshRegionCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->GetMeshRegionCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–552

```
551 Возвращает ReaderPtr->GetMeshRegionCount(MeshIndex)
```

<a id="sym-55519"></a>

## FDNACalibDNAReader::GetMeshRegionName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 554 · function

```
FString FDNACalibDNAReader::GetMeshRegionName(uint16 MeshIndex,uint16 RegionIndex) const
```

Возвращает результат ReaderPtr->GetMeshRegionName с аргументами MeshIndex, RegionIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–557

```
556 Возвращает ReaderPtr->GetMeshRegionName(MeshIndex, RegionIndex)
```

<a id="sym-55520"></a>

## FDNACalibDNAReader::GetNeuralNetworkIndicesForMeshRegion

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 559 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetNeuralNetworkIndicesForMeshRegion(uint16 MeshIndex,uint16 RegionIndex) const
```

Возвращает результат ReaderPtr->GetNeuralNetworkIndicesForMeshRegion с аргументами MeshIndex, RegionIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–562

```
561 Возвращает ReaderPtr->GetNeuralNetworkIndicesForMeshRegion(MeshIndex, RegionIndex)
```

<a id="sym-55521"></a>

## FDNACalibDNAReader::GetNeuralNetworkInputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 564 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetNeuralNetworkInputIndices(uint16 NetIndex) const
```

Возвращает результат ReaderPtr->GetNeuralNetworkInputIndices с аргументами NetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 564–567

```
566 Возвращает ReaderPtr->GetNeuralNetworkInputIndices(NetIndex)
```

<a id="sym-55522"></a>

## FDNACalibDNAReader::GetNeuralNetworkOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 569 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetNeuralNetworkOutputIndices(uint16 NetIndex) const
```

Возвращает результат ReaderPtr->GetNeuralNetworkOutputIndices с аргументами NetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–572

```
571 Возвращает ReaderPtr->GetNeuralNetworkOutputIndices(NetIndex)
```

<a id="sym-55523"></a>

## FDNACalibDNAReader::GetNeuralNetworkLayerCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 574 · function

```
uint16 FDNACalibDNAReader::GetNeuralNetworkLayerCount(uint16 NetIndex) const
```

Возвращает результат ReaderPtr->GetNeuralNetworkLayerCount с аргументами NetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 574–577

```
576 Возвращает ReaderPtr->GetNeuralNetworkLayerCount(NetIndex)
```

<a id="sym-55524"></a>

## FDNACalibDNAReader::GetNeuralNetworkLayerActivationFunction

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 579 · function

```
EActivationFunction FDNACalibDNAReader::GetNeuralNetworkLayerActivationFunction(uint16 NetIndex,uint16 LayerIndex) const
```

Возвращает результат ReaderPtr->GetNeuralNetworkLayerActivationFunction с аргументами NetIndex, LayerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–582

```
581 Возвращает ReaderPtr->GetNeuralNetworkLayerActivationFunction(NetIndex, LayerIndex)
```

<a id="sym-55525"></a>

## FDNACalibDNAReader::GetNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 584 · function

```
TArrayView<const float> FDNACalibDNAReader::GetNeuralNetworkLayerActivationFunctionParameters(uint16 NetIndex,uint16 LayerIndex) const
```

Возвращает результат ReaderPtr->GetNeuralNetworkLayerActivationFunctionParameters с аргументами NetIndex, LayerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 584–587

```
586 Возвращает ReaderPtr->GetNeuralNetworkLayerActivationFunctionParameters(NetIndex, LayerIndex)
```

<a id="sym-55526"></a>

## FDNACalibDNAReader::GetNeuralNetworkLayerBiases

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 589 · function

```
TArrayView<const float> FDNACalibDNAReader::GetNeuralNetworkLayerBiases(uint16 NetIndex,uint16 LayerIndex) const
```

Возвращает результат ReaderPtr->GetNeuralNetworkLayerBiases с аргументами NetIndex, LayerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 589–592

```
591 Возвращает ReaderPtr->GetNeuralNetworkLayerBiases(NetIndex, LayerIndex)
```

<a id="sym-55527"></a>

## FDNACalibDNAReader::GetNeuralNetworkLayerWeights

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 594 · function

```
TArrayView<const float> FDNACalibDNAReader::GetNeuralNetworkLayerWeights(uint16 NetIndex,uint16 LayerIndex) const
```

Возвращает результат ReaderPtr->GetNeuralNetworkLayerWeights с аргументами NetIndex, LayerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–597

```
596 Возвращает ReaderPtr->GetNeuralNetworkLayerWeights(NetIndex, LayerIndex)
```

<a id="sym-55528"></a>

## FDNACalibDNAReader::GetJointTranslationRepresentation

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 600 · function

```
ETranslationRepresentation FDNACalibDNAReader::GetJointTranslationRepresentation(uint16 JointIndex) const
```

Возвращает результат ReaderPtr->GetJointTranslationRepresentation с аргументами JointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–603

```
602 Возвращает ReaderPtr->GetJointTranslationRepresentation(JointIndex)
```

<a id="sym-55529"></a>

## FDNACalibDNAReader::GetJointRotationRepresentation

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 605 · function

```
ERotationRepresentation FDNACalibDNAReader::GetJointRotationRepresentation(uint16 JointIndex) const
```

Возвращает результат ReaderPtr->GetJointRotationRepresentation с аргументами JointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 605–608

```
607 Возвращает ReaderPtr->GetJointRotationRepresentation(JointIndex)
```

<a id="sym-55530"></a>

## FDNACalibDNAReader::GetJointScaleRepresentation

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 610 · function

```
EScaleRepresentation FDNACalibDNAReader::GetJointScaleRepresentation(uint16 JointIndex) const
```

Возвращает результат ReaderPtr->GetJointScaleRepresentation с аргументами JointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–613

```
612 Возвращает ReaderPtr->GetJointScaleRepresentation(JointIndex)
```

<a id="sym-55531"></a>

## FDNACalibDNAReader::GetRBFPoseCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 615 · function

```
uint16 FDNACalibDNAReader::GetRBFPoseCount() const
```

Возвращает результат ReaderPtr->GetRBFPoseCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–618

```
617 Возвращает ReaderPtr->GetRBFPoseCount()
```

<a id="sym-55532"></a>

## FDNACalibDNAReader::GetRBFPoseName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 620 · function

```
FString FDNACalibDNAReader::GetRBFPoseName(uint16 PoseIndex) const
```

Возвращает результат ReaderPtr->GetRBFPoseName с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 620–623

```
622 Возвращает ReaderPtr->GetRBFPoseName(PoseIndex)
```

<a id="sym-55533"></a>

## FDNACalibDNAReader::GetRBFPoseJointOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 625 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetRBFPoseJointOutputIndices(uint16 PoseIndex) const
```

Возвращает результат ReaderPtr->GetRBFPoseJointOutputIndices с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 625–628

```
627 Возвращает ReaderPtr->GetRBFPoseJointOutputIndices(PoseIndex)
```

<a id="sym-55534"></a>

## FDNACalibDNAReader::GetRBFPoseBlendShapeChannelOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 630 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetRBFPoseBlendShapeChannelOutputIndices(uint16 PoseIndex) const
```

Возвращает результат ReaderPtr->GetRBFPoseBlendShapeChannelOutputIndices с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 630–633

```
632 Возвращает ReaderPtr->GetRBFPoseBlendShapeChannelOutputIndices(PoseIndex)
```

<a id="sym-55535"></a>

## FDNACalibDNAReader::GetRBFPoseAnimatedMapOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 635 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetRBFPoseAnimatedMapOutputIndices(uint16 PoseIndex) const
```

Возвращает результат ReaderPtr->GetRBFPoseAnimatedMapOutputIndices с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 635–638

```
637 Возвращает ReaderPtr->GetRBFPoseAnimatedMapOutputIndices(PoseIndex)
```

<a id="sym-55536"></a>

## FDNACalibDNAReader::GetRBFPoseJointOutputValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 640 · function

```
TArrayView<const float> FDNACalibDNAReader::GetRBFPoseJointOutputValues(uint16 PoseIndex) const
```

Возвращает результат ReaderPtr->GetRBFPoseJointOutputValues с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 640–643

```
642 Возвращает ReaderPtr->GetRBFPoseJointOutputValues(PoseIndex)
```

<a id="sym-55537"></a>

## FDNACalibDNAReader::GetRBFPoseScale

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 645 · function

```
float FDNACalibDNAReader::GetRBFPoseScale(uint16 PoseIndex) const
```

Возвращает результат ReaderPtr->GetRBFPoseScale с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 645–648

```
647 Возвращает ReaderPtr->GetRBFPoseScale(PoseIndex)
```

<a id="sym-55538"></a>

## FDNACalibDNAReader::GetRBFPoseControlCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 650 · function

```
uint16 FDNACalibDNAReader::GetRBFPoseControlCount() const
```

Возвращает результат ReaderPtr->GetRBFPoseControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 650–653

```
652 Возвращает ReaderPtr->GetRBFPoseControlCount()
```

<a id="sym-55539"></a>

## FDNACalibDNAReader::GetRBFPoseControlName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 655 · function

```
FString FDNACalibDNAReader::GetRBFPoseControlName(uint16 PoseControlIndex) const
```

Возвращает результат ReaderPtr->GetRBFPoseControlName с аргументами PoseControlIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–658

```
657 Возвращает ReaderPtr->GetRBFPoseControlName(PoseControlIndex)
```

<a id="sym-55540"></a>

## FDNACalibDNAReader::GetRBFPoseInputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 660 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetRBFPoseInputControlIndices(uint16 PoseIndex) const
```

Возвращает результат ReaderPtr->GetRBFPoseInputControlIndices с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 660–663

```
662 Возвращает ReaderPtr->GetRBFPoseInputControlIndices(PoseIndex)
```

<a id="sym-55541"></a>

## FDNACalibDNAReader::GetRBFPoseOutputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 665 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetRBFPoseOutputControlIndices(uint16 PoseIndex) const
```

Возвращает результат ReaderPtr->GetRBFPoseOutputControlIndices с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 665–668

```
667 Возвращает ReaderPtr->GetRBFPoseOutputControlIndices(PoseIndex)
```

<a id="sym-55542"></a>

## FDNACalibDNAReader::GetRBFPoseOutputControlWeights

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 670 · function

```
TArrayView<const float> FDNACalibDNAReader::GetRBFPoseOutputControlWeights(uint16 PoseIndex) const
```

Возвращает результат ReaderPtr->GetRBFPoseOutputControlWeights с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 670–673

```
672 Возвращает ReaderPtr->GetRBFPoseOutputControlWeights(PoseIndex)
```

<a id="sym-55543"></a>

## FDNACalibDNAReader::GetRBFSolverCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 675 · function

```
uint16 FDNACalibDNAReader::GetRBFSolverCount() const
```

Возвращает результат ReaderPtr->GetRBFSolverCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 675–678

```
677 Возвращает ReaderPtr->GetRBFSolverCount()
```

<a id="sym-55544"></a>

## FDNACalibDNAReader::GetRBFSolverIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 680 · function

```
uint16 FDNACalibDNAReader::GetRBFSolverIndexListCount() const
```

Возвращает результат ReaderPtr->GetRBFSolverIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 680–683

```
682 Возвращает ReaderPtr->GetRBFSolverIndexListCount()
```

<a id="sym-55545"></a>

## FDNACalibDNAReader::GetRBFSolverIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 685 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetRBFSolverIndicesForLOD(uint16 LOD) const
```

Возвращает результат ReaderPtr->GetRBFSolverIndicesForLOD с аргументами LOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 685–688

```
687 Возвращает ReaderPtr->GetRBFSolverIndicesForLOD(LOD)
```

<a id="sym-55546"></a>

## FDNACalibDNAReader::GetRBFSolverName

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 690 · function

```
FString FDNACalibDNAReader::GetRBFSolverName(uint16 SolverIndex) const
```

Возвращает результат ReaderPtr->GetRBFSolverName с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 690–693

```
692 Возвращает ReaderPtr->GetRBFSolverName(SolverIndex)
```

<a id="sym-55547"></a>

## FDNACalibDNAReader::GetRBFSolverRawControlIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 695 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetRBFSolverRawControlIndices(uint16 SolverIndex) const
```

Возвращает результат ReaderPtr->GetRBFSolverRawControlIndices с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 695–698

```
697 Возвращает ReaderPtr->GetRBFSolverRawControlIndices(SolverIndex)
```

<a id="sym-55548"></a>

## FDNACalibDNAReader::GetRBFSolverPoseIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 700 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetRBFSolverPoseIndices(uint16 SolverIndex) const
```

Возвращает результат ReaderPtr->GetRBFSolverPoseIndices с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 700–703

```
702 Возвращает ReaderPtr->GetRBFSolverPoseIndices(SolverIndex)
```

<a id="sym-55549"></a>

## FDNACalibDNAReader::GetRBFSolverRawControlValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 705 · function

```
TArrayView<const float> FDNACalibDNAReader::GetRBFSolverRawControlValues(uint16 SolverIndex) const
```

Возвращает результат ReaderPtr->GetRBFSolverRawControlValues с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 705–708

```
707 Возвращает ReaderPtr->GetRBFSolverRawControlValues(SolverIndex)
```

<a id="sym-55550"></a>

## FDNACalibDNAReader::GetRBFSolverType

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 710 · function

```
ERBFSolverType FDNACalibDNAReader::GetRBFSolverType(uint16 SolverIndex) const
```

Возвращает результат ReaderPtr->GetRBFSolverType с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 710–713

```
712 Возвращает ReaderPtr->GetRBFSolverType(SolverIndex)
```

<a id="sym-55551"></a>

## FDNACalibDNAReader::GetRBFSolverRadius

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 715 · function

```
float FDNACalibDNAReader::GetRBFSolverRadius(uint16 SolverIndex) const
```

Возвращает результат ReaderPtr->GetRBFSolverRadius с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 715–718

```
717 Возвращает ReaderPtr->GetRBFSolverRadius(SolverIndex)
```

<a id="sym-55552"></a>

## FDNACalibDNAReader::GetRBFSolverAutomaticRadius

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 720 · function

```
EAutomaticRadius FDNACalibDNAReader::GetRBFSolverAutomaticRadius(uint16 SolverIndex) const
```

Возвращает результат ReaderPtr->GetRBFSolverAutomaticRadius с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 720–723

```
722 Возвращает ReaderPtr->GetRBFSolverAutomaticRadius(SolverIndex)
```

<a id="sym-55553"></a>

## FDNACalibDNAReader::GetRBFSolverWeightThreshold

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 725 · function

```
float FDNACalibDNAReader::GetRBFSolverWeightThreshold(uint16 SolverIndex) const
```

Возвращает результат ReaderPtr->GetRBFSolverWeightThreshold с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 725–728

```
727 Возвращает ReaderPtr->GetRBFSolverWeightThreshold(SolverIndex)
```

<a id="sym-55554"></a>

## FDNACalibDNAReader::GetRBFSolverDistanceMethod

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 730 · function

```
ERBFDistanceMethod FDNACalibDNAReader::GetRBFSolverDistanceMethod(uint16 SolverIndex) const
```

Возвращает результат ReaderPtr->GetRBFSolverDistanceMethod с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 730–733

```
732 Возвращает ReaderPtr->GetRBFSolverDistanceMethod(SolverIndex)
```

<a id="sym-55555"></a>

## FDNACalibDNAReader::GetRBFSolverNormalizeMethod

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 735 · function

```
ERBFNormalizeMethod FDNACalibDNAReader::GetRBFSolverNormalizeMethod(uint16 SolverIndex) const
```

Возвращает результат ReaderPtr->GetRBFSolverNormalizeMethod с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 735–738

```
737 Возвращает ReaderPtr->GetRBFSolverNormalizeMethod(SolverIndex)
```

<a id="sym-55556"></a>

## FDNACalibDNAReader::GetRBFSolverFunctionType

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 740 · function

```
ERBFFunctionType FDNACalibDNAReader::GetRBFSolverFunctionType(uint16 SolverIndex) const
```

Возвращает результат ReaderPtr->GetRBFSolverFunctionType с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 740–743

```
742 Возвращает ReaderPtr->GetRBFSolverFunctionType(SolverIndex)
```

<a id="sym-55557"></a>

## FDNACalibDNAReader::GetRBFSolverTwistAxis

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 745 · function

```
ETwistAxis FDNACalibDNAReader::GetRBFSolverTwistAxis(uint16 SolverIndex) const
```

Возвращает результат ReaderPtr->GetRBFSolverTwistAxis с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 745–748

```
747 Возвращает ReaderPtr->GetRBFSolverTwistAxis(SolverIndex)
```

<a id="sym-55558"></a>

## FDNACalibDNAReader::GetTwistCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 750 · function

```
uint16 FDNACalibDNAReader::GetTwistCount() const
```

Возвращает результат ReaderPtr->GetTwistCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–753

```
752 Возвращает ReaderPtr->GetTwistCount()
```

<a id="sym-55559"></a>

## FDNACalibDNAReader::GetTwistSetupTwistAxis

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 755 · function

```
ETwistAxis FDNACalibDNAReader::GetTwistSetupTwistAxis(uint16 TwistIndex) const
```

Возвращает результат ReaderPtr->GetTwistSetupTwistAxis с аргументами TwistIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–758

```
757 Возвращает ReaderPtr->GetTwistSetupTwistAxis(TwistIndex)
```

<a id="sym-55560"></a>

## FDNACalibDNAReader::GetTwistInputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 760 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetTwistInputControlIndices(uint16 TwistIndex) const
```

Возвращает результат ReaderPtr->GetTwistInputControlIndices с аргументами TwistIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 760–763

```
762 Возвращает ReaderPtr->GetTwistInputControlIndices(TwistIndex)
```

<a id="sym-55561"></a>

## FDNACalibDNAReader::GetTwistOutputJointIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 765 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetTwistOutputJointIndices(uint16 TwistIndex) const
```

Возвращает результат ReaderPtr->GetTwistOutputJointIndices с аргументами TwistIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 765–768

```
767 Возвращает ReaderPtr->GetTwistOutputJointIndices(TwistIndex)
```

<a id="sym-55562"></a>

## FDNACalibDNAReader::GetTwistBlendWeights

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 770 · function

```
TArrayView<const float> FDNACalibDNAReader::GetTwistBlendWeights(uint16 TwistIndex) const
```

Возвращает результат ReaderPtr->GetTwistBlendWeights с аргументами TwistIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 770–773

```
772 Возвращает ReaderPtr->GetTwistBlendWeights(TwistIndex)
```

<a id="sym-55563"></a>

## FDNACalibDNAReader::GetSwingCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 775 · function

```
uint16 FDNACalibDNAReader::GetSwingCount() const
```

Возвращает результат ReaderPtr->GetSwingCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 775–778

```
777 Возвращает ReaderPtr->GetSwingCount()
```

<a id="sym-55564"></a>

## FDNACalibDNAReader::GetSwingSetupTwistAxis

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 780 · function

```
ETwistAxis FDNACalibDNAReader::GetSwingSetupTwistAxis(uint16 SwingIndex) const
```

Возвращает результат ReaderPtr->GetSwingSetupTwistAxis с аргументами SwingIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–783

```
782 Возвращает ReaderPtr->GetSwingSetupTwistAxis(SwingIndex)
```

<a id="sym-55565"></a>

## FDNACalibDNAReader::GetSwingInputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 785 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetSwingInputControlIndices(uint16 SwingIndex) const
```

Возвращает результат ReaderPtr->GetSwingInputControlIndices с аргументами SwingIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 785–788

```
787 Возвращает ReaderPtr->GetSwingInputControlIndices(SwingIndex)
```

<a id="sym-55566"></a>

## FDNACalibDNAReader::GetSwingOutputJointIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 790 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetSwingOutputJointIndices(uint16 SwingIndex) const
```

Возвращает результат ReaderPtr->GetSwingOutputJointIndices с аргументами SwingIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 790–793

```
792 Возвращает ReaderPtr->GetSwingOutputJointIndices(SwingIndex)
```

<a id="sym-55567"></a>

## FDNACalibDNAReader::GetSwingBlendWeights

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 795 · function

```
TArrayView<const float> FDNACalibDNAReader::GetSwingBlendWeights(uint16 SwingIndex) const
```

Возвращает результат ReaderPtr->GetSwingBlendWeights с аргументами SwingIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 795–798

```
797 Возвращает ReaderPtr->GetSwingBlendWeights(SwingIndex)
```

<a id="sym-55568"></a>

## FDNACalibDNAReader::GetMLTypeCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 800 · function

```
uint16 FDNACalibDNAReader::GetMLTypeCount() const
```

Возвращает результат ReaderPtr->GetMLTypeCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 800–803

```
802 Возвращает ReaderPtr->GetMLTypeCount()
```

<a id="sym-55569"></a>

## FDNACalibDNAReader::GetMLOperationSetCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 805 · function

```
uint16 FDNACalibDNAReader::GetMLOperationSetCount(uint16 MLTypeIndex) const
```

Возвращает результат ReaderPtr->GetMLOperationSetCount с аргументами MLTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 805–808

```
807 Возвращает ReaderPtr->GetMLOperationSetCount(MLTypeIndex)
```

<a id="sym-55570"></a>

## FDNACalibDNAReader::GetMLOperationCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 810 · function

```
uint16 FDNACalibDNAReader::GetMLOperationCount(uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

Возвращает результат ReaderPtr->GetMLOperationCount с аргументами MLTypeIndex, MLOperationSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 810–813

```
812 Возвращает ReaderPtr->GetMLOperationCount(MLTypeIndex, MLOperationSetIndex)
```

<a id="sym-55571"></a>

## FDNACalibDNAReader::GetMLOperationType

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 815 · function

```
EMachineLearnedBehaviorOperationType FDNACalibDNAReader::GetMLOperationType(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

AST · строки 815–818

```
817 Возвращает static_cast<EMachineLearnedBehaviorOperationType>(ReaderPtr->GetMLOperationType(MLTypeIndex, MLOperationSetIndex, MLOperationIndex))
```

<a id="sym-55572"></a>

## FDNACalibDNAReader::GetMLOperationParameters

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 820 · function

```
TArrayView<const uint32> FDNACalibDNAReader::GetMLOperationParameters(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

Возвращает результат ReaderPtr->GetMLOperationParameters с аргументами MLTypeIndex, MLOperationSetIndex, MLOperationIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 820–823

```
822 Возвращает ReaderPtr->GetMLOperationParameters(MLTypeIndex, MLOperationSetIndex, MLOperationIndex)
```

<a id="sym-55573"></a>

## FDNACalibDNAReader::GetMLOperationDependencyOperationSetIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 825 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetMLOperationDependencyOperationSetIndices(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

Возвращает результат ReaderPtr->GetMLOperationDependencyOperationSetIndices с аргументами MLTypeIndex, MLOperationSetIndex, MLOperationIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 825–828

```
827 Возвращает ReaderPtr->GetMLOperationDependencyOperationSetIndices(MLTypeIndex, MLOperationSetIndex, MLOperationIndex)
```

<a id="sym-55574"></a>

## FDNACalibDNAReader::GetMLOperationDependencyOperationIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 830 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetMLOperationDependencyOperationIndices(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

Возвращает результат ReaderPtr->GetMLOperationDependencyOperationIndices с аргументами MLTypeIndex, MLOperationSetIndex, MLOperationIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 830–833

```
832 Возвращает ReaderPtr->GetMLOperationDependencyOperationIndices(MLTypeIndex, MLOperationSetIndex, MLOperationIndex)
```

<a id="sym-55575"></a>

## FDNACalibDNAReader::GetMLOperationIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 835 · function

```
uint16 FDNACalibDNAReader::GetMLOperationIndexListCount(uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

Возвращает результат ReaderPtr->GetMLOperationIndexListCount с аргументами MLTypeIndex, MLOperationSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 835–838

```
837 Возвращает ReaderPtr->GetMLOperationIndexListCount(MLTypeIndex, MLOperationSetIndex)
```

<a id="sym-55576"></a>

## FDNACalibDNAReader::GetMLOperationIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 840 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetMLOperationIndicesForLOD(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 LOD) const
```

Возвращает результат ReaderPtr->GetMLOperationIndicesForLOD с аргументами MLTypeIndex, MLOperationSetIndex, LOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 840–843

```
842 Возвращает ReaderPtr->GetMLOperationIndicesForLOD(MLTypeIndex, MLOperationSetIndex, LOD)
```

<a id="sym-55577"></a>

## FDNACalibDNAReader::GetMLJointsInputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 845 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetMLJointsInputIndices() const
```

Возвращает результат ReaderPtr->GetMLJointsInputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 845–848

```
847 Возвращает ReaderPtr->GetMLJointsInputIndices()
```

<a id="sym-55578"></a>

## FDNACalibDNAReader::GetMLJointsOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 850 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetMLJointsOutputIndices() const
```

Возвращает результат ReaderPtr->GetMLJointsOutputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 850–853

```
852 Возвращает ReaderPtr->GetMLJointsOutputIndices()
```

<a id="sym-55579"></a>

## FDNACalibDNAReader::GetMLJointsParameterKeys

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 855 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetMLJointsParameterKeys() const
```

Возвращает результат ReaderPtr->GetMLJointsParameterKeys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 855–858

```
857 Возвращает ReaderPtr->GetMLJointsParameterKeys()
```

<a id="sym-55580"></a>

## FDNACalibDNAReader::GetMLJointsParameterValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 860 · function

```
TArrayView<const uint16> FDNACalibDNAReader::GetMLJointsParameterValues() const
```

Возвращает результат ReaderPtr->GetMLJointsParameterValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 860–863

```
862 Возвращает ReaderPtr->GetMLJointsParameterValues()
```

<a id="sym-55581"></a>

## FDNACalibDNAReader::GetConfig

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 865 · function

```
const FDNAConfig & FDNACalibDNAReader::GetConfig() const
```

Возвращает результат ReaderPtr->GetConfig без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 865–868

```
867 Возвращает ReaderPtr->GetConfig()
```

<a id="sym-55582"></a>

## FDNACalibDNAReader::Unload

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibDNAReader.cpp, строка 870 · function

```
void FDNACalibDNAReader::Unload(EDNADataLayer Layer)
```

Возвращает результат ReaderPtr->Unload с аргументами Layer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 870–872

```
871 Возвращает ReaderPtr->Unload(Layer)
```

<a id="sym-55583"></a>

## FDNACalibModule::StartupModule

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibModule.cpp, строка 7 · function

```
void FDNACalibModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-55584"></a>

## FDNACalibModule::ShutdownModule

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibModule.cpp, строка 11 · function

```
void FDNACalibModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-55585"></a>

## ViewOf

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/DNACalibUtils.h, строка 10 · function

```
dnac::ConstArrayView<typename TContainer::ElementType> ViewOf(const TContainer & Source)
```

AST · строки 10–13

```
12 Возвращает dnac::ConstArrayView<typename TContainer::ElementType>{Source.GetData(), static_cast<size_t>(Source.Num())}
```

<a id="sym-55586"></a>

## FVecArray::FVecArray

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/VecArray.h, строка 15 · prototype

```
FVecArray::FVecArray()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55587"></a>

## FVecArray::FVecArray

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/VecArray.h, строка 18 · function

```
FVecArray::FVecArray(TArrayView<TVec> Source)
```

Передаёт управление Assign с аргументами Source. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Assign(Source)
```

<a id="sym-55588"></a>

## FVecArray::FVecArray

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/VecArray.h, строка 24 · function

```
FVecArray::FVecArray(TArrayView<T> SourceXs,TArrayView<T> SourceYs,TArrayView<T> SourceZs)
```

Передаёт управление Assign с аргументами SourceXs, SourceYs, SourceZs. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Assign(SourceXs, SourceYs, SourceZs)
```

<a id="sym-55589"></a>

## FVecArray::Num

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/VecArray.h, строка 29 · function

```
int FVecArray::Num()
```

AST · строки 29–33

```
31 Вызывает check((Xs.Num() == Ys.Num()) && (Ys.Num() == Zs.Num()))
32 Возвращает Xs.Num()
```

<a id="sym-55590"></a>

## FVecArray::Empty

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/VecArray.h, строка 35 · function

```
void FVecArray::Empty()
```

AST · строки 35–40

```
37 Вызывает Xs.Empty()
38 Вызывает Ys.Empty()
39 Вызывает Zs.Empty()
```

<a id="sym-55591"></a>

## FVecArray::Reserve

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/VecArray.h, строка 42 · function

```
void FVecArray::Reserve(int Number)
```

AST · строки 42–47

```
44 Вызывает Xs.Reserve(Number)
45 Вызывает Ys.Reserve(Number)
46 Вызывает Zs.Reserve(Number)
```

<a id="sym-55592"></a>

## FVecArray::AddUninitialized

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/VecArray.h, строка 49 · function

```
void FVecArray::AddUninitialized(int Count)
```

AST · строки 49–54

```
51 Вызывает Xs.AddUninitialized(Count)
52 Вызывает Ys.AddUninitialized(Count)
53 Вызывает Zs.AddUninitialized(Count)
```

<a id="sym-55593"></a>

## FVecArray::Assign

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/VecArray.h, строка 57 · function

```
void FVecArray::Assign(TArrayView<TVec> Source)
```

AST · строки 57–67

```
59 Вызывает Empty()
60 Вызывает Reserve(Source.Num())
61 Перебор — for (const auto& Vec : Source)
63   Вызывает Xs.Add(Vec.X)
64   Вызывает Ys.Add(Vec.Y)
65   Вызывает Zs.Add(Vec.Z)
```

<a id="sym-55594"></a>

## FVecArray::Assign

Plugins/Animation/DNACalib/Source/DNACalibModule/Private/VecArray.h, строка 70 · function

```
void FVecArray::Assign(TArrayView<T> SourceXs,TArrayView<T> SourceYs,TArrayView<T> SourceZs)
```

AST · строки 70–78

```
72 Вызывает check((SourceXs.Num() == SourceYs.Num()) && (SourceYs.Num() == SourceZs.Num()))
73 Вызывает Empty()
74 Вызывает AddUninitialized(SourceXs.Num())
75 Вызывает FMemory::Memcpy(Xs.GetData(), SourceXs.GetData(), SourceXs.Num() * sizeof(float))
76 Вызывает FMemory::Memcpy(Ys.GetData(), SourceYs.GetData(), SourceYs.Num() * sizeof(float))
77 Вызывает FMemory::Memcpy(Zs.GetData(), SourceZs.GetData(), SourceZs.Num() * sizeof(float))
```

<a id="sym-55595"></a>

## FDNACalibCalculateMeshLowerLODsCommand::FDNACalibCalculateMeshLowerLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCalculateMeshLowerLODsCommand.h, строка 15 · prototype

```
FDNACalibCalculateMeshLowerLODsCommand::FDNACalibCalculateMeshLowerLODsCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55099)

<a id="sym-55596"></a>

## FDNACalibCalculateMeshLowerLODsCommand::FDNACalibCalculateMeshLowerLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCalculateMeshLowerLODsCommand.h, строка 16 · prototype

```
FDNACalibCalculateMeshLowerLODsCommand::FDNACalibCalculateMeshLowerLODsCommand(uint16 MeshIndex)
```

[Разбор связанной реализации](symbols-0056.md#sym-55100)

<a id="sym-55597"></a>

## FDNACalibCalculateMeshLowerLODsCommand::~FDNACalibCalculateMeshLowerLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCalculateMeshLowerLODsCommand.h, строка 18 · prototype

```
FDNACalibCalculateMeshLowerLODsCommand::~FDNACalibCalculateMeshLowerLODsCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55101)

<a id="sym-55598"></a>

## FDNACalibCalculateMeshLowerLODsCommand::FDNACalibCalculateMeshLowerLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCalculateMeshLowerLODsCommand.h, строка 20 · prototype

```
FDNACalibCalculateMeshLowerLODsCommand::FDNACalibCalculateMeshLowerLODsCommand(const FDNACalibCalculateMeshLowerLODsCommand &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55599"></a>

## FDNACalibCalculateMeshLowerLODsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCalculateMeshLowerLODsCommand.h, строка 21 · prototype

```
FDNACalibCalculateMeshLowerLODsCommand & FDNACalibCalculateMeshLowerLODsCommand::operator =(const FDNACalibCalculateMeshLowerLODsCommand &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55600"></a>

## FDNACalibCalculateMeshLowerLODsCommand::FDNACalibCalculateMeshLowerLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCalculateMeshLowerLODsCommand.h, строка 23 · prototype

```
FDNACalibCalculateMeshLowerLODsCommand::FDNACalibCalculateMeshLowerLODsCommand(FDNACalibCalculateMeshLowerLODsCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55102)

<a id="sym-55601"></a>

## FDNACalibCalculateMeshLowerLODsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCalculateMeshLowerLODsCommand.h, строка 24 · prototype

```
FDNACalibCalculateMeshLowerLODsCommand & FDNACalibCalculateMeshLowerLODsCommand::operator =(FDNACalibCalculateMeshLowerLODsCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55103)

<a id="sym-55602"></a>

## FDNACalibCalculateMeshLowerLODsCommand::SetMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCalculateMeshLowerLODsCommand.h, строка 26 · prototype

```
void FDNACalibCalculateMeshLowerLODsCommand::SetMeshIndex(uint16 MeshIndex)
```

[Разбор связанной реализации](symbols-0056.md#sym-55104)

<a id="sym-55603"></a>

## FDNACalibCalculateMeshLowerLODsCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCalculateMeshLowerLODsCommand.h, строка 27 · prototype

```
void FDNACalibCalculateMeshLowerLODsCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55105)

<a id="sym-55604"></a>

## FDNACalibClearBlendShapesCommand::FDNACalibClearBlendShapesCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibClearBlendShapesCommand.h, строка 15 · prototype

```
FDNACalibClearBlendShapesCommand::FDNACalibClearBlendShapesCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55108)

<a id="sym-55605"></a>

## FDNACalibClearBlendShapesCommand::~FDNACalibClearBlendShapesCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibClearBlendShapesCommand.h, строка 17 · prototype

```
FDNACalibClearBlendShapesCommand::~FDNACalibClearBlendShapesCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55109)

<a id="sym-55606"></a>

## FDNACalibClearBlendShapesCommand::FDNACalibClearBlendShapesCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibClearBlendShapesCommand.h, строка 19 · prototype

```
FDNACalibClearBlendShapesCommand::FDNACalibClearBlendShapesCommand(const FDNACalibClearBlendShapesCommand &)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55607"></a>

## FDNACalibClearBlendShapesCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibClearBlendShapesCommand.h, строка 20 · prototype

```
FDNACalibClearBlendShapesCommand & FDNACalibClearBlendShapesCommand::operator =(const FDNACalibClearBlendShapesCommand &)
```

Явное объявление · строки 20–20

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55608"></a>

## FDNACalibClearBlendShapesCommand::FDNACalibClearBlendShapesCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibClearBlendShapesCommand.h, строка 22 · prototype

```
FDNACalibClearBlendShapesCommand::FDNACalibClearBlendShapesCommand(FDNACalibClearBlendShapesCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55110)

<a id="sym-55609"></a>

## FDNACalibClearBlendShapesCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibClearBlendShapesCommand.h, строка 23 · prototype

```
FDNACalibClearBlendShapesCommand & FDNACalibClearBlendShapesCommand::operator =(FDNACalibClearBlendShapesCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55111)

<a id="sym-55610"></a>

## FDNACalibClearBlendShapesCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibClearBlendShapesCommand.h, строка 25 · prototype

```
void FDNACalibClearBlendShapesCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55112)

<a id="sym-55611"></a>

## FDNACalibCommandSequence::FDNACalibCommandSequence

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCommandSequence.h, строка 15 · prototype

```
FDNACalibCommandSequence::FDNACalibCommandSequence()
```

[Разбор связанной реализации](symbols-0056.md#sym-55118)

<a id="sym-55612"></a>

## FDNACalibCommandSequence::~FDNACalibCommandSequence

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCommandSequence.h, строка 16 · prototype

```
FDNACalibCommandSequence::~FDNACalibCommandSequence()
```

[Разбор связанной реализации](symbols-0056.md#sym-55119)

<a id="sym-55613"></a>

## FDNACalibCommandSequence::FDNACalibCommandSequence

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCommandSequence.h, строка 18 · prototype

```
FDNACalibCommandSequence::FDNACalibCommandSequence(const FDNACalibCommandSequence &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55614"></a>

## FDNACalibCommandSequence::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCommandSequence.h, строка 19 · prototype

```
FDNACalibCommandSequence & FDNACalibCommandSequence::operator =(const FDNACalibCommandSequence &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55615"></a>

## FDNACalibCommandSequence::FDNACalibCommandSequence

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCommandSequence.h, строка 21 · prototype

```
FDNACalibCommandSequence::FDNACalibCommandSequence(FDNACalibCommandSequence &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55120)

<a id="sym-55616"></a>

## FDNACalibCommandSequence::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCommandSequence.h, строка 22 · prototype

```
FDNACalibCommandSequence & FDNACalibCommandSequence::operator =(FDNACalibCommandSequence &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55121)

<a id="sym-55617"></a>

## FDNACalibCommandSequence::Add

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCommandSequence.h, строка 24 · prototype

```
void FDNACalibCommandSequence::Add(IDNACalibCommand * Command)
```

[Разбор связанной реализации](symbols-0056.md#sym-55122)

<a id="sym-55618"></a>

## FDNACalibCommandSequence::Add

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCommandSequence.h, строка 25 · prototype

```
void FDNACalibCommandSequence::Add(TArrayView<IDNACalibCommand> Commands)
```

[Разбор связанной реализации](symbols-0056.md#sym-55123)

<a id="sym-55619"></a>

## FDNACalibCommandSequence::Add

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCommandSequence.h, строка 28 · function

```
void FDNACalibCommandSequence::Add(TCommands...Commands)
```

AST · строки 28–34

```
29 Операция — static_assert(sizeof...(TCommands) > 0, "At least one command must be passed.");
30 Объявляет — IDNACalibCommand* CommandList[] = {Commands ...};
31 Перебор — for (auto Cmd : CommandList)
32   Вызывает Add(Cmd)
```

<a id="sym-55620"></a>

## FDNACalibCommandSequence::Remove

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCommandSequence.h, строка 36 · prototype

```
void FDNACalibCommandSequence::Remove(IDNACalibCommand * Command)
```

[Разбор связанной реализации](symbols-0056.md#sym-55124)

<a id="sym-55621"></a>

## FDNACalibCommandSequence::Remove

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCommandSequence.h, строка 37 · prototype

```
void FDNACalibCommandSequence::Remove(TArrayView<IDNACalibCommand> Commands)
```

[Разбор связанной реализации](symbols-0056.md#sym-55125)

<a id="sym-55622"></a>

## FDNACalibCommandSequence::Remove

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCommandSequence.h, строка 40 · function

```
void FDNACalibCommandSequence::Remove(TCommands...Commands)
```

AST · строки 40–46

```
41 Операция — static_assert(sizeof...(Commands) > 0, "At least one command must be passed.");
42 Объявляет — IDNACalibCommand* CommandList[] = {Commands ...};
43 Перебор — for (auto Cmd : CommandList)
44   Вызывает Remove(Cmd)
```

<a id="sym-55623"></a>

## FDNACalibCommandSequence::Contains

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCommandSequence.h, строка 48 · prototype

```
bool FDNACalibCommandSequence::Contains(IDNACalibCommand * Command) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55126)

<a id="sym-55624"></a>

## FDNACalibCommandSequence::Size

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCommandSequence.h, строка 49 · prototype

```
size_t FDNACalibCommandSequence::Size() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55127)

<a id="sym-55625"></a>

## FDNACalibCommandSequence::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibCommandSequence.h, строка 51 · prototype

```
void FDNACalibCommandSequence::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55128)

<a id="sym-55626"></a>

## FDNACalibComputeVertexPositionDeltasCommand::FDNACalibComputeVertexPositionDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibComputeVertexPositionDeltasCommand.h, строка 17 · prototype

```
FDNACalibComputeVertexPositionDeltasCommand::FDNACalibComputeVertexPositionDeltasCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55133)

<a id="sym-55627"></a>

## FDNACalibComputeVertexPositionDeltasCommand::FDNACalibComputeVertexPositionDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibComputeVertexPositionDeltasCommand.h, строка 18 · prototype

```
FDNACalibComputeVertexPositionDeltasCommand::FDNACalibComputeVertexPositionDeltasCommand(IDNAReader * ReaderA,IDNAReader * ReaderB)
```

[Разбор связанной реализации](symbols-0056.md#sym-55134)

<a id="sym-55628"></a>

## FDNACalibComputeVertexPositionDeltasCommand::~FDNACalibComputeVertexPositionDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibComputeVertexPositionDeltasCommand.h, строка 20 · prototype

```
FDNACalibComputeVertexPositionDeltasCommand::~FDNACalibComputeVertexPositionDeltasCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55135)

<a id="sym-55629"></a>

## FDNACalibComputeVertexPositionDeltasCommand::FDNACalibComputeVertexPositionDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibComputeVertexPositionDeltasCommand.h, строка 22 · prototype

```
FDNACalibComputeVertexPositionDeltasCommand::FDNACalibComputeVertexPositionDeltasCommand(const FDNACalibComputeVertexPositionDeltasCommand &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55630"></a>

## FDNACalibComputeVertexPositionDeltasCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibComputeVertexPositionDeltasCommand.h, строка 23 · prototype

```
FDNACalibComputeVertexPositionDeltasCommand & FDNACalibComputeVertexPositionDeltasCommand::operator =(const FDNACalibComputeVertexPositionDeltasCommand &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55631"></a>

## FDNACalibComputeVertexPositionDeltasCommand::FDNACalibComputeVertexPositionDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibComputeVertexPositionDeltasCommand.h, строка 25 · prototype

```
FDNACalibComputeVertexPositionDeltasCommand::FDNACalibComputeVertexPositionDeltasCommand(FDNACalibComputeVertexPositionDeltasCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55136)

<a id="sym-55632"></a>

## FDNACalibComputeVertexPositionDeltasCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibComputeVertexPositionDeltasCommand.h, строка 26 · prototype

```
FDNACalibComputeVertexPositionDeltasCommand & FDNACalibComputeVertexPositionDeltasCommand::operator =(FDNACalibComputeVertexPositionDeltasCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55137)

<a id="sym-55633"></a>

## FDNACalibComputeVertexPositionDeltasCommand::SetReaderA

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibComputeVertexPositionDeltasCommand.h, строка 28 · prototype

```
void FDNACalibComputeVertexPositionDeltasCommand::SetReaderA(IDNAReader * Reader)
```

[Разбор связанной реализации](symbols-0056.md#sym-55138)

<a id="sym-55634"></a>

## FDNACalibComputeVertexPositionDeltasCommand::SetReaderB

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibComputeVertexPositionDeltasCommand.h, строка 29 · prototype

```
void FDNACalibComputeVertexPositionDeltasCommand::SetReaderB(IDNAReader * Reader)
```

[Разбор связанной реализации](symbols-0056.md#sym-55139)

<a id="sym-55635"></a>

## FDNACalibComputeVertexPositionDeltasCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibComputeVertexPositionDeltasCommand.h, строка 31 · prototype

```
void FDNACalibComputeVertexPositionDeltasCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55140)

<a id="sym-55636"></a>

## FDNACalibConditionalCommand::FDNACalibConditionalCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibConditionalCommand.h, строка 18 · prototype

```
FDNACalibConditionalCommand::FDNACalibConditionalCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55145)

<a id="sym-55637"></a>

## FDNACalibConditionalCommand::FDNACalibConditionalCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibConditionalCommand.h, строка 19 · prototype

```
FDNACalibConditionalCommand::FDNACalibConditionalCommand(IDNACalibCommand * Command,TCondition Condition)
```

[Разбор связанной реализации](symbols-0056.md#sym-55146)

<a id="sym-55638"></a>

## FDNACalibConditionalCommand::~FDNACalibConditionalCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibConditionalCommand.h, строка 21 · prototype

```
FDNACalibConditionalCommand::~FDNACalibConditionalCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55147)

<a id="sym-55639"></a>

## FDNACalibConditionalCommand::FDNACalibConditionalCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibConditionalCommand.h, строка 23 · prototype

```
FDNACalibConditionalCommand::FDNACalibConditionalCommand(const FDNACalibConditionalCommand &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55640"></a>

## FDNACalibConditionalCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibConditionalCommand.h, строка 24 · prototype

```
FDNACalibConditionalCommand & FDNACalibConditionalCommand::operator =(const FDNACalibConditionalCommand &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55641"></a>

## FDNACalibConditionalCommand::FDNACalibConditionalCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibConditionalCommand.h, строка 26 · prototype

```
FDNACalibConditionalCommand::FDNACalibConditionalCommand(FDNACalibConditionalCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55148)

<a id="sym-55642"></a>

## FDNACalibConditionalCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibConditionalCommand.h, строка 27 · prototype

```
FDNACalibConditionalCommand & FDNACalibConditionalCommand::operator =(FDNACalibConditionalCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55149)

<a id="sym-55643"></a>

## FDNACalibConditionalCommand::SetCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibConditionalCommand.h, строка 29 · prototype

```
void FDNACalibConditionalCommand::SetCommand(IDNACalibCommand * Command)
```

[Разбор связанной реализации](symbols-0056.md#sym-55150)

<a id="sym-55644"></a>

## FDNACalibConditionalCommand::SetCondition

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibConditionalCommand.h, строка 30 · prototype

```
void FDNACalibConditionalCommand::SetCondition(TCondition Condition)
```

[Разбор связанной реализации](symbols-0056.md#sym-55151)

<a id="sym-55645"></a>

## FDNACalibConditionalCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibConditionalCommand.h, строка 32 · prototype

```
void FDNACalibConditionalCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55152)

<a id="sym-55646"></a>

## FDNACalibPruneBlendShapeTargetsCommand::FDNACalibPruneBlendShapeTargetsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibPruneBlendShapeTargetsCommand.h, строка 15 · prototype

```
FDNACalibPruneBlendShapeTargetsCommand::FDNACalibPruneBlendShapeTargetsCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55156)

<a id="sym-55647"></a>

## FDNACalibPruneBlendShapeTargetsCommand::FDNACalibPruneBlendShapeTargetsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibPruneBlendShapeTargetsCommand.h, строка 16 · prototype

```
FDNACalibPruneBlendShapeTargetsCommand::FDNACalibPruneBlendShapeTargetsCommand(float Threshold)
```

[Разбор связанной реализации](symbols-0056.md#sym-55157)

<a id="sym-55648"></a>

## FDNACalibPruneBlendShapeTargetsCommand::~FDNACalibPruneBlendShapeTargetsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibPruneBlendShapeTargetsCommand.h, строка 18 · prototype

```
FDNACalibPruneBlendShapeTargetsCommand::~FDNACalibPruneBlendShapeTargetsCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55158)

<a id="sym-55649"></a>

## FDNACalibPruneBlendShapeTargetsCommand::FDNACalibPruneBlendShapeTargetsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibPruneBlendShapeTargetsCommand.h, строка 20 · prototype

```
FDNACalibPruneBlendShapeTargetsCommand::FDNACalibPruneBlendShapeTargetsCommand(const FDNACalibPruneBlendShapeTargetsCommand &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55650"></a>

## FDNACalibPruneBlendShapeTargetsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibPruneBlendShapeTargetsCommand.h, строка 21 · prototype

```
FDNACalibPruneBlendShapeTargetsCommand & FDNACalibPruneBlendShapeTargetsCommand::operator =(const FDNACalibPruneBlendShapeTargetsCommand &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55651"></a>

## FDNACalibPruneBlendShapeTargetsCommand::FDNACalibPruneBlendShapeTargetsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibPruneBlendShapeTargetsCommand.h, строка 23 · prototype

```
FDNACalibPruneBlendShapeTargetsCommand::FDNACalibPruneBlendShapeTargetsCommand(FDNACalibPruneBlendShapeTargetsCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55159)

<a id="sym-55652"></a>

## FDNACalibPruneBlendShapeTargetsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibPruneBlendShapeTargetsCommand.h, строка 24 · prototype

```
FDNACalibPruneBlendShapeTargetsCommand & FDNACalibPruneBlendShapeTargetsCommand::operator =(FDNACalibPruneBlendShapeTargetsCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55160)

<a id="sym-55653"></a>

## FDNACalibPruneBlendShapeTargetsCommand::SetThreshold

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibPruneBlendShapeTargetsCommand.h, строка 26 · prototype

```
void FDNACalibPruneBlendShapeTargetsCommand::SetThreshold(float Threshold)
```

[Разбор связанной реализации](symbols-0056.md#sym-55161)

<a id="sym-55654"></a>

## FDNACalibPruneBlendShapeTargetsCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibPruneBlendShapeTargetsCommand.h, строка 27 · prototype

```
void FDNACalibPruneBlendShapeTargetsCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55162)

<a id="sym-55655"></a>

## FDNACalibRemoveAnimatedMapCommand::FDNACalibRemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveAnimatedMapCommand.h, строка 15 · prototype

```
FDNACalibRemoveAnimatedMapCommand::FDNACalibRemoveAnimatedMapCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55167)

<a id="sym-55656"></a>

## FDNACalibRemoveAnimatedMapCommand::FDNACalibRemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveAnimatedMapCommand.h, строка 16 · prototype

```
FDNACalibRemoveAnimatedMapCommand::FDNACalibRemoveAnimatedMapCommand(uint16 AnimatedMapIndex)
```

[Разбор связанной реализации](symbols-0056.md#sym-55168)

<a id="sym-55657"></a>

## FDNACalibRemoveAnimatedMapCommand::FDNACalibRemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveAnimatedMapCommand.h, строка 17 · prototype

```
FDNACalibRemoveAnimatedMapCommand::FDNACalibRemoveAnimatedMapCommand(TArrayView<uint16> AnimatedMapIndices)
```

[Разбор связанной реализации](symbols-0056.md#sym-55169)

<a id="sym-55658"></a>

## FDNACalibRemoveAnimatedMapCommand::~FDNACalibRemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveAnimatedMapCommand.h, строка 19 · prototype

```
FDNACalibRemoveAnimatedMapCommand::~FDNACalibRemoveAnimatedMapCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55170)

<a id="sym-55659"></a>

## FDNACalibRemoveAnimatedMapCommand::FDNACalibRemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveAnimatedMapCommand.h, строка 21 · prototype

```
FDNACalibRemoveAnimatedMapCommand::FDNACalibRemoveAnimatedMapCommand(const FDNACalibRemoveAnimatedMapCommand &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55660"></a>

## FDNACalibRemoveAnimatedMapCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveAnimatedMapCommand.h, строка 22 · prototype

```
FDNACalibRemoveAnimatedMapCommand & FDNACalibRemoveAnimatedMapCommand::operator =(const FDNACalibRemoveAnimatedMapCommand &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55661"></a>

## FDNACalibRemoveAnimatedMapCommand::FDNACalibRemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveAnimatedMapCommand.h, строка 24 · prototype

```
FDNACalibRemoveAnimatedMapCommand::FDNACalibRemoveAnimatedMapCommand(FDNACalibRemoveAnimatedMapCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55171)

<a id="sym-55662"></a>

## FDNACalibRemoveAnimatedMapCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveAnimatedMapCommand.h, строка 25 · prototype

```
FDNACalibRemoveAnimatedMapCommand & FDNACalibRemoveAnimatedMapCommand::operator =(FDNACalibRemoveAnimatedMapCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55172)

<a id="sym-55663"></a>

## FDNACalibRemoveAnimatedMapCommand::SetAnimatedMapIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveAnimatedMapCommand.h, строка 27 · prototype

```
void FDNACalibRemoveAnimatedMapCommand::SetAnimatedMapIndex(uint16 AnimatedMapIndex)
```

[Разбор связанной реализации](symbols-0056.md#sym-55173)

<a id="sym-55664"></a>

## FDNACalibRemoveAnimatedMapCommand::SetAnimatedMapIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveAnimatedMapCommand.h, строка 28 · prototype

```
void FDNACalibRemoveAnimatedMapCommand::SetAnimatedMapIndices(TArrayView<uint16> AnimatedMapIndices)
```

[Разбор связанной реализации](symbols-0056.md#sym-55174)

<a id="sym-55665"></a>

## FDNACalibRemoveAnimatedMapCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveAnimatedMapCommand.h, строка 29 · prototype

```
void FDNACalibRemoveAnimatedMapCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55175)

<a id="sym-55666"></a>

## FDNACalibRemoveBlendShapeCommand::FDNACalibRemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveBlendShapeCommand.h, строка 15 · prototype

```
FDNACalibRemoveBlendShapeCommand::FDNACalibRemoveBlendShapeCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55180)

<a id="sym-55667"></a>

## FDNACalibRemoveBlendShapeCommand::FDNACalibRemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveBlendShapeCommand.h, строка 16 · prototype

```
FDNACalibRemoveBlendShapeCommand::FDNACalibRemoveBlendShapeCommand(uint16 BlendShapeIndex)
```

[Разбор связанной реализации](symbols-0056.md#sym-55181)

<a id="sym-55668"></a>

## FDNACalibRemoveBlendShapeCommand::FDNACalibRemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveBlendShapeCommand.h, строка 17 · prototype

```
FDNACalibRemoveBlendShapeCommand::FDNACalibRemoveBlendShapeCommand(TArrayView<uint16> BlendShapeIndices)
```

[Разбор связанной реализации](symbols-0056.md#sym-55182)

<a id="sym-55669"></a>

## FDNACalibRemoveBlendShapeCommand::~FDNACalibRemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveBlendShapeCommand.h, строка 19 · prototype

```
FDNACalibRemoveBlendShapeCommand::~FDNACalibRemoveBlendShapeCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55183)

<a id="sym-55670"></a>

## FDNACalibRemoveBlendShapeCommand::FDNACalibRemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveBlendShapeCommand.h, строка 21 · prototype

```
FDNACalibRemoveBlendShapeCommand::FDNACalibRemoveBlendShapeCommand(const FDNACalibRemoveBlendShapeCommand &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55671"></a>

## FDNACalibRemoveBlendShapeCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveBlendShapeCommand.h, строка 22 · prototype

```
FDNACalibRemoveBlendShapeCommand & FDNACalibRemoveBlendShapeCommand::operator =(const FDNACalibRemoveBlendShapeCommand &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55672"></a>

## FDNACalibRemoveBlendShapeCommand::FDNACalibRemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveBlendShapeCommand.h, строка 24 · prototype

```
FDNACalibRemoveBlendShapeCommand::FDNACalibRemoveBlendShapeCommand(FDNACalibRemoveBlendShapeCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55184)

<a id="sym-55673"></a>

## FDNACalibRemoveBlendShapeCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveBlendShapeCommand.h, строка 25 · prototype

```
FDNACalibRemoveBlendShapeCommand & FDNACalibRemoveBlendShapeCommand::operator =(FDNACalibRemoveBlendShapeCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55185)

<a id="sym-55674"></a>

## FDNACalibRemoveBlendShapeCommand::SetBlendShapeIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveBlendShapeCommand.h, строка 27 · prototype

```
void FDNACalibRemoveBlendShapeCommand::SetBlendShapeIndex(uint16 BlendShapeIndex)
```

[Разбор связанной реализации](symbols-0056.md#sym-55186)

<a id="sym-55675"></a>

## FDNACalibRemoveBlendShapeCommand::SetBlendShapeIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveBlendShapeCommand.h, строка 28 · prototype

```
void FDNACalibRemoveBlendShapeCommand::SetBlendShapeIndices(TArrayView<uint16> BlendShapeIndices)
```

[Разбор связанной реализации](symbols-0056.md#sym-55187)

<a id="sym-55676"></a>

## FDNACalibRemoveBlendShapeCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveBlendShapeCommand.h, строка 29 · prototype

```
void FDNACalibRemoveBlendShapeCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55188)

<a id="sym-55677"></a>

## FDNACalibRemoveJointAnimationCommand::FDNACalibRemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointAnimationCommand.h, строка 15 · prototype

```
FDNACalibRemoveJointAnimationCommand::FDNACalibRemoveJointAnimationCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55193)

<a id="sym-55678"></a>

## FDNACalibRemoveJointAnimationCommand::FDNACalibRemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointAnimationCommand.h, строка 16 · prototype

```
FDNACalibRemoveJointAnimationCommand::FDNACalibRemoveJointAnimationCommand(uint16 JointIndex)
```

[Разбор связанной реализации](symbols-0056.md#sym-55194)

<a id="sym-55679"></a>

## FDNACalibRemoveJointAnimationCommand::FDNACalibRemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointAnimationCommand.h, строка 17 · prototype

```
FDNACalibRemoveJointAnimationCommand::FDNACalibRemoveJointAnimationCommand(TArrayView<uint16> JointIndices)
```

[Разбор связанной реализации](symbols-0056.md#sym-55195)

<a id="sym-55680"></a>

## FDNACalibRemoveJointAnimationCommand::~FDNACalibRemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointAnimationCommand.h, строка 19 · prototype

```
FDNACalibRemoveJointAnimationCommand::~FDNACalibRemoveJointAnimationCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55196)

<a id="sym-55681"></a>

## FDNACalibRemoveJointAnimationCommand::FDNACalibRemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointAnimationCommand.h, строка 21 · prototype

```
FDNACalibRemoveJointAnimationCommand::FDNACalibRemoveJointAnimationCommand(const FDNACalibRemoveJointAnimationCommand &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55682"></a>

## FDNACalibRemoveJointAnimationCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointAnimationCommand.h, строка 22 · prototype

```
FDNACalibRemoveJointAnimationCommand & FDNACalibRemoveJointAnimationCommand::operator =(const FDNACalibRemoveJointAnimationCommand &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55683"></a>

## FDNACalibRemoveJointAnimationCommand::FDNACalibRemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointAnimationCommand.h, строка 24 · prototype

```
FDNACalibRemoveJointAnimationCommand::FDNACalibRemoveJointAnimationCommand(FDNACalibRemoveJointAnimationCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55197)

<a id="sym-55684"></a>

## FDNACalibRemoveJointAnimationCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointAnimationCommand.h, строка 25 · prototype

```
FDNACalibRemoveJointAnimationCommand & FDNACalibRemoveJointAnimationCommand::operator =(FDNACalibRemoveJointAnimationCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55198)

<a id="sym-55685"></a>

## FDNACalibRemoveJointAnimationCommand::SetJointIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointAnimationCommand.h, строка 27 · prototype

```
void FDNACalibRemoveJointAnimationCommand::SetJointIndex(uint16 JointIndex)
```

[Разбор связанной реализации](symbols-0056.md#sym-55199)

<a id="sym-55686"></a>

## FDNACalibRemoveJointAnimationCommand::SetJointIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointAnimationCommand.h, строка 28 · prototype

```
void FDNACalibRemoveJointAnimationCommand::SetJointIndices(TArrayView<uint16> JointIndices)
```

[Разбор связанной реализации](symbols-0056.md#sym-55200)

<a id="sym-55687"></a>

## FDNACalibRemoveJointAnimationCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointAnimationCommand.h, строка 29 · prototype

```
void FDNACalibRemoveJointAnimationCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55201)

<a id="sym-55688"></a>

## FDNACalibRemoveJointCommand::FDNACalibRemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointCommand.h, строка 15 · prototype

```
FDNACalibRemoveJointCommand::FDNACalibRemoveJointCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55206)

<a id="sym-55689"></a>

## FDNACalibRemoveJointCommand::FDNACalibRemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointCommand.h, строка 16 · prototype

```
FDNACalibRemoveJointCommand::FDNACalibRemoveJointCommand(uint16 JointIndex)
```

[Разбор связанной реализации](symbols-0056.md#sym-55207)

<a id="sym-55690"></a>

## FDNACalibRemoveJointCommand::FDNACalibRemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointCommand.h, строка 17 · prototype

```
FDNACalibRemoveJointCommand::FDNACalibRemoveJointCommand(TArrayView<uint16> JointIndices)
```

[Разбор связанной реализации](symbols-0056.md#sym-55208)

<a id="sym-55691"></a>

## FDNACalibRemoveJointCommand::~FDNACalibRemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointCommand.h, строка 19 · prototype

```
FDNACalibRemoveJointCommand::~FDNACalibRemoveJointCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55209)

<a id="sym-55692"></a>

## FDNACalibRemoveJointCommand::FDNACalibRemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointCommand.h, строка 21 · prototype

```
FDNACalibRemoveJointCommand::FDNACalibRemoveJointCommand(const FDNACalibRemoveJointCommand &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55693"></a>

## FDNACalibRemoveJointCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointCommand.h, строка 22 · prototype

```
FDNACalibRemoveJointCommand & FDNACalibRemoveJointCommand::operator =(const FDNACalibRemoveJointCommand &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55694"></a>

## FDNACalibRemoveJointCommand::FDNACalibRemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointCommand.h, строка 24 · prototype

```
FDNACalibRemoveJointCommand::FDNACalibRemoveJointCommand(FDNACalibRemoveJointCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55210)

<a id="sym-55695"></a>

## FDNACalibRemoveJointCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointCommand.h, строка 25 · prototype

```
FDNACalibRemoveJointCommand & FDNACalibRemoveJointCommand::operator =(FDNACalibRemoveJointCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55211)

<a id="sym-55696"></a>

## FDNACalibRemoveJointCommand::SetJointIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointCommand.h, строка 27 · prototype

```
void FDNACalibRemoveJointCommand::SetJointIndex(uint16 JointIndex)
```

[Разбор связанной реализации](symbols-0056.md#sym-55212)

<a id="sym-55697"></a>

## FDNACalibRemoveJointCommand::SetJointIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointCommand.h, строка 28 · prototype

```
void FDNACalibRemoveJointCommand::SetJointIndices(TArrayView<uint16> JointIndices)
```

[Разбор связанной реализации](symbols-0056.md#sym-55213)

<a id="sym-55698"></a>

## FDNACalibRemoveJointCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveJointCommand.h, строка 29 · prototype

```
void FDNACalibRemoveJointCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55214)

<a id="sym-55699"></a>

## FDNACalibRemoveMeshCommand::FDNACalibRemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveMeshCommand.h, строка 15 · prototype

```
FDNACalibRemoveMeshCommand::FDNACalibRemoveMeshCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55219)

<a id="sym-55700"></a>

## FDNACalibRemoveMeshCommand::FDNACalibRemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveMeshCommand.h, строка 16 · prototype

```
FDNACalibRemoveMeshCommand::FDNACalibRemoveMeshCommand(uint16 MeshIndex)
```

[Разбор связанной реализации](symbols-0056.md#sym-55220)

<a id="sym-55701"></a>

## FDNACalibRemoveMeshCommand::FDNACalibRemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveMeshCommand.h, строка 17 · prototype

```
FDNACalibRemoveMeshCommand::FDNACalibRemoveMeshCommand(TArrayView<uint16> MeshIndices)
```

[Разбор связанной реализации](symbols-0056.md#sym-55221)

<a id="sym-55702"></a>

## FDNACalibRemoveMeshCommand::~FDNACalibRemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveMeshCommand.h, строка 19 · prototype

```
FDNACalibRemoveMeshCommand::~FDNACalibRemoveMeshCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55222)

<a id="sym-55703"></a>

## FDNACalibRemoveMeshCommand::FDNACalibRemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveMeshCommand.h, строка 21 · prototype

```
FDNACalibRemoveMeshCommand::FDNACalibRemoveMeshCommand(const FDNACalibRemoveMeshCommand &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55704"></a>

## FDNACalibRemoveMeshCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveMeshCommand.h, строка 22 · prototype

```
FDNACalibRemoveMeshCommand & FDNACalibRemoveMeshCommand::operator =(const FDNACalibRemoveMeshCommand &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55705"></a>

## FDNACalibRemoveMeshCommand::FDNACalibRemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveMeshCommand.h, строка 24 · prototype

```
FDNACalibRemoveMeshCommand::FDNACalibRemoveMeshCommand(FDNACalibRemoveMeshCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55223)

<a id="sym-55706"></a>

## FDNACalibRemoveMeshCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveMeshCommand.h, строка 25 · prototype

```
FDNACalibRemoveMeshCommand & FDNACalibRemoveMeshCommand::operator =(FDNACalibRemoveMeshCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55224)

<a id="sym-55707"></a>

## FDNACalibRemoveMeshCommand::SetMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveMeshCommand.h, строка 27 · prototype

```
void FDNACalibRemoveMeshCommand::SetMeshIndex(uint16 MeshIndex)
```

[Разбор связанной реализации](symbols-0056.md#sym-55225)

<a id="sym-55708"></a>

## FDNACalibRemoveMeshCommand::SetMeshIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveMeshCommand.h, строка 28 · prototype

```
void FDNACalibRemoveMeshCommand::SetMeshIndices(TArrayView<uint16> MeshIndices)
```

[Разбор связанной реализации](symbols-0056.md#sym-55226)

<a id="sym-55709"></a>

## FDNACalibRemoveMeshCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRemoveMeshCommand.h, строка 29 · prototype

```
void FDNACalibRemoveMeshCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55227)

<a id="sym-55710"></a>

## FDNACalibRenameAnimatedMapCommand::FDNACalibRenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameAnimatedMapCommand.h, строка 15 · prototype

```
FDNACalibRenameAnimatedMapCommand::FDNACalibRenameAnimatedMapCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55232)

<a id="sym-55711"></a>

## FDNACalibRenameAnimatedMapCommand::FDNACalibRenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameAnimatedMapCommand.h, строка 16 · prototype

```
FDNACalibRenameAnimatedMapCommand::FDNACalibRenameAnimatedMapCommand(uint16 AnimatedMapIndex,const FString & NewName)
```

[Разбор связанной реализации](symbols-0056.md#sym-55233)

<a id="sym-55712"></a>

## FDNACalibRenameAnimatedMapCommand::FDNACalibRenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameAnimatedMapCommand.h, строка 17 · prototype

```
FDNACalibRenameAnimatedMapCommand::FDNACalibRenameAnimatedMapCommand(const FString & OldName,const FString & NewName)
```

[Разбор связанной реализации](symbols-0056.md#sym-55234)

<a id="sym-55713"></a>

## FDNACalibRenameAnimatedMapCommand::~FDNACalibRenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameAnimatedMapCommand.h, строка 19 · prototype

```
FDNACalibRenameAnimatedMapCommand::~FDNACalibRenameAnimatedMapCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55235)

<a id="sym-55714"></a>

## FDNACalibRenameAnimatedMapCommand::FDNACalibRenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameAnimatedMapCommand.h, строка 21 · prototype

```
FDNACalibRenameAnimatedMapCommand::FDNACalibRenameAnimatedMapCommand(const FDNACalibRenameAnimatedMapCommand &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55715"></a>

## FDNACalibRenameAnimatedMapCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameAnimatedMapCommand.h, строка 22 · prototype

```
FDNACalibRenameAnimatedMapCommand & FDNACalibRenameAnimatedMapCommand::operator =(const FDNACalibRenameAnimatedMapCommand &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55716"></a>

## FDNACalibRenameAnimatedMapCommand::FDNACalibRenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameAnimatedMapCommand.h, строка 24 · prototype

```
FDNACalibRenameAnimatedMapCommand::FDNACalibRenameAnimatedMapCommand(FDNACalibRenameAnimatedMapCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55236)

<a id="sym-55717"></a>

## FDNACalibRenameAnimatedMapCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameAnimatedMapCommand.h, строка 25 · prototype

```
FDNACalibRenameAnimatedMapCommand & FDNACalibRenameAnimatedMapCommand::operator =(FDNACalibRenameAnimatedMapCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55237)

<a id="sym-55718"></a>

## FDNACalibRenameAnimatedMapCommand::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameAnimatedMapCommand.h, строка 27 · prototype

```
void FDNACalibRenameAnimatedMapCommand::SetName(uint16 AnimatedMapIndex,const FString & NewName)
```

[Разбор связанной реализации](symbols-0056.md#sym-55238)

<a id="sym-55719"></a>

## FDNACalibRenameAnimatedMapCommand::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameAnimatedMapCommand.h, строка 28 · prototype

```
void FDNACalibRenameAnimatedMapCommand::SetName(const FString & OldName,const FString & NewName)
```

[Разбор связанной реализации](symbols-0056.md#sym-55239)

<a id="sym-55720"></a>

## FDNACalibRenameAnimatedMapCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameAnimatedMapCommand.h, строка 30 · prototype

```
void FDNACalibRenameAnimatedMapCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55240)

<a id="sym-55721"></a>

## FDNACalibRenameBlendShapeCommand::FDNACalibRenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameBlendShapeCommand.h, строка 15 · prototype

```
FDNACalibRenameBlendShapeCommand::FDNACalibRenameBlendShapeCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55245)

<a id="sym-55722"></a>

## FDNACalibRenameBlendShapeCommand::FDNACalibRenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameBlendShapeCommand.h, строка 16 · prototype

```
FDNACalibRenameBlendShapeCommand::FDNACalibRenameBlendShapeCommand(uint16 BlendShapeIndex,const FString & NewName)
```

[Разбор связанной реализации](symbols-0056.md#sym-55246)

<a id="sym-55723"></a>

## FDNACalibRenameBlendShapeCommand::FDNACalibRenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameBlendShapeCommand.h, строка 17 · prototype

```
FDNACalibRenameBlendShapeCommand::FDNACalibRenameBlendShapeCommand(const FString & OldName,const FString & NewName)
```

[Разбор связанной реализации](symbols-0056.md#sym-55247)

<a id="sym-55724"></a>

## FDNACalibRenameBlendShapeCommand::~FDNACalibRenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameBlendShapeCommand.h, строка 19 · prototype

```
FDNACalibRenameBlendShapeCommand::~FDNACalibRenameBlendShapeCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55248)

<a id="sym-55725"></a>

## FDNACalibRenameBlendShapeCommand::FDNACalibRenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameBlendShapeCommand.h, строка 21 · prototype

```
FDNACalibRenameBlendShapeCommand::FDNACalibRenameBlendShapeCommand(const FDNACalibRenameBlendShapeCommand &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55726"></a>

## FDNACalibRenameBlendShapeCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameBlendShapeCommand.h, строка 22 · prototype

```
FDNACalibRenameBlendShapeCommand & FDNACalibRenameBlendShapeCommand::operator =(const FDNACalibRenameBlendShapeCommand &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55727"></a>

## FDNACalibRenameBlendShapeCommand::FDNACalibRenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameBlendShapeCommand.h, строка 24 · prototype

```
FDNACalibRenameBlendShapeCommand::FDNACalibRenameBlendShapeCommand(FDNACalibRenameBlendShapeCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55249)

<a id="sym-55728"></a>

## FDNACalibRenameBlendShapeCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameBlendShapeCommand.h, строка 25 · prototype

```
FDNACalibRenameBlendShapeCommand & FDNACalibRenameBlendShapeCommand::operator =(FDNACalibRenameBlendShapeCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55250)

<a id="sym-55729"></a>

## FDNACalibRenameBlendShapeCommand::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameBlendShapeCommand.h, строка 27 · prototype

```
void FDNACalibRenameBlendShapeCommand::SetName(uint16 BlendShapeIndex,const FString & NewName)
```

[Разбор связанной реализации](symbols-0056.md#sym-55251)

<a id="sym-55730"></a>

## FDNACalibRenameBlendShapeCommand::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameBlendShapeCommand.h, строка 28 · prototype

```
void FDNACalibRenameBlendShapeCommand::SetName(const FString & OldName,const FString & NewName)
```

[Разбор связанной реализации](symbols-0056.md#sym-55252)

<a id="sym-55731"></a>

## FDNACalibRenameBlendShapeCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameBlendShapeCommand.h, строка 30 · prototype

```
void FDNACalibRenameBlendShapeCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55253)

<a id="sym-55732"></a>

## FDNACalibRenameJointCommand::FDNACalibRenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameJointCommand.h, строка 15 · prototype

```
FDNACalibRenameJointCommand::FDNACalibRenameJointCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55258)

<a id="sym-55733"></a>

## FDNACalibRenameJointCommand::FDNACalibRenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameJointCommand.h, строка 16 · prototype

```
FDNACalibRenameJointCommand::FDNACalibRenameJointCommand(uint16 JointIndex,const FString & NewName)
```

[Разбор связанной реализации](symbols-0056.md#sym-55259)

<a id="sym-55734"></a>

## FDNACalibRenameJointCommand::FDNACalibRenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameJointCommand.h, строка 17 · prototype

```
FDNACalibRenameJointCommand::FDNACalibRenameJointCommand(const FString & OldName,const FString & NewName)
```

[Разбор связанной реализации](symbols-0056.md#sym-55260)

<a id="sym-55735"></a>

## FDNACalibRenameJointCommand::~FDNACalibRenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameJointCommand.h, строка 19 · prototype

```
FDNACalibRenameJointCommand::~FDNACalibRenameJointCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55261)

<a id="sym-55736"></a>

## FDNACalibRenameJointCommand::FDNACalibRenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameJointCommand.h, строка 21 · prototype

```
FDNACalibRenameJointCommand::FDNACalibRenameJointCommand(const FDNACalibRenameJointCommand &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55737"></a>

## FDNACalibRenameJointCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameJointCommand.h, строка 22 · prototype

```
FDNACalibRenameJointCommand & FDNACalibRenameJointCommand::operator =(const FDNACalibRenameJointCommand &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55738"></a>

## FDNACalibRenameJointCommand::FDNACalibRenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameJointCommand.h, строка 24 · prototype

```
FDNACalibRenameJointCommand::FDNACalibRenameJointCommand(FDNACalibRenameJointCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55262)

<a id="sym-55739"></a>

## FDNACalibRenameJointCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameJointCommand.h, строка 25 · prototype

```
FDNACalibRenameJointCommand & FDNACalibRenameJointCommand::operator =(FDNACalibRenameJointCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55263)

<a id="sym-55740"></a>

## FDNACalibRenameJointCommand::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameJointCommand.h, строка 27 · prototype

```
void FDNACalibRenameJointCommand::SetName(uint16 JointIndex,const FString & NewName)
```

[Разбор связанной реализации](symbols-0056.md#sym-55264)

<a id="sym-55741"></a>

## FDNACalibRenameJointCommand::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameJointCommand.h, строка 28 · prototype

```
void FDNACalibRenameJointCommand::SetName(const FString & OldName,const FString & NewName)
```

[Разбор связанной реализации](symbols-0056.md#sym-55265)

<a id="sym-55742"></a>

## FDNACalibRenameJointCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameJointCommand.h, строка 30 · prototype

```
void FDNACalibRenameJointCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55266)

<a id="sym-55743"></a>

## FDNACalibRenameMeshCommand::FDNACalibRenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameMeshCommand.h, строка 15 · prototype

```
FDNACalibRenameMeshCommand::FDNACalibRenameMeshCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55271)

<a id="sym-55744"></a>

## FDNACalibRenameMeshCommand::FDNACalibRenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameMeshCommand.h, строка 16 · prototype

```
FDNACalibRenameMeshCommand::FDNACalibRenameMeshCommand(uint16 MeshIndex,const FString & NewName)
```

[Разбор связанной реализации](symbols-0056.md#sym-55272)

<a id="sym-55745"></a>

## FDNACalibRenameMeshCommand::FDNACalibRenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameMeshCommand.h, строка 17 · prototype

```
FDNACalibRenameMeshCommand::FDNACalibRenameMeshCommand(const FString & OldName,const FString & NewName)
```

[Разбор связанной реализации](symbols-0056.md#sym-55273)

<a id="sym-55746"></a>

## FDNACalibRenameMeshCommand::~FDNACalibRenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameMeshCommand.h, строка 19 · prototype

```
FDNACalibRenameMeshCommand::~FDNACalibRenameMeshCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55274)

<a id="sym-55747"></a>

## FDNACalibRenameMeshCommand::FDNACalibRenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameMeshCommand.h, строка 21 · prototype

```
FDNACalibRenameMeshCommand::FDNACalibRenameMeshCommand(const FDNACalibRenameMeshCommand &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55748"></a>

## FDNACalibRenameMeshCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameMeshCommand.h, строка 22 · prototype

```
FDNACalibRenameMeshCommand & FDNACalibRenameMeshCommand::operator =(const FDNACalibRenameMeshCommand &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55749"></a>

## FDNACalibRenameMeshCommand::FDNACalibRenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameMeshCommand.h, строка 24 · prototype

```
FDNACalibRenameMeshCommand::FDNACalibRenameMeshCommand(FDNACalibRenameMeshCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55275)

<a id="sym-55750"></a>

## FDNACalibRenameMeshCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameMeshCommand.h, строка 25 · prototype

```
FDNACalibRenameMeshCommand & FDNACalibRenameMeshCommand::operator =(FDNACalibRenameMeshCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55276)

<a id="sym-55751"></a>

## FDNACalibRenameMeshCommand::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameMeshCommand.h, строка 27 · prototype

```
void FDNACalibRenameMeshCommand::SetName(uint16 MeshIndex,const FString & NewName)
```

[Разбор связанной реализации](symbols-0056.md#sym-55277)

<a id="sym-55752"></a>

## FDNACalibRenameMeshCommand::SetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameMeshCommand.h, строка 28 · prototype

```
void FDNACalibRenameMeshCommand::SetName(const FString & OldName,const FString & NewName)
```

[Разбор связанной реализации](symbols-0056.md#sym-55278)

<a id="sym-55753"></a>

## FDNACalibRenameMeshCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRenameMeshCommand.h, строка 30 · prototype

```
void FDNACalibRenameMeshCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55279)

<a id="sym-55754"></a>

## FDNACalibRotateCommand::FDNACalibRotateCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRotateCommand.h, строка 15 · prototype

```
FDNACalibRotateCommand::FDNACalibRotateCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55284)

<a id="sym-55755"></a>

## FDNACalibRotateCommand::FDNACalibRotateCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRotateCommand.h, строка 16 · prototype

```
FDNACalibRotateCommand::FDNACalibRotateCommand(FVector Degrees,FVector Origin)
```

[Разбор связанной реализации](symbols-0056.md#sym-55285)

<a id="sym-55756"></a>

## FDNACalibRotateCommand::~FDNACalibRotateCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRotateCommand.h, строка 18 · prototype

```
FDNACalibRotateCommand::~FDNACalibRotateCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55286)

<a id="sym-55757"></a>

## FDNACalibRotateCommand::FDNACalibRotateCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRotateCommand.h, строка 20 · prototype

```
FDNACalibRotateCommand::FDNACalibRotateCommand(const FDNACalibRotateCommand &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55758"></a>

## FDNACalibRotateCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRotateCommand.h, строка 21 · prototype

```
FDNACalibRotateCommand & FDNACalibRotateCommand::operator =(const FDNACalibRotateCommand &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55759"></a>

## FDNACalibRotateCommand::FDNACalibRotateCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRotateCommand.h, строка 23 · prototype

```
FDNACalibRotateCommand::FDNACalibRotateCommand(FDNACalibRotateCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55287)

<a id="sym-55760"></a>

## FDNACalibRotateCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRotateCommand.h, строка 24 · prototype

```
FDNACalibRotateCommand & FDNACalibRotateCommand::operator =(FDNACalibRotateCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55288)

<a id="sym-55761"></a>

## FDNACalibRotateCommand::SetRotation

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRotateCommand.h, строка 26 · prototype

```
void FDNACalibRotateCommand::SetRotation(FVector Degrees)
```

[Разбор связанной реализации](symbols-0056.md#sym-55289)

<a id="sym-55762"></a>

## FDNACalibRotateCommand::SetOrigin

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRotateCommand.h, строка 27 · prototype

```
void FDNACalibRotateCommand::SetOrigin(FVector Origin)
```

[Разбор связанной реализации](symbols-0056.md#sym-55290)

<a id="sym-55763"></a>

## FDNACalibRotateCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibRotateCommand.h, строка 29 · prototype

```
void FDNACalibRotateCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55291)

<a id="sym-55764"></a>

## FDNACalibScaleCommand::FDNACalibScaleCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibScaleCommand.h, строка 15 · prototype

```
FDNACalibScaleCommand::FDNACalibScaleCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55296)

<a id="sym-55765"></a>

## FDNACalibScaleCommand::FDNACalibScaleCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibScaleCommand.h, строка 16 · prototype

```
FDNACalibScaleCommand::FDNACalibScaleCommand(float Scale,FVector Origin)
```

[Разбор связанной реализации](symbols-0056.md#sym-55297)

<a id="sym-55766"></a>

## FDNACalibScaleCommand::~FDNACalibScaleCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibScaleCommand.h, строка 18 · prototype

```
FDNACalibScaleCommand::~FDNACalibScaleCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55298)

<a id="sym-55767"></a>

## FDNACalibScaleCommand::FDNACalibScaleCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibScaleCommand.h, строка 20 · prototype

```
FDNACalibScaleCommand::FDNACalibScaleCommand(const FDNACalibScaleCommand &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55768"></a>

## FDNACalibScaleCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibScaleCommand.h, строка 21 · prototype

```
FDNACalibScaleCommand & FDNACalibScaleCommand::operator =(const FDNACalibScaleCommand &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55769"></a>

## FDNACalibScaleCommand::FDNACalibScaleCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibScaleCommand.h, строка 23 · prototype

```
FDNACalibScaleCommand::FDNACalibScaleCommand(FDNACalibScaleCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55299)

<a id="sym-55770"></a>

## FDNACalibScaleCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibScaleCommand.h, строка 24 · prototype

```
FDNACalibScaleCommand & FDNACalibScaleCommand::operator =(FDNACalibScaleCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55300)

<a id="sym-55771"></a>

## FDNACalibScaleCommand::SetScale

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibScaleCommand.h, строка 26 · prototype

```
void FDNACalibScaleCommand::SetScale(float Scale)
```

[Разбор связанной реализации](symbols-0056.md#sym-55301)

<a id="sym-55772"></a>

## FDNACalibScaleCommand::SetOrigin

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibScaleCommand.h, строка 27 · prototype

```
void FDNACalibScaleCommand::SetOrigin(FVector Origin)
```

[Разбор связанной реализации](symbols-0056.md#sym-55302)

<a id="sym-55773"></a>

## FDNACalibScaleCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibScaleCommand.h, строка 29 · prototype

```
void FDNACalibScaleCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55303)

<a id="sym-55774"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetBlendShapeTargetDeltasCommand.h, строка 16 · prototype

```
FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55313)

<a id="sym-55775"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetBlendShapeTargetDeltasCommand.h, строка 17 · prototype

```
FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand(uint16 MeshIndex,uint16 BlendShapeTargetIndex,TArrayView<const FVector> Deltas,TArrayView<const uint32> VertexIndices,EDNACalibVectorOperation Operation)
```

[Разбор связанной реализации](symbols-0056.md#sym-55314)

<a id="sym-55776"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetBlendShapeTargetDeltasCommand.h, строка 18 · prototype

```
FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand(uint16 MeshIndex,uint16 BlendShapeTargetIndex,TArrayView<const float> DXs,TArrayView<const float> DYs,TArrayView<const float> DZs,TArrayView<const uint32> VertexIndices,EDNACalibVectorOperation Operation)
```

[Разбор связанной реализации](symbols-0056.md#sym-55315)

<a id="sym-55777"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetBlendShapeTargetDeltasCommand.h, строка 19 · prototype

```
FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand(uint16 MeshIndex,uint16 BlendShapeTargetIndex,TArrayView<const FVector> Deltas,TArrayView<const uint32> VertexIndices,TArrayView<const float> Masks,EDNACalibVectorOperation Operation)
```

[Разбор связанной реализации](symbols-0056.md#sym-55316)

<a id="sym-55778"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetBlendShapeTargetDeltasCommand.h, строка 20 · prototype

```
FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand(uint16 MeshIndex,uint16 BlendShapeTargetIndex,TArrayView<const float> DXs,TArrayView<const float> DYs,TArrayView<const float> DZs,TArrayView<const uint32> VertexIndices,TArrayView<const float> Masks,EDNACalibVectorOperation Operation)
```

[Разбор связанной реализации](symbols-0056.md#sym-55317)

<a id="sym-55779"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::~FDNACalibSetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetBlendShapeTargetDeltasCommand.h, строка 22 · prototype

```
FDNACalibSetBlendShapeTargetDeltasCommand::~FDNACalibSetBlendShapeTargetDeltasCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55318)

<a id="sym-55780"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetBlendShapeTargetDeltasCommand.h, строка 24 · prototype

```
FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand(const FDNACalibSetBlendShapeTargetDeltasCommand &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55781"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetBlendShapeTargetDeltasCommand.h, строка 25 · prototype

```
FDNACalibSetBlendShapeTargetDeltasCommand & FDNACalibSetBlendShapeTargetDeltasCommand::operator =(const FDNACalibSetBlendShapeTargetDeltasCommand &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55782"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetBlendShapeTargetDeltasCommand.h, строка 27 · prototype

```
FDNACalibSetBlendShapeTargetDeltasCommand::FDNACalibSetBlendShapeTargetDeltasCommand(FDNACalibSetBlendShapeTargetDeltasCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55319)

<a id="sym-55783"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetBlendShapeTargetDeltasCommand.h, строка 28 · prototype

```
FDNACalibSetBlendShapeTargetDeltasCommand & FDNACalibSetBlendShapeTargetDeltasCommand::operator =(FDNACalibSetBlendShapeTargetDeltasCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55320)

<a id="sym-55784"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::SetMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetBlendShapeTargetDeltasCommand.h, строка 30 · prototype

```
void FDNACalibSetBlendShapeTargetDeltasCommand::SetMeshIndex(uint16 MeshIndex)
```

[Разбор связанной реализации](symbols-0056.md#sym-55321)

<a id="sym-55785"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::SetBlendShapeTargetIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetBlendShapeTargetDeltasCommand.h, строка 31 · prototype

```
void FDNACalibSetBlendShapeTargetDeltasCommand::SetBlendShapeTargetIndex(uint16 BlendShapeTargetIndex)
```

[Разбор связанной реализации](symbols-0056.md#sym-55322)

<a id="sym-55786"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::SetDeltas

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetBlendShapeTargetDeltasCommand.h, строка 32 · prototype

```
void FDNACalibSetBlendShapeTargetDeltasCommand::SetDeltas(TArrayView<const FVector> Deltas)
```

[Разбор связанной реализации](symbols-0056.md#sym-55323)

<a id="sym-55787"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::SetDeltas

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetBlendShapeTargetDeltasCommand.h, строка 33 · prototype

```
void FDNACalibSetBlendShapeTargetDeltasCommand::SetDeltas(TArrayView<const float> DXs,TArrayView<const float> DYs,TArrayView<const float> DZs)
```

[Разбор связанной реализации](symbols-0056.md#sym-55324)

<a id="sym-55788"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::SetVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetBlendShapeTargetDeltasCommand.h, строка 34 · prototype

```
void FDNACalibSetBlendShapeTargetDeltasCommand::SetVertexIndices(TArrayView<const uint32> VertexIndices)
```

[Разбор связанной реализации](symbols-0056.md#sym-55325)

<a id="sym-55789"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::SetMasks

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetBlendShapeTargetDeltasCommand.h, строка 35 · prototype

```
void FDNACalibSetBlendShapeTargetDeltasCommand::SetMasks(TArrayView<const float> Masks)
```

[Разбор связанной реализации](symbols-0056.md#sym-55326)

<a id="sym-55790"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::SetOperation

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetBlendShapeTargetDeltasCommand.h, строка 36 · prototype

```
void FDNACalibSetBlendShapeTargetDeltasCommand::SetOperation(EDNACalibVectorOperation Operation)
```

[Разбор связанной реализации](symbols-0056.md#sym-55327)

<a id="sym-55791"></a>

## FDNACalibSetBlendShapeTargetDeltasCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetBlendShapeTargetDeltasCommand.h, строка 38 · prototype

```
void FDNACalibSetBlendShapeTargetDeltasCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55328)

<a id="sym-55792"></a>

## FDNACalibSetLODsCommand::FDNACalibSetLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetLODsCommand.h, строка 15 · prototype

```
FDNACalibSetLODsCommand::FDNACalibSetLODsCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55332)

<a id="sym-55793"></a>

## FDNACalibSetLODsCommand::FDNACalibSetLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetLODsCommand.h, строка 16 · prototype

```
FDNACalibSetLODsCommand::FDNACalibSetLODsCommand(TArrayView<const uint16> LODs)
```

[Разбор связанной реализации](symbols-0056.md#sym-55333)

<a id="sym-55794"></a>

## FDNACalibSetLODsCommand::~FDNACalibSetLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetLODsCommand.h, строка 18 · prototype

```
FDNACalibSetLODsCommand::~FDNACalibSetLODsCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55334)

<a id="sym-55795"></a>

## FDNACalibSetLODsCommand::FDNACalibSetLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetLODsCommand.h, строка 20 · prototype

```
FDNACalibSetLODsCommand::FDNACalibSetLODsCommand(const FDNACalibSetLODsCommand &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55796"></a>

## FDNACalibSetLODsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetLODsCommand.h, строка 21 · prototype

```
FDNACalibSetLODsCommand & FDNACalibSetLODsCommand::operator =(const FDNACalibSetLODsCommand &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55797"></a>

## FDNACalibSetLODsCommand::FDNACalibSetLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetLODsCommand.h, строка 23 · prototype

```
FDNACalibSetLODsCommand::FDNACalibSetLODsCommand(FDNACalibSetLODsCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55335)

<a id="sym-55798"></a>

## FDNACalibSetLODsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetLODsCommand.h, строка 24 · prototype

```
FDNACalibSetLODsCommand & FDNACalibSetLODsCommand::operator =(FDNACalibSetLODsCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55336)

<a id="sym-55799"></a>

## FDNACalibSetLODsCommand::SetLODs

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetLODsCommand.h, строка 26 · prototype

```
void FDNACalibSetLODsCommand::SetLODs(TArrayView<const uint16> LODs)
```

[Разбор связанной реализации](symbols-0056.md#sym-55337)

<a id="sym-55800"></a>

## FDNACalibSetLODsCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetLODsCommand.h, строка 28 · prototype

```
void FDNACalibSetLODsCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55338)

<a id="sym-55801"></a>

## FDNACalibSetNeutralJointRotationsCommand::FDNACalibSetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointRotationsCommand.h, строка 15 · prototype

```
FDNACalibSetNeutralJointRotationsCommand::FDNACalibSetNeutralJointRotationsCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55343)

<a id="sym-55802"></a>

## FDNACalibSetNeutralJointRotationsCommand::FDNACalibSetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointRotationsCommand.h, строка 16 · prototype

```
FDNACalibSetNeutralJointRotationsCommand::FDNACalibSetNeutralJointRotationsCommand(TArrayView<const FVector> Positions)
```

[Разбор связанной реализации](symbols-0056.md#sym-55344)

<a id="sym-55803"></a>

## FDNACalibSetNeutralJointRotationsCommand::FDNACalibSetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointRotationsCommand.h, строка 17 · prototype

```
FDNACalibSetNeutralJointRotationsCommand::FDNACalibSetNeutralJointRotationsCommand(TArrayView<const float> Xs,TArrayView<const float> Ys,TArrayView<const float> Zs)
```

[Разбор связанной реализации](symbols-0056.md#sym-55345)

<a id="sym-55804"></a>

## FDNACalibSetNeutralJointRotationsCommand::~FDNACalibSetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointRotationsCommand.h, строка 19 · prototype

```
FDNACalibSetNeutralJointRotationsCommand::~FDNACalibSetNeutralJointRotationsCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55346)

<a id="sym-55805"></a>

## FDNACalibSetNeutralJointRotationsCommand::FDNACalibSetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointRotationsCommand.h, строка 21 · prototype

```
FDNACalibSetNeutralJointRotationsCommand::FDNACalibSetNeutralJointRotationsCommand(const FDNACalibSetNeutralJointRotationsCommand &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55806"></a>

## FDNACalibSetNeutralJointRotationsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointRotationsCommand.h, строка 22 · prototype

```
FDNACalibSetNeutralJointRotationsCommand & FDNACalibSetNeutralJointRotationsCommand::operator =(const FDNACalibSetNeutralJointRotationsCommand &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55807"></a>

## FDNACalibSetNeutralJointRotationsCommand::FDNACalibSetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointRotationsCommand.h, строка 24 · prototype

```
FDNACalibSetNeutralJointRotationsCommand::FDNACalibSetNeutralJointRotationsCommand(FDNACalibSetNeutralJointRotationsCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55347)

<a id="sym-55808"></a>

## FDNACalibSetNeutralJointRotationsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointRotationsCommand.h, строка 25 · prototype

```
FDNACalibSetNeutralJointRotationsCommand & FDNACalibSetNeutralJointRotationsCommand::operator =(FDNACalibSetNeutralJointRotationsCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55348)

<a id="sym-55809"></a>

## FDNACalibSetNeutralJointRotationsCommand::SetRotations

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointRotationsCommand.h, строка 27 · prototype

```
void FDNACalibSetNeutralJointRotationsCommand::SetRotations(TArrayView<const FVector> Positions)
```

[Разбор связанной реализации](symbols-0056.md#sym-55349)

<a id="sym-55810"></a>

## FDNACalibSetNeutralJointRotationsCommand::SetRotations

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointRotationsCommand.h, строка 28 · prototype

```
void FDNACalibSetNeutralJointRotationsCommand::SetRotations(TArrayView<const float> Xs,TArrayView<const float> Ys,TArrayView<const float> Zs)
```

[Разбор связанной реализации](symbols-0056.md#sym-55350)

<a id="sym-55811"></a>

## FDNACalibSetNeutralJointRotationsCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointRotationsCommand.h, строка 30 · prototype

```
void FDNACalibSetNeutralJointRotationsCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55351)

<a id="sym-55812"></a>

## FDNACalibSetNeutralJointTranslationsCommand::FDNACalibSetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointTranslationsCommand.h, строка 15 · prototype

```
FDNACalibSetNeutralJointTranslationsCommand::FDNACalibSetNeutralJointTranslationsCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55356)

<a id="sym-55813"></a>

## FDNACalibSetNeutralJointTranslationsCommand::FDNACalibSetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointTranslationsCommand.h, строка 16 · prototype

```
FDNACalibSetNeutralJointTranslationsCommand::FDNACalibSetNeutralJointTranslationsCommand(TArrayView<const FVector> Translations)
```

[Разбор связанной реализации](symbols-0056.md#sym-55357)

<a id="sym-55814"></a>

## FDNACalibSetNeutralJointTranslationsCommand::FDNACalibSetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointTranslationsCommand.h, строка 17 · prototype

```
FDNACalibSetNeutralJointTranslationsCommand::FDNACalibSetNeutralJointTranslationsCommand(TArrayView<const float> Xs,TArrayView<const float> Ys,TArrayView<const float> Zs)
```

[Разбор связанной реализации](symbols-0056.md#sym-55358)

<a id="sym-55815"></a>

## FDNACalibSetNeutralJointTranslationsCommand::~FDNACalibSetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointTranslationsCommand.h, строка 19 · prototype

```
FDNACalibSetNeutralJointTranslationsCommand::~FDNACalibSetNeutralJointTranslationsCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55359)

<a id="sym-55816"></a>

## FDNACalibSetNeutralJointTranslationsCommand::FDNACalibSetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointTranslationsCommand.h, строка 21 · prototype

```
FDNACalibSetNeutralJointTranslationsCommand::FDNACalibSetNeutralJointTranslationsCommand(const FDNACalibSetNeutralJointTranslationsCommand &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55817"></a>

## FDNACalibSetNeutralJointTranslationsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointTranslationsCommand.h, строка 22 · prototype

```
FDNACalibSetNeutralJointTranslationsCommand & FDNACalibSetNeutralJointTranslationsCommand::operator =(const FDNACalibSetNeutralJointTranslationsCommand &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55818"></a>

## FDNACalibSetNeutralJointTranslationsCommand::FDNACalibSetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointTranslationsCommand.h, строка 24 · prototype

```
FDNACalibSetNeutralJointTranslationsCommand::FDNACalibSetNeutralJointTranslationsCommand(FDNACalibSetNeutralJointTranslationsCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55360)

<a id="sym-55819"></a>

## FDNACalibSetNeutralJointTranslationsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointTranslationsCommand.h, строка 25 · prototype

```
FDNACalibSetNeutralJointTranslationsCommand & FDNACalibSetNeutralJointTranslationsCommand::operator =(FDNACalibSetNeutralJointTranslationsCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55361)

<a id="sym-55820"></a>

## FDNACalibSetNeutralJointTranslationsCommand::SetTranslations

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointTranslationsCommand.h, строка 27 · prototype

```
void FDNACalibSetNeutralJointTranslationsCommand::SetTranslations(TArrayView<const FVector> Translations)
```

[Разбор связанной реализации](symbols-0056.md#sym-55362)

<a id="sym-55821"></a>

## FDNACalibSetNeutralJointTranslationsCommand::SetTranslations

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointTranslationsCommand.h, строка 28 · prototype

```
void FDNACalibSetNeutralJointTranslationsCommand::SetTranslations(TArrayView<const float> Xs,TArrayView<const float> Ys,TArrayView<const float> Zs)
```

[Разбор связанной реализации](symbols-0056.md#sym-55363)

<a id="sym-55822"></a>

## FDNACalibSetNeutralJointTranslationsCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetNeutralJointTranslationsCommand.h, строка 30 · prototype

```
void FDNACalibSetNeutralJointTranslationsCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55364)

<a id="sym-55823"></a>

## FDNACalibSetSkinWeightsCommand::FDNACalibSetSkinWeightsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetSkinWeightsCommand.h, строка 15 · prototype

```
FDNACalibSetSkinWeightsCommand::FDNACalibSetSkinWeightsCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55371)

<a id="sym-55824"></a>

## FDNACalibSetSkinWeightsCommand::FDNACalibSetSkinWeightsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetSkinWeightsCommand.h, строка 16 · prototype

```
FDNACalibSetSkinWeightsCommand::FDNACalibSetSkinWeightsCommand(uint16 MeshIndex,uint32 VertexIndex,TArrayView<const float> Weights,TArrayView<const uint16> JointIndices)
```

[Разбор связанной реализации](symbols-0056.md#sym-55372)

<a id="sym-55825"></a>

## FDNACalibSetSkinWeightsCommand::~FDNACalibSetSkinWeightsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetSkinWeightsCommand.h, строка 18 · prototype

```
FDNACalibSetSkinWeightsCommand::~FDNACalibSetSkinWeightsCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55373)

<a id="sym-55826"></a>

## FDNACalibSetSkinWeightsCommand::FDNACalibSetSkinWeightsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetSkinWeightsCommand.h, строка 20 · prototype

```
FDNACalibSetSkinWeightsCommand::FDNACalibSetSkinWeightsCommand(const FDNACalibSetSkinWeightsCommand &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55827"></a>

## FDNACalibSetSkinWeightsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetSkinWeightsCommand.h, строка 21 · prototype

```
FDNACalibSetSkinWeightsCommand & FDNACalibSetSkinWeightsCommand::operator =(const FDNACalibSetSkinWeightsCommand &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55828"></a>

## FDNACalibSetSkinWeightsCommand::FDNACalibSetSkinWeightsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetSkinWeightsCommand.h, строка 23 · prototype

```
FDNACalibSetSkinWeightsCommand::FDNACalibSetSkinWeightsCommand(FDNACalibSetSkinWeightsCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55374)

<a id="sym-55829"></a>

## FDNACalibSetSkinWeightsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetSkinWeightsCommand.h, строка 24 · prototype

```
FDNACalibSetSkinWeightsCommand & FDNACalibSetSkinWeightsCommand::operator =(FDNACalibSetSkinWeightsCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55375)

<a id="sym-55830"></a>

## FDNACalibSetSkinWeightsCommand::SetMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetSkinWeightsCommand.h, строка 26 · prototype

```
void FDNACalibSetSkinWeightsCommand::SetMeshIndex(uint16 MeshIndex)
```

[Разбор связанной реализации](symbols-0056.md#sym-55376)

<a id="sym-55831"></a>

## FDNACalibSetSkinWeightsCommand::SetVertexIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetSkinWeightsCommand.h, строка 27 · prototype

```
void FDNACalibSetSkinWeightsCommand::SetVertexIndex(uint32 VertexIndex)
```

[Разбор связанной реализации](symbols-0056.md#sym-55377)

<a id="sym-55832"></a>

## FDNACalibSetSkinWeightsCommand::SetWeights

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetSkinWeightsCommand.h, строка 28 · prototype

```
void FDNACalibSetSkinWeightsCommand::SetWeights(TArrayView<const float> Weights)
```

[Разбор связанной реализации](symbols-0056.md#sym-55378)

<a id="sym-55833"></a>

## FDNACalibSetSkinWeightsCommand::SetJointIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetSkinWeightsCommand.h, строка 29 · prototype

```
void FDNACalibSetSkinWeightsCommand::SetJointIndices(TArrayView<const uint16> JointIndices)
```

[Разбор связанной реализации](symbols-0056.md#sym-55379)

<a id="sym-55834"></a>

## FDNACalibSetSkinWeightsCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetSkinWeightsCommand.h, строка 31 · prototype

```
void FDNACalibSetSkinWeightsCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55380)

<a id="sym-55835"></a>

## FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetVertexPositionsCommand.h, строка 16 · prototype

```
FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55388)

<a id="sym-55836"></a>

## FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetVertexPositionsCommand.h, строка 17 · prototype

```
FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand(uint16 MeshIndex,TArrayView<const FVector> Positions,EDNACalibVectorOperation Operation)
```

[Разбор связанной реализации](symbols-0056.md#sym-55389)

<a id="sym-55837"></a>

## FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetVertexPositionsCommand.h, строка 18 · prototype

```
FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand(uint16 MeshIndex,TArrayView<const float> Xs,TArrayView<const float> Ys,TArrayView<const float> Zs,EDNACalibVectorOperation Operation)
```

[Разбор связанной реализации](symbols-0056.md#sym-55390)

<a id="sym-55838"></a>

## FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetVertexPositionsCommand.h, строка 19 · prototype

```
FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand(uint16 MeshIndex,TArrayView<const FVector> Positions,TArrayView<const float> Masks,EDNACalibVectorOperation Operation)
```

[Разбор связанной реализации](symbols-0056.md#sym-55391)

<a id="sym-55839"></a>

## FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetVertexPositionsCommand.h, строка 20 · prototype

```
FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand(uint16 MeshIndex,TArrayView<const float> Xs,TArrayView<const float> Ys,TArrayView<const float> Zs,TArrayView<const float> Masks,EDNACalibVectorOperation Operation)
```

[Разбор связанной реализации](symbols-0056.md#sym-55392)

<a id="sym-55840"></a>

## FDNACalibSetVertexPositionsCommand::~FDNACalibSetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetVertexPositionsCommand.h, строка 22 · prototype

```
FDNACalibSetVertexPositionsCommand::~FDNACalibSetVertexPositionsCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55393)

<a id="sym-55841"></a>

## FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetVertexPositionsCommand.h, строка 24 · prototype

```
FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand(const FDNACalibSetVertexPositionsCommand &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55842"></a>

## FDNACalibSetVertexPositionsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetVertexPositionsCommand.h, строка 25 · prototype

```
FDNACalibSetVertexPositionsCommand & FDNACalibSetVertexPositionsCommand::operator =(const FDNACalibSetVertexPositionsCommand &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55843"></a>

## FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetVertexPositionsCommand.h, строка 27 · prototype

```
FDNACalibSetVertexPositionsCommand::FDNACalibSetVertexPositionsCommand(FDNACalibSetVertexPositionsCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55394)

<a id="sym-55844"></a>

## FDNACalibSetVertexPositionsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetVertexPositionsCommand.h, строка 28 · prototype

```
FDNACalibSetVertexPositionsCommand & FDNACalibSetVertexPositionsCommand::operator =(FDNACalibSetVertexPositionsCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55395)

<a id="sym-55845"></a>

## FDNACalibSetVertexPositionsCommand::SetMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetVertexPositionsCommand.h, строка 30 · prototype

```
void FDNACalibSetVertexPositionsCommand::SetMeshIndex(uint16 MeshIndex)
```

[Разбор связанной реализации](symbols-0056.md#sym-55396)

<a id="sym-55846"></a>

## FDNACalibSetVertexPositionsCommand::SetPositions

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetVertexPositionsCommand.h, строка 31 · prototype

```
void FDNACalibSetVertexPositionsCommand::SetPositions(TArrayView<const FVector> Positions)
```

[Разбор связанной реализации](symbols-0056.md#sym-55397)

<a id="sym-55847"></a>

## FDNACalibSetVertexPositionsCommand::SetPositions

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetVertexPositionsCommand.h, строка 32 · prototype

```
void FDNACalibSetVertexPositionsCommand::SetPositions(TArrayView<const float> Xs,TArrayView<const float> Ys,TArrayView<const float> Zs)
```

[Разбор связанной реализации](symbols-0056.md#sym-55398)

<a id="sym-55848"></a>

## FDNACalibSetVertexPositionsCommand::SetMasks

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetVertexPositionsCommand.h, строка 33 · prototype

```
void FDNACalibSetVertexPositionsCommand::SetMasks(TArrayView<const float> Masks)
```

[Разбор связанной реализации](symbols-0056.md#sym-55399)

<a id="sym-55849"></a>

## FDNACalibSetVertexPositionsCommand::SetOperation

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetVertexPositionsCommand.h, строка 34 · prototype

```
void FDNACalibSetVertexPositionsCommand::SetOperation(EDNACalibVectorOperation Operation)
```

[Разбор связанной реализации](symbols-0056.md#sym-55400)

<a id="sym-55850"></a>

## FDNACalibSetVertexPositionsCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibSetVertexPositionsCommand.h, строка 36 · prototype

```
void FDNACalibSetVertexPositionsCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55401)

<a id="sym-55851"></a>

## FDNACalibTranslateCommand::FDNACalibTranslateCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibTranslateCommand.h, строка 15 · prototype

```
FDNACalibTranslateCommand::FDNACalibTranslateCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55405)

<a id="sym-55852"></a>

## FDNACalibTranslateCommand::FDNACalibTranslateCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibTranslateCommand.h, строка 16 · prototype

```
FDNACalibTranslateCommand::FDNACalibTranslateCommand(FVector Translation)
```

[Разбор связанной реализации](symbols-0056.md#sym-55406)

<a id="sym-55853"></a>

## FDNACalibTranslateCommand::~FDNACalibTranslateCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibTranslateCommand.h, строка 18 · prototype

```
FDNACalibTranslateCommand::~FDNACalibTranslateCommand()
```

[Разбор связанной реализации](symbols-0056.md#sym-55407)

<a id="sym-55854"></a>

## FDNACalibTranslateCommand::FDNACalibTranslateCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibTranslateCommand.h, строка 20 · prototype

```
FDNACalibTranslateCommand::FDNACalibTranslateCommand(const FDNACalibTranslateCommand &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-55855"></a>

## FDNACalibTranslateCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibTranslateCommand.h, строка 21 · prototype

```
FDNACalibTranslateCommand & FDNACalibTranslateCommand::operator =(const FDNACalibTranslateCommand &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-55856"></a>

## FDNACalibTranslateCommand::FDNACalibTranslateCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibTranslateCommand.h, строка 23 · prototype

```
FDNACalibTranslateCommand::FDNACalibTranslateCommand(FDNACalibTranslateCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55408)

<a id="sym-55857"></a>

## FDNACalibTranslateCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibTranslateCommand.h, строка 24 · prototype

```
FDNACalibTranslateCommand & FDNACalibTranslateCommand::operator =(FDNACalibTranslateCommand &&)
```

[Разбор связанной реализации](symbols-0056.md#sym-55409)

<a id="sym-55858"></a>

## FDNACalibTranslateCommand::SetTranslation

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibTranslateCommand.h, строка 26 · prototype

```
void FDNACalibTranslateCommand::SetTranslation(FVector Translation)
```

[Разбор связанной реализации](symbols-0056.md#sym-55410)

<a id="sym-55859"></a>

## FDNACalibTranslateCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/Commands/DNACalibTranslateCommand.h, строка 28 · prototype

```
void FDNACalibTranslateCommand::Run(FDNACalibDNAReader * Output)
```

[Разбор связанной реализации](symbols-0056.md#sym-55411)

<a id="sym-55860"></a>

## IDNACalibCommand::~IDNACalibCommand

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibCommand.h, строка 13 · prototype

```
IDNACalibCommand::~IDNACalibCommand()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-55861"></a>

## IDNACalibCommand::Run

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibCommand.h, строка 14 · prototype

```
void IDNACalibCommand::Run(FDNACalibDNAReader * Output)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-55862"></a>

## FDNACalibDNAReader::FDNACalibDNAReader

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 20 · prototype

```
UE_API FDNACalibDNAReader::FDNACalibDNAReader(IDNAReader * Source)
```

[Разбор связанной реализации](symbols-0056.md#sym-55412)

<a id="sym-55863"></a>

## FDNACalibDNAReader::GetFileFormatGeneration

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 23 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetFileFormatGeneration() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55414)

Комментарий исходника

```
Header
```

<a id="sym-55864"></a>

## FDNACalibDNAReader::GetFileFormatVersion

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 24 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetFileFormatVersion() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55415)

<a id="sym-55865"></a>

## FDNACalibDNAReader::GetName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 26 · prototype

```
UE_API FString FDNACalibDNAReader::GetName() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55416)

Комментарий исходника

```
Descriptor
```

<a id="sym-55866"></a>

## FDNACalibDNAReader::GetArchetype

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 27 · prototype

```
UE_API EArchetype FDNACalibDNAReader::GetArchetype() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55417)

<a id="sym-55867"></a>

## FDNACalibDNAReader::GetGender

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 28 · prototype

```
UE_API EGender FDNACalibDNAReader::GetGender() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55418)

<a id="sym-55868"></a>

## FDNACalibDNAReader::GetAge

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 29 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetAge() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55419)

<a id="sym-55869"></a>

## FDNACalibDNAReader::GetMetaDataCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 30 · prototype

```
UE_API uint32 FDNACalibDNAReader::GetMetaDataCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55420)

<a id="sym-55870"></a>

## FDNACalibDNAReader::GetMetaDataKey

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 31 · prototype

```
UE_API FString FDNACalibDNAReader::GetMetaDataKey(uint32 Index) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55421)

<a id="sym-55871"></a>

## FDNACalibDNAReader::GetMetaDataValue

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 32 · prototype

```
UE_API FString FDNACalibDNAReader::GetMetaDataValue(const FString & Key) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55422)

<a id="sym-55872"></a>

## FDNACalibDNAReader::GetTranslationUnit

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 33 · prototype

```
UE_API ETranslationUnit FDNACalibDNAReader::GetTranslationUnit() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55423)

<a id="sym-55873"></a>

## FDNACalibDNAReader::GetRotationUnit

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 34 · prototype

```
UE_API ERotationUnit FDNACalibDNAReader::GetRotationUnit() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55424)

<a id="sym-55874"></a>

## FDNACalibDNAReader::GetCoordinateSystem

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 35 · prototype

```
UE_API FCoordinateSystem FDNACalibDNAReader::GetCoordinateSystem() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55425)

<a id="sym-55875"></a>

## FDNACalibDNAReader::GetRotationSequence

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 36 · prototype

```
UE_API ERotationSequence FDNACalibDNAReader::GetRotationSequence() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55426)

<a id="sym-55876"></a>

## FDNACalibDNAReader::GetRotationSign

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 37 · prototype

```
UE_API FRotationSign FDNACalibDNAReader::GetRotationSign() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55427)

<a id="sym-55877"></a>

## FDNACalibDNAReader::GetFaceWindingOrder

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 38 · prototype

```
UE_API EFaceWindingOrder FDNACalibDNAReader::GetFaceWindingOrder() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55428)

<a id="sym-55878"></a>

## FDNACalibDNAReader::GetLODCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 39 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetLODCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55429)

<a id="sym-55879"></a>

## FDNACalibDNAReader::GetDBMaxLOD

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 40 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetDBMaxLOD() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55430)

<a id="sym-55880"></a>

## FDNACalibDNAReader::GetDBComplexity

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 41 · prototype

```
UE_API FString FDNACalibDNAReader::GetDBComplexity() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55431)

<a id="sym-55881"></a>

## FDNACalibDNAReader::GetDBName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 42 · prototype

```
UE_API FString FDNACalibDNAReader::GetDBName() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55432)

<a id="sym-55882"></a>

## FDNACalibDNAReader::GetGUIControlCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 44 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetGUIControlCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55433)

Комментарий исходника

```
Definition
```

<a id="sym-55883"></a>

## FDNACalibDNAReader::GetGUIControlName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 45 · prototype

```
UE_API FString FDNACalibDNAReader::GetGUIControlName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55434)

<a id="sym-55884"></a>

## FDNACalibDNAReader::GetRawControlCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 46 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetRawControlCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55435)

<a id="sym-55885"></a>

## FDNACalibDNAReader::GetRawControlName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 47 · prototype

```
UE_API FString FDNACalibDNAReader::GetRawControlName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55436)

<a id="sym-55886"></a>

## FDNACalibDNAReader::GetJointCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 48 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetJointCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55437)

<a id="sym-55887"></a>

## FDNACalibDNAReader::GetJointName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 49 · prototype

```
UE_API FString FDNACalibDNAReader::GetJointName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55438)

<a id="sym-55888"></a>

## FDNACalibDNAReader::GetJointIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 50 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetJointIndexListCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55439)

<a id="sym-55889"></a>

## FDNACalibDNAReader::GetJointIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 51 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetJointIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55440)

<a id="sym-55890"></a>

## FDNACalibDNAReader::GetJointParentIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 52 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetJointParentIndex(uint16 Index) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55458)

<a id="sym-55891"></a>

## FDNACalibDNAReader::GetBlendShapeChannelCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 53 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetBlendShapeChannelCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55441)

<a id="sym-55892"></a>

## FDNACalibDNAReader::GetBlendShapeChannelName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 54 · prototype

```
UE_API FString FDNACalibDNAReader::GetBlendShapeChannelName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55442)

<a id="sym-55893"></a>

## FDNACalibDNAReader::GetBlendShapeChannelIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 55 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetBlendShapeChannelIndexListCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55443)

<a id="sym-55894"></a>

## FDNACalibDNAReader::GetBlendShapeChannelIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 56 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetBlendShapeChannelIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55444)

<a id="sym-55895"></a>

## FDNACalibDNAReader::GetAnimatedMapCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 57 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetAnimatedMapCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55445)

<a id="sym-55896"></a>

## FDNACalibDNAReader::GetAnimatedMapName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 58 · prototype

```
UE_API FString FDNACalibDNAReader::GetAnimatedMapName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55446)

<a id="sym-55897"></a>

## FDNACalibDNAReader::GetAnimatedMapIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 59 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetAnimatedMapIndexListCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55447)

<a id="sym-55898"></a>

## FDNACalibDNAReader::GetAnimatedMapIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 60 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetAnimatedMapIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55448)

<a id="sym-55899"></a>

## FDNACalibDNAReader::GetMeshCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 61 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetMeshCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55449)

<a id="sym-55900"></a>

## FDNACalibDNAReader::GetMeshName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 62 · prototype

```
UE_API FString FDNACalibDNAReader::GetMeshName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55450)

<a id="sym-55901"></a>

## FDNACalibDNAReader::GetMeshIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 63 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetMeshIndexListCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55451)

<a id="sym-55902"></a>

## FDNACalibDNAReader::GetMeshIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 64 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetMeshIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55452)

<a id="sym-55903"></a>

## FDNACalibDNAReader::GetMeshBlendShapeChannelMappingCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 65 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetMeshBlendShapeChannelMappingCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55453)

<a id="sym-55904"></a>

## FDNACalibDNAReader::GetMeshBlendShapeChannelMapping

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 66 · prototype

```
UE_API FMeshBlendShapeChannelMapping FDNACalibDNAReader::GetMeshBlendShapeChannelMapping(uint16 Index) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55454)

<a id="sym-55905"></a>

## FDNACalibDNAReader::GetMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 67 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetMeshBlendShapeChannelMappingIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55455)

<a id="sym-55906"></a>

## FDNACalibDNAReader::GetNeutralJointTranslation

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 68 · prototype

```
UE_API FVector FDNACalibDNAReader::GetNeutralJointTranslation(uint16 Index) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55456)

<a id="sym-55907"></a>

## FDNACalibDNAReader::GetNeutralJointRotation

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 69 · prototype

```
UE_API FVector FDNACalibDNAReader::GetNeutralJointRotation(uint16 Index) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55457)

<a id="sym-55908"></a>

## FDNACalibDNAReader::GetGUIToRawInputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 71 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetGUIToRawInputIndices() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55459)

Комментарий исходника

```
Behavior
```

<a id="sym-55909"></a>

## FDNACalibDNAReader::GetGUIToRawOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 72 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetGUIToRawOutputIndices() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55460)

<a id="sym-55910"></a>

## FDNACalibDNAReader::GetGUIToRawFromValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 73 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetGUIToRawFromValues() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55461)

<a id="sym-55911"></a>

## FDNACalibDNAReader::GetGUIToRawToValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 74 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetGUIToRawToValues() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55462)

<a id="sym-55912"></a>

## FDNACalibDNAReader::GetGUIToRawSlopeValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 75 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetGUIToRawSlopeValues() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55463)

<a id="sym-55913"></a>

## FDNACalibDNAReader::GetGUIToRawCutValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 76 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetGUIToRawCutValues() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55464)

<a id="sym-55914"></a>

## FDNACalibDNAReader::GetPSDCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 77 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetPSDCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55465)

<a id="sym-55915"></a>

## FDNACalibDNAReader::GetPSDRowIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 78 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetPSDRowIndices() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55466)

<a id="sym-55916"></a>

## FDNACalibDNAReader::GetPSDColumnIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 79 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetPSDColumnIndices() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55467)

<a id="sym-55917"></a>

## FDNACalibDNAReader::GetPSDValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 80 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetPSDValues() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55468)

<a id="sym-55918"></a>

## FDNACalibDNAReader::GetJointRowCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 81 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetJointRowCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55469)

<a id="sym-55919"></a>

## FDNACalibDNAReader::GetJointColumnCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 82 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetJointColumnCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55470)

<a id="sym-55920"></a>

## FDNACalibDNAReader::GetJointVariableAttributeIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 83 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetJointVariableAttributeIndices(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55472)

<a id="sym-55921"></a>

## FDNACalibDNAReader::GetJointGroupCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 84 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetJointGroupCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55473)

<a id="sym-55922"></a>

## FDNACalibDNAReader::GetJointGroupLODs

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 85 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetJointGroupLODs(uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55474)

<a id="sym-55923"></a>

## FDNACalibDNAReader::GetJointGroupInputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 86 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetJointGroupInputIndices(uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55475)

<a id="sym-55924"></a>

## FDNACalibDNAReader::GetJointGroupOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 87 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetJointGroupOutputIndices(uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55476)

<a id="sym-55925"></a>

## FDNACalibDNAReader::GetJointGroupValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 88 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetJointGroupValues(uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55477)

<a id="sym-55926"></a>

## FDNACalibDNAReader::GetJointGroupJointIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 89 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetJointGroupJointIndices(uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55471)

<a id="sym-55927"></a>

## FDNACalibDNAReader::GetBlendShapeChannelLODs

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 90 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetBlendShapeChannelLODs() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55478)

<a id="sym-55928"></a>

## FDNACalibDNAReader::GetBlendShapeChannelOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 91 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetBlendShapeChannelOutputIndices() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55480)

<a id="sym-55929"></a>

## FDNACalibDNAReader::GetBlendShapeChannelInputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 92 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetBlendShapeChannelInputIndices() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55479)

<a id="sym-55930"></a>

## FDNACalibDNAReader::GetAnimatedMapLODs

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 93 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetAnimatedMapLODs() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55481)

<a id="sym-55931"></a>

## FDNACalibDNAReader::GetAnimatedMapInputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 94 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetAnimatedMapInputIndices() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55482)

<a id="sym-55932"></a>

## FDNACalibDNAReader::GetAnimatedMapOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 95 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetAnimatedMapOutputIndices() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55483)

<a id="sym-55933"></a>

## FDNACalibDNAReader::GetAnimatedMapFromValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 96 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetAnimatedMapFromValues() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55484)

<a id="sym-55934"></a>

## FDNACalibDNAReader::GetAnimatedMapToValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 97 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetAnimatedMapToValues() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55485)

<a id="sym-55935"></a>

## FDNACalibDNAReader::GetAnimatedMapSlopeValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 98 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetAnimatedMapSlopeValues() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55486)

<a id="sym-55936"></a>

## FDNACalibDNAReader::GetAnimatedMapCutValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 99 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetAnimatedMapCutValues() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55487)

<a id="sym-55937"></a>

## FDNACalibDNAReader::GetVertexPositionCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 101 · prototype

```
UE_API uint32 FDNACalibDNAReader::GetVertexPositionCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55488)

Комментарий исходника

```
Geometry
```

<a id="sym-55938"></a>

## FDNACalibDNAReader::GetVertexPosition

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 102 · prototype

```
UE_API FVector FDNACalibDNAReader::GetVertexPosition(uint16 MeshIndex,uint32 VertexIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55489)

<a id="sym-55939"></a>

## FDNACalibDNAReader::GetVertexPositionXs

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 103 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetVertexPositionXs(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55490)

<a id="sym-55940"></a>

## FDNACalibDNAReader::GetVertexPositionYs

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 104 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetVertexPositionYs(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55491)

<a id="sym-55941"></a>

## FDNACalibDNAReader::GetVertexPositionZs

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 105 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetVertexPositionZs(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55492)

<a id="sym-55942"></a>

## FDNACalibDNAReader::GetVertexTextureCoordinateCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 106 · prototype

```
UE_API uint32 FDNACalibDNAReader::GetVertexTextureCoordinateCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55493)

<a id="sym-55943"></a>

## FDNACalibDNAReader::GetVertexTextureCoordinate

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 107 · prototype

```
UE_API FTextureCoordinate FDNACalibDNAReader::GetVertexTextureCoordinate(uint16 MeshIndex,uint32 TextureCoordinateIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55494)

<a id="sym-55944"></a>

## FDNACalibDNAReader::GetVertexNormalCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 108 · prototype

```
UE_API uint32 FDNACalibDNAReader::GetVertexNormalCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55495)

<a id="sym-55945"></a>

## FDNACalibDNAReader::GetVertexNormal

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 109 · prototype

```
UE_API FVector FDNACalibDNAReader::GetVertexNormal(uint16 MeshIndex,uint32 NormalIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55496)

<a id="sym-55946"></a>

## FDNACalibDNAReader::GetFaceCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 110 · prototype

```
UE_API uint32 FDNACalibDNAReader::GetFaceCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55499)

<a id="sym-55947"></a>

## FDNACalibDNAReader::GetFaceVertexLayoutIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 111 · prototype

```
UE_API TArrayView<const uint32> FDNACalibDNAReader::GetFaceVertexLayoutIndices(uint16 MeshIndex,uint32 FaceIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55500)

<a id="sym-55948"></a>

## FDNACalibDNAReader::GetVertexLayoutCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 112 · prototype

```
UE_API uint32 FDNACalibDNAReader::GetVertexLayoutCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55497)

<a id="sym-55949"></a>

## FDNACalibDNAReader::GetVertexLayout

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 113 · prototype

```
UE_API FVertexLayout FDNACalibDNAReader::GetVertexLayout(uint16 MeshIndex,uint32 LayoutIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55498)

<a id="sym-55950"></a>

## FDNACalibDNAReader::GetMaximumInfluencePerVertex

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 114 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetMaximumInfluencePerVertex(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55501)

<a id="sym-55951"></a>

## FDNACalibDNAReader::GetSkinWeightsCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 115 · prototype

```
UE_API uint32 FDNACalibDNAReader::GetSkinWeightsCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55502)

<a id="sym-55952"></a>

## FDNACalibDNAReader::GetSkinWeightsValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 116 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetSkinWeightsValues(uint16 MeshIndex,uint32 VertexIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55503)

<a id="sym-55953"></a>

## FDNACalibDNAReader::GetSkinWeightsJointIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 117 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetSkinWeightsJointIndices(uint16 MeshIndex,uint32 VertexIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55504)

<a id="sym-55954"></a>

## FDNACalibDNAReader::GetBlendShapeTargetCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 118 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetBlendShapeTargetCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55505)

<a id="sym-55955"></a>

## FDNACalibDNAReader::GetBlendShapeChannelIndex

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 119 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetBlendShapeChannelIndex(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55506)

<a id="sym-55956"></a>

## FDNACalibDNAReader::GetBlendShapeTargetDeltaCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 120 · prototype

```
UE_API uint32 FDNACalibDNAReader::GetBlendShapeTargetDeltaCount(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55507)

<a id="sym-55957"></a>

## FDNACalibDNAReader::GetBlendShapeTargetDelta

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 121 · prototype

```
UE_API FVector FDNACalibDNAReader::GetBlendShapeTargetDelta(uint16 MeshIndex,uint16 BlendShapeTargetIndex,uint32 DeltaIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55508)

<a id="sym-55958"></a>

## FDNACalibDNAReader::GetBlendShapeTargetDeltaXs

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 122 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetBlendShapeTargetDeltaXs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55509)

<a id="sym-55959"></a>

## FDNACalibDNAReader::GetBlendShapeTargetDeltaYs

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 123 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetBlendShapeTargetDeltaYs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55510)

<a id="sym-55960"></a>

## FDNACalibDNAReader::GetBlendShapeTargetDeltaZs

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 124 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetBlendShapeTargetDeltaZs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55511)

<a id="sym-55961"></a>

## FDNACalibDNAReader::GetBlendShapeTargetVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 125 · prototype

```
UE_API TArrayView<const uint32> FDNACalibDNAReader::GetBlendShapeTargetVertexIndices(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55512)

<a id="sym-55962"></a>

## FDNACalibDNAReader::GetMLControlCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 127 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetMLControlCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55513)

Комментарий исходника

```
Machine Learned Behavior
```

<a id="sym-55963"></a>

## FDNACalibDNAReader::GetMLControlName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 128 · prototype

```
UE_API FString FDNACalibDNAReader::GetMLControlName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55514)

<a id="sym-55964"></a>

## FDNACalibDNAReader::GetNeuralNetworkCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 129 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetNeuralNetworkCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55515)

<a id="sym-55965"></a>

## FDNACalibDNAReader::GetNeuralNetworkIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 130 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetNeuralNetworkIndexListCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55516)

<a id="sym-55966"></a>

## FDNACalibDNAReader::GetNeuralNetworkIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 131 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetNeuralNetworkIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55517)

<a id="sym-55967"></a>

## FDNACalibDNAReader::GetMeshRegionCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 132 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetMeshRegionCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55518)

<a id="sym-55968"></a>

## FDNACalibDNAReader::GetMeshRegionName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 133 · prototype

```
UE_API FString FDNACalibDNAReader::GetMeshRegionName(uint16 MeshIndex,uint16 RegionIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55519)

<a id="sym-55969"></a>

## FDNACalibDNAReader::GetNeuralNetworkIndicesForMeshRegion

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 134 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetNeuralNetworkIndicesForMeshRegion(uint16 MeshIndex,uint16 RegionIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55520)

<a id="sym-55970"></a>

## FDNACalibDNAReader::GetNeuralNetworkInputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 135 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetNeuralNetworkInputIndices(uint16 NetIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55521)

<a id="sym-55971"></a>

## FDNACalibDNAReader::GetNeuralNetworkOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 136 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetNeuralNetworkOutputIndices(uint16 NetIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55522)

<a id="sym-55972"></a>

## FDNACalibDNAReader::GetNeuralNetworkLayerCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 137 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetNeuralNetworkLayerCount(uint16 NetIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55523)

<a id="sym-55973"></a>

## FDNACalibDNAReader::GetNeuralNetworkLayerActivationFunction

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 138 · prototype

```
UE_API EActivationFunction FDNACalibDNAReader::GetNeuralNetworkLayerActivationFunction(uint16 NetIndex,uint16 LayerIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55524)

<a id="sym-55974"></a>

## FDNACalibDNAReader::GetNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 139 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetNeuralNetworkLayerActivationFunctionParameters(uint16 NetIndex,uint16 LayerIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55525)

<a id="sym-55975"></a>

## FDNACalibDNAReader::GetNeuralNetworkLayerBiases

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 140 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetNeuralNetworkLayerBiases(uint16 NetIndex,uint16 LayerIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55526)

<a id="sym-55976"></a>

## FDNACalibDNAReader::GetNeuralNetworkLayerWeights

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 141 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetNeuralNetworkLayerWeights(uint16 NetIndex,uint16 LayerIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55527)

<a id="sym-55977"></a>

## FDNACalibDNAReader::GetJointTranslationRepresentation

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 143 · prototype

```
UE_API ETranslationRepresentation FDNACalibDNAReader::GetJointTranslationRepresentation(uint16 JointIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55528)

Комментарий исходника

```
JointBehaviorMetadataReader
```

<a id="sym-55978"></a>

## FDNACalibDNAReader::GetJointRotationRepresentation

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 144 · prototype

```
UE_API ERotationRepresentation FDNACalibDNAReader::GetJointRotationRepresentation(uint16 JointIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55529)

<a id="sym-55979"></a>

## FDNACalibDNAReader::GetJointScaleRepresentation

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 145 · prototype

```
UE_API EScaleRepresentation FDNACalibDNAReader::GetJointScaleRepresentation(uint16 JointIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55530)

<a id="sym-55980"></a>

## FDNACalibDNAReader::GetRBFPoseCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 147 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetRBFPoseCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55531)

Комментарий исходника

```
RBFBehavior
```

<a id="sym-55981"></a>

## FDNACalibDNAReader::GetRBFPoseName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 148 · prototype

```
UE_API FString FDNACalibDNAReader::GetRBFPoseName(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55532)

<a id="sym-55982"></a>

## FDNACalibDNAReader::GetRBFPoseJointOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 149 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetRBFPoseJointOutputIndices(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55533)

<a id="sym-55983"></a>

## FDNACalibDNAReader::GetRBFPoseBlendShapeChannelOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 150 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetRBFPoseBlendShapeChannelOutputIndices(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55534)

<a id="sym-55984"></a>

## FDNACalibDNAReader::GetRBFPoseAnimatedMapOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 151 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetRBFPoseAnimatedMapOutputIndices(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55535)

<a id="sym-55985"></a>

## FDNACalibDNAReader::GetRBFPoseJointOutputValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 152 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetRBFPoseJointOutputValues(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55536)

<a id="sym-55986"></a>

## FDNACalibDNAReader::GetRBFPoseScale

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 153 · prototype

```
UE_API float FDNACalibDNAReader::GetRBFPoseScale(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55537)

<a id="sym-55987"></a>

## FDNACalibDNAReader::GetRBFPoseControlCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 154 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetRBFPoseControlCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55538)

<a id="sym-55988"></a>

## FDNACalibDNAReader::GetRBFPoseControlName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 155 · prototype

```
UE_API FString FDNACalibDNAReader::GetRBFPoseControlName(uint16 PoseControlIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55539)

<a id="sym-55989"></a>

## FDNACalibDNAReader::GetRBFPoseInputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 156 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetRBFPoseInputControlIndices(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55540)

<a id="sym-55990"></a>

## FDNACalibDNAReader::GetRBFPoseOutputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 157 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetRBFPoseOutputControlIndices(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55541)

<a id="sym-55991"></a>

## FDNACalibDNAReader::GetRBFPoseOutputControlWeights

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 158 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetRBFPoseOutputControlWeights(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55542)

<a id="sym-55992"></a>

## FDNACalibDNAReader::GetRBFSolverCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 159 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetRBFSolverCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55543)

<a id="sym-55993"></a>

## FDNACalibDNAReader::GetRBFSolverIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 160 · prototype

```
UE_API uint16 FDNACalibDNAReader::GetRBFSolverIndexListCount() const
```

[Разбор связанной реализации](symbols-0056.md#sym-55544)

<a id="sym-55994"></a>

## FDNACalibDNAReader::GetRBFSolverIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 161 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetRBFSolverIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55545)

<a id="sym-55995"></a>

## FDNACalibDNAReader::GetRBFSolverName

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 162 · prototype

```
UE_API FString FDNACalibDNAReader::GetRBFSolverName(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55546)

<a id="sym-55996"></a>

## FDNACalibDNAReader::GetRBFSolverRawControlIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 163 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetRBFSolverRawControlIndices(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55547)

<a id="sym-55997"></a>

## FDNACalibDNAReader::GetRBFSolverPoseIndices

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 164 · prototype

```
UE_API TArrayView<const uint16> FDNACalibDNAReader::GetRBFSolverPoseIndices(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55548)

<a id="sym-55998"></a>

## FDNACalibDNAReader::GetRBFSolverRawControlValues

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 165 · prototype

```
UE_API TArrayView<const float> FDNACalibDNAReader::GetRBFSolverRawControlValues(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55549)

<a id="sym-55999"></a>

## FDNACalibDNAReader::GetRBFSolverType

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 166 · prototype

```
UE_API ERBFSolverType FDNACalibDNAReader::GetRBFSolverType(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55550)

<a id="sym-56000"></a>

## FDNACalibDNAReader::GetRBFSolverRadius

Plugins/Animation/DNACalib/Source/DNACalibModule/Public/DNACalibDNAReader.h, строка 167 · prototype

```
UE_API float FDNACalibDNAReader::GetRBFSolverRadius(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0056.md#sym-55551)

