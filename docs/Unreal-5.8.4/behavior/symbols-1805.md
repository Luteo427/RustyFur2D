# Записи 1804001–1805000

[По модулям](README.md) · [Предыдущий том](symbols-1804.md) · [Следующий том](symbols-1806.md)

<a id="sym-1804001"></a>

## Eigen::internal::operator /

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIntDiv.h, строка 255 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::operator /(const T & numerator,const TensorIntDivisor<T,div_gt_one> & divisor)
```

Возвращает результат divisor.divide с аргументами numerator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–257

```
256 Возвращает divisor.divide(numerator)
```

<a id="sym-1804002"></a>

## Eigen::TensorLayoutSwapOp::TensorLayoutSwapOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorLayoutSwap.h, строка 80 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorLayoutSwapOp::TensorLayoutSwapOp(const XprType & expr)
```

Границы Ctags · строки 80–81

```
81 Пустое тело функции.
```

<a id="sym-1804003"></a>

## Eigen::TensorLayoutSwapOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorLayoutSwap.h, строка 85 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorLayoutSwapOp::expression() const
```

AST · строки 85–85

```
85 Возвращает m_xpr
```

<a id="sym-1804004"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorLayoutSwap.h, строка 116 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 116–122

```
119 Цикл — for(int i = 0; i < NumDims; ++i)
120   Записывает в m_dimensions[i] значение m_impl.dimensions()[NumDims-1-i]
```

<a id="sym-1804005"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorLayoutSwap.h, строка 126 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_impl.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 126–128

```
127 Вызывает m_impl.bind(cgh)
```

<a id="sym-1804006"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorLayoutSwap.h, строка 137 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 137–137

```
137 Возвращает m_dimensions
```

<a id="sym-1804007"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorLayoutSwap.h, строка 139 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType data)
```

Возвращает результат m_impl.evalSubExprsIfNeeded с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–141

```
140 Возвращает m_impl.evalSubExprsIfNeeded(data)
```

<a id="sym-1804008"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorLayoutSwap.h, строка 142 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

Передаёт управление m_impl.cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 142–144

```
143 Вызывает m_impl.cleanup()
```

<a id="sym-1804009"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorLayoutSwap.h, строка 146 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

Возвращает результат m_impl.coeff с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает m_impl.coeff(index)
```

<a id="sym-1804010"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorLayoutSwap.h, строка 152 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST · строки 152–155

```
154 Возвращает m_impl.template packet<LoadMode>(index)
```

<a id="sym-1804011"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorLayoutSwap.h, строка 157 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

Возвращает результат m_impl.costPerCoeff с аргументами vectorized. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–159

```
158 Возвращает m_impl.costPerCoeff(vectorized)
```

<a id="sym-1804012"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorLayoutSwap.h, строка 161 · function

```
EIGEN_DEVICE_FUNC typename Storage::Type Eigen::TensorEvaluator::data() const
```

Границы Ctags · строки 161–163

```
162 Возвращает constCast(m_impl.data())
```

<a id="sym-1804013"></a>

## Eigen::TensorEvaluator::impl

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorLayoutSwap.h, строка 165 · function

```
const TensorEvaluator<ArgType,Device> & Eigen::TensorEvaluator::impl() const
```

Границы Ctags · строки 165–165

```
165 Возвращает m_impl
```

<a id="sym-1804014"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorLayoutSwap.h, строка 194 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 194–196

```
196 Пустое тело функции.
```

<a id="sym-1804015"></a>

## Eigen::TensorEvaluator::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorLayoutSwap.h, строка 203 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType & Eigen::TensorEvaluator::coeffRef(Index index)
```

Возвращает результат this->m_impl.coeffRef с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 203–206

```
205 Возвращает this->m_impl.coeffRef(index)
```

<a id="sym-1804016"></a>

## Eigen::TensorEvaluator::writePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorLayoutSwap.h, строка 208 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::writePacket(Index index,const PacketReturnType & x)
```

AST · строки 208–211

```
210 Вызывает this->m_impl.template writePacket<StoreMode>(index, x)
```

<a id="sym-1804017"></a>

## Eigen::TensorMap::TensorMap

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 80 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorMap::TensorMap(StoragePointerType dataPtr)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1804017)

<a id="sym-1804018"></a>

## Eigen::TensorMap::TensorMap

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 87 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorMap::TensorMap(StoragePointerType dataPtr,Index firstDimension,IndexTypes...otherDimensions)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1804018)

<a id="sym-1804019"></a>

## Eigen::TensorMap::TensorMap

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 93 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorMap::TensorMap(StoragePointerType dataPtr,Index firstDimension)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1804019)

<a id="sym-1804020"></a>

## Eigen::TensorMap::TensorMap

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 98 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorMap::TensorMap(StoragePointerType dataPtr,Index dim1,Index dim2)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1804020)

<a id="sym-1804021"></a>

## Eigen::TensorMap::TensorMap

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 102 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorMap::TensorMap(StoragePointerType dataPtr,Index dim1,Index dim2,Index dim3)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1804021)

<a id="sym-1804022"></a>

## Eigen::TensorMap::TensorMap

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 106 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorMap::TensorMap(StoragePointerType dataPtr,Index dim1,Index dim2,Index dim3,Index dim4)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1804022)

<a id="sym-1804023"></a>

## Eigen::TensorMap::TensorMap

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 110 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorMap::TensorMap(StoragePointerType dataPtr,Index dim1,Index dim2,Index dim3,Index dim4,Index dim5)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1804023)

<a id="sym-1804024"></a>

## Eigen::TensorMap::TensorMap

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 115 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorMap::TensorMap(StoragePointerType dataPtr,const array<Index,NumIndices> & dimensions)
```

Границы Ctags · строки 115–117

```
117 Пустое тело функции.
```

<a id="sym-1804025"></a>

## Eigen::TensorMap::TensorMap

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 120 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorMap::TensorMap(StoragePointerType dataPtr,const Dimensions & dimensions)
```

Границы Ctags · строки 120–122

```
122 Пустое тело функции.
```

<a id="sym-1804026"></a>

## Eigen::TensorMap::TensorMap

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 124 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorMap::TensorMap(PlainObjectType & tensor)
```

Границы Ctags · строки 124–126

```
126 Пустое тело функции.
```

<a id="sym-1804027"></a>

## Eigen::TensorMap::rank

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 129 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorMap::rank() const
```

Возвращает результат m_dimensions.rank без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает m_dimensions.rank()
```

<a id="sym-1804028"></a>

## Eigen::TensorMap::dimension

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 131 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorMap::dimension(Index n) const
```

Возвращает результат индексирования m_dimensions значением n. Проверка допустимости индекса внутри оператора [] зависит от типа m_dimensions.

AST · строки 131–131

```
131 Возвращает m_dimensions[n]
```

<a id="sym-1804029"></a>

## Eigen::TensorMap::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 133 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorMap::dimensions() const
```

Границы Ctags · строки 133–133

```
133 Возвращает m_dimensions
```

<a id="sym-1804030"></a>

## Eigen::TensorMap::size

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 135 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorMap::size() const
```

Возвращает результат m_dimensions.TotalSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает m_dimensions.TotalSize()
```

<a id="sym-1804031"></a>

## Eigen::TensorMap::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 137 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE StoragePointerType Eigen::TensorMap::data()
```

AST · строки 137–137

```
137 Возвращает m_data
```

<a id="sym-1804032"></a>

## Eigen::TensorMap::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 139 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE StoragePointerType Eigen::TensorMap::data() const
```

AST · строки 139–139

```
139 Возвращает m_data
```

<a id="sym-1804033"></a>

## Eigen::TensorMap::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 142 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE StorageRefType Eigen::TensorMap::operator ()(const array<Index,NumIndices> & indices) const
```

AST · строки 142–152

```
145 Если (PlainObjectType::Options&RowMajor)
146   Объявляет — const Index index = m_dimensions.IndexOfRowMajor(indices);
147   Возвращает m_data[index]
148 Иначе
149   Объявляет — const Index index = m_dimensions.IndexOfColMajor(indices);
150   Возвращает m_data[index]
```

<a id="sym-1804034"></a>

## Eigen::TensorMap::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 155 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE StorageRefType Eigen::TensorMap::operator ()() const
```

AST с фрагментами · строки 155–159

```
157 Вызывает EIGEN_STATIC_ASSERT(NumIndices == 0, YOU_MADE_A_PROGRAMMING_MISTAKE)
158 Возвращает m_data[0]
```

<a id="sym-1804035"></a>

## Eigen::TensorMap::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 162 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE StorageRefType Eigen::TensorMap::operator ()(Index index) const
```

AST · строки 162–166

```
164 Вызывает eigen_internal_assert(index >= 0 && index < size())
165 Возвращает m_data[index]
```

<a id="sym-1804036"></a>

## Eigen::TensorMap::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 170 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE StorageRefType Eigen::TensorMap::operator ()(Index firstIndex,Index secondIndex,IndexTypes...otherIndices) const
```

AST с фрагментами · строки 170–181

```
172 Вызывает EIGEN_STATIC_ASSERT(sizeof...(otherIndices) + 2 == NumIndices, YOU_MADE_A_PROGRAMMING_MISTAKE)
173 Вызывает eigen_assert(internal::all((Eigen::NumTraits<Index>::highest() >= otherIndices)...))
174 Если (PlainObjectType::Options&RowMajor)
175   Объявляет — const Index index = m_dimensions.IndexOfRowMajor(array<Index, NumIndices>{{firstIndex, secondIndex, otherIndices...}});
176   Возвращает m_data[index]
177 Иначе
178   Объявляет — const Index index = m_dimensions.IndexOfColMajor(array<Index, NumIndices>{{firstIndex, secondIndex, otherIndices...}});
179   Возвращает m_data[index]
```

<a id="sym-1804037"></a>

## Eigen::TensorMap::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 184 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE StorageRefType Eigen::TensorMap::operator ()(Index i0,Index i1) const
```

AST · строки 184–193

```
186 Если (PlainObjectType::Options&RowMajor)
187   Объявляет — const Index index = i1 + i0 * m_dimensions[1];
188   Возвращает m_data[index]
189 Иначе
190   Объявляет — const Index index = i0 + i1 * m_dimensions[0];
191   Возвращает m_data[index]
```

<a id="sym-1804038"></a>

## Eigen::TensorMap::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 195 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE StorageRefType Eigen::TensorMap::operator ()(Index i0,Index i1,Index i2) const
```

AST · строки 195–204

```
197 Если (PlainObjectType::Options&RowMajor)
198   Объявляет — const Index index = i2 + m_dimensions[2] * (i1 + m_dimensions[1] * i0);
199   Возвращает m_data[index]
200 Иначе
201   Объявляет — const Index index = i0 + m_dimensions[0] * (i1 + m_dimensions[1] * i2);
202   Возвращает m_data[index]
```

<a id="sym-1804039"></a>

## Eigen::TensorMap::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 206 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE StorageRefType Eigen::TensorMap::operator ()(Index i0,Index i1,Index i2,Index i3) const
```

AST · строки 206–215

```
208 Если (PlainObjectType::Options&RowMajor)
209   Объявляет — const Index index = i3 + m_dimensions[3] * (i2 + m_dimensions[2] * (i1 + m_dimensions[1] * i0));
210   Возвращает m_data[index]
211 Иначе
212   Объявляет — const Index index = i0 + m_dimensions[0] * (i1 + m_dimensions[1] * (i2 + m_dimensions[2] * i3));
213   Возвращает m_data[index]
```

<a id="sym-1804040"></a>

## Eigen::TensorMap::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 217 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE StorageRefType Eigen::TensorMap::operator ()(Index i0,Index i1,Index i2,Index i3,Index i4) const
```

AST · строки 217–226

```
219 Если (PlainObjectType::Options&RowMajor)
220   Объявляет — const Index index = i4 + m_dimensions[4] * (i3 + m_dimensions[3] * (i2 + m_dimensions[2] * (i1 + m_dimensions[1] * i0)));
221   Возвращает m_data[index]
222 Иначе
223   Объявляет — const Index index = i0 + m_dimensions[0] * (i1 + m_dimensions[1] * (i2 + m_dimensions[2] * (i3 + m_dimensions[3] * i4)));
224   Возвращает m_data[index]
```

<a id="sym-1804041"></a>

## Eigen::TensorMap::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 230 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE StorageRefType Eigen::TensorMap::operator ()(const array<Index,NumIndices> & indices)
```

AST · строки 230–240

```
233 Если (PlainObjectType::Options&RowMajor)
234   Объявляет — const Index index = m_dimensions.IndexOfRowMajor(indices);
235   Возвращает m_data[index]
236 Иначе
237   Объявляет — const Index index = m_dimensions.IndexOfColMajor(indices);
238   Возвращает m_data[index]
```

<a id="sym-1804042"></a>

## Eigen::TensorMap::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 243 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE StorageRefType Eigen::TensorMap::operator ()()
```

AST с фрагментами · строки 243–247

```
245 Вызывает EIGEN_STATIC_ASSERT(NumIndices == 0, YOU_MADE_A_PROGRAMMING_MISTAKE)
246 Возвращает m_data[0]
```

<a id="sym-1804043"></a>

## Eigen::TensorMap::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 250 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE StorageRefType Eigen::TensorMap::operator ()(Index index)
```

AST · строки 250–254

```
252 Вызывает eigen_internal_assert(index >= 0 && index < size())
253 Возвращает m_data[index]
```

<a id="sym-1804044"></a>

## Eigen::TensorMap::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 258 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE StorageRefType Eigen::TensorMap::operator ()(Index firstIndex,Index secondIndex,IndexTypes...otherIndices)
```

AST · строки 258–270

```
260 Операция — static_assert(sizeof...(otherIndices) + 2 == NumIndices || NumIndices == Dynamic, "Number of indices used to access a tensor coefficient must be equal to the rank of the tensor.");
261 Вызывает eigen_assert(internal::all((Eigen::NumTraits<Index>::highest() >= otherIndices)...))
262 Объявляет — const std::size_t NumDims = sizeof...(otherIndices) + 2;
263 Если (PlainObjectType::Options&RowMajor)
264   Объявляет — const Index index = m_dimensions.IndexOfRowMajor(array<Index, NumDims>{{firstIndex, secondIndex, otherIndices...}});
265   Возвращает m_data[index]
266 Иначе
267   Объявляет — const Index index = m_dimensions.IndexOfColMajor(array<Index, NumDims>{{firstIndex, secondIndex, otherIndices...}});
268   Возвращает m_data[index]
```

<a id="sym-1804045"></a>

## Eigen::TensorMap::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 273 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE StorageRefType Eigen::TensorMap::operator ()(Index i0,Index i1)
```

AST · строки 273–282

```
275 Если (PlainObjectType::Options&RowMajor)
276   Объявляет — const Index index = i1 + i0 * m_dimensions[1];
277   Возвращает m_data[index]
278 Иначе
279   Объявляет — const Index index = i0 + i1 * m_dimensions[0];
280   Возвращает m_data[index]
```

<a id="sym-1804046"></a>

## Eigen::TensorMap::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 284 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE StorageRefType Eigen::TensorMap::operator ()(Index i0,Index i1,Index i2)
```

AST · строки 284–293

```
286 Если (PlainObjectType::Options&RowMajor)
287   Объявляет — const Index index = i2 + m_dimensions[2] * (i1 + m_dimensions[1] * i0);
288   Возвращает m_data[index]
289 Иначе
290   Объявляет — const Index index = i0 + m_dimensions[0] * (i1 + m_dimensions[1] * i2);
291   Возвращает m_data[index]
```

<a id="sym-1804047"></a>

## Eigen::TensorMap::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 295 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE StorageRefType Eigen::TensorMap::operator ()(Index i0,Index i1,Index i2,Index i3)
```

AST · строки 295–304

```
297 Если (PlainObjectType::Options&RowMajor)
298   Объявляет — const Index index = i3 + m_dimensions[3] * (i2 + m_dimensions[2] * (i1 + m_dimensions[1] * i0));
299   Возвращает m_data[index]
300 Иначе
301   Объявляет — const Index index = i0 + m_dimensions[0] * (i1 + m_dimensions[1] * (i2 + m_dimensions[2] * i3));
302   Возвращает m_data[index]
```

<a id="sym-1804048"></a>

## Eigen::TensorMap::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMap.h, строка 306 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE StorageRefType Eigen::TensorMap::operator ()(Index i0,Index i1,Index i2,Index i3,Index i4)
```

AST · строки 306–315

```
308 Если (PlainObjectType::Options&RowMajor)
309   Объявляет — const Index index = i4 + m_dimensions[4] * (i3 + m_dimensions[3] * (i2 + m_dimensions[2] * (i1 + m_dimensions[1] * i0)));
310   Возвращает m_data[index]
311 Иначе
312   Объявляет — const Index index = i0 + m_dimensions[0] * (i1 + m_dimensions[1] * (i2 + m_dimensions[2] * (i3 + m_dimensions[3] * i4)));
313   Возвращает m_data[index]
```

<a id="sym-1804049"></a>

## Eigen::choose

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 18 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE const T1 & Eigen::choose(Cond<true>,const T1 & first,const T2 &)
```

Границы Ctags · строки 18–20

```
19 Возвращает first
```

<a id="sym-1804050"></a>

## Eigen::choose

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 23 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE const T2 & Eigen::choose(Cond<false>,const T1 &,const T2 & second)
```

Границы Ctags · строки 23–25

```
24 Возвращает second
```

<a id="sym-1804051"></a>

## Eigen::divup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 30 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::divup(const X x,const Y y)
```

AST · строки 30–32

```
31 Возвращает static_cast<T>((x + y - 1) / y)
```

<a id="sym-1804052"></a>

## Eigen::divup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 36 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::divup(const T x,const T y)
```

AST · строки 36–38

```
37 Возвращает static_cast<T>((x + y - 1) / y)
```

<a id="sym-1804053"></a>

## Eigen::TensorSycl::internal::static_for::loop

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 106 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorSycl::internal::static_for::loop(UnaryOperator op)
```

AST · строки 106–110

```
107 Вызывает op(start)
108 Вызывает static_for<Index, StepOp<Index, start, step>::Value, end, step, StepOp>::loop(op)
```

<a id="sym-1804054"></a>

## Eigen::TensorSycl::internal::static_for::loop

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 116 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorSycl::internal::static_for::loop(UnaryOperator)
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-1804055"></a>

## Eigen::TensorSycl::internal::roundUp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 131 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Index Eigen::TensorSycl::internal::roundUp(Index x,Index y)
```

AST · строки 131–133

```
132 Возвращает ((((x) + (y)-1) / (y)) * (y))
```

<a id="sym-1804056"></a>

## Eigen::Tuple::Tuple

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 220 · function

```
EIGEN_CONSTEXPR EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Tuple::Tuple()
```

AST · строки 220–220

```
220 Инициализирует — : first(), second()
220 Пустое тело функции.
```

<a id="sym-1804057"></a>

## Eigen::Tuple::Tuple

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 223 · function

```
EIGEN_CONSTEXPR EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Tuple::Tuple(const U & f,const V & s)
```

AST · строки 223–223

```
223 Инициализирует — : first(f), second(s)
223 Пустое тело функции.
```

<a id="sym-1804058"></a>

## Eigen::Tuple::swap

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 226 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::Tuple::swap(Tuple & rhs)
```

AST · строки 226–230

```
227 Объявляет — using numext::swap;
228 Вызывает swap(first, rhs.first)
229 Вызывает swap(second, rhs.second)
```

<a id="sym-1804059"></a>

## Eigen::operator ==

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 235 · function

```
EIGEN_CONSTEXPR EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::operator ==(const Tuple<U,V> & x,const Tuple<U,V> & y)
```

AST · строки 235–237

```
236 Возвращает (x.first == y.first && x.second == y.second)
```

<a id="sym-1804060"></a>

## Eigen::operator !=

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 241 · function

```
EIGEN_CONSTEXPR EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::operator !=(const Tuple<U,V> & x,const Tuple<U,V> & y)
```

AST · строки 241–243

```
242 Возвращает !(x == y)
```

<a id="sym-1804061"></a>

## Eigen::IndexPair::IndexPair

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 248 · function

```
EIGEN_CONSTEXPR EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Eigen::IndexPair::IndexPair()
```

Границы Ctags · строки 248–248

```
248 Пустое тело функции.
```

<a id="sym-1804062"></a>

## Eigen::IndexPair::IndexPair

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 249 · function

```
EIGEN_CONSTEXPR EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Eigen::IndexPair::IndexPair(Idx f,Idx s)
```

Границы Ctags · строки 249–249

```
249 Пустое тело функции.
```

<a id="sym-1804063"></a>

## Eigen::IndexPair::set

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 251 · function

```
EIGEN_DEVICE_FUNC void Eigen::IndexPair::set(IndexPair<Idx> val)
```

AST · строки 251–254

```
252 Записывает в first значение val.first
253 Записывает в second значение val.second
```

<a id="sym-1804064"></a>

## Eigen::internal::customIndices2Array

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 266 · function

```
EIGEN_CONSTEXPR EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE array<Index,sizeof...(Is)> Eigen::internal::customIndices2Array(IndexType & idx,numeric_list<Index,Is...>)
```

AST · строки 266–268

```
267 Возвращает { idx[Is]... }
```

<a id="sym-1804065"></a>

## Eigen::internal::customIndices2Array

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 271 · function

```
EIGEN_CONSTEXPR EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE array<Index,0> Eigen::internal::customIndices2Array(IndexType &,numeric_list<Index>)
```

AST · строки 271–273

```
272 Возвращает array<Index, 0>()
```

<a id="sym-1804066"></a>

## Eigen::internal::customIndices2Array

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 278 · function

```
EIGEN_CONSTEXPR EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE array<Index,NumIndices> Eigen::internal::customIndices2Array(IndexType & idx)
```

Возвращает результат customIndices2Array с аргументами idx, typename gen_numeric_list<Index, NumIndices>::type{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 278–280

```
279 Возвращает customIndices2Array(idx, typename gen_numeric_list<Index, NumIndices>::type{})
```

<a id="sym-1804067"></a>

## Eigen::internal::is_base_of::Host::operator BB*

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 293 · prototype

```
Eigen::internal::is_base_of::Host::operator BB*() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1804068"></a>

## Eigen::internal::is_base_of::Host::operator DD*

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 294 · prototype

```
Eigen::internal::is_base_of::Host::operator DD*()
```

Реализация для этой записи пока не установлена.

<a id="sym-1804069"></a>

## Eigen::internal::is_base_of::check

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 298 · prototype

```
yes Eigen::internal::is_base_of::check(D *,T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804070"></a>

## Eigen::internal::is_base_of::check

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMeta.h, строка 299 · prototype

```
no Eigen::internal::is_base_of::check(B *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804071"></a>

## Eigen::TensorReshapingOp::TensorReshapingOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 64 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorReshapingOp::TensorReshapingOp(const XprType & expr,const NewDimensions & dims)
```

Границы Ctags · строки 64–65

```
65 Пустое тело функции.
```

<a id="sym-1804072"></a>

## Eigen::TensorReshapingOp::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 68 · function

```
EIGEN_DEVICE_FUNC const NewDimensions & Eigen::TensorReshapingOp::dimensions() const
```

Границы Ctags · строки 68–68

```
68 Возвращает m_dims
```

<a id="sym-1804073"></a>

## Eigen::TensorReshapingOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 72 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorReshapingOp::expression() const
```

AST · строки 72–72

```
72 Возвращает m_xpr
```

<a id="sym-1804074"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 145 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 145–151

```
150 Вызывает eigen_assert(internal::array_prod(m_impl.dimensions()) == internal::array_prod(op.dimensions()))
```

<a id="sym-1804075"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 153 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 153–153

```
153 Возвращает m_dimensions
```

<a id="sym-1804076"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 157 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::evalSubExprsIfNeededAsync(EvaluatorPointerType data,EvalSubExprsCallback done)
```

AST · строки 157–160

```
159 Вызывает m_impl.evalSubExprsIfNeededAsync(data, std::move(done))
```

<a id="sym-1804077"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 163 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType data)
```

Возвращает результат m_impl.evalSubExprsIfNeeded с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–165

```
164 Возвращает m_impl.evalSubExprsIfNeeded(data)
```

<a id="sym-1804078"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 166 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

Передаёт управление m_impl.cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 166–168

```
167 Вызывает m_impl.cleanup()
```

<a id="sym-1804079"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 170 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

Возвращает результат m_impl.coeff с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает m_impl.coeff(index)
```

<a id="sym-1804080"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 176 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST · строки 176–179

```
178 Возвращает m_impl.template packet<LoadMode>(index)
```

<a id="sym-1804081"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 181 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

Возвращает результат m_impl.costPerCoeff с аргументами vectorized. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–183

```
182 Возвращает m_impl.costPerCoeff(vectorized)
```

<a id="sym-1804082"></a>

## Eigen::TensorEvaluator::getResourceRequirements

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 186 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE internal::TensorBlockResourceRequirements Eigen::TensorEvaluator::getResourceRequirements() const
```

Возвращает результат internal::TensorBlockResourceRequirements::any без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–188

```
187 Возвращает internal::TensorBlockResourceRequirements::any()
```

<a id="sym-1804083"></a>

## Eigen::TensorEvaluator::block

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 200 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorBlock Eigen::TensorEvaluator::block(TensorBlockDesc & desc,TensorBlockScratch & scratch,bool=false) const
```

AST · строки 200–218

```
202 Вызывает eigen_assert(m_impl.data() != NULL)
203 Вызывает eigen_assert((kind == Runtime) || (kind == OneByN && desc.dimensions()[0] == 1) || (kind == NByOne && desc.dimensions()[1] == 1))
207 Если (kind == OneByN || kind == NByOne)
210   Возвращает TensorBlock(internal::TensorBlockKind::kView, m_impl.data() + desc.offset(), desc.dimensions())
212 Иначе
215   Возвращает TensorBlock::materialize(m_impl.data(), m_dimensions, desc, scratch)
```

<a id="sym-1804084"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 220 · function

```
EIGEN_DEVICE_FUNC typename Storage::Type Eigen::TensorEvaluator::data() const
```

Границы Ctags · строки 220–222

```
221 Возвращает constCast(m_impl.data())
```

<a id="sym-1804085"></a>

## Eigen::TensorEvaluator::impl

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 224 · function

```
EIGEN_DEVICE_FUNC const TensorEvaluator<ArgType,Device> & Eigen::TensorEvaluator::impl() const
```

Границы Ctags · строки 224–224

```
224 Возвращает m_impl
```

<a id="sym-1804086"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 228 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_impl.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 228–230

```
229 Вызывает m_impl.bind(cgh)
```

<a id="sym-1804087"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 258 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 258–260

```
260 Пустое тело функции.
```

<a id="sym-1804088"></a>

## Eigen::TensorEvaluator::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 272 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType & Eigen::TensorEvaluator::coeffRef(Index index)
```

Возвращает результат this->m_impl.coeffRef с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 272–275

```
274 Возвращает this->m_impl.coeffRef(index)
```

<a id="sym-1804089"></a>

## Eigen::TensorEvaluator::writePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 278 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::writePacket(Index index,const PacketReturnType & x)
```

AST · строки 278–281

```
280 Вызывает this->m_impl.template writePacket<StoreMode>(index, x)
```

<a id="sym-1804090"></a>

## Eigen::TensorEvaluator::writeBlock

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 284 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::writeBlock(const TensorBlockDesc & desc,const TensorBlock & block)
```

AST · строки 284–298

```
286 Вызывает assert(this->m_impl.data() != NULL)
288 Операция — typedef typename TensorBlock::XprType TensorBlockExpr;
289 Операция — typedef internal::TensorBlockAssignment< Scalar, TensorEvaluator::NumOutputDims, TensorBlockExpr, Index> TensorBlockAssign;
293 Вызывает TensorBlockAssign::Run( TensorBlockAssign::target(desc.dimensions(), internal::strides<Layout>(this->dimensions()), this->m_impl.data(), desc.offset()), block.expr())
```

<a id="sym-1804091"></a>

## Eigen::TensorSlicingOp::TensorSlicingOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 351 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorSlicingOp::TensorSlicingOp(const XprType & expr,const StartIndices & indices,const Sizes & sizes)
```

Границы Ctags · строки 351–352

```
352 Пустое тело функции.
```

<a id="sym-1804092"></a>

## Eigen::TensorSlicingOp::startIndices

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 355 · function

```
EIGEN_DEVICE_FUNC const StartIndices & Eigen::TensorSlicingOp::startIndices() const
```

Границы Ctags · строки 355–355

```
355 Возвращает m_indices
```

<a id="sym-1804093"></a>

## Eigen::TensorSlicingOp::sizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 357 · function

```
EIGEN_DEVICE_FUNC const Sizes & Eigen::TensorSlicingOp::sizes() const
```

Границы Ctags · строки 357–357

```
357 Возвращает m_sizes
```

<a id="sym-1804094"></a>

## Eigen::TensorSlicingOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 361 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorSlicingOp::expression() const
```

AST · строки 361–361

```
361 Возвращает m_xpr
```

<a id="sym-1804095"></a>

## Eigen::__anon1322753f0311::MemcpyTriggerForSlicing::MemcpyTriggerForSlicing

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 375 · function

```
EIGEN_DEVICE_FUNC Eigen::__anon1322753f0311::MemcpyTriggerForSlicing::MemcpyTriggerForSlicing(const Device & device)
```

Границы Ctags · строки 375–375

```
375 Пустое тело функции.
```

<a id="sym-1804096"></a>

## Eigen::__anon1322753f0311::MemcpyTriggerForSlicing::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 376 · function

```
EIGEN_DEVICE_FUNC bool Eigen::__anon1322753f0311::MemcpyTriggerForSlicing::operator ()(Index total,Index contiguous) const
```

AST · строки 376–379

```
377 Объявляет — const bool prefer_block_evaluation = BlockAccess && total > 32*1024;
378 Возвращает !prefer_block_evaluation && contiguous > threshold_
```

<a id="sym-1804097"></a>

## Eigen::__anon1322753f0311::MemcpyTriggerForSlicing::MemcpyTriggerForSlicing

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 389 · function

```
EIGEN_DEVICE_FUNC Eigen::__anon1322753f0311::MemcpyTriggerForSlicing::MemcpyTriggerForSlicing(const GpuDevice &)
```

AST · строки 389–389

```
389 Пустое тело функции.
```

<a id="sym-1804098"></a>

## Eigen::__anon1322753f0311::MemcpyTriggerForSlicing::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 390 · function

```
EIGEN_DEVICE_FUNC bool Eigen::__anon1322753f0311::MemcpyTriggerForSlicing::operator ()(Index,Index contiguous) const
```

AST · строки 390–390

```
390 Возвращает contiguous > 4*1024*1024
```

<a id="sym-1804099"></a>

## Eigen::__anon1322753f0311::MemcpyTriggerForSlicing::MemcpyTriggerForSlicing

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 398 · function

```
EIGEN_DEVICE_FUNC Eigen::__anon1322753f0311::MemcpyTriggerForSlicing::MemcpyTriggerForSlicing(const SyclDevice &)
```

AST · строки 398–398

```
398 Пустое тело функции.
```

<a id="sym-1804100"></a>

## Eigen::__anon1322753f0311::MemcpyTriggerForSlicing::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 399 · function

```
EIGEN_DEVICE_FUNC bool Eigen::__anon1322753f0311::MemcpyTriggerForSlicing::operator ()(Index,Index contiguous) const
```

AST · строки 399–399

```
399 Возвращает contiguous > 4*1024*1024
```

<a id="sym-1804101"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 446 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 446–489

```
449 Записывает в m_is_identity значение true
450 Цикл — for (int i = 0; i < internal::array_size<Dimensions>::value; ++i)
451   Вызывает eigen_assert(m_impl.dimensions()[i] >= op.sizes()[i] + op.startIndices()[i])
453   Если (m_impl.dimensions()[i] != op.sizes()[i] || op.startIndices()[i] != 0)
455     Записывает в m_is_identity значение false
460 Если (NumDims == 0)
460   Завершает вызов без значения
462 Объявляет — const typename TensorEvaluator<ArgType, Device>::Dimensions& input_dims = m_impl.dimensions();
463 Объявляет — const Sizes& output_dims = op.sizes();
464 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
465   Записывает в m_inputStrides[0] значение 1
466   Цикл — for (int i = 1; i < NumDims; ++i)
467     Записывает в m_inputStrides[i] значение m_inputStrides[i-1] * input_dims[i-1]
471   Записывает в m_outputStrides[0] значение 1
472   Цикл — for (int i = 1; i < NumDims; ++i)
473     Записывает в m_outputStrides[i] значение m_outputStrides[i-1] * output_dims[i-1]
474     Записывает в m_fastOutputStrides[i] значение internal::TensorIntDivisor<Index>(m_outputStrides[i] > 0 ? m_outputStrides[i] : 1)
476 Иначе
477   Записывает в m_inputStrides[NumDims-1] значение 1
478   Цикл — for (int i = NumDims - 2; i >= 0; --i)
479     Записывает в m_inputStrides[i] значение m_inputStrides[i+1] * input_dims[i+1]
483   Записывает в m_outputStrides[NumDims-1] значение 1
484   Цикл — for (int i = NumDims - 2; i >= 0; --i)
485     Записывает в m_outputStrides[i] значение m_outputStrides[i+1] * output_dims[i+1]
486     Записывает в m_fastOutputStrides[i] значение internal::TensorIntDivisor<Index>(m_outputStrides[i] > 0 ? m_outputStrides[i] : 1)
```

<a id="sym-1804102"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 491 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 491–491

```
491 Возвращает m_dimensions
```

<a id="sym-1804103"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 493 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType data)
```

AST · строки 493–525

```
494 Вызывает m_impl.evalSubExprsIfNeeded(NULL)
495 Если (!NumTraits<typename internal::remove_const<Scalar>::type>::RequireInitialization && data && m_impl.data())
497   Объявляет — Index contiguous_values = 1;
498   Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
499     Цикл — for (int i = 0; i < NumDims; ++i)
500       Обновляет contiguous_values операцией *= с dimensions()[i]
501       Если (dimensions()[i] != m_impl.dimensions()[i])
502         Выходит из ближайшего цикла или switch — break;
505   Иначе
506     Цикл — for (int i = NumDims-1; i >= 0; --i)
507       Обновляет contiguous_values операцией *= с dimensions()[i]
508       Если (dimensions()[i] != m_impl.dimensions()[i])
509         Выходит из ближайшего цикла или switch — break;
514   Объявляет — const MemcpyTriggerForSlicing<Index, Device, BlockAccess> trigger(m_device);
515   Если (trigger(internal::array_prod(dimensions()), contiguous_values))
516     Объявляет — EvaluatorPointerType src = (EvaluatorPointerType)m_impl.data();
517     Цикл — for (Index i = 0; i < internal::array_prod(dimensions()); i += contiguous_values)
518       Объявляет — Index offset = srcCoeff(i);
519       Вызывает m_device.memcpy((void*)(m_device.get(data + i)), m_device.get(src+offset), contiguous_values * sizeof(Scalar))
521     Возвращает false
524 Возвращает true
```

<a id="sym-1804104"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 529 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::evalSubExprsIfNeededAsync(EvaluatorPointerType,EvalSubExprsCallback done)
```

AST · строки 529–532

```
531 Вызывает m_impl.evalSubExprsIfNeededAsync(nullptr, [done](bool) { done(true); })
```

<a id="sym-1804105"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anon1322753f0502

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 531 · function

```
Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anon1322753f0502(bool)
```

Лямбда AST · строки 531–531

```
531 Захват лямбды — [done]
531 Вызывает done(true)
```

<a id="sym-1804106"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 535 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

Передаёт управление m_impl.cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 535–537

```
536 Вызывает m_impl.cleanup()
```

<a id="sym-1804107"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 539 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST · строки 539–546

```
541 Если (m_is_identity)
542   Возвращает m_impl.coeff(index)
543 Иначе
544   Возвращает m_impl.coeff(srcCoeff(index))
```

<a id="sym-1804108"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 549 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST с фрагментами · строки 549–601

```
551 Объявляет — const int packetSize = PacketType<CoeffReturnType, Device>::size;
552 Вызывает EIGEN_STATIC_ASSERT((packetSize > 1), YOU_MADE_A_PROGRAMMING_MISTAKE)
553 Вызывает eigen_assert(index+packetSize-1 < internal::array_prod(dimensions()))
555 Если (m_is_identity)
556   Возвращает m_impl.template packet<LoadMode>(index)
559 Объявляет — Index inputIndices[] = {0, 0};
560 Объявляет — Index indices[] = {index, index + packetSize - 1};
561 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
562   Объявляет — EIGEN_UNROLL_LOOP for (int i = NumDims - 1;
563   Операция — i > 0
563   Фрагмент с неоднозначным синтаксисом — --i)
564   Объявляет — const Index idx0 = indices[0] / m_fastOutputStrides[i];
565   Объявляет — const Index idx1 = indices[1] / m_fastOutputStrides[i];
566   Обновляет inputIndices[0] операцией += с (idx0 + m_offsets[i]) * m_inputStrides[i]
567   Обновляет inputIndices[1] операцией += с (idx1 + m_offsets[i]) * m_inputStrides[i]
568   Обновляет indices[0] операцией -= с idx0 * m_outputStrides[i]
569   Обновляет indices[1] операцией -= с idx1 * m_outputStrides[i]
571   Обновляет inputIndices[0] операцией += с (indices[0] + m_offsets[0])
572   Обновляет inputIndices[1] операцией += с (indices[1] + m_offsets[0])
573 Иначе
574   Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
575   Операция — i < NumDims - 1
575   Фрагмент с неоднозначным синтаксисом — ++i)
576   Объявляет — const Index idx0 = indices[0] / m_fastOutputStrides[i];
577   Объявляет — const Index idx1 = indices[1] / m_fastOutputStrides[i];
578   Обновляет inputIndices[0] операцией += с (idx0 + m_offsets[i]) * m_inputStrides[i]
579   Обновляет inputIndices[1] операцией += с (idx1 + m_offsets[i]) * m_inputStrides[i]
580   Обновляет indices[0] операцией -= с idx0 * m_outputStrides[i]
581   Обновляет indices[1] операцией -= с idx1 * m_outputStrides[i]
583   Обновляет inputIndices[0] операцией += с (indices[0] + m_offsets[NumDims-1])
584   Обновляет inputIndices[1] операцией += с (indices[1] + m_offsets[NumDims-1])
586 Если (inputIndices[1] - inputIndices[0] == packetSize - 1)
587   Объявляет — PacketReturnType rslt = m_impl.template packet<Unaligned>(inputIndices[0]);
588   Возвращает rslt
590 Иначе
591   Объявляет — EIGEN_ALIGN_MAX typename internal::remove_const<CoeffReturnType>::type values[packetSize];
592   Записывает в values[0] значение m_impl.coeff(inputIndices[0])
593   Записывает в values[packetSize-1] значение m_impl.coeff(inputIndices[1])
594   Объявляет — EIGEN_UNROLL_LOOP for (int i = 1;
595   Операция — i < packetSize-1
595   Фрагмент с неоднозначным синтаксисом — ++i)
596   Записывает в values[i] значение coeff(index+i)
598   Объявляет — PacketReturnType rslt = internal::pload<PacketReturnType>(values);
599   Возвращает rslt
```

<a id="sym-1804109"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 603 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 603–605

```
604 Возвращает m_impl.costPerCoeff(vectorized) + TensorOpCost(0, 0, m_is_identity ? 1 : NumDims)
```

<a id="sym-1804110"></a>

## Eigen::TensorEvaluator::getResourceRequirements

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 608 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE internal::TensorBlockResourceRequirements Eigen::TensorEvaluator::getResourceRequirements() const
```

AST · строки 608–613

```
609 Объявляет — const size_t target_size = m_device.lastLevelCacheSize();
610 Возвращает internal::TensorBlockResourceRequirements::merge( internal::TensorBlockResourceRequirements::skewed<Scalar>(target_size), m_impl.getResourceRequirements())
```

<a id="sym-1804111"></a>

## Eigen::TensorEvaluator::block

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 616 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorBlock Eigen::TensorEvaluator::block(TensorBlockDesc & desc,TensorBlockScratch & scratch,bool=false) const
```

AST · строки 616–622

```
618 Объявляет — TensorBlockDesc arg_desc = desc.WithOffset(srcCoeff(desc.offset()));
619 Объявляет — TensorBlock block = m_impl.block(arg_desc, scratch);
620 Если (!arg_desc.HasDestinationBuffer())
620   Вызывает desc.DropDestinationBuffer()
621 Возвращает block
```

<a id="sym-1804112"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 624 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename Storage::Type Eigen::TensorEvaluator::data() const
```

Границы Ctags · строки 624–658

```
625 Объявляет — typename Storage::Type result = constCast(m_impl.data());
626 Если (result)
627   Объявляет — Index offset = 0;
628   Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
629     Цикл — for (int i = 0; i < NumDims; ++i)
630       Если (m_dimensions[i] != m_impl.dimensions()[i])
631         Обновляет offset операцией += с m_offsets[i] * m_inputStrides[i]
632         Цикл — for (int j = i+1; j < NumDims; ++j)
633           Если (m_dimensions[j] > 1)
634             Возвращает NULL
636           Обновляет offset операцией += с m_offsets[j] * m_inputStrides[j]
638         Выходит из ближайшего цикла или switch — break;
641   Иначе
642     Цикл — for (int i = NumDims - 1; i >= 0; --i)
643       Если (m_dimensions[i] != m_impl.dimensions()[i])
644         Обновляет offset операцией += с m_offsets[i] * m_inputStrides[i]
645         Цикл — for (int j = i-1; j >= 0; --j)
646           Если (m_dimensions[j] > 1)
647             Возвращает NULL
649           Обновляет offset операцией += с m_offsets[j] * m_inputStrides[j]
651         Выходит из ближайшего цикла или switch — break;
655   Возвращает result + offset
657 Возвращает NULL
```

<a id="sym-1804113"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 661 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_impl.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 661–663

```
662 Вызывает m_impl.bind(cgh)
```

<a id="sym-1804114"></a>

## Eigen::TensorEvaluator::srcCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 667 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::srcCoeff(Index index) const
```

AST с фрагментами · строки 667–688

```
669 Объявляет — Index inputIndex = 0;
670 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
671   Объявляет — EIGEN_UNROLL_LOOP for (int i = NumDims - 1;
672   Операция — i > 0
672   Фрагмент с неоднозначным синтаксисом — --i)
673   Объявляет — const Index idx = index / m_fastOutputStrides[i];
674   Обновляет inputIndex операцией += с (idx + m_offsets[i]) * m_inputStrides[i]
675   Обновляет index операцией -= с idx * m_outputStrides[i]
677   Обновляет inputIndex операцией += с (index + m_offsets[0])
678 Иначе
679   Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
680   Операция — i < NumDims - 1
680   Фрагмент с неоднозначным синтаксисом — ++i)
681   Объявляет — const Index idx = index / m_fastOutputStrides[i];
682   Обновляет inputIndex операцией += с (idx + m_offsets[i]) * m_inputStrides[i]
683   Обновляет index операцией -= с idx * m_outputStrides[i]
685   Обновляет inputIndex операцией += с (index + m_offsets[NumDims-1])
687 Возвращает inputIndex
```

<a id="sym-1804115"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 733 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 733–735

```
735 Пустое тело функции.
```

<a id="sym-1804116"></a>

## Eigen::TensorEvaluator::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 737 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType & Eigen::TensorEvaluator::coeffRef(Index index)
```

Границы Ctags · строки 737–744

```
739 Если (this->m_is_identity)
740   Возвращает this->m_impl.coeffRef(index)
741 Иначе
742   Возвращает this->m_impl.coeffRef(this->srcCoeff(index))
```

<a id="sym-1804117"></a>

## Eigen::TensorEvaluator::writePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 747 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::writePacket(Index index,const PacketReturnType & x)
```

AST с фрагментами · строки 747–795

```
749 Если (this->m_is_identity)
750   Вызывает this->m_impl.template writePacket<StoreMode>(index, x)
751   Завершает вызов без значения
754 Объявляет — const int packetSize = PacketType<CoeffReturnType, Device>::size;
755 Объявляет — Index inputIndices[] = {0, 0};
756 Объявляет — Index indices[] = {index, index + packetSize - 1};
757 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
758   Объявляет — EIGEN_UNROLL_LOOP for (int i = NumDims - 1;
759   Операция — i > 0
759   Фрагмент с неоднозначным синтаксисом — --i)
760   Объявляет — const Index idx0 = indices[0] / this->m_fastOutputStrides[i];
761   Объявляет — const Index idx1 = indices[1] / this->m_fastOutputStrides[i];
762   Обновляет inputIndices[0] операцией += с (idx0 + this->m_offsets[i]) * this->m_inputStrides[i]
763   Обновляет inputIndices[1] операцией += с (idx1 + this->m_offsets[i]) * this->m_inputStrides[i]
764   Обновляет indices[0] операцией -= с idx0 * this->m_outputStrides[i]
765   Обновляет indices[1] операцией -= с idx1 * this->m_outputStrides[i]
767   Обновляет inputIndices[0] операцией += с (indices[0] + this->m_offsets[0])
768   Обновляет inputIndices[1] операцией += с (indices[1] + this->m_offsets[0])
769 Иначе
770   Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
771   Операция — i < NumDims - 1
771   Фрагмент с неоднозначным синтаксисом — ++i)
772   Объявляет — const Index idx0 = indices[0] / this->m_fastOutputStrides[i];
773   Объявляет — const Index idx1 = indices[1] / this->m_fastOutputStrides[i];
774   Обновляет inputIndices[0] операцией += с (idx0 + this->m_offsets[i]) * this->m_inputStrides[i]
775   Обновляет inputIndices[1] операцией += с (idx1 + this->m_offsets[i]) * this->m_inputStrides[i]
776   Обновляет indices[0] операцией -= с idx0 * this->m_outputStrides[i]
777   Обновляет indices[1] операцией -= с idx1 * this->m_outputStrides[i]
779   Обновляет inputIndices[0] операцией += с (indices[0] + this->m_offsets[NumDims-1])
780   Обновляет inputIndices[1] операцией += с (indices[1] + this->m_offsets[NumDims-1])
782 Если (inputIndices[1] - inputIndices[0] == packetSize - 1)
783   Вызывает this->m_impl.template writePacket<StoreMode>(inputIndices[0], x)
785 Иначе
786   Объявляет — EIGEN_ALIGN_MAX CoeffReturnType values[packetSize];
787   Вызывает internal::pstore<CoeffReturnType, PacketReturnType>(values, x)
788   Записывает в this->m_impl.coeffRef(inputIndices[0]) значение values[0]
789   Записывает в this->m_impl.coeffRef(inputIndices[1]) значение values[packetSize-1]
790   Объявляет — EIGEN_UNROLL_LOOP for (int i = 1;
791   Операция — i < packetSize-1
791   Фрагмент с неоднозначным синтаксисом — ++i)
792   Записывает в this->coeffRef(index+i) значение values[i]
```

<a id="sym-1804118"></a>

## Eigen::TensorEvaluator::writeBlock

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 798 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::writeBlock(const TensorBlockDesc & desc,const TensorBlock & block)
```

AST · строки 798–802

```
800 Объявляет — TensorBlockDesc arg_desc = desc.WithOffset(this->srcCoeff(desc.offset()));
801 Вызывает this->m_impl.writeBlock(arg_desc, block)
```

<a id="sym-1804119"></a>

## Eigen::TensorStridingSlicingOp::TensorStridingSlicingOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 846 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorStridingSlicingOp::TensorStridingSlicingOp(const XprType & expr,const StartIndices & startIndices,const StopIndices & stopIndices,const Strides & strides)
```

Границы Ctags · строки 846–850

```
850 Пустое тело функции.
```

<a id="sym-1804120"></a>

## Eigen::TensorStridingSlicingOp::startIndices

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 853 · function

```
EIGEN_DEVICE_FUNC const StartIndices & Eigen::TensorStridingSlicingOp::startIndices() const
```

Границы Ctags · строки 853–853

```
853 Возвращает m_startIndices
```

<a id="sym-1804121"></a>

## Eigen::TensorStridingSlicingOp::stopIndices

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 855 · function

```
EIGEN_DEVICE_FUNC const StartIndices & Eigen::TensorStridingSlicingOp::stopIndices() const
```

Границы Ctags · строки 855–855

```
855 Возвращает m_stopIndices
```

<a id="sym-1804122"></a>

## Eigen::TensorStridingSlicingOp::strides

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 857 · function

```
EIGEN_DEVICE_FUNC const StartIndices & Eigen::TensorStridingSlicingOp::strides() const
```

Границы Ctags · строки 857–857

```
857 Возвращает m_strides
```

<a id="sym-1804123"></a>

## Eigen::TensorStridingSlicingOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 861 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorStridingSlicingOp::expression() const
```

AST · строки 861–861

```
861 Возвращает m_xpr
```

<a id="sym-1804124"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 901 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 901–978

```
907 Объявляет — DSizes<Index, NumDims> startIndicesClamped, stopIndicesClamped;
908 Цикл — for (ptrdiff_t i = 0; i < internal::array_size<Dimensions>::value; ++i)
909   Вызывает eigen_assert(m_strides[i] != 0 && "0 stride is invalid")
910   Если (m_strides[i] > 0)
911     Записывает в startIndicesClamped[i] значение clamp(op.startIndices()[i], 0, m_impl.dimensions()[i])
913     Записывает в stopIndicesClamped[i] значение clamp(op.stopIndices()[i], 0, m_impl.dimensions()[i])
915   Иначе
917     Записывает в startIndicesClamped[i] значение clamp(op.startIndices()[i], -1, m_impl.dimensions()[i] - 1)
919     Записывает в stopIndicesClamped[i] значение clamp(op.stopIndices()[i], -1, m_impl.dimensions()[i] - 1)
922   Записывает в m_startIndices[i] значение startIndicesClamped[i]
925 Операция — typedef typename TensorEvaluator<ArgType, Device>::Dimensions InputDimensions;
926 Объявляет — const InputDimensions& input_dims = m_impl.dimensions();
929 Записывает в m_is_identity значение true
930 Цикл — for (int i = 0; i < NumDims; i++)
931   Объявляет — Index interval = stopIndicesClamped[i] - startIndicesClamped[i];
932   Если (interval == 0 || ((interval < 0) != (m_strides[i] < 0)))
933     Записывает в m_dimensions[i] значение 0
934   Иначе
935     Записывает в m_dimensions[i] значение (interval / m_strides[i]) + (interval % m_strides[i] != 0 ? 1 : 0)
937     Вызывает eigen_assert(m_dimensions[i] >= 0)
939   Если (m_strides[i] != 1 || interval != m_impl.dimensions()[i])
940     Записывает в m_is_identity значение false
944 Объявляет — Strides output_dims = m_dimensions;
946 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
947   Записывает в m_inputStrides[0] значение m_strides[0]
948   Записывает в m_offsets[0] значение startIndicesClamped[0]
949   Объявляет — Index previousDimProduct = 1;
950   Цикл — for (int i = 1; i < NumDims; ++i)
951     Обновляет previousDimProduct операцией *= с input_dims[i-1]
952     Записывает в m_inputStrides[i] значение previousDimProduct * m_strides[i]
953     Записывает в m_offsets[i] значение startIndicesClamped[i] * previousDimProduct
957   Записывает в m_outputStrides[0] значение 1
958   Цикл — for (int i = 1; i < NumDims; ++i)
959     Записывает в m_outputStrides[i] значение m_outputStrides[i-1] * output_dims[i-1]
960     Записывает в m_fastOutputStrides[i] значение internal::TensorIntDivisor<Index>(m_outputStrides[i] > 0 ? m_outputStrides[i] : 1)
962 Иначе
963   Записывает в m_inputStrides[NumDims-1] значение m_strides[NumDims-1]
964   Записывает в m_offsets[NumDims-1] значение startIndicesClamped[NumDims-1]
965   Объявляет — Index previousDimProduct = 1;
966   Цикл — for (int i = NumDims - 2; i >= 0; --i)
967     Обновляет previousDimProduct операцией *= с input_dims[i+1]
968     Записывает в m_inputStrides[i] значение previousDimProduct * m_strides[i]
969     Записывает в m_offsets[i] значение startIndicesClamped[i] * previousDimProduct
972   Записывает в m_outputStrides[NumDims-1] значение 1
973   Цикл — for (int i = NumDims - 2; i >= 0; --i)
974     Записывает в m_outputStrides[i] значение m_outputStrides[i+1] * output_dims[i+1]
975     Записывает в m_fastOutputStrides[i] значение internal::TensorIntDivisor<Index>(m_outputStrides[i] > 0 ? m_outputStrides[i] : 1)
```

<a id="sym-1804125"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 980 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 980–980

```
980 Возвращает m_dimensions
```

<a id="sym-1804126"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 983 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType)
```

AST · строки 983–986

```
984 Вызывает m_impl.evalSubExprsIfNeeded(NULL)
985 Возвращает true
```

<a id="sym-1804127"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 988 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

Передаёт управление m_impl.cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 988–990

```
989 Вызывает m_impl.cleanup()
```

<a id="sym-1804128"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 992 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST · строки 992–999

```
994 Если (m_is_identity)
995   Возвращает m_impl.coeff(index)
996 Иначе
997   Возвращает m_impl.coeff(srcCoeff(index))
```

<a id="sym-1804129"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 1001 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 1001–1003

```
1002 Возвращает m_impl.costPerCoeff(vectorized) + TensorOpCost(0, 0, m_is_identity ? 1 : NumDims)
```

<a id="sym-1804130"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 1005 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename Storage::Type Eigen::TensorEvaluator::data() const
```

Границы Ctags · строки 1005–1007

```
1006 Возвращает NULL
```

<a id="sym-1804131"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 1010 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_impl.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 1010–1012

```
1011 Вызывает m_impl.bind(cgh)
```

<a id="sym-1804132"></a>

## Eigen::TensorEvaluator::srcCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 1015 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::srcCoeff(Index index) const
```

AST с фрагментами · строки 1015–1034

```
1017 Объявляет — Index inputIndex = 0;
1018 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
1019   Объявляет — EIGEN_UNROLL_LOOP for (int i = NumDims - 1;
1020   Операция — i >= 0
1020   Фрагмент с неоднозначным синтаксисом — --i)
1021   Объявляет — const Index idx = index / m_fastOutputStrides[i];
1022   Обновляет inputIndex операцией += с idx * m_inputStrides[i] + m_offsets[i]
1023   Обновляет index операцией -= с idx * m_outputStrides[i]
1025 Иначе
1026   Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
1027   Операция — i < NumDims
1027   Фрагмент с неоднозначным синтаксисом — ++i)
1028   Объявляет — const Index idx = index / m_fastOutputStrides[i];
1029   Обновляет inputIndex операцией += с idx * m_inputStrides[i] + m_offsets[i]
1030   Обновляет index операцией -= с idx * m_outputStrides[i]
1033 Возвращает inputIndex
```

<a id="sym-1804133"></a>

## Eigen::TensorEvaluator::clamp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 1036 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::clamp(Index value,Index min,Index max)
```

AST · строки 1036–1042

```
1037 Ветка препроцессора — #ifndef SYCL_DEVICE_ONLY
1038   Возвращает numext::maxi(min, numext::mini(max,value))
1039   Ветка препроцессора — #else
1040     Возвращает cl::sycl::clamp(value, min, max)
```

<a id="sym-1804134"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 1079 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 1079–1081

```
1081 Пустое тело функции.
```

<a id="sym-1804135"></a>

## Eigen::TensorEvaluator::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorMorphing.h, строка 1089 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType & Eigen::TensorEvaluator::coeffRef(Index index)
```

Границы Ctags · строки 1089–1096

```
1091 Если (this->m_is_identity)
1092   Возвращает this->m_impl.coeffRef(index)
1093 Иначе
1094   Возвращает this->m_impl.coeffRef(this->srcCoeff(index))
```

<a id="sym-1804136"></a>

## Eigen::TensorPaddingOp::TensorPaddingOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 64 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorPaddingOp::TensorPaddingOp(const XprType & expr,const PaddingDimensions & padding_dims,const Scalar padding_value)
```

Границы Ctags · строки 64–65

```
65 Пустое тело функции.
```

<a id="sym-1804137"></a>

## Eigen::TensorPaddingOp::padding

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 68 · function

```
EIGEN_DEVICE_FUNC const PaddingDimensions & Eigen::TensorPaddingOp::padding() const
```

Границы Ctags · строки 68–68

```
68 Возвращает m_padding_dims
```

<a id="sym-1804138"></a>

## Eigen::TensorPaddingOp::padding_value

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 70 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::TensorPaddingOp::padding_value() const
```

AST · строки 70–70

```
70 Возвращает m_padding_value
```

<a id="sym-1804139"></a>

## Eigen::TensorPaddingOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 74 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorPaddingOp::expression() const
```

AST · строки 74–74

```
74 Возвращает m_xpr
```

<a id="sym-1804140"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 119 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 119–150

```
125 Вызывает EIGEN_STATIC_ASSERT((NumDims > 0), YOU_MADE_A_PROGRAMMING_MISTAKE)
128 Записывает в m_dimensions значение m_impl.dimensions()
129 Цикл — for (int i = 0; i < NumDims; ++i)
130   Обновляет m_dimensions[i] операцией += с m_padding[i].first + m_padding[i].second
132 Объявляет — const typename TensorEvaluator<ArgType, Device>::Dimensions& input_dims = m_impl.dimensions();
133 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
134   Записывает в m_inputStrides[0] значение 1
135   Записывает в m_outputStrides[0] значение 1
136   Цикл — for (int i = 1; i < NumDims; ++i)
137     Записывает в m_inputStrides[i] значение m_inputStrides[i-1] * input_dims[i-1]
138     Записывает в m_outputStrides[i] значение m_outputStrides[i-1] * m_dimensions[i-1]
140   Записывает в m_outputStrides[NumDims] значение m_outputStrides[NumDims-1] * m_dimensions[NumDims-1]
141 Иначе
142   Записывает в m_inputStrides[NumDims - 1] значение 1
143   Записывает в m_outputStrides[NumDims] значение 1
144   Цикл — for (int i = NumDims - 2; i >= 0; --i)
145     Записывает в m_inputStrides[i] значение m_inputStrides[i+1] * input_dims[i+1]
146     Записывает в m_outputStrides[i+1] значение m_outputStrides[i+2] * m_dimensions[i+1]
148   Записывает в m_outputStrides[0] значение m_outputStrides[1] * m_dimensions[0]
```

<a id="sym-1804141"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 152 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 152–152

```
152 Возвращает m_dimensions
```

<a id="sym-1804142"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 154 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType)
```

AST · строки 154–157

```
155 Вызывает m_impl.evalSubExprsIfNeeded(NULL)
156 Возвращает true
```

<a id="sym-1804143"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 161 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::evalSubExprsIfNeededAsync(EvaluatorPointerType,EvalSubExprsCallback done)
```

AST · строки 161–164

```
163 Вызывает m_impl.evalSubExprsIfNeededAsync(nullptr, [done](bool) { done(true); })
```

<a id="sym-1804144"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anon7deedc120202

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 163 · function

```
Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anon7deedc120202(bool)
```

Лямбда AST · строки 163–163

```
163 Захват лямбды — [done]
163 Вызывает done(true)
```

<a id="sym-1804145"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 167 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

Передаёт управление m_impl.cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 167–169

```
168 Вызывает m_impl.cleanup()
```

<a id="sym-1804146"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 171 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST с фрагментами · строки 171–205

```
173 Вызывает eigen_assert(index < dimensions().TotalSize())
174 Объявляет — Index inputIndex = 0;
175 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
176   Объявляет — EIGEN_UNROLL_LOOP for (int i = NumDims - 1;
177   Операция — i > 0
177   Фрагмент с неоднозначным синтаксисом — --i)
178   Объявляет — const Index idx = index / m_outputStrides[i];
179   Если (isPaddingAtIndexForDim(idx, i))
180     Возвращает m_paddingValue
182   Обновляет inputIndex операцией += с (idx - m_padding[i].first) * m_inputStrides[i]
183   Обновляет index операцией -= с idx * m_outputStrides[i]
185   Если (isPaddingAtIndexForDim(index, 0))
186     Возвращает m_paddingValue
188   Обновляет inputIndex операцией += с (index - m_padding[0].first)
189 Иначе
190   Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
191   Операция — i < NumDims - 1
191   Фрагмент с неоднозначным синтаксисом — ++i)
192   Объявляет — const Index idx = index / m_outputStrides[i+1];
193   Если (isPaddingAtIndexForDim(idx, i))
194     Возвращает m_paddingValue
196   Обновляет inputIndex операцией += с (idx - m_padding[i].first) * m_inputStrides[i]
197   Обновляет index операцией -= с idx * m_outputStrides[i+1]
199   Если (isPaddingAtIndexForDim(index, NumDims-1))
200     Возвращает m_paddingValue
202   Обновляет inputIndex операцией += с (index - m_padding[NumDims-1].first)
204 Возвращает m_impl.coeff(inputIndex)
```

<a id="sym-1804147"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 208 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST · строки 208–214

```
210 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
211   Возвращает packetColMajor(index)
213 Возвращает packetRowMajor(index)
```

<a id="sym-1804148"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 216 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST с фрагментами · строки 216–228

```
217 Объявляет — TensorOpCost cost = m_impl.costPerCoeff(vectorized);
218 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
219   Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
220   Операция — i < NumDims
220   Фрагмент с неоднозначным синтаксисом — ++i)
221   Вызывает updateCostPerDimension(cost, i, i == 0)
222 Иначе
223   Объявляет — EIGEN_UNROLL_LOOP for (int i = NumDims - 1;
224   Операция — i >= 0
224   Фрагмент с неоднозначным синтаксисом — --i)
225   Вызывает updateCostPerDimension(cost, i, i == NumDims - 1)
227 Возвращает cost
```

<a id="sym-1804149"></a>

## Eigen::TensorEvaluator::getResourceRequirements

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 231 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE internal::TensorBlockResourceRequirements Eigen::TensorEvaluator::getResourceRequirements() const
```

AST · строки 231–236

```
232 Объявляет — const size_t target_size = m_device.lastLevelCacheSize();
233 Возвращает internal::TensorBlockResourceRequirements::merge( internal::TensorBlockResourceRequirements::skewed<Scalar>(target_size), m_impl.getResourceRequirements())
```

<a id="sym-1804150"></a>

## Eigen::TensorEvaluator::block

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 239 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorBlock Eigen::TensorEvaluator::block(TensorBlockDesc & desc,TensorBlockScratch & scratch,bool=false) const
```

AST с фрагментами · строки 239–482

```
242 Если (desc.size() == 0)
243   Возвращает TensorBlock(internal::TensorBlockKind::kView, NULL, desc.dimensions())
247 Объявляет — static const bool IsColMajor = Layout == static_cast<int>(ColMajor);
248 Объявляет — const int inner_dim_idx = IsColMajor ? 0 : NumDims - 1;
250 Объявляет — Index offset = desc.offset();
253 Объявляет — DSizes<Index, NumDims> output_offsets;
254 Цикл — for (int i = NumDims - 1; i > 0; --i)
255   Объявляет — const int dim = IsColMajor ? i : NumDims - i - 1;
256   Объявляет — const int stride_dim = IsColMajor ? dim : dim + 1;
257   Записывает в output_offsets[dim] значение offset / m_outputStrides[stride_dim]
258   Обновляет offset операцией -= с output_offsets[dim] * m_outputStrides[stride_dim]
260 Записывает в output_offsets[inner_dim_idx] значение offset
263 Объявляет — DSizes<Index, NumDims> input_offsets = output_offsets;
264 Цикл — for (int i = 0; i < NumDims; ++i)
265   Объявляет — const int dim = IsColMajor ? i : NumDims - i - 1;
266   Записывает в input_offsets[dim] значение input_offsets[dim] - m_padding[dim].first
272 Объявляет — Index input_offset = 0;
273 Цикл — for (int i = 0; i < NumDims; ++i)
274   Объявляет — const int dim = IsColMajor ? i : NumDims - i - 1;
275   Обновляет input_offset операцией += с input_offsets[dim] * m_inputStrides[dim]
281 Объявляет — Index output_offset = 0;
282 Объявляет — const DSizes<Index, NumDims> output_strides = internal::strides<Layout>(desc.dimensions());
293 Объявляет — array<BlockIteratorState, NumDims - 1> it;
294 Цикл — for (int i = 0; i < NumDims - 1; ++i)
295   Объявляет — const int dim = IsColMajor ? i + 1 : NumDims - i - 2;
296   Записывает в it[i].count значение 0
297   Записывает в it[i].size значение desc.dimension(dim)
299   Записывает в it[i].input_stride значение m_inputStrides[dim]
300   Записывает в it[i].input_span значение it[i].input_stride * (it[i].size - 1)
302   Записывает в it[i].output_stride значение output_strides[dim]
303   Записывает в it[i].output_span значение it[i].output_stride * (it[i].size - 1)
306 Объявляет — const Index input_inner_dim_size = static_cast<Index>(m_impl.dimensions()[inner_dim_idx]);
310 Объявляет — const Index output_size = desc.size();
315 Объявляет — const Index output_inner_dim_size = desc.dimension(inner_dim_idx);
319 Объявляет — const Index output_inner_pad_before_size = input_offsets[inner_dim_idx] < 0 ? numext::mini(numext::abs(input_offsets[inner_dim_idx]), output_inner_dim_size) : 0;
326 Объявляет — const Index output_inner_copy_size = numext::mini( // Want to copy from input. (output_inner_dim_size - output_inner_pad_before_size), // Can copy from input. numext::maxi(input_inner_dim_size - (input_offsets[inner_dim_idx] + output_inner_pad_before_size), Index(0)));
334 Вызывает eigen_assert(output_inner_copy_size >= 0)
338 Объявляет — const Index output_inner_pad_after_size = (output_inner_dim_size - output_inner_copy_size - output_inner_pad_before_size);
343 Вызывает eigen_assert(output_inner_dim_size == (output_inner_pad_before_size + output_inner_copy_size + output_inner_pad_after_size))
348 Объявляет — DSizes<Index, NumDims> output_coord = output_offsets;
349 Объявляет — DSizes<Index, NumDims> output_padded;
350 Цикл — for (int i = 0; i < NumDims; ++i)
351   Объявляет — const int dim = IsColMajor ? i : NumDims - i - 1;
352   Записывает в output_padded[dim] значение isPaddingAtIndexForDim(output_coord[dim], dim)
355 Операция — typedef internal::StridedLinearBufferCopy<ScalarNoConst, Index> LinCopy;
358 Объявляет — const typename TensorBlock::Storage block_storage = TensorBlock::prepareStorage(desc, scratch);
367 Объявляет — const bool squeeze_writes = NumDims > 1 && // inner dimension is not padded (input_inner_dim_size == m_dimensions[inner_dim_idx]) && // and equal to the block inner dimension (input_inner_dim_size == output_inner_dim_size);
374 Объявляет — const int squeeze_dim = IsColMajor ? inner_dim_idx + 1 : inner_dim_idx - 1;
377 Объявляет — const Index squeeze_max_coord = squeeze_writes ? numext::mini( // max non-padded element in the input static_cast<Index>(m_dimensions[squeeze_dim] - m_padding[squeeze_dim].second), // max element in the output buffer static_cast<Index>(output_offsets[squeeze_dim] + desc.dimension(squeeze_dim))) : static_cast<Index>(0);
388 Цикл — for (Index size = 0; size < output_size;)
390   Объявляет — bool is_padded = false;
391   Цикл — for (int j = 1; j < NumDims; ++j)
392     Объявляет — const int dim = IsColMajor ? j : NumDims - j - 1;
393     Записывает в is_padded значение output_padded[dim]
394     Если (is_padded)
394       Выходит из ближайшего цикла или switch — break;
397   Если (is_padded)
399     Обновляет size операцией += с output_inner_dim_size
401     Операция — LinCopy::template Run<LinCopy::Kind::FillLinear>( typename LinCopy::Dst(output_offset, 1, block_storage.data()), typename LinCopy::Src(0, 0, &m_paddingValue), output_inner_dim_size
407   Иначе
407     Если (squeeze_writes)
409       Объявляет — const Index squeeze_num = squeeze_max_coord - output_coord[squeeze_dim];
410       Обновляет size операцией += с output_inner_dim_size * squeeze_num
413       Операция — LinCopy::template Run<LinCopy::Kind::Linear>( typename LinCopy::Dst(output_offset, 1, block_storage.data()), typename LinCopy::Src(input_offset, 1, m_impl.data()), output_inner_dim_size * squeeze_num
422       Обновляет it[0].count операцией += с (squeeze_num - 1)
423       Обновляет input_offset операцией += с it[0].input_stride * (squeeze_num - 1)
424       Обновляет output_offset операцией += с it[0].output_stride * (squeeze_num - 1)
425       Обновляет output_coord[squeeze_dim] операцией += с (squeeze_num - 1)
427     Иначе
429       Обновляет size операцией += с output_inner_dim_size
432       Объявляет — const Index out = output_offset;
434       Операция — LinCopy::template Run<LinCopy::Kind::FillLinear>( typename LinCopy::Dst(out, 1, block_storage.data()), typename LinCopy::Src(0, 0, &m_paddingValue), output_inner_pad_before_size
441       Объявляет — const Index out = output_offset + output_inner_pad_before_size;
442       Объявляет — const Index in = input_offset + output_inner_pad_before_size;
444       Вызывает eigen_assert(output_inner_copy_size == 0 || m_impl.data() != NULL)
446       Операция — LinCopy::template Run<LinCopy::Kind::Linear>( typename LinCopy::Dst(out, 1, block_storage.data()), typename LinCopy::Src(in, 1, m_impl.data()), output_inner_copy_size
453       Объявляет — const Index out = output_offset + output_inner_pad_before_size + output_inner_copy_size;
456       Операция — LinCopy::template Run<LinCopy::Kind::FillLinear>( typename LinCopy::Dst(out, 1, block_storage.data()), typename LinCopy::Src(0, 0, &m_paddingValue), output_inner_pad_after_size
463   Цикл — for (int j = 0; j < NumDims - 1; ++j)
464     Объявляет — const int dim = IsColMajor ? j + 1 : NumDims - j - 2;
466     Если (++it[j].count < it[j].size)
467       Обновляет input_offset операцией += с it[j].input_stride
468       Обновляет output_offset операцией += с it[j].output_stride
469       Обновляет output_coord[dim] операцией += с 1
470       Записывает в output_padded[dim] значение isPaddingAtIndexForDim(output_coord[dim], dim)
471       Выходит из ближайшего цикла или switch — break;
473     Записывает в it[j].count значение 0
474     Обновляет input_offset операцией -= с it[j].input_span
475     Обновляет output_offset операцией -= с it[j].output_span
476     Обновляет output_coord[dim] операцией -= с it[j].size - 1
477     Записывает в output_padded[dim] значение isPaddingAtIndexForDim(output_coord[dim], dim)
481 Возвращает block_storage.AsTensorMaterializedBlock()
```

<a id="sym-1804151"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 484 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 484–484

```
484 Возвращает NULL
```

<a id="sym-1804152"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 488 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_impl.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 488–490

```
489 Вызывает m_impl.bind(cgh)
```

<a id="sym-1804153"></a>

## Eigen::TensorEvaluator::BlockIteratorState::BlockIteratorState

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 495 · function

```
Eigen::TensorEvaluator::BlockIteratorState::BlockIteratorState()
```

AST · строки 495–501

```
496 Инициализирует — : count(0), size(0), input_stride(0), input_span(0), output_stride(0), output_span(0)
501 Пустое тело функции.
```

<a id="sym-1804154"></a>

## Eigen::TensorEvaluator::isPaddingAtIndexForDim

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 511 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::TensorEvaluator::isPaddingAtIndexForDim(Index index,int dim_index) const
```

AST · строки 511–522

```
513 Ветка препроцессора — #if defined(EIGEN_HAS_INDEX_LIST)
514   Возвращает (!internal::index_pair_first_statically_eq<PaddingDimensions>(dim_index, 0) && index < m_padding[dim_index].first) || (!internal::index_pair_second_statically_eq<PaddingDimensions>(dim_index, 0) && index >= m_dimensions[dim_index] - m_padding[dim_index].second)
518   Ветка препроцессора — #else
519     Возвращает (index < m_padding[dim_index].first) || (index >= m_dimensions[dim_index] - m_padding[dim_index].second)
```

<a id="sym-1804155"></a>

## Eigen::TensorEvaluator::isLeftPaddingCompileTimeZero

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 524 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::TensorEvaluator::isLeftPaddingCompileTimeZero(int dim_index) const
```

AST · строки 524–532

```
526 Ветка препроцессора — #if defined(EIGEN_HAS_INDEX_LIST)
527   Возвращает internal::index_pair_first_statically_eq<PaddingDimensions>(dim_index, 0)
528   Ветка препроцессора — #else
529     Вызывает EIGEN_UNUSED_VARIABLE(dim_index)
530     Возвращает false
```

<a id="sym-1804156"></a>

## Eigen::TensorEvaluator::isRightPaddingCompileTimeZero

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 534 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::TensorEvaluator::isRightPaddingCompileTimeZero(int dim_index) const
```

AST · строки 534–542

```
536 Ветка препроцессора — #if defined(EIGEN_HAS_INDEX_LIST)
537   Возвращает internal::index_pair_second_statically_eq<PaddingDimensions>(dim_index, 0)
538   Ветка препроцессора — #else
539     Вызывает EIGEN_UNUSED_VARIABLE(dim_index)
540     Возвращает false
```

<a id="sym-1804157"></a>

## Eigen::TensorEvaluator::updateCostPerDimension

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 545 · function

```
void Eigen::TensorEvaluator::updateCostPerDimension(TensorOpCost & cost,int i,bool first) const
```

AST · строки 545–561

```
546 Объявляет — const double in = static_cast<double>(m_impl.dimensions()[i]);
547 Объявляет — const double out = in + m_padding[i].first + m_padding[i].second;
548 Если (out == 0)
549   Завершает вызов без значения
550 Объявляет — const double reduction = in / out;
551 Обновляет cost операцией *= с reduction
552 Если (first)
553   Обновляет cost операцией += с TensorOpCost(0, 0, 2 * TensorOpCost::AddCost<Index>() + reduction * (1 * TensorOpCost::AddCost<Index>()))
555 Иначе
556   Обновляет cost операцией += с TensorOpCost(0, 0, 2 * TensorOpCost::AddCost<Index>() + 2 * TensorOpCost::MulCost<Index>() + reduction * (2 * TensorOpCost::MulCost<Index>() + 1 * TensorOpCost::DivCost<Index>()))
```

<a id="sym-1804158"></a>

## Eigen::TensorEvaluator::packetColMajor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 565 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packetColMajor(Index index) const
```

AST с фрагментами · строки 565–621

```
567 Вызывает EIGEN_STATIC_ASSERT((PacketSize > 1), YOU_MADE_A_PROGRAMMING_MISTAKE)
568 Вызывает eigen_assert(index+PacketSize-1 < dimensions().TotalSize())
570 Объявляет — const Index initialIndex = index;
571 Объявляет — Index inputIndex = 0;
572 Объявляет — EIGEN_UNROLL_LOOP for (int i = NumDims - 1;
573 Операция — i > 0
573 Фрагмент с неоднозначным синтаксисом — --i)
574 Объявляет — const Index firstIdx = index;
575 Объявляет — const Index lastIdx = index + PacketSize - 1;
576 Объявляет — const Index lastPaddedLeft = m_padding[i].first * m_outputStrides[i];
577 Объявляет — const Index firstPaddedRight = (m_dimensions[i] - m_padding[i].second) * m_outputStrides[i];
578 Объявляет — const Index lastPaddedRight = m_outputStrides[i+1];
580 Если (!isLeftPaddingCompileTimeZero(i) && lastIdx < lastPaddedLeft)
582   Возвращает internal::pset1<PacketReturnType>(m_paddingValue)
584 Иначе
584   Если (!isRightPaddingCompileTimeZero(i) && firstIdx >= firstPaddedRight && lastIdx < lastPaddedRight)
586     Возвращает internal::pset1<PacketReturnType>(m_paddingValue)
588   Иначе
588     Если ((isLeftPaddingCompileTimeZero(i) && isRightPaddingCompileTimeZero(i)) || (firstIdx >= lastPaddedLeft && lastIdx < firstPaddedRight))
590       Объявляет — const Index idx = index / m_outputStrides[i];
591       Обновляет inputIndex операцией += с (idx - m_padding[i].first) * m_inputStrides[i]
592       Обновляет index операцией -= с idx * m_outputStrides[i]
594     Иначе
596       Возвращает packetWithPossibleZero(initialIndex)
600 Объявляет — const Index lastIdx = index + PacketSize - 1;
601 Объявляет — const Index firstIdx = index;
602 Объявляет — const Index lastPaddedLeft = m_padding[0].first;
603 Объявляет — const Index firstPaddedRight = (m_dimensions[0] - m_padding[0].second);
604 Объявляет — const Index lastPaddedRight = m_outputStrides[1];
606 Если (!isLeftPaddingCompileTimeZero(0) && lastIdx < lastPaddedLeft)
608   Возвращает internal::pset1<PacketReturnType>(m_paddingValue)
610 Иначе
610   Если (!isRightPaddingCompileTimeZero(0) && firstIdx >= firstPaddedRight && lastIdx < lastPaddedRight)
612     Возвращает internal::pset1<PacketReturnType>(m_paddingValue)
614   Иначе
614     Если ((isLeftPaddingCompileTimeZero(0) && isRightPaddingCompileTimeZero(0)) || (firstIdx >= lastPaddedLeft && lastIdx < firstPaddedRight))
616       Обновляет inputIndex операцией += с (index - m_padding[0].first)
617       Возвращает m_impl.template packet<Unaligned>(inputIndex)
620 Возвращает packetWithPossibleZero(initialIndex)
```

<a id="sym-1804159"></a>

## Eigen::TensorEvaluator::packetRowMajor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 623 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packetRowMajor(Index index) const
```

AST с фрагментами · строки 623–679

```
625 Вызывает EIGEN_STATIC_ASSERT((PacketSize > 1), YOU_MADE_A_PROGRAMMING_MISTAKE)
626 Вызывает eigen_assert(index+PacketSize-1 < dimensions().TotalSize())
628 Объявляет — const Index initialIndex = index;
629 Объявляет — Index inputIndex = 0;
630 Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
631 Операция — i < NumDims - 1
631 Фрагмент с неоднозначным синтаксисом — ++i)
632 Объявляет — const Index firstIdx = index;
633 Объявляет — const Index lastIdx = index + PacketSize - 1;
634 Объявляет — const Index lastPaddedLeft = m_padding[i].first * m_outputStrides[i+1];
635 Объявляет — const Index firstPaddedRight = (m_dimensions[i] - m_padding[i].second) * m_outputStrides[i+1];
636 Объявляет — const Index lastPaddedRight = m_outputStrides[i];
638 Если (!isLeftPaddingCompileTimeZero(i) && lastIdx < lastPaddedLeft)
640   Возвращает internal::pset1<PacketReturnType>(m_paddingValue)
642 Иначе
642   Если (!isRightPaddingCompileTimeZero(i) && firstIdx >= firstPaddedRight && lastIdx < lastPaddedRight)
644     Возвращает internal::pset1<PacketReturnType>(m_paddingValue)
646   Иначе
646     Если ((isLeftPaddingCompileTimeZero(i) && isRightPaddingCompileTimeZero(i)) || (firstIdx >= lastPaddedLeft && lastIdx < firstPaddedRight))
648       Объявляет — const Index idx = index / m_outputStrides[i+1];
649       Обновляет inputIndex операцией += с (idx - m_padding[i].first) * m_inputStrides[i]
650       Обновляет index операцией -= с idx * m_outputStrides[i+1]
652     Иначе
654       Возвращает packetWithPossibleZero(initialIndex)
658 Объявляет — const Index lastIdx = index + PacketSize - 1;
659 Объявляет — const Index firstIdx = index;
660 Объявляет — const Index lastPaddedLeft = m_padding[NumDims-1].first;
661 Объявляет — const Index firstPaddedRight = (m_dimensions[NumDims-1] - m_padding[NumDims-1].second);
662 Объявляет — const Index lastPaddedRight = m_outputStrides[NumDims-1];
664 Если (!isLeftPaddingCompileTimeZero(NumDims-1) && lastIdx < lastPaddedLeft)
666   Возвращает internal::pset1<PacketReturnType>(m_paddingValue)
668 Иначе
668   Если (!isRightPaddingCompileTimeZero(NumDims-1) && firstIdx >= firstPaddedRight && lastIdx < lastPaddedRight)
670     Возвращает internal::pset1<PacketReturnType>(m_paddingValue)
672   Иначе
672     Если ((isLeftPaddingCompileTimeZero(NumDims-1) && isRightPaddingCompileTimeZero(NumDims-1)) || (firstIdx >= lastPaddedLeft && lastIdx < firstPaddedRight))
674       Обновляет inputIndex операцией += с (index - m_padding[NumDims-1].first)
675       Возвращает m_impl.template packet<Unaligned>(inputIndex)
678 Возвращает packetWithPossibleZero(initialIndex)
```

<a id="sym-1804160"></a>

## Eigen::TensorEvaluator::packetWithPossibleZero

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPadding.h, строка 681 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packetWithPossibleZero(Index index) const
```

AST с фрагментами · строки 681–690

```
683 Объявляет — EIGEN_ALIGN_MAX typename internal::remove_const<CoeffReturnType>::type values[PacketSize];
684 Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
685 Операция — i < PacketSize
685 Фрагмент с неоднозначным синтаксисом — ++i)
686 Записывает в values[i] значение coeff(index+i)
688 Объявляет — PacketReturnType rslt = internal::pload<PacketReturnType>(values);
689 Возвращает rslt
```

<a id="sym-1804161"></a>

## Eigen::TensorPatchOp::TensorPatchOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPatch.h, строка 64 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorPatchOp::TensorPatchOp(const XprType & expr,const PatchDim & patch_dims)
```

Границы Ctags · строки 64–65

```
65 Пустое тело функции.
```

<a id="sym-1804162"></a>

## Eigen::TensorPatchOp::patch_dims

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPatch.h, строка 68 · function

```
EIGEN_DEVICE_FUNC const PatchDim & Eigen::TensorPatchOp::patch_dims() const
```

Границы Ctags · строки 68–68

```
68 Возвращает m_patch_dims
```

<a id="sym-1804163"></a>

## Eigen::TensorPatchOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPatch.h, строка 72 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorPatchOp::expression() const
```

AST · строки 72–72

```
72 Возвращает m_xpr
```

<a id="sym-1804164"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPatch.h, строка 110 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 110–151

```
113 Объявляет — Index num_patches = 1;
114 Объявляет — const typename TensorEvaluator<ArgType, Device>::Dimensions& input_dims = m_impl.dimensions();
115 Объявляет — const PatchDim& patch_dims = op.patch_dims();
116 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
117   Цикл — for (int i = 0; i < NumDims-1; ++i)
118     Записывает в m_dimensions[i] значение patch_dims[i]
119     Обновляет num_patches операцией *= с (input_dims[i] - patch_dims[i] + 1)
121   Записывает в m_dimensions[NumDims-1] значение num_patches
123   Записывает в m_inputStrides[0] значение 1
124   Записывает в m_patchStrides[0] значение 1
125   Цикл — for (int i = 1; i < NumDims-1; ++i)
126     Записывает в m_inputStrides[i] значение m_inputStrides[i-1] * input_dims[i-1]
127     Записывает в m_patchStrides[i] значение m_patchStrides[i-1] * (input_dims[i-1] - patch_dims[i-1] + 1)
129   Записывает в m_outputStrides[0] значение 1
130   Цикл — for (int i = 1; i < NumDims; ++i)
131     Записывает в m_outputStrides[i] значение m_outputStrides[i-1] * m_dimensions[i-1]
133 Иначе
134   Цикл — for (int i = 0; i < NumDims-1; ++i)
135     Записывает в m_dimensions[i+1] значение patch_dims[i]
136     Обновляет num_patches операцией *= с (input_dims[i] - patch_dims[i] + 1)
138   Записывает в m_dimensions[0] значение num_patches
140   Записывает в m_inputStrides[NumDims-2] значение 1
141   Записывает в m_patchStrides[NumDims-2] значение 1
142   Цикл — for (int i = NumDims-3; i >= 0; --i)
143     Записывает в m_inputStrides[i] значение m_inputStrides[i+1] * input_dims[i+1]
144     Записывает в m_patchStrides[i] значение m_patchStrides[i+1] * (input_dims[i+1] - patch_dims[i+1] + 1)
146   Записывает в m_outputStrides[NumDims-1] значение 1
147   Цикл — for (int i = NumDims-2; i >= 0; --i)
148     Записывает в m_outputStrides[i] значение m_outputStrides[i+1] * m_dimensions[i+1]
```

<a id="sym-1804165"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPatch.h, строка 153 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 153–153

```
153 Возвращает m_dimensions
```

<a id="sym-1804166"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPatch.h, строка 155 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType)
```

AST · строки 155–158

```
156 Вызывает m_impl.evalSubExprsIfNeeded(NULL)
157 Возвращает true
```

<a id="sym-1804167"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPatch.h, строка 160 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

Передаёт управление m_impl.cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 160–162

```
161 Вызывает m_impl.cleanup()
```

<a id="sym-1804168"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPatch.h, строка 164 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST с фрагментами · строки 164–193

```
166 Объявляет — Index output_stride_index = (static_cast<int>(Layout) == static_cast<int>(ColMajor)) ? NumDims - 1 : 0;
168 Объявляет — Index patchIndex = index / m_outputStrides[output_stride_index];
170 Объявляет — Index patchOffset = index - patchIndex * m_outputStrides[output_stride_index];
171 Объявляет — Index inputIndex = 0;
172 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
173   Объявляет — EIGEN_UNROLL_LOOP for (int i = NumDims - 2;
174   Операция — i > 0
174   Фрагмент с неоднозначным синтаксисом — --i)
175   Объявляет — const Index patchIdx = patchIndex / m_patchStrides[i];
176   Обновляет patchIndex операцией -= с patchIdx * m_patchStrides[i]
177   Объявляет — const Index offsetIdx = patchOffset / m_outputStrides[i];
178   Обновляет patchOffset операцией -= с offsetIdx * m_outputStrides[i]
179   Обновляет inputIndex операцией += с (patchIdx + offsetIdx) * m_inputStrides[i]
181 Иначе
182   Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
183   Операция — i < NumDims - 2
183   Фрагмент с неоднозначным синтаксисом — ++i)
184   Объявляет — const Index patchIdx = patchIndex / m_patchStrides[i];
185   Обновляет patchIndex операцией -= с patchIdx * m_patchStrides[i]
186   Объявляет — const Index offsetIdx = patchOffset / m_outputStrides[i+1];
187   Обновляет patchOffset операцией -= с offsetIdx * m_outputStrides[i+1]
188   Обновляет inputIndex операцией += с (patchIdx + offsetIdx) * m_inputStrides[i]
191 Обновляет inputIndex операцией += с (patchIndex + patchOffset)
192 Возвращает m_impl.coeff(inputIndex)
```

<a id="sym-1804169"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPatch.h, строка 196 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST с фрагментами · строки 196–260

```
198 Вызывает EIGEN_STATIC_ASSERT((PacketSize > 1), YOU_MADE_A_PROGRAMMING_MISTAKE)
199 Вызывает eigen_assert(index+PacketSize-1 < dimensions().TotalSize())
201 Объявляет — Index output_stride_index = (static_cast<int>(Layout) == static_cast<int>(ColMajor)) ? NumDims - 1 : 0;
202 Объявляет — Index indices[2] = {index, index + PacketSize - 1};
203 Объявляет — Index patchIndices[2] = {indices[0] / m_outputStrides[output_stride_index], indices[1] / m_outputStrides[output_stride_index]};
205 Объявляет — Index patchOffsets[2] = {indices[0] - patchIndices[0] * m_outputStrides[output_stride_index], indices[1] - patchIndices[1] * m_outputStrides[output_stride_index]};
208 Объявляет — Index inputIndices[2] = {0, 0};
209 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
210   Объявляет — EIGEN_UNROLL_LOOP for (int i = NumDims - 2;
211   Операция — i > 0
211   Фрагмент с неоднозначным синтаксисом — --i)
212   Объявляет — const Index patchIdx[2] = {patchIndices[0] / m_patchStrides[i], patchIndices[1] / m_patchStrides[i]};
214   Обновляет patchIndices[0] операцией -= с patchIdx[0] * m_patchStrides[i]
215   Обновляет patchIndices[1] операцией -= с patchIdx[1] * m_patchStrides[i]
217   Объявляет — const Index offsetIdx[2] = {patchOffsets[0] / m_outputStrides[i], patchOffsets[1] / m_outputStrides[i]};
219   Обновляет patchOffsets[0] операцией -= с offsetIdx[0] * m_outputStrides[i]
220   Обновляет patchOffsets[1] операцией -= с offsetIdx[1] * m_outputStrides[i]
222   Обновляет inputIndices[0] операцией += с (patchIdx[0] + offsetIdx[0]) * m_inputStrides[i]
223   Обновляет inputIndices[1] операцией += с (patchIdx[1] + offsetIdx[1]) * m_inputStrides[i]
225 Иначе
226   Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
227   Операция — i < NumDims - 2
227   Фрагмент с неоднозначным синтаксисом — ++i)
228   Объявляет — const Index patchIdx[2] = {patchIndices[0] / m_patchStrides[i], patchIndices[1] / m_patchStrides[i]};
230   Обновляет patchIndices[0] операцией -= с patchIdx[0] * m_patchStrides[i]
231   Обновляет patchIndices[1] операцией -= с patchIdx[1] * m_patchStrides[i]
233   Объявляет — const Index offsetIdx[2] = {patchOffsets[0] / m_outputStrides[i+1], patchOffsets[1] / m_outputStrides[i+1]};
235   Обновляет patchOffsets[0] операцией -= с offsetIdx[0] * m_outputStrides[i+1]
236   Обновляет patchOffsets[1] операцией -= с offsetIdx[1] * m_outputStrides[i+1]
238   Обновляет inputIndices[0] операцией += с (patchIdx[0] + offsetIdx[0]) * m_inputStrides[i]
239   Обновляет inputIndices[1] операцией += с (patchIdx[1] + offsetIdx[1]) * m_inputStrides[i]
242 Обновляет inputIndices[0] операцией += с (patchIndices[0] + patchOffsets[0])
243 Обновляет inputIndices[1] операцией += с (patchIndices[1] + patchOffsets[1])
245 Если (inputIndices[1] - inputIndices[0] == PacketSize - 1)
246   Объявляет — PacketReturnType rslt = m_impl.template packet<Unaligned>(inputIndices[0]);
247   Возвращает rslt
249 Иначе
250   Объявляет — EIGEN_ALIGN_MAX CoeffReturnType values[PacketSize];
251   Записывает в values[0] значение m_impl.coeff(inputIndices[0])
252   Записывает в values[PacketSize-1] значение m_impl.coeff(inputIndices[1])
253   Объявляет — EIGEN_UNROLL_LOOP for (int i = 1;
254   Операция — i < PacketSize-1
254   Фрагмент с неоднозначным синтаксисом — ++i)
255   Записывает в values[i] значение coeff(index+i)
257   Объявляет — PacketReturnType rslt = internal::pload<PacketReturnType>(values);
258   Возвращает rslt
```

<a id="sym-1804170"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPatch.h, строка 262 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 262–268

```
263 Объявляет — const double compute_cost = NumDims * (TensorOpCost::DivCost<Index>() + TensorOpCost::MulCost<Index>() + 2 * TensorOpCost::AddCost<Index>());
266 Возвращает m_impl.costPerCoeff(vectorized) + TensorOpCost(0, 0, compute_cost, vectorized, PacketSize)
```

<a id="sym-1804171"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPatch.h, строка 270 · function

```
EIGEN_DEVICE_FUNC EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 270–270

```
270 Возвращает NULL
```

<a id="sym-1804172"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorPatch.h, строка 274 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_impl.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 274–276

```
275 Вызывает m_impl.bind(cgh)
```

<a id="sym-1804173"></a>

## Eigen::internal::__anone4278d5c0111::get_random_seed

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 19 · function

```
EIGEN_DEVICE_FUNC uint64_t Eigen::internal::__anone4278d5c0111::get_random_seed()
```

AST · строки 19–30

```
20 Ветка препроцессора — #if defined(EIGEN_GPU_COMPILE_PHASE)
23   Вызывает gpu_assert(threadIdx.z == 0)
24   Возвращает blockIdx.x * blockDim.x + threadIdx.x + gridDim.x * blockDim.x * (blockIdx.y * blockDim.y + threadIdx.y)
26   Ветка препроцессора — #else
28     Возвращает random<uint64_t>()
```

<a id="sym-1804174"></a>

## Eigen::internal::__anone4278d5c0111::PCG_XSH_RS_generator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 32 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE unsigned Eigen::internal::__anone4278d5c0111::PCG_XSH_RS_generator(uint64_t * state,uint64_t stream)
```

AST · строки 32–39

```
34 Объявляет — uint64_t current = *state;
36 Записывает в *state значение current * 6364136223846793005ULL + (stream << 1 | 1)
38 Возвращает static_cast<unsigned>((current ^ (current >> 22)) >> (22 + (current >> 61)))
```

<a id="sym-1804175"></a>

## Eigen::internal::__anone4278d5c0111::PCG_XSH_RS_state

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 41 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE uint64_t Eigen::internal::__anone4278d5c0111::PCG_XSH_RS_state(uint64_t seed)
```

AST · строки 41–44

```
42 Записывает в seed значение seed ? seed : get_random_seed()
43 Возвращает seed * 6364136223846793005ULL + 0xda3e39cb94b95bdbULL
```

<a id="sym-1804176"></a>

## Eigen::internal::RandomToTypeUniform

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 50 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::RandomToTypeUniform(uint64_t * state,uint64_t stream)
```

AST · строки 50–53

```
51 Объявляет — unsigned rnd = PCG_XSH_RS_generator(state, stream);
52 Возвращает static_cast<T>(rnd)
```

<a id="sym-1804177"></a>

## Eigen::internal::RandomToTypeUniform

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 57 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::half Eigen::internal::RandomToTypeUniform(uint64_t * state,uint64_t stream)
```

AST · строки 57–64

```
59 Объявляет — unsigned rnd = PCG_XSH_RS_generator(state, stream);
60 Объявляет — const uint16_t half_bits = static_cast<uint16_t>(rnd & 0x3ffu) | (static_cast<uint16_t>(15) << 10);
61 Объявляет — Eigen::half result = Eigen::numext::bit_cast<Eigen::half>(half_bits);
63 Возвращает result - Eigen::half(1.0f)
```

<a id="sym-1804178"></a>

## Eigen::internal::RandomToTypeUniform

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 67 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::bfloat16 Eigen::internal::RandomToTypeUniform(uint64_t * state,uint64_t stream)
```

AST · строки 67–75

```
70 Объявляет — unsigned rnd = PCG_XSH_RS_generator(state, stream);
71 Объявляет — const uint16_t half_bits = static_cast<uint16_t>(rnd & 0x7fu) | (static_cast<uint16_t>(127) << 7);
72 Объявляет — Eigen::bfloat16 result = Eigen::numext::bit_cast<Eigen::bfloat16>(half_bits);
74 Возвращает result - Eigen::bfloat16(1.0f)
```

<a id="sym-1804179"></a>

## Eigen::internal::RandomToTypeUniform

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 78 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float Eigen::internal::RandomToTypeUniform(uint64_t * state,uint64_t stream)
```

AST · строки 78–91

```
79 Операция — typedef union { uint32_t raw; float fp; } internal;
83 Объявляет — internal result;
85 Объявляет — const unsigned rnd = PCG_XSH_RS_generator(state, stream);
86 Записывает в result.raw значение rnd & 0x7fffffu
88 Обновляет result.raw операцией |= с (static_cast<uint32_t>(127) << 23)
90 Возвращает result.fp - 1.0f
```

<a id="sym-1804180"></a>

## Eigen::internal::RandomToTypeUniform

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 94 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::internal::RandomToTypeUniform(uint64_t * state,uint64_t stream)
```

AST · строки 94–111

```
95 Операция — typedef union { uint64_t raw; double dp; } internal;
99 Объявляет — internal result;
100 Записывает в result.raw значение 0
103 Объявляет — unsigned rnd1 = PCG_XSH_RS_generator(state, stream) & 0xfffffu;
105 Объявляет — unsigned rnd2 = PCG_XSH_RS_generator(state, stream);
106 Записывает в result.raw значение (static_cast<uint64_t>(rnd1) << 32) | rnd2
108 Обновляет result.raw операцией |= с (static_cast<uint64_t>(1023) << 52)
110 Возвращает result.dp - 1.0
```

<a id="sym-1804181"></a>

## Eigen::internal::RandomToTypeUniform

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 114 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::RandomToTypeUniform(uint64_t * state,uint64_t stream)
```

AST · строки 114–117

```
115 Возвращает std::complex<float>(RandomToTypeUniform<float>(state, stream), RandomToTypeUniform<float>(state, stream))
```

<a id="sym-1804182"></a>

## Eigen::internal::RandomToTypeUniform

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 119 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::RandomToTypeUniform(uint64_t * state,uint64_t stream)
```

AST · строки 119–122

```
120 Возвращает std::complex<double>(RandomToTypeUniform<double>(state, stream), RandomToTypeUniform<double>(state, stream))
```

<a id="sym-1804183"></a>

## Eigen::internal::UniformRandomGenerator::UniformRandomGenerator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 129 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::UniformRandomGenerator::UniformRandomGenerator(uint64_t seed=0)
```

AST · строки 129–148

```
131 Записывает в m_state значение PCG_XSH_RS_state(seed)
132 Ветка препроцессора — #ifdef EIGEN_USE_SYCL
146   Записывает в m_exec_once значение false
```

<a id="sym-1804184"></a>

## Eigen::internal::UniformRandomGenerator::UniformRandomGenerator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 149 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::UniformRandomGenerator::UniformRandomGenerator(const UniformRandomGenerator & other)
```

AST · строки 149–155

```
151 Записывает в m_state значение other.m_state
152 Ветка препроцессора — #ifdef EIGEN_USE_SYCL
153   Записывает в m_exec_once значение other.m_exec_once
```

<a id="sym-1804185"></a>

## Eigen::internal::UniformRandomGenerator::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 158 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::UniformRandomGenerator::operator ()(Index i) const
```

AST · строки 158–169

```
159 Ветка препроцессора — #ifdef EIGEN_USE_SYCL
160   Если (!m_exec_once)
163     Обновляет m_state операцией += с (i * 6364136223846793005ULL)
164     Записывает в m_exec_once значение true
167 Объявляет — T result = RandomToTypeUniform<T>(&m_state, i);
168 Возвращает result
```

<a id="sym-1804186"></a>

## Eigen::internal::UniformRandomGenerator::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 172 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::UniformRandomGenerator::packetOp(Index i) const
```

AST с фрагментами · строки 172–187

```
173 Объявляет — const int packetSize = internal::unpacket_traits<Packet>::size;
174 Объявляет — EIGEN_ALIGN_MAX T values[packetSize];
175 Ветка препроцессора — #ifdef EIGEN_USE_SYCL
176   Если (!m_exec_once)
178     Обновляет m_state операцией += с (i * 6364136223846793005ULL)
179     Записывает в m_exec_once значение true
182 Объявляет — EIGEN_UNROLL_LOOP for (int j = 0;
183 Операция — j < packetSize
183 Фрагмент с неоднозначным синтаксисом — ++j)
184 Записывает в values[j] значение RandomToTypeUniform<T>(&m_state, i)
186 Возвращает internal::pload<Packet>(values)
```

<a id="sym-1804187"></a>

## Eigen::internal::RandomToTypeNormal

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 209 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::RandomToTypeNormal(uint64_t * state,uint64_t stream)
```

AST · строки 209–224

```
213 Объявляет — T u, v, q;
214 Тело цикла — do
215   Записывает в u значение RandomToTypeUniform<T>(state, stream)
216   Записывает в v значение T(1.7156) * (RandomToTypeUniform<T>(state, stream) - T(0.5))
217   Объявляет — const T x = u - T(0.449871);
218   Объявляет — const T y = numext::abs(v) + T(0.386595);
219   Записывает в q значение x*x + y * (T(0.196)*y - T(0.25472)*x)
214 Условие продолжения — (q > T(0.27597) && (q > T(0.27846) || v*v > T(-4) * numext::log(u) * u*u))
223 Возвращает v/u
```

<a id="sym-1804188"></a>

## Eigen::internal::RandomToTypeNormal

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 227 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::RandomToTypeNormal(uint64_t * state,uint64_t stream)
```

AST · строки 227–230

```
228 Возвращает std::complex<float>(RandomToTypeNormal<float>(state, stream), RandomToTypeNormal<float>(state, stream))
```

<a id="sym-1804189"></a>

## Eigen::internal::RandomToTypeNormal

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 232 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::RandomToTypeNormal(uint64_t * state,uint64_t stream)
```

AST · строки 232–235

```
233 Возвращает std::complex<double>(RandomToTypeNormal<double>(state, stream), RandomToTypeNormal<double>(state, stream))
```

<a id="sym-1804190"></a>

## Eigen::internal::NormalRandomGenerator::NormalRandomGenerator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 243 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::NormalRandomGenerator::NormalRandomGenerator(uint64_t seed=0)
```

AST · строки 243–258

```
244 Записывает в m_state значение PCG_XSH_RS_state(seed)
245 Ветка препроцессора — #ifdef EIGEN_USE_SYCL
256   Записывает в m_exec_once значение false
```

<a id="sym-1804191"></a>

## Eigen::internal::NormalRandomGenerator::NormalRandomGenerator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 259 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::NormalRandomGenerator::NormalRandomGenerator(const NormalRandomGenerator & other)
```

AST · строки 259–265

```
261 Записывает в m_state значение other.m_state
262 Ветка препроцессора — #ifdef EIGEN_USE_SYCL
263   Записывает в m_exec_once значение other.m_exec_once
```

<a id="sym-1804192"></a>

## Eigen::internal::NormalRandomGenerator::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 268 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::NormalRandomGenerator::operator ()(Index i) const
```

AST · строки 268–278

```
269 Ветка препроцессора — #ifdef EIGEN_USE_SYCL
270   Если (!m_exec_once)
272     Обновляет m_state операцией += с (i * 6364136223846793005ULL)
273     Записывает в m_exec_once значение true
276 Объявляет — T result = RandomToTypeNormal<T>(&m_state, i);
277 Возвращает result
```

<a id="sym-1804193"></a>

## Eigen::internal::NormalRandomGenerator::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRandom.h, строка 281 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::NormalRandomGenerator::packetOp(Index i) const
```

AST с фрагментами · строки 281–296

```
282 Объявляет — const int packetSize = internal::unpacket_traits<Packet>::size;
283 Объявляет — EIGEN_ALIGN_MAX T values[packetSize];
284 Ветка препроцессора — #ifdef EIGEN_USE_SYCL
285   Если (!m_exec_once)
287     Обновляет m_state операцией += с (i * 6364136223846793005ULL)
288     Записывает в m_exec_once значение true
291 Объявляет — EIGEN_UNROLL_LOOP for (int j = 0;
292 Операция — j < packetSize
292 Фрагмент с неоднозначным синтаксисом — ++j)
293 Записывает в values[j] значение RandomToTypeNormal<T>(&m_state, i)
295 Возвращает internal::pload<Packet>(values)
```

<a id="sym-1804194"></a>

## Eigen::internal::DimInitializer::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 71 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::DimInitializer::run(const InputDims & input_dims,const array<bool,internal::array_size<InputDims>::value> & reduced,OutputDims * output_dims,ReducedDims * reduced_dims)
```

AST · строки 71–86

```
74 Объявляет — const int NumInputDims = internal::array_size<InputDims>::value;
75 Объявляет — int outputIndex = 0;
76 Объявляет — int reduceIndex = 0;
77 Цикл — for (int i = 0; i < NumInputDims; ++i)
78   Если (reduced[i])
79     Записывает в (*reduced_dims)[reduceIndex] значение input_dims[i]
80     Операция — ++reduceIndex
81   Иначе
82     Записывает в (*output_dims)[outputIndex] значение input_dims[i]
83     Операция — ++outputIndex
```

<a id="sym-1804195"></a>

## Eigen::internal::GenericDimReducer::reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 144 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::GenericDimReducer::reduce(const Self & self,typename Self::Index firstIndex,Op & reducer,typename Self::CoeffReturnType * accum)
```

AST · строки 144–150

```
145 Вызывает EIGEN_STATIC_ASSERT((DimIndex > 0), YOU_MADE_A_PROGRAMMING_MISTAKE)
146 Цикл — for (int j = 0; j < self.m_reducedDims[DimIndex]; ++j)
147   Объявляет — const typename Self::Index input = firstIndex + j * self.m_reducedStrides[DimIndex];
148   Вызывает GenericDimReducer<DimIndex-1, Self, Op>::reduce(self, input, reducer, accum)
```

<a id="sym-1804196"></a>

## Eigen::internal::GenericDimReducer::reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 154 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::GenericDimReducer::reduce(const Self & self,typename Self::Index firstIndex,Op & reducer,typename Self::CoeffReturnType * accum)
```

AST · строки 154–159

```
155 Цикл — for (int j = 0; j < self.m_reducedDims[0]; ++j)
156   Объявляет — const typename Self::Index input = firstIndex + j * self.m_reducedStrides[0];
157   Вызывает reducer.reduce(self.m_impl.coeff(input), accum)
```

<a id="sym-1804197"></a>

## Eigen::internal::GenericDimReducer::reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 163 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::GenericDimReducer::reduce(const Self & self,typename Self::Index index,Op & reducer,typename Self::CoeffReturnType * accum)
```

AST · строки 163–165

```
164 Вызывает reducer.reduce(self.m_impl.coeff(index), accum)
```

<a id="sym-1804198"></a>

## Eigen::internal::InnerMostDimReducer::reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 172 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename Self::CoeffReturnType Eigen::internal::InnerMostDimReducer::reduce(const Self & self,typename Self::Index firstIndex,typename Self::Index numValuesToReduce,Op & reducer)
```

Границы Ctags · строки 172–178

```
173 Объявляет — typename Self::CoeffReturnType accum = reducer.initialize();
174 Цикл — for (typename Self::Index j = 0; j < numValuesToReduce; ++j)
175   Вызывает reducer.reduce(self.m_impl.coeff(firstIndex + j), &accum)
177 Возвращает reducer.finalize(accum)
```

<a id="sym-1804199"></a>

## Eigen::internal::InnerMostDimReducer::reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 183 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename Self::CoeffReturnType Eigen::internal::InnerMostDimReducer::reduce(const Self & self,typename Self::Index firstIndex,typename Self::Index numValuesToReduce,Op & reducer)
```

Границы Ctags · строки 183–195

```
184 Объявляет — const typename Self::Index packetSize = internal::unpacket_traits<typename Self::PacketReturnType>::size;
185 Объявляет — const typename Self::Index VectorizedSize = (numValuesToReduce / packetSize) * packetSize;
186 Объявляет — typename Self::PacketReturnType paccum = reducer.template initializePacket<typename Self::PacketReturnType>();
187 Цикл — for (typename Self::Index j = 0; j < VectorizedSize; j += packetSize)
188   Вызывает reducer.reducePacket(self.m_impl.template packet<Unaligned>(firstIndex + j), &paccum)
190 Объявляет — typename Self::CoeffReturnType accum = reducer.initialize();
191 Цикл — for (typename Self::Index j = VectorizedSize; j < numValuesToReduce; ++j)
192   Вызывает reducer.reduce(self.m_impl.coeff(firstIndex + j), &accum)
194 Возвращает reducer.finalizeBoth(accum, paccum)
```

<a id="sym-1804200"></a>

## Eigen::internal::InnerMostDimReducer::reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 204 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename Self::CoeffReturnType Eigen::internal::InnerMostDimReducer::reduce(const Self & self,typename Self::Index firstIndex,typename Self::Index numValuesToReduce,Op & reducer)
```

AST · строки 204–219

```
206 Объявляет — typename Self::CoeffReturnType accum = reducer.initialize();
207 Если (numValuesToReduce > kLeafSize)
208   Объявляет — const typename Self::Index half = numValuesToReduce / 2;
209   Вызывает reducer.reduce(reduce(self, firstIndex, half, reducer), &accum)
210   Вызывает reducer.reduce( reduce(self, firstIndex + half, numValuesToReduce - half, reducer), &accum)
213 Иначе
214   Цикл — for (typename Self::Index j = 0; j < numValuesToReduce; ++j)
215     Вызывает reducer.reduce(self.m_impl.coeff(firstIndex + j), &accum)
218 Возвращает reducer.finalize(accum)
```

<a id="sym-1804201"></a>

## Eigen::internal::InnerMostDimReducer::reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 225 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename Self::CoeffReturnType Eigen::internal::InnerMostDimReducer::reduce(const Self & self,typename Self::Index firstIndex,typename Self::Index numValuesToReduce,Op & reducer)
```

AST с фрагментами · строки 225–271

```
227 Объявляет — const typename Self::Index packetSize = internal::unpacket_traits<typename Self::PacketReturnType>::size;
229 Объявляет — typename Self::CoeffReturnType accum = reducer.initialize();
230 Если (numValuesToReduce > packetSize * kLeafSize)
232   Объявляет — const typename Self::Index split = packetSize * divup(firstIndex + divup(numValuesToReduce, typename Self::Index(2)), packetSize);
236   Объявляет — const typename Self::Index num_left = numext::mini(split - firstIndex, numValuesToReduce);
238   Вызывает reducer.reduce(reduce(self, firstIndex, num_left, reducer), &accum)
239   Если (num_left < numValuesToReduce)
240     Вызывает reducer.reduce( reduce(self, split, numValuesToReduce - num_left, reducer), &accum)
243   Возвращает reducer.finalize(accum)
244 Иначе
245   Объявляет — const typename Self::Index UnrollSize = (numValuesToReduce / (2*packetSize)) * 2*packetSize;
247   Объявляет — const typename Self::Index VectorizedSize = (numValuesToReduce / packetSize) * packetSize;
249   Объявляет — typename Self::PacketReturnType paccum = reducer.template initializePacket<typename Self::PacketReturnType>();
251   Объявляет — typename Self::PacketReturnType paccum2 = reducer.template initializePacket<typename Self::PacketReturnType>();
253   Цикл — for (typename Self::Index j = 0; j < UnrollSize; j += packetSize * 2)
254     Вызывает reducer.reducePacket( self.m_impl.template packet<Unaligned>(firstIndex + j), &paccum)
256     Вызывает reducer.reducePacket( self.m_impl.template packet<Unaligned>(firstIndex + j + packetSize), &paccum2)
260   Цикл — for (typename Self::Index j = UnrollSize; j < VectorizedSize; j+= packetSize)
261     Вызывает reducer.reducePacket(self.m_impl.template packet<Unaligned>( firstIndex + j), &paccum)
264   Вызывает reducer.reducePacket(paccum2, &paccum)
265   Цикл — for (typename Self::Index j = VectorizedSize; j < numValuesToReduce; ++j)
267     Вызывает reducer.reduce(self.m_impl.coeff(firstIndex + j), &accum)
269   Возвращает reducer.finalizeBoth(accum, paccum)
```

<a id="sym-1804202"></a>

## Eigen::internal::InnerMostDimPreserver::reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 277 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::InnerMostDimPreserver::reduce(const Self &,typename Self::Index,Op &,typename Self::PacketReturnType *)
```

Передаёт управление eigen_assert с аргументами false && "should never be called". Сам вызов записан как отдельная инструкция.

AST · строки 277–279

```
278 Вызывает eigen_assert(false && "should never be called")
```

<a id="sym-1804203"></a>

## Eigen::internal::InnerMostDimPreserver::reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 284 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::InnerMostDimPreserver::reduce(const Self & self,typename Self::Index firstIndex,Op & reducer,typename Self::PacketReturnType * accum)
```

AST · строки 284–290

```
285 Вызывает EIGEN_STATIC_ASSERT((DimIndex > 0), YOU_MADE_A_PROGRAMMING_MISTAKE)
286 Цикл — for (typename Self::Index j = 0; j < self.m_reducedDims[DimIndex]; ++j)
287   Объявляет — const typename Self::Index input = firstIndex + j * self.m_reducedStrides[DimIndex];
288   Вызывает InnerMostDimPreserver<DimIndex-1, Self, Op>::reduce(self, input, reducer, accum)
```

<a id="sym-1804204"></a>

## Eigen::internal::InnerMostDimPreserver::reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 295 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::InnerMostDimPreserver::reduce(const Self & self,typename Self::Index firstIndex,Op & reducer,typename Self::PacketReturnType * accum)
```

AST · строки 295–300

```
296 Цикл — for (typename Self::Index j = 0; j < self.m_reducedDims[0]; ++j)
297   Объявляет — const typename Self::Index input = firstIndex + j * self.m_reducedStrides[0];
298   Вызывает reducer.reducePacket(self.m_impl.template packet<Unaligned>(input), accum)
```

<a id="sym-1804205"></a>

## Eigen::internal::InnerMostDimPreserver::reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 304 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::InnerMostDimPreserver::reduce(const Self &,typename Self::Index,Op &,typename Self::PacketReturnType *)
```

Передаёт управление eigen_assert с аргументами false && "should never be called". Сам вызов записан как отдельная инструкция.

AST · строки 304–306

```
305 Вызывает eigen_assert(false && "should never be called")
```

<a id="sym-1804206"></a>

## Eigen::internal::FullReducer::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 314 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::FullReducer::run(const Self & self,Op & reducer,const Device &,typename Self::EvaluatorPointerType output)
```

AST · строки 314–317

```
315 Объявляет — const typename Self::Index num_coeffs = array_prod(self.m_impl.dimensions());
316 Записывает в *output значение InnerMostDimReducer<Self, Op, Vectorizable>::reduce(self, 0, num_coeffs, reducer)
```

<a id="sym-1804207"></a>

## Eigen::internal::FullReducerShard::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 326 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::FullReducerShard::run(const Self & self,typename Self::Index firstIndex,typename Self::Index numValuesToReduce,Op & reducer,typename Self::CoeffReturnType * output)
```

AST · строки 326–331

```
329 Записывает в *output значение InnerMostDimReducer<Self, Op, Vectorizable>::reduce( self, firstIndex, numValuesToReduce, reducer)
```

<a id="sym-1804208"></a>

## Eigen::internal::FullReducer::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 342 · function

```
void Eigen::internal::FullReducer::run(const Self & self,Op & reducer,const ThreadPoolDevice & device,typename Self::CoeffReturnType * output)
```

AST · строки 342–387

```
344 Операция — typedef typename Self::Index Index;
345 Объявляет — const Index num_coeffs = array_prod(self.m_impl.dimensions());
346 Если (num_coeffs == 0)
347   Записывает в *output значение reducer.finalize(reducer.initialize())
348   Завершает вызов без значения
350 Объявляет — const TensorOpCost cost = self.m_impl.costPerCoeff(Vectorizable) + TensorOpCost(0, 0, internal::functor_traits<Op>::Cost, Vectorizable, PacketSize);
354 Объявляет — const int num_threads = TensorCostModel<ThreadPoolDevice>::numThreads( num_coeffs, cost, device.numThreads());
356 Если (num_threads == 1)
357   Записывает в *output значение InnerMostDimReducer<Self, Op, Vectorizable>::reduce(self, 0, num_coeffs, reducer)
359   Завершает вызов без значения
361 Объявляет — const Index blocksize = std::floor<Index>(static_cast<float>(num_coeffs) / num_threads);
363 Объявляет — const Index numblocks = blocksize > 0 ? num_coeffs / blocksize : 0;
364 Вызывает eigen_assert(num_coeffs >= numblocks * blocksize)
366 Объявляет — Barrier barrier(internal::convert_index<unsigned int>(numblocks));
367 Объявляет — MaxSizeVector<typename Self::CoeffReturnType> shards(numblocks, reducer.initialize());
368 Цикл — for (Index i = 0; i < numblocks; ++i)
369   Вызывает device.enqueue_with_barrier(&barrier, &FullReducerShard<Self, Op, Vectorizable>::run, self, i * blocksize, blocksize, reducer, &shards[i])
373 Объявляет — typename Self::CoeffReturnType finalShard;
374 Если (numblocks * blocksize < num_coeffs)
375   Записывает в finalShard значение InnerMostDimReducer<Self, Op, Vectorizable>::reduce( self, numblocks * blocksize, num_coeffs - numblocks * blocksize, reducer)
378 Иначе
379   Записывает в finalShard значение reducer.initialize()
381 Вызывает barrier.Wait()
383 Цикл — for (Index i = 0; i < numblocks; ++i)
384   Вызывает reducer.reduce(shards[i], &finalShard)
386 Записывает в *output значение reducer.finalize(finalShard)
```

<a id="sym-1804209"></a>

## Eigen::internal::InnerReducer::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 398 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::InnerReducer::run(const Self &,Op &,const Device &,typename Self::CoeffReturnType *,typename Self::Index,typename Self::Index)
```

AST · строки 398–401

```
399 Вызывает eigen_assert(false && "Not implemented")
400 Возвращает true
```

<a id="sym-1804210"></a>

## Eigen::internal::OuterReducer::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 409 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::OuterReducer::run(const Self &,Op &,const Device &,typename Self::CoeffReturnType *,typename Self::Index,typename Self::Index)
```

AST · строки 409–412

```
410 Вызывает eigen_assert(false && "Not implemented")
411 Возвращает true
```

<a id="sym-1804211"></a>

## Eigen::internal::GenericReducer::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 421 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::GenericReducer::run(const Self &,Op &,const Device &,typename Self::CoeffReturnType *,typename Self::Index,typename Self::Index)
```

AST · строки 421–424

```
422 Вызывает eigen_assert(false && "Not implemented")
423 Возвращает true
```

<a id="sym-1804212"></a>

## Eigen::internal::FullReductionKernel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 430 · prototype

```
__global__ EIGEN_HIP_LAUNCH_BOUNDS_1024 void Eigen::internal::FullReductionKernel(R,const S,I_,typename S::CoeffReturnType *,unsigned int *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804213"></a>

## Eigen::internal::ReductionInitFullReduxKernelHalfFloat

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 435 · prototype

```
__global__ EIGEN_HIP_LAUNCH_BOUNDS_1024 void Eigen::internal::ReductionInitFullReduxKernelHalfFloat(R,const S,I_,internal::packet_traits<half>::type *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804214"></a>

## Eigen::internal::FullReductionKernelHalfFloat

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 437 · prototype

```
__global__ EIGEN_HIP_LAUNCH_BOUNDS_1024 void Eigen::internal::FullReductionKernelHalfFloat(R,const S,I_,half *,internal::packet_traits<half>::type *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804215"></a>

## Eigen::internal::InnerReductionKernelHalfFloat

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 439 · prototype

```
__global__ EIGEN_HIP_LAUNCH_BOUNDS_1024 void Eigen::internal::InnerReductionKernelHalfFloat(R,const S,I_,I_,half *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804216"></a>

## Eigen::internal::InnerReductionKernel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 444 · prototype

```
__global__ EIGEN_HIP_LAUNCH_BOUNDS_1024 void Eigen::internal::InnerReductionKernel(R,const S,I_,I_,typename S::CoeffReturnType *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804217"></a>

## Eigen::internal::OuterReductionKernel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 447 · prototype

```
__global__ EIGEN_HIP_LAUNCH_BOUNDS_1024 void Eigen::internal::OuterReductionKernel(R,const S,I_,I_,typename S::CoeffReturnType *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804218"></a>

## Eigen::TensorReductionOp::TensorReductionOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 481 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorReductionOp::TensorReductionOp(const XprType & expr,const Dims & dims)
```

AST · строки 481–482

```
481 Инициализирует — : m_expr(expr), m_dims(dims)
482 Пустое тело функции.
```

<a id="sym-1804219"></a>

## Eigen::TensorReductionOp::TensorReductionOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 484 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorReductionOp::TensorReductionOp(const XprType & expr,const Dims & dims,const Op & reducer)
```

AST · строки 484–485

```
484 Инициализирует — : m_expr(expr), m_dims(dims), m_reducer(reducer)
485 Пустое тело функции.
```

<a id="sym-1804220"></a>

## Eigen::TensorReductionOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 488 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const XprType & Eigen::TensorReductionOp::expression() const
```

Границы Ctags · строки 488–488

```
488 Возвращает m_expr
```

<a id="sym-1804221"></a>

## Eigen::TensorReductionOp::dims

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 490 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dims & Eigen::TensorReductionOp::dims() const
```

Границы Ctags · строки 490–490

```
490 Возвращает m_dims
```

<a id="sym-1804222"></a>

## Eigen::TensorReductionOp::reducer

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 492 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Op & Eigen::TensorReductionOp::reducer() const
```

Границы Ctags · строки 492–492

```
492 Возвращает m_reducer
```

<a id="sym-1804223"></a>

## Eigen::TensorReductionEvaluatorBase::TensorReductionEvaluatorBase

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 552 · function

```
EIGEN_STRONG_INLINE Eigen::TensorReductionEvaluatorBase::TensorReductionEvaluatorBase(const XprType & op,const Device & device)
```

Границы Ctags · строки 552–629

```
555 Вызывает EIGEN_STATIC_ASSERT((NumInputDims >= NumReducedDims), YOU_MADE_A_PROGRAMMING_MISTAKE)
556 Вызывает EIGEN_STATIC_ASSERT((!ReducingInnerMostDims | !PreservingInnerMostDims | (NumReducedDims == NumInputDims)), YOU_MADE_A_PROGRAMMING_MISTAKE)
560 Цикл — for (int i = 0; i < NumInputDims; ++i)
561   Записывает в m_reduced[i] значение false
563 Цикл — for (int i = 0; i < NumReducedDims; ++i)
564   Вызывает eigen_assert(op.dims()[i] >= 0)
565   Вызывает eigen_assert(op.dims()[i] < NumInputDims)
566   Записывает в m_reduced[op.dims()[i]] значение true
569 Объявляет — const typename TensorEvaluator<ArgType, Device>::Dimensions& input_dims = m_impl.dimensions();
570 Вызывает internal::DimInitializer<Dimensions>::run(input_dims, m_reduced, &m_dimensions, &m_reducedDims)
573 Если (NumOutputDims > 0)
574   Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
575     Записывает в m_outputStrides[0] значение 1
576     Цикл — for (int i = 1; i < NumOutputDims; ++i)
577       Записывает в m_outputStrides[i] значение m_outputStrides[i - 1] * m_dimensions[i - 1]
578       Записывает в m_fastOutputStrides[i] значение internal::TensorIntDivisor<Index>(m_outputStrides[i])
580   Иначе
581     Записывает в m_outputStrides[NumOutputDims - 1] значение 1
582     Цикл — for (int i = NumOutputDims - 2; i >= 0; --i)
583       Записывает в m_outputStrides[i] значение m_outputStrides[i + 1] * m_dimensions[i + 1]
584       Записывает в m_fastOutputStrides[i] значение internal::TensorIntDivisor<Index>(m_outputStrides[i])
590 Если (NumInputDims > 0)
591   Объявляет — array<Index, NumInputDims> input_strides;
592   Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
593     Записывает в input_strides[0] значение 1
594     Цикл — for (int i = 1; i < NumInputDims; ++i)
595       Записывает в input_strides[i] значение input_strides[i-1] * input_dims[i-1]
597   Иначе
598     Записывает в input_strides.back() значение 1
599     Цикл — for (int i = NumInputDims - 2; i >= 0; --i)
600       Записывает в input_strides[i] значение input_strides[i + 1] * input_dims[i + 1]
604   Объявляет — int outputIndex = 0;
605   Объявляет — int reduceIndex = 0;
606   Цикл — for (int i = 0; i < NumInputDims; ++i)
607     Если (m_reduced[i])
608       Записывает в m_reducedStrides[reduceIndex] значение input_strides[i]
609       Операция — ++reduceIndex
610     Иначе
611       Записывает в m_preservedStrides[outputIndex] значение input_strides[i]
612       Записывает в m_output_to_input_dim_map[outputIndex] значение i
613       Операция — ++outputIndex
619 Если (NumOutputDims == 0)
620   Записывает в m_preservedStrides[0] значение internal::array_prod(input_dims)
623 Записывает в m_numValuesToReduce значение NumOutputDims == 0 ? internal::array_prod(input_dims) : (static_cast<int>(Layout) == static_cast<int>(ColMajor)) ? m_preservedStrides[0] : m_preservedStrides[NumOutputDims - 1]
```

<a id="sym-1804224"></a>

## Eigen::TensorReductionEvaluatorBase::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 631 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorReductionEvaluatorBase::dimensions() const
```

Границы Ctags · строки 631–631

```
631 Возвращает m_dimensions
```

<a id="sym-1804225"></a>

## Eigen::TensorReductionEvaluatorBase::evalSubExprsIfNeededCommon

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 634 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorReductionEvaluatorBase::evalSubExprsIfNeededCommon(EvaluatorPointerType data)
```

AST · строки 634–737

```
636 Если ((RunningFullReduction && RunningOnSycl) ||(RunningFullReduction && internal::FullReducer<Self, Op, Device>::HasOptimizedImplementation && ((RunningOnGPU && (m_device.majorDeviceVersion() >= 3)) || !RunningOnGPU)))
640   Объявляет — bool need_assign = false;
641   Если (!data)
642     Записывает в m_result значение static_cast<EvaluatorPointerType>(m_device.get((CoeffReturnType*)m_device.allocate_temp(sizeof(CoeffReturnType))))
643     Записывает в data значение m_result
644     Записывает в need_assign значение true
646   Объявляет — Op reducer(m_reducer);
647   Вызывает internal::FullReducer<Self, Op, Device>::run(*this, reducer, m_device, data)
648   Возвращает need_assign
652 Иначе
652   Если ((RunningOnGPU && (m_device.majorDeviceVersion() >= 3)) || (RunningOnSycl))
653     Объявляет — bool reducing_inner_dims = true;
654     Цикл — for (int i = 0; i < NumReducedDims; ++i)
655       Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
656         Обновляет reducing_inner_dims операцией &= с m_reduced[i]
657       Иначе
658         Обновляет reducing_inner_dims операцией &= с m_reduced[NumInputDims - 1 - i]
661     Если (internal::InnerReducer<Self, Op, Device>::HasOptimizedImplementation && (reducing_inner_dims || ReducingInnerMostDims))
663       Объявляет — const Index num_values_to_reduce = internal::array_prod(m_reducedDims);
664       Объявляет — const Index num_coeffs_to_preserve = internal::array_prod(m_dimensions);
665       Если (!data)
666         Если ((num_coeffs_to_preserve < 1024 && num_values_to_reduce > num_coeffs_to_preserve && num_values_to_reduce > 128) || (RunningOnSycl))
667           Записывает в data значение static_cast<EvaluatorPointerType>(m_device.get((CoeffReturnType*)m_device.allocate_temp(sizeof(CoeffReturnType) * num_coeffs_to_preserve)))
668           Записывает в m_result значение data
670         Иначе
671           Возвращает true
674       Объявляет — Op reducer(m_reducer);
676       Если (internal::InnerReducer<Self, Op, Device>::run(*this, reducer, m_device, data, num_values_to_reduce, num_coeffs_to_preserve))
677         Если (m_result)
678           Вызывает m_device.deallocate_temp(m_result)
679           Записывает в m_result значение NULL
681         Возвращает true
682       Иначе
683         Возвращает (m_result != NULL)
687     Объявляет — bool preserving_inner_dims = true;
688     Цикл — for (int i = 0; i < NumReducedDims; ++i)
689       Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
690         Обновляет preserving_inner_dims операцией &= с m_reduced[NumInputDims - 1 - i]
691       Иначе
692         Обновляет preserving_inner_dims операцией &= с m_reduced[i]
695     Если (internal::OuterReducer<Self, Op, Device>::HasOptimizedImplementation && preserving_inner_dims)
697       Объявляет — const Index num_values_to_reduce = internal::array_prod(m_reducedDims);
698       Объявляет — const Index num_coeffs_to_preserve = internal::array_prod(m_dimensions);
699       Если (!data)
700         Если ((num_coeffs_to_preserve < 1024 && num_values_to_reduce > num_coeffs_to_preserve && num_values_to_reduce > 32) || (RunningOnSycl))
701           Записывает в data значение static_cast<EvaluatorPointerType>(m_device.get((CoeffReturnType*)m_device.allocate_temp(sizeof(CoeffReturnType) * num_coeffs_to_preserve)))
702           Записывает в m_result значение data
704         Иначе
705           Возвращает true
708       Объявляет — Op reducer(m_reducer);
710       Если (internal::OuterReducer<Self, Op, Device>::run(*this, reducer, m_device, data, num_values_to_reduce, num_coeffs_to_preserve))
711         Если (m_result)
712           Вызывает m_device.deallocate_temp(m_result)
713           Записывает в m_result значение NULL
715         Возвращает true
716       Иначе
717         Возвращает (m_result != NULL)
720     Ветка препроцессора — #if defined(EIGEN_USE_SYCL)
723       Если (RunningOnSycl)
724         Объявляет — const Index num_values_to_reduce = internal::array_prod(m_reducedDims);
725         Объявляет — const Index num_coeffs_to_preserve = internal::array_prod(m_dimensions);
726         Если (!data)
727           Записывает в data значение static_cast<EvaluatorPointerType>(m_device.get((CoeffReturnType*)m_device.allocate_temp(sizeof(CoeffReturnType) * num_coeffs_to_preserve)))
728           Записывает в m_result значение data
730         Объявляет — Op reducer(m_reducer);
731         Вызывает internal::GenericReducer<Self, Op, Device>::run(*this, reducer, m_device, data, num_values_to_reduce, num_coeffs_to_preserve)
732         Возвращает (m_result != NULL)
736 Возвращает true
```

<a id="sym-1804226"></a>

## Eigen::TensorReductionEvaluatorBase::evalSubExprsIfNeededAsync

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 743 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorReductionEvaluatorBase::evalSubExprsIfNeededAsync(EvaluatorPointerType data,EvalSubExprsCallback done)
```

AST · строки 743–748

```
745 Вызывает m_impl.evalSubExprsIfNeededAsync(NULL, [this, data, done](bool) { done(evalSubExprsIfNeededCommon(data)); })
```

<a id="sym-1804227"></a>

## Eigen::TensorReductionEvaluatorBase::evalSubExprsIfNeededAsync::__anonc0c277480202

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 745 · function

```
Eigen::TensorReductionEvaluatorBase::evalSubExprsIfNeededAsync::__anonc0c277480202(bool)
```

Лямбда AST · строки 745–747

```
745 Захват лямбды — [this, data, done]
746 Вызывает done(evalSubExprsIfNeededCommon(data))
```

<a id="sym-1804228"></a>

## Eigen::TensorReductionEvaluatorBase::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 752 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorReductionEvaluatorBase::evalSubExprsIfNeeded(EvaluatorPointerType data)
```

AST · строки 752–755

```
753 Вызывает m_impl.evalSubExprsIfNeeded(NULL)
754 Возвращает evalSubExprsIfNeededCommon(data)
```

<a id="sym-1804229"></a>

## Eigen::TensorReductionEvaluatorBase::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 757 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorReductionEvaluatorBase::cleanup()
```

AST · строки 757–763

```
758 Вызывает m_impl.cleanup()
759 Если (m_result)
760   Вызывает m_device.deallocate_temp(m_result)
761   Записывает в m_result значение NULL
```

<a id="sym-1804230"></a>

## Eigen::TensorReductionEvaluatorBase::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 765 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorReductionEvaluatorBase::coeff(Index index) const
```

AST · строки 765–781

```
767 Если (( RunningFullReduction || RunningOnGPU) && m_result )
768   Возвращает *(m_result + index)
770 Объявляет — Op reducer(m_reducer);
771 Если (ReducingInnerMostDims || RunningFullReduction)
772   Объявляет — const Index num_values_to_reduce = (static_cast<int>(Layout) == static_cast<int>(ColMajor)) ? m_preservedStrides[0] : m_preservedStrides[NumPreservedStrides - 1];
774   Возвращает internal::InnerMostDimReducer<Self, Op>::reduce(*this, firstInput(index), num_values_to_reduce, reducer)
776 Иначе
777   Объявляет — typename Self::CoeffReturnType accum = reducer.initialize();
778   Вызывает internal::GenericDimReducer<NumReducedDims-1, Self, Op>::reduce(*this, firstInput(index), reducer, &accum)
779   Возвращает reducer.finalize(accum)
```

<a id="sym-1804231"></a>

## Eigen::TensorReductionEvaluatorBase::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 785 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorReductionEvaluatorBase::packet(Index index) const
```

AST с фрагментами · строки 785–825

```
787 Вызывает EIGEN_STATIC_ASSERT((PacketSize > 1), YOU_MADE_A_PROGRAMMING_MISTAKE)
788 Вызывает eigen_assert(index + PacketSize - 1 < Index(internal::array_prod(dimensions())))
790 Если (RunningOnGPU && m_result)
791   Возвращает internal::pload<PacketReturnType>(m_result + index)
794 Объявляет — EIGEN_ALIGN_MAX typename internal::remove_const<CoeffReturnType>::type values[PacketSize];
795 Если (ReducingInnerMostDims)
796   Объявляет — const Index num_values_to_reduce = (static_cast<int>(Layout) == static_cast<int>(ColMajor)) ? m_preservedStrides[0] : m_preservedStrides[NumPreservedStrides - 1];
798   Объявляет — const Index firstIndex = firstInput(index);
799   Цикл — for (Index i = 0; i < PacketSize; ++i)
800     Объявляет — Op reducer(m_reducer);
801     Записывает в values[i] значение internal::InnerMostDimReducer<Self, Op>::reduce(*this, firstIndex + i * num_values_to_reduce, num_values_to_reduce, reducer)
804 Иначе
804   Если (PreservingInnerMostDims)
805     Объявляет — const Index firstIndex = firstInput(index);
806     Объявляет — const int innermost_dim = (static_cast<int>(Layout) == static_cast<int>(ColMajor)) ? 0 : NumOutputDims - 1;
808     Если (((firstIndex % m_dimensions[innermost_dim]) + PacketSize - 1) < m_dimensions[innermost_dim])
809       Объявляет — Op reducer(m_reducer);
810       Объявляет — typename Self::PacketReturnType accum = reducer.template initializePacket<typename Self::PacketReturnType>();
811       Вызывает internal::InnerMostDimPreserver<NumReducedDims-1, Self, Op>::reduce(*this, firstIndex, reducer, &accum)
812       Возвращает reducer.finalizePacket(accum)
813     Иначе
814       Цикл — for (int i = 0; i < PacketSize; ++i)
815         Записывает в values[i] значение coeff(index + i)
818   Иначе
819     Цикл — for (int i = 0; i < PacketSize; ++i)
820       Записывает в values[i] значение coeff(index + i)
823 Объявляет — PacketReturnType rslt = internal::pload<PacketReturnType>(values);
824 Возвращает rslt
```

<a id="sym-1804232"></a>

## Eigen::TensorReductionEvaluatorBase::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 828 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorReductionEvaluatorBase::costPerCoeff(bool vectorized) const
```

AST · строки 828–837

```
829 Если (RunningFullReduction && m_result)
830   Возвращает TensorOpCost(sizeof(CoeffReturnType), 0, 0, vectorized, PacketSize)
831 Иначе
832   Объявляет — const Index num_values_to_reduce = internal::array_prod(m_reducedDims);
833   Объявляет — const double compute_cost = num_values_to_reduce * internal::functor_traits<Op>::Cost;
834   Возвращает m_impl.costPerCoeff(vectorized) * num_values_to_reduce + TensorOpCost(0, 0, compute_cost, vectorized, PacketSize)
```

<a id="sym-1804233"></a>

## Eigen::TensorReductionEvaluatorBase::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 839 · function

```
EIGEN_DEVICE_FUNC EvaluatorPointerType Eigen::TensorReductionEvaluatorBase::data() const
```

AST · строки 839–839

```
839 Возвращает m_result
```

<a id="sym-1804234"></a>

## Eigen::TensorReductionEvaluatorBase::impl

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 840 · function

```
EIGEN_DEVICE_FUNC const TensorEvaluator<ArgType,Device> & Eigen::TensorReductionEvaluatorBase::impl() const
```

Границы Ctags · строки 840–840

```
840 Возвращает m_impl
```

<a id="sym-1804235"></a>

## Eigen::TensorReductionEvaluatorBase::device

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 841 · function

```
EIGEN_DEVICE_FUNC const Device & Eigen::TensorReductionEvaluatorBase::device() const
```

Границы Ctags · строки 841–841

```
841 Возвращает m_device
```

<a id="sym-1804236"></a>

## Eigen::TensorReductionEvaluatorBase::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 844 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorReductionEvaluatorBase::bind(cl::sycl::handler & cgh) const
```

AST · строки 844–847

```
845 Вызывает m_impl.bind(cgh)
846 Вызывает m_result.bind(cgh)
```

<a id="sym-1804237"></a>

## Eigen::TensorReductionEvaluatorBase::internal::FullReductionKernel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 859 · prototype

```
KERNEL_FRIEND void Eigen::TensorReductionEvaluatorBase::internal::FullReductionKernel(R,const S,I_,typename S::CoeffReturnType *,unsigned int *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804238"></a>

## Eigen::TensorReductionEvaluatorBase::internal::ReductionInitFullReduxKernelHalfFloat

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 861 · prototype

```
KERNEL_FRIEND void Eigen::TensorReductionEvaluatorBase::internal::ReductionInitFullReduxKernelHalfFloat(R,const S,I_,internal::packet_traits<Eigen::half>::type *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804239"></a>

## Eigen::TensorReductionEvaluatorBase::internal::FullReductionKernelHalfFloat

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 862 · prototype

```
KERNEL_FRIEND void Eigen::TensorReductionEvaluatorBase::internal::FullReductionKernelHalfFloat(R,const S,I_,half *,internal::packet_traits<Eigen::half>::type *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804240"></a>

## Eigen::TensorReductionEvaluatorBase::internal::InnerReductionKernelHalfFloat

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 863 · prototype

```
KERNEL_FRIEND void Eigen::TensorReductionEvaluatorBase::internal::InnerReductionKernelHalfFloat(R,const S,I_,I_,half *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804241"></a>

## Eigen::TensorReductionEvaluatorBase::internal::InnerReductionKernel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 865 · prototype

```
KERNEL_FRIEND void Eigen::TensorReductionEvaluatorBase::internal::InnerReductionKernel(R,const S,I_,I_,typename S::CoeffReturnType *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804242"></a>

## Eigen::TensorReductionEvaluatorBase::internal::OuterReductionKernel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 867 · prototype

```
KERNEL_FRIEND void Eigen::TensorReductionEvaluatorBase::internal::OuterReductionKernel(R,const S,I_,I_,typename S::CoeffReturnType *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804243"></a>

## Eigen::TensorReductionEvaluatorBase::firstInput

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 887 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorReductionEvaluatorBase::firstInput(Index index) const
```

AST · строки 887–925

```
888 Если (ReducingInnerMostDims)
889   Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
890     Возвращает index * m_preservedStrides[0]
891   Иначе
892     Возвращает index * m_preservedStrides[NumPreservedStrides - 1]
896 Объявляет — Index startInput = 0;
897 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
898   Цикл — for (int i = NumOutputDims - 1; i > 0; --i)
900     Объявляет — const Index idx = index / m_outputStrides[i];
901     Обновляет startInput операцией += с idx * m_preservedStrides[i]
902     Обновляет index операцией -= с idx * m_outputStrides[i]
904   Если (PreservingInnerMostDims)
905     Вызывает eigen_assert(m_preservedStrides[0] == 1)
906     Обновляет startInput операцией += с index
907   Иначе
908     Обновляет startInput операцией += с index * m_preservedStrides[0]
910 Иначе
911   Цикл — for (int i = 0; i < NumOutputDims - 1; ++i)
913     Объявляет — const Index idx = index / m_outputStrides[i];
914     Обновляет startInput операцией += с idx * m_preservedStrides[i]
915     Обновляет index операцией -= с idx * m_outputStrides[i]
917   Если (PreservingInnerMostDims)
918     Вызывает eigen_assert(m_preservedStrides[NumPreservedStrides - 1] == 1)
919     Обновляет startInput операцией += с index
920   Иначе
921     Обновляет startInput операцией += с index * m_preservedStrides[NumPreservedStrides - 1]
924 Возвращает startInput
```

<a id="sym-1804244"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 973 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const typename Base::XprType & op,const Device & device)
```

Границы Ctags · строки 973–973

```
973 Пустое тело функции.
```

<a id="sym-1804245"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 982 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const typename Base::XprType & op,const Eigen::SyclDevice & device)
```

Границы Ctags · строки 982–982

```
982 Пустое тело функции.
```

<a id="sym-1804246"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 985 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename Base::CoeffReturnType Eigen::TensorEvaluator::coeff(typename Base::Index index) const
```

Границы Ctags · строки 985–987

```
986 Возвращает *(this->data() + index)
```

<a id="sym-1804247"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReduction.h, строка 991 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename Base::PacketReturnType Eigen::TensorEvaluator::packet(typename Base::Index index) const
```

Границы Ctags · строки 991–993

```
992 Возвращает internal::pload<typename Base::PacketReturnType>(this->data() + index)
```

<a id="sym-1804248"></a>

## Eigen::internal::atomicReduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 25 · function

```
__device__ EIGEN_ALWAYS_INLINE void Eigen::internal::atomicReduce(T * output,T accum,R & reducer)
```

AST · строки 25–68

```
26 Ветка препроцессора — #if (defined(EIGEN_HIP_DEVICE_COMPILE) && defined(__HIP_ARCH_HAS_WARP_SHUFFLE__)) || (EIGEN_CUDA_ARCH >= 300)
27   Если (sizeof(T) == 4)
29     Объявляет — unsigned int oldval = *reinterpret_cast<unsigned int*>(output);
30     Объявляет — unsigned int newval = oldval;
31     Вызывает reducer.reduce(accum, reinterpret_cast<T*>(&newval))
32     Если (newval == oldval)
33       Завершает вызов без значения
35     Объявляет — unsigned int readback;
36     Цикл с условием — while ((readback = atomicCAS((unsigned int*)output, oldval, newval)) != oldval)
37       Записывает в oldval значение readback
38       Записывает в newval значение oldval
39       Вызывает reducer.reduce(accum, reinterpret_cast<T*>(&newval))
40       Если (newval == oldval)
41         Завершает вызов без значения
45   Иначе
45     Если (sizeof(T) == 8)
46       Объявляет — unsigned long long oldval = *reinterpret_cast<unsigned long long*>(output);
47       Объявляет — unsigned long long newval = oldval;
48       Вызывает reducer.reduce(accum, reinterpret_cast<T*>(&newval))
49       Если (newval == oldval)
50         Завершает вызов без значения
52       Объявляет — unsigned long long readback;
53       Цикл с условием — while ((readback = atomicCAS((unsigned long long*)output, oldval, newval)) != oldval)
54         Записывает в oldval значение readback
55         Записывает в newval значение oldval
56         Вызывает reducer.reduce(accum, reinterpret_cast<T*>(&newval))
57         Если (newval == oldval)
58           Завершает вызов без значения
62     Иначе
63       Вызывает gpu_assert(0 && "Wordsize not supported")
65   Ветка препроцессора — #else // EIGEN_CUDA_ARCH >= 300
66     Вызывает gpu_assert(0 && "Shouldn't be called on unsupported device")
```

<a id="sym-1804249"></a>

## Eigen::internal::atomicExchCustom

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 72 · function

```
__device__ Type Eigen::internal::atomicExchCustom(Type * address,Type val)
```

Возвращает результат atomicExch с аргументами address, val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает atomicExch(address, val)
```

<a id="sym-1804250"></a>

## Eigen::internal::atomicExchCustom

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 77 · function

```
__device__ double Eigen::internal::atomicExchCustom(double * address,double val)
```

AST · строки 77–80

```
78 Объявляет — unsigned long long int* address_as_ull = reinterpret_cast<unsigned long long int*>(address);
79 Возвращает __longlong_as_double(atomicExch(address_as_ull, __double_as_longlong(val)))
```

<a id="sym-1804251"></a>

## Eigen::internal::atomicReduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 84 · function

```
__device__ void Eigen::internal::atomicReduce(half2 * output,half2 accum,R & reducer)
```

AST · строки 84–100

```
85 Объявляет — unsigned int oldval = *reinterpret_cast<unsigned int*>(output);
86 Объявляет — unsigned int newval = oldval;
87 Вызывает reducer.reducePacket(accum, reinterpret_cast<half2*>(&newval))
88 Если (newval == oldval)
89   Завершает вызов без значения
91 Объявляет — unsigned int readback;
92 Цикл с условием — while ((readback = atomicCAS((unsigned int*)output, oldval, newval)) != oldval)
93   Записывает в oldval значение readback
94   Записывает в newval значение oldval
95   Вызывает reducer.reducePacket(accum, reinterpret_cast<half2*>(&newval))
96   Если (newval == oldval)
97     Завершает вызов без значения
```

<a id="sym-1804252"></a>

## Eigen::internal::atomicReduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 103 · function

```
__device__ void Eigen::internal::atomicReduce(Packet4h2 * output,Packet4h2 accum,R & reducer)
```

AST · строки 103–109

```
104 Объявляет — half2* houtput=reinterpret_cast<half2*>(output);
105 Объявляет — half2* haccum=reinterpret_cast<half2*>(&accum);
106 Цикл — for(int i=0;i<4;++i)
107   Вызывает atomicReduce(houtput+i,*(haccum+i),reducer)
```

<a id="sym-1804253"></a>

## Eigen::internal::atomicReduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 113 · function

```
__device__ void Eigen::internal::atomicReduce(float * output,float accum,SumReducer<float> &)
```

AST · строки 113–119

```
114 Ветка препроцессора — #if (defined(EIGEN_HIP_DEVICE_COMPILE) && defined(__HIP_ARCH_HAS_WARP_SHUFFLE__)) || (EIGEN_CUDA_ARCH >= 300)
115   Вызывает atomicAdd(output, accum)
116   Ветка препроцессора — #else // EIGEN_CUDA_ARCH >= 300
117     Вызывает gpu_assert(0 && "Shouldn't be called on unsupported device")
```

<a id="sym-1804254"></a>

## Eigen::internal::ReductionInitKernel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 123 · function

```
__global__ EIGEN_HIP_LAUNCH_BOUNDS_1024 void Eigen::internal::ReductionInitKernel(const CoeffType val,Index num_preserved_coeffs,CoeffType * output)
```

AST · строки 123–129

```
124 Объявляет — const Index thread_id = blockIdx.x * blockDim.x + threadIdx.x;
125 Объявляет — const Index num_threads = blockDim.x * gridDim.x;
126 Цикл — for (Index i = thread_id; i < num_preserved_coeffs; i += num_threads)
127   Записывает в output[i] значение val
```

<a id="sym-1804255"></a>

## Eigen::internal::FullReductionKernel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 134 · function

```
__global__ EIGEN_HIP_LAUNCH_BOUNDS_1024 void Eigen::internal::FullReductionKernel(Reducer reducer,const Self input,Index num_coeffs,typename Self::CoeffReturnType * output,unsigned int * semaphore)
```

AST · строки 134–210

```
136 Ветка препроцессора — #if (defined(EIGEN_HIP_DEVICE_COMPILE) && defined(__HIP_ARCH_HAS_WARP_SHUFFLE__)) || (EIGEN_CUDA_ARCH >= 300)
138   Объявляет — const Index first_index = blockIdx.x * BlockSize * NumPerThread + threadIdx.x;
139   Если (gridDim.x == 1)
140     Если (first_index == 0)
141       Записывает в *output значение reducer.initialize()
144   Иначе
145     Если (threadIdx.x == 0)
146       Объявляет — unsigned int block = atomicCAS(semaphore, 0u, 1u);
147       Если (block == 0)
149         Вызывает atomicExchCustom(output, reducer.initialize())
150         Вызывает __threadfence()
151         Вызывает atomicExch(semaphore, 2u)
153       Иначе
156         Объявляет — unsigned int val;
157         Тело цикла — do
158           Записывает в val значение atomicCAS(semaphore, 2u, 2u)
157         Условие продолжения — (val < 2u)
165   Вызывает __syncthreads()
167   Вызывает eigen_assert(gridDim.x == 1 || *semaphore >= 2u)
169   Объявляет — typename Self::CoeffReturnType accum = reducer.initialize();
170   Объявляет — Index max_iter = numext::mini<Index>(num_coeffs - first_index, NumPerThread*BlockSize);
171   Цикл — for (Index i = 0; i < max_iter; i+=BlockSize)
172     Объявляет — const Index index = first_index + i;
173     Вызывает eigen_assert(index < num_coeffs)
174     Объявляет — typename Self::CoeffReturnType val = input.m_impl.coeff(index);
175     Вызывает reducer.reduce(val, &accum)
178   Операция — #pragma unroll
179   Цикл — for (int offset = warpSize/2; offset > 0; offset /= 2)
180     Ветка препроцессора — #if defined(EIGEN_HIPCC)
184       Если (std::is_floating_point<typename Self::CoeffReturnType>::value)
185         Вызывает reducer.reduce(__shfl_down(static_cast<float>(accum), offset, warpSize), &accum)
186       Иначе
187         Вызывает reducer.reduce(__shfl_down(static_cast<int>(accum), offset, warpSize), &accum)
189       Ветка препроцессора — #elif defined(EIGEN_CUDA_SDK_VER) && EIGEN_CUDA_SDK_VER < 90000
190         Вызывает reducer.reduce(__shfl_down(accum, offset, warpSize), &accum)
191         Ветка препроцессора — #else
192           Вызывает reducer.reduce(__shfl_down_sync(0xFFFFFFFF, accum, offset, warpSize), &accum)
196   Если ((threadIdx.x & (warpSize - 1)) == 0)
197     Вызывает atomicReduce(output, accum, reducer)
200   Если (gridDim.x > 1 && threadIdx.x == 0)
202     Вызывает atomicInc(semaphore, gridDim.x + 1)
203     Ветка препроцессора — #if defined(EIGEN_HIPCC)
204       Вызывает __threadfence_system()
207   Ветка препроцессора — #else // EIGEN_CUDA_ARCH >= 300
208     Вызывает gpu_assert(0 && "Shouldn't be called on unsupported device")
```

<a id="sym-1804256"></a>

## Eigen::internal::ReductionInitFullReduxKernelHalfFloat

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 216 · function

```
__global__ EIGEN_HIP_LAUNCH_BOUNDS_1024 void Eigen::internal::ReductionInitFullReduxKernelHalfFloat(Reducer reducer,const Self input,Index num_coeffs,packet_traits<Eigen::half>::type * scratch)
```

AST · строки 216–237

```
218 Вызывает eigen_assert(blockDim.x == 1)
219 Вызывает eigen_assert(gridDim.x == 1)
220 Операция — typedef packet_traits<Eigen::half>::type packet_type;
221 Объявляет — Index packet_remainder = num_coeffs % Index(unpacket_traits<packet_type>::size);
223 Если (packet_remainder != 0)
224   Объявляет — half2* h2scratch = reinterpret_cast<half2*>(scratch);
225   Цикл — for (Index i = num_coeffs - packet_remainder; i + 2 <= num_coeffs; i += 2)
226     Записывает в *h2scratch значение __halves2half2(input.m_impl.coeff(i), input.m_impl.coeff(i + 1))
228     Операция — h2scratch++
230   Если ((num_coeffs & 1) != 0)
231     Объявляет — half lastCoeff = input.m_impl.coeff(num_coeffs - 1);
232     Записывает в *h2scratch значение __halves2half2(lastCoeff, reducer.initialize())
234 Иначе
235   Записывает в *scratch значение reducer.template initializePacket<packet_type>()
```

<a id="sym-1804257"></a>

## Eigen::internal::ReductionInitKernelHalfFloat

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 241 · function

```
__global__ EIGEN_HIP_LAUNCH_BOUNDS_1024 void Eigen::internal::ReductionInitKernelHalfFloat(Reducer reducer,const Self input,Index num_coeffs,half * output)
```

AST · строки 241–257

```
242 Объявляет — const Index thread_id = blockIdx.x * blockDim.x + threadIdx.x;
243 Объявляет — const Index num_threads = blockDim.x * gridDim.x;
244 Операция — typedef typename packet_traits<Eigen::half>::type PacketType;
246 Объявляет — const Index num_packets = num_coeffs / Index(unpacket_traits<PacketType>::size);
248 Объявляет — PacketType* p_output = reinterpret_cast<PacketType*>(output);
249 Цикл — for (Index i = thread_id; i < num_packets; i += num_threads)
250   Записывает в p_output[i] значение reducer.template initializePacket<PacketType>()
252 Объявляет — Index packet_remainder = num_coeffs % Index(unpacket_traits<PacketType>::size);
254 Если (thread_id < packet_remainder)
255   Записывает в output[num_coeffs - packet_remainder + thread_id] значение reducer.initialize()
```

<a id="sym-1804258"></a>

## Eigen::internal::FullReductionKernelHalfFloat

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 261 · function

```
__global__ EIGEN_HIP_LAUNCH_BOUNDS_1024 void Eigen::internal::FullReductionKernelHalfFloat(Reducer reducer,const Self input,Index num_coeffs,half * output,packet_traits<Eigen::half>::type * scratch)
```

AST · строки 261–357

```
263 Операция — typedef typename packet_traits<Eigen::half>::type PacketType;
264 Объявляет — const int packet_width = unpacket_traits<PacketType>::size;
265 Вызывает eigen_assert(NumPerThread % packet_width == 0)
266 Объявляет — const Index first_index = blockIdx.x * BlockSize * NumPerThread + packet_width * threadIdx.x;
271 Если (gridDim.x == 1)
272   Если (first_index == 0)
273     Объявляет — int rem = num_coeffs % packet_width;
274     Если (rem != 0)
275       Объявляет — half2* p_scratch = reinterpret_cast<half2*>(scratch);
276       Записывает в *scratch значение reducer.template initializePacket<PacketType>()
277       Цикл — for (int i = 0; i < rem / 2; i++)
278         Записывает в *p_scratch значение __halves2half2( input.m_impl.coeff(num_coeffs - packet_width + 2 * i), input.m_impl.coeff(num_coeffs - packet_width + 2 * i + 1))
281         Операция — p_scratch++
283       Если ((num_coeffs & 1) != 0)
284         Объявляет — half last = input.m_impl.coeff(num_coeffs - 1);
285         Записывает в *p_scratch значение __halves2half2(last, reducer.initialize())
287     Иначе
288       Записывает в *scratch значение reducer.template initializePacket<PacketType>()
291   Вызывает __syncthreads()
294 Объявляет — PacketType accum = reducer.template initializePacket<PacketType>();
295 Объявляет — const Index max_iter = numext::mini<Index>((num_coeffs - first_index) / packet_width, NumPerThread * BlockSize / packet_width);
298 Цикл — for (Index i = 0; i < max_iter; i += BlockSize)
299   Объявляет — const Index index = first_index + packet_width * i;
300   Вызывает eigen_assert(index + packet_width < num_coeffs)
301   Объявляет — PacketType val = input.m_impl.template packet<Unaligned>(index);
302   Вызывает reducer.reducePacket(val, &accum)
305 Операция — #pragma unroll
306 Цикл — for (int offset = warpSize/2; offset > 0; offset /= 2)
307   Ветка препроцессора — #if defined(EIGEN_HIPCC)
308     Объявляет — PacketType r1;
309     Объявляет — half2* hr = reinterpret_cast<half2*>(&r1);
310     Объявляет — half2* hacc = reinterpret_cast<half2*>(&accum);
311     Цикл — for (int i = 0; i < packet_width / 2; i++)
313       Объявляет — union { int i; half2 h; } wka_in, wka_out;
314       Записывает в wka_in.h значение hacc[i]
315       Записывает в wka_out.i значение __shfl_down(wka_in.i, offset, warpSize)
316       Записывает в hr[i] значение wka_out.h
318     Вызывает reducer.reducePacket(r1, &accum)
319     Ветка препроцессора — #elif defined(EIGEN_CUDA_SDK_VER) && EIGEN_CUDA_SDK_VER < 90000
320       Объявляет — PacketType r1;
321       Объявляет — half2* hr = reinterpret_cast<half2*>(&r1);
322       Объявляет — half2* hacc = reinterpret_cast<half2*>(&accum);
323       Цикл — for (int i = 0; i < packet_width / 2; i++)
324         Записывает в hr[i] значение __shfl_down(hacc[i], offset, warpSize)
326       Вызывает reducer.reducePacket(r1, &accum)
327       Ветка препроцессора — #else
328         Объявляет — PacketType r1;
329         Объявляет — half2* hr = reinterpret_cast<half2*>(&r1);
330         Объявляет — half2* hacc = reinterpret_cast<half2*>(&accum);
331         Цикл — for (int i = 0; i < packet_width / 2; i++)
332           Записывает в hr[i] значение __shfl_down_sync(0xFFFFFFFF, hacc[i], (unsigned)offset, warpSize)
334         Вызывает reducer.reducePacket(r1, &accum)
339 Если ((threadIdx.x & (warpSize - 1)) == 0)
340   Вызывает atomicReduce(scratch, accum, reducer)
343 Вызывает __syncthreads()
344 Объявляет — half2* rv1 = reinterpret_cast<half2*>(scratch);
345 Если (packet_width > 2)
346   Вызывает reducer.reducePacket(rv1[2], rv1)
347   Вызывает reducer.reducePacket(rv1[3], rv1 + 1)
348   Вызывает reducer.reducePacket(rv1[1], rv1)
350 Если (gridDim.x == 1)
351   Если (first_index == 0)
352     Объявляет — half tmp = __low2half(*rv1);
353     Вызывает reducer.reduce(__high2half(*rv1), &tmp)
354     Записывает в *output значение tmp
```

<a id="sym-1804259"></a>

## Eigen::internal::ReductionCleanupKernelHalfFloat

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 360 · function

```
__global__ EIGEN_HIP_LAUNCH_BOUNDS_1024 void Eigen::internal::ReductionCleanupKernelHalfFloat(Op reducer,half * output,packet_traits<Eigen::half>::type * scratch)
```

AST · строки 360–371

```
361 Вызывает eigen_assert(threadIdx.x == 1)
362 Объявляет — half2* pscratch = reinterpret_cast<half2*>(scratch);
363 Объявляет — half tmp = __float2half(0.f);
364 Операция — typedef packet_traits<Eigen::half>::type packet_type;
365 Цикл — for (int i = 0; i < unpacket_traits<packet_type>::size; i += 2)
366   Вызывает reducer.reduce(__low2half(*pscratch), &tmp)
367   Вызывает reducer.reduce(__high2half(*pscratch), &tmp)
368   Операция — pscratch++
370 Записывает в *output значение tmp
```

<a id="sym-1804260"></a>

## Eigen::internal::FullReductionLauncher::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 377 · function

```
void Eigen::internal::FullReductionLauncher::run(const Self &,Op &,const GpuDevice &,OutputType *,typename Self::Index)
```

Передаёт управление gpu_assert с аргументами false && "Should only be called on doubles, floats and half floats". Сам вызов записан как отдельная инструкция.

AST · строки 377–379

```
378 Вызывает gpu_assert(false && "Should only be called on doubles, floats and half floats")
```

<a id="sym-1804261"></a>

## Eigen::internal::FullReductionLauncher::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 390 · function

```
void Eigen::internal::FullReductionLauncher::run(const Self & self,Op & reducer,const GpuDevice & device,OutputType * output,typename Self::Index num_coeffs)
```

AST · строки 390–404

```
392 Операция — typedef typename Self::Index Index;
393 Объявляет — const int block_size = 256;
394 Объявляет — const int num_per_thread = 128;
395 Объявляет — const int num_blocks = divup<int>(num_coeffs, block_size * num_per_thread);
397 Объявляет — unsigned int* semaphore = NULL;
398 Если (num_blocks > 1)
399   Записывает в semaphore значение device.semaphore()
402 Вызывает LAUNCH_GPU_KERNEL((FullReductionKernel<block_size, num_per_thread, Self, Op, Index>), num_blocks, block_size, 0, device, reducer, self, num_coeffs, output, semaphore)
```

<a id="sym-1804262"></a>

## Eigen::internal::FullReductionLauncher::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 410 · function

```
void Eigen::internal::FullReductionLauncher::run(const Self &,Op &,const GpuDevice &,half *,typename Self::Index)
```

Передаёт управление gpu_assert с аргументами false && "Should not be called since there is no packet accessor". Сам вызов записан как отдельная инструкция.

AST · строки 410–412

```
411 Вызывает gpu_assert(false && "Should not be called since there is no packet accessor")
```

<a id="sym-1804263"></a>

## Eigen::internal::FullReductionLauncher::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 417 · function

```
void Eigen::internal::FullReductionLauncher::run(const Self & self,Op & reducer,const GpuDevice & device,half * output,typename Self::Index num_coeffs)
```

AST · строки 417–441

```
418 Операция — typedef typename Self::Index Index;
419 Операция — typedef typename packet_traits<Eigen::half>::type PacketType;
421 Объявляет — const int block_size = 256;
422 Объявляет — const int num_per_thread = 128;
423 Объявляет — const int num_blocks = divup<int>(num_coeffs, block_size * num_per_thread);
424 Объявляет — PacketType* scratch = static_cast<PacketType*>(device.scratchpad());
427 Если (num_blocks > 1)
430   Вызывает LAUNCH_GPU_KERNEL((ReductionInitFullReduxKernelHalfFloat<Self, Op, Index>), 1, 1, 0, device, reducer, self, num_coeffs, scratch)
434 Вызывает LAUNCH_GPU_KERNEL((FullReductionKernelHalfFloat<block_size, num_per_thread, Self, Op, Index>), num_blocks, block_size, 0, device, reducer, self, num_coeffs, output, scratch)
437 Если (num_blocks > 1)
438   Вызывает LAUNCH_GPU_KERNEL((ReductionCleanupKernelHalfFloat<Op>), 1, 1, 0, device, reducer, output, scratch)
```

<a id="sym-1804264"></a>

## Eigen::internal::FullReducer::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 463 · function

```
void Eigen::internal::FullReducer::run(const Self & self,Op & reducer,const GpuDevice & device,OutputType * output)
```

AST · строки 463–472

```
464 Вызывает gpu_assert(HasOptimizedImplementation && "Should only be called on doubles, floats or half floats")
465 Объявляет — const Index num_coeffs = array_prod(self.m_impl.dimensions());
467 Если (num_coeffs == 0)
468   Завершает вызов без значения
471 Вызывает FullReductionLauncher<Self, Op, OutputType, reducer_traits<Op, GpuDevice>::PacketAccess>::run(self, reducer, device, output, num_coeffs)
```

<a id="sym-1804265"></a>

## Eigen::internal::InnerReductionKernel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 478 · function

```
__global__ EIGEN_HIP_LAUNCH_BOUNDS_1024 void Eigen::internal::InnerReductionKernel(Reducer reducer,const Self input,Index num_coeffs_to_reduce,Index num_preserved_coeffs,typename Self::CoeffReturnType * output)
```

AST · строки 478–557

```
480 Ветка препроцессора — #if (defined(EIGEN_HIP_DEVICE_COMPILE) && defined(__HIP_ARCH_HAS_WARP_SHUFFLE__)) || (EIGEN_CUDA_ARCH >= 300)
481   Операция — typedef typename Self::CoeffReturnType Type;
482   Вызывает eigen_assert(blockDim.y == 1)
483   Вызывает eigen_assert(blockDim.z == 1)
484   Вызывает eigen_assert(gridDim.y == 1)
485   Вызывает eigen_assert(gridDim.z == 1)
487   Объявляет — const int unroll_times = 16;
488   Вызывает eigen_assert(NumPerThread % unroll_times == 0)
490   Объявляет — const Index input_col_blocks = divup<Index>(num_coeffs_to_reduce, blockDim.x * NumPerThread);
491   Объявляет — const Index num_input_blocks = input_col_blocks * num_preserved_coeffs;
493   Объявляет — const Index num_threads = blockDim.x * gridDim.x;
494   Объявляет — const Index thread_id = blockIdx.x * blockDim.x + threadIdx.x;
497   Если (gridDim.x == 1)
498     Цикл — for (Index i = thread_id; i < num_preserved_coeffs; i += num_threads)
499       Записывает в output[i] значение reducer.initialize()
501     Вызывает __syncthreads()
504   Цикл — for (Index i = blockIdx.x; i < num_input_blocks; i += gridDim.x)
505     Объявляет — const Index row = i / input_col_blocks;
507     Если (row < num_preserved_coeffs)
508       Объявляет — const Index col_block = i % input_col_blocks;
509       Объявляет — const Index col_begin = col_block * blockDim.x * NumPerThread + threadIdx.x;
511       Объявляет — Type reduced_val = reducer.initialize();
513       Цикл — for (Index j = 0; j < NumPerThread; j += unroll_times)
514         Объявляет — const Index last_col = col_begin + blockDim.x * (j + unroll_times - 1);
515         Если (last_col >= num_coeffs_to_reduce)
516           Цикл — for (Index col = col_begin + blockDim.x * j; col < num_coeffs_to_reduce; col += blockDim.x)
517             Объявляет — const Type val = input.m_impl.coeff(row * num_coeffs_to_reduce + col);
518             Вызывает reducer.reduce(val, &reduced_val)
520           Выходит из ближайшего цикла или switch — break;
521         Иначе
523           Операция — #pragma unroll
524           Цикл — for (int k = 0; k < unroll_times; ++k)
525             Объявляет — const Index col = col_begin + blockDim.x * (j + k);
526             Вызывает reducer.reduce(input.m_impl.coeff(row * num_coeffs_to_reduce + col), &reduced_val)
531       Операция — #pragma unroll
532       Цикл — for (int offset = warpSize/2; offset > 0; offset /= 2)
533         Ветка препроцессора — #if defined(EIGEN_HIPCC)
537           Если (std::is_floating_point<Type>::value)
538             Вызывает reducer.reduce(__shfl_down(static_cast<float>(reduced_val), offset), &reduced_val)
539           Иначе
540             Вызывает reducer.reduce(__shfl_down(static_cast<int>(reduced_val), offset), &reduced_val)
542           Ветка препроцессора — #elif defined(EIGEN_CUDA_SDK_VER) && EIGEN_CUDA_SDK_VER < 90000
543             Вызывает reducer.reduce(__shfl_down(reduced_val, offset), &reduced_val)
544             Ветка препроцессора — #else
545               Вызывает reducer.reduce(__shfl_down_sync(0xFFFFFFFF, reduced_val, offset), &reduced_val)
549       Если ((threadIdx.x & (warpSize - 1)) == 0)
550         Вызывает atomicReduce(&(output[row]), reduced_val, reducer)
554   Ветка препроцессора — #else // EIGEN_CUDA_ARCH >= 300
555     Вызывает gpu_assert(0 && "Shouldn't be called on unsupported device")
```

<a id="sym-1804266"></a>

## Eigen::internal::InnerReductionKernelHalfFloat

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 563 · function

```
__global__ EIGEN_HIP_LAUNCH_BOUNDS_1024 void Eigen::internal::InnerReductionKernelHalfFloat(Reducer reducer,const Self input,Index num_coeffs_to_reduce,Index num_preserved_coeffs,half * output)
```

AST · строки 563–742

```
565 Вызывает eigen_assert(blockDim.y == 1)
566 Вызывает eigen_assert(blockDim.z == 1)
567 Вызывает eigen_assert(gridDim.y == 1)
568 Вызывает eigen_assert(gridDim.z == 1)
570 Операция — typedef typename packet_traits<Eigen::half>::type PacketType;
571 Объявляет — const int packet_width = unpacket_traits<PacketType>::size;
572 Объявляет — const int unroll_times = 16 / packet_width;
573 Вызывает eigen_assert(NumPerThread % unroll_times == 0)
574 Вызывает eigen_assert(unroll_times % 2 == 0)
576 Объявляет — const Index input_col_blocks = divup<Index>(num_coeffs_to_reduce, blockDim.x * NumPerThread * 2);
577 Объявляет — const Index num_input_blocks = divup<Index>(input_col_blocks * num_preserved_coeffs, 2);
579 Объявляет — const Index num_threads = blockDim.x * gridDim.x;
580 Объявляет — const Index thread_id = blockIdx.x * blockDim.x + threadIdx.x;
583 Если (gridDim.x == 1)
584   Объявляет — Index i = packet_width * thread_id;
585   Цикл — for (; i + packet_width <= num_preserved_coeffs; i += packet_width * num_threads)
587     Объявляет — PacketType* poutput = reinterpret_cast<PacketType*>(output + i);
588     Записывает в *poutput значение reducer.template initializePacket<PacketType>()
590   Если (i < num_preserved_coeffs)
591     Записывает в output[i] значение reducer.initialize()
593   Вызывает __syncthreads()
596 Цикл — for (Index i = blockIdx.x; i < num_input_blocks; i += gridDim.x)
597   Объявляет — const Index row = 2 * (i / input_col_blocks);
599   Если (row + 1 < num_preserved_coeffs)
600     Объявляет — const Index col_block = i % input_col_blocks;
601     Объявляет — const Index col_begin = packet_width * (col_block * blockDim.x * NumPerThread + threadIdx.x);
604     Объявляет — PacketType reduced_val1 = reducer.template initializePacket<PacketType>();
605     Объявляет — PacketType reduced_val2 = reducer.template initializePacket<PacketType>();
607     Цикл — for (Index j = 0; j < NumPerThread; j += unroll_times)
608       Объявляет — const Index last_col = col_begin + blockDim.x * (j + unroll_times - 1) * packet_width;
610       Если (last_col >= num_coeffs_to_reduce)
611         Объявляет — Index col = col_begin + blockDim.x * j;
612         Цикл — for (; col + packet_width <= num_coeffs_to_reduce; col += blockDim.x)
614           Объявляет — const PacketType val1 = input.m_impl.template packet<Unaligned>( row * num_coeffs_to_reduce + col);
616           Вызывает reducer.reducePacket(val1, &reduced_val1)
617           Объявляет — const PacketType val2 = input.m_impl.template packet<Unaligned>( (row + 1) * num_coeffs_to_reduce + col);
619           Вызывает reducer.reducePacket(val2, &reduced_val2)
621         Если (col < num_coeffs_to_reduce)
622           Объявляет — PacketType r1 = reducer.template initializePacket<PacketType>();
623           Объявляет — PacketType r2 = reducer.template initializePacket<PacketType>();
624           Объявляет — half2* hr1 = reinterpret_cast<half2*>(&r1);
625           Объявляет — half2* hr2 = reinterpret_cast<half2*>(&r2);
626           Цикл с условием — while (col + 1 < num_coeffs_to_reduce)
627             Записывает в *hr1 значение __halves2half2( input.m_impl.coeff(row * num_coeffs_to_reduce + col), input.m_impl.coeff(row * num_coeffs_to_reduce + col + 1))
630             Записывает в *hr2 значение __halves2half2( input.m_impl.coeff((row + 1) * num_coeffs_to_reduce + col), input.m_impl.coeff((row + 1) * num_coeffs_to_reduce + col + 1))
634             Операция — hr1++
635             Операция — hr2++
636             Обновляет col операцией += с 2
638           Если (col < num_coeffs_to_reduce)
640             Объявляет — const half last1 = input.m_impl.coeff(row * num_coeffs_to_reduce + col);
642             Записывает в *hr1 значение __halves2half2(last1, reducer.initialize())
643             Объявляет — const half last2 = input.m_impl.coeff((row + 1) * num_coeffs_to_reduce + col);
645             Записывает в *hr2 значение __halves2half2(last2, reducer.initialize())
647           Вызывает reducer.reducePacket(r1, &reduced_val1)
648           Вызывает reducer.reducePacket(r2, &reduced_val2)
650         Выходит из ближайшего цикла или switch — break;
651       Иначе
653         Операция — #pragma unroll
654         Цикл — for (int k = 0; k < unroll_times; ++k)
655           Объявляет — const Index col = col_begin + blockDim.x * (j + k) * packet_width;
656           Вызывает reducer.reducePacket(input.m_impl.template packet<Unaligned>( row * num_coeffs_to_reduce + col), &reduced_val1)
659           Вызывает reducer.reducePacket(input.m_impl.template packet<Unaligned>( (row + 1) * num_coeffs_to_reduce + col), &reduced_val2)
666     Операция — #pragma unroll
667     Цикл — for (int offset = warpSize/2; offset > 0; offset /= 2)
668       Ветка препроцессора — #if defined(EIGEN_HIPCC)
669         Объявляет — PacketType r1;
670         Объявляет — PacketType r2;
671         Объявляет — half2* hr1 = reinterpret_cast<half2*>(&r1);
672         Объявляет — half2* hr2 = reinterpret_cast<half2*>(&r2);
673         Объявляет — half2* rv1 = reinterpret_cast<half2*>(&reduced_val1);
674         Объявляет — half2* rv2 = reinterpret_cast<half2*>(&reduced_val2);
675         Цикл — for (int i = 0; i < packet_width / 2; i++)
677           Объявляет — union { int i; half2 h; } wka_in1, wka_out1;
678           Записывает в wka_in1.h значение rv1[i]
679           Записывает в wka_out1.i значение __shfl_down(wka_in1.i, offset, warpSize)
680           Записывает в hr1[i] значение wka_out1.h
682           Объявляет — union { int i; half2 h; } wka_in2, wka_out2;
683           Записывает в wka_in2.h значение rv2[i]
684           Записывает в wka_out2.i значение __shfl_down(wka_in2.i, offset, warpSize)
685           Записывает в hr2[i] значение wka_out2.h
687         Вызывает reducer.reducePacket(r1, &reduced_val1)
688         Вызывает reducer.reducePacket(r2, &reduced_val2)
689         Ветка препроцессора — #elif defined(EIGEN_CUDA_SDK_VER) && EIGEN_CUDA_SDK_VER < 90000
690           Объявляет — PacketType r1;
691           Объявляет — PacketType r2;
692           Объявляет — half2* hr1 = reinterpret_cast<half2*>(&r1);
693           Объявляет — half2* hr2 = reinterpret_cast<half2*>(&r2);
694           Объявляет — half2* rv1 = reinterpret_cast<half2*>(&reduced_val1);
695           Объявляет — half2* rv2 = reinterpret_cast<half2*>(&reduced_val2);
696           Цикл — for (int i = 0; i < packet_width / 2; i++)
697             Записывает в hr1[i] значение __shfl_down(rv1[i], offset, warpSize)
698             Записывает в hr2[i] значение __shfl_down(rv2[i], offset, warpSize)
700           Вызывает reducer.reducePacket(r1, &reduced_val1)
701           Вызывает reducer.reducePacket(r2, &reduced_val2)
702           Ветка препроцессора — #else
703             Объявляет — PacketType r1;
704             Объявляет — PacketType r2;
705             Объявляет — half2* hr1 = reinterpret_cast<half2*>(&r1);
706             Объявляет — half2* hr2 = reinterpret_cast<half2*>(&r2);
707             Объявляет — half2* rr1 = reinterpret_cast<half2*>(&reduced_val1);
708             Объявляет — half2* rr2 = reinterpret_cast<half2*>(&reduced_val2);
709             Цикл — for (int i = 0; i < packet_width / 2; i++)
710               Записывает в hr1[i] значение __shfl_down_sync(0xFFFFFFFF, rr1[i], (unsigned)offset, warpSize)
712               Записывает в hr2[i] значение __shfl_down_sync(0xFFFFFFFF, rr2[i], (unsigned)offset, warpSize)
715             Вызывает reducer.reducePacket(r1, &reduced_val1)
716             Вызывает reducer.reducePacket(r2, &reduced_val2)
720     Объявляет — half2* rv1 = reinterpret_cast<half2*>(&reduced_val1);
721     Объявляет — half2* rv2 = reinterpret_cast<half2*>(&reduced_val2);
722     Объявляет — half2 val;
723     Если (packet_width > 2)
724       Вызывает reducer.reducePacket(rv1[2], rv1)
725       Вызывает reducer.reducePacket(rv1[3], rv1 + 1)
726       Вызывает reducer.reducePacket(rv1[1], rv1)
727       Вызывает reducer.reducePacket(rv2[2], rv2)
728       Вызывает reducer.reducePacket(rv2[3], rv2 + 1)
729       Вызывает reducer.reducePacket(rv2[1], rv2)
731     Объявляет — half val1 = __low2half(*rv1);
732     Вызывает reducer.reduce(__high2half(*rv1), &val1)
733     Объявляет — half val2 = __low2half(*rv2);
734     Вызывает reducer.reduce(__high2half(*rv2), &val2)
735     Записывает в val значение __halves2half2(val1, val2)
736     Если ((threadIdx.x & (warpSize - 1)) == 0)
737       Объявляет — half* loc = output + row;
738       Вызывает atomicReduce((half2*)loc, val, reducer)
```

<a id="sym-1804267"></a>

## Eigen::internal::InnerReductionLauncher::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 748 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::InnerReductionLauncher::run(const Self &,Op &,const GpuDevice &,OutputType *,typename Self::Index,typename Self::Index)
```

AST · строки 748–751

```
749 Вызывает gpu_assert(false && "Should only be called to reduce doubles, floats and half floats on a gpu device")
750 Возвращает true
```

<a id="sym-1804268"></a>

## Eigen::internal::InnerReductionLauncher::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 762 · function

```
bool Eigen::internal::InnerReductionLauncher::run(const Self & self,Op & reducer,const GpuDevice & device,OutputType * output,typename Self::Index num_coeffs_to_reduce,typename Self::Index num_preserved_vals)
```

AST · строки 762–789

```
763 Операция — typedef typename Self::Index Index;
765 Объявляет — const Index num_coeffs = num_coeffs_to_reduce * num_preserved_vals;
766 Объявляет — const int block_size = 256;
767 Объявляет — const int num_per_thread = 128;
768 Объявляет — const int dyn_blocks = divup<int>(num_coeffs, block_size * num_per_thread);
769 Объявляет — const int max_blocks = device.getNumGpuMultiProcessors() * device.maxGpuThreadsPerMultiProcessor() / block_size;
771 Объявляет — const int num_blocks = numext::mini<int>(max_blocks, dyn_blocks);
773 Если (num_blocks > 1)
776   Объявляет — const int dyn_blocks = divup<int>(num_preserved_vals, 1024);
777   Объявляет — const int max_blocks = device.getNumGpuMultiProcessors() * device.maxGpuThreadsPerMultiProcessor() / 1024;
779   Объявляет — const int num_blocks = numext::mini<int>(max_blocks, dyn_blocks);
780   Вызывает LAUNCH_GPU_KERNEL((ReductionInitKernel<OutputType, Index>), num_blocks, 1024, 0, device, reducer.initialize(), num_preserved_vals, output)
785 Вызывает LAUNCH_GPU_KERNEL((InnerReductionKernel<num_per_thread, Self, Op, Index>), num_blocks, block_size, 0, device, reducer, self, num_coeffs_to_reduce, num_preserved_vals, output)
788 Возвращает false
```

<a id="sym-1804269"></a>

## Eigen::internal::InnerReductionLauncher::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 795 · function

```
bool Eigen::internal::InnerReductionLauncher::run(const Self &,Op &,const GpuDevice &,half *,typename Self::Index,typename Self::Index)
```

AST · строки 795–798

```
796 Вызывает gpu_assert(false && "Should not be called since there is no packet accessor")
797 Возвращает true
```

<a id="sym-1804270"></a>

## Eigen::internal::InnerReductionLauncher::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 803 · function

```
bool Eigen::internal::InnerReductionLauncher::run(const Self & self,Op & reducer,const GpuDevice & device,half * output,typename Self::Index num_coeffs_to_reduce,typename Self::Index num_preserved_vals)
```

AST · строки 803–830

```
804 Операция — typedef typename Self::Index Index;
806 Если (num_preserved_vals % 2 != 0)
808   Возвращает true
811 Объявляет — const Index num_coeffs = num_coeffs_to_reduce * num_preserved_vals;
812 Объявляет — const int block_size = /*256*/128;
813 Объявляет — const int num_per_thread = /*128*/64;
814 Объявляет — const int dyn_blocks = divup<int>(num_coeffs, block_size * num_per_thread);
815 Объявляет — const int max_blocks = device.getNumGpuMultiProcessors() * device.maxGpuThreadsPerMultiProcessor() / block_size;
817 Объявляет — const int num_blocks = numext::mini<int>(max_blocks, dyn_blocks);
819 Если (num_blocks > 1)
822   Вызывает LAUNCH_GPU_KERNEL((ReductionInitKernelHalfFloat<Self, Op, Index>), 1, 1, 0, device, reducer, self, num_preserved_vals, output)
826 Вызывает LAUNCH_GPU_KERNEL((InnerReductionKernelHalfFloat<num_per_thread, Self, Op, Index>), num_blocks, block_size, 0, device, reducer, self, num_coeffs_to_reduce, num_preserved_vals, output)
829 Возвращает false
```

<a id="sym-1804271"></a>

## Eigen::internal::InnerReducer::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 852 · function

```
bool Eigen::internal::InnerReducer::run(const Self & self,Op & reducer,const GpuDevice & device,OutputType * output,typename Self::Index num_coeffs_to_reduce,typename Self::Index num_preserved_vals)
```

AST · строки 852–865

```
853 Вызывает gpu_assert(HasOptimizedImplementation && "Should only be called on doubles, floats or half floats")
854 Объявляет — const Index num_coeffs = array_prod(self.m_impl.dimensions());
856 Если (num_coeffs == 0)
857   Возвращает true
860 Если (num_coeffs_to_reduce <= 128)
861   Возвращает true
864 Возвращает InnerReductionLauncher<Self, Op, OutputType, reducer_traits<Op, GpuDevice>::PacketAccess>::run(self, reducer, device, output, num_coeffs_to_reduce, num_preserved_vals)
```

<a id="sym-1804272"></a>

## Eigen::internal::OuterReductionKernel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 870 · function

```
__global__ EIGEN_HIP_LAUNCH_BOUNDS_1024 void Eigen::internal::OuterReductionKernel(Reducer reducer,const Self input,Index num_coeffs_to_reduce,Index num_preserved_coeffs,typename Self::CoeffReturnType * output)
```

AST · строки 870–895

```
872 Объявляет — const Index num_threads = blockDim.x * gridDim.x;
873 Объявляет — const Index thread_id = blockIdx.x * blockDim.x + threadIdx.x;
875 Если (gridDim.x == 1)
876   Цикл — for (Index i = thread_id; i < num_preserved_coeffs; i += num_threads)
877     Записывает в output[i] значение reducer.initialize()
879   Вызывает __syncthreads()
883 Объявляет — const Index max_iter = num_preserved_coeffs * divup<Index>(num_coeffs_to_reduce, NumPerThread);
884 Цикл — for (Index i = thread_id; i < max_iter; i += num_threads)
885   Объявляет — const Index input_col = i % num_preserved_coeffs;
886   Объявляет — const Index input_row = (i / num_preserved_coeffs) * NumPerThread;
887   Объявляет — typename Self::CoeffReturnType reduced_val = reducer.initialize();
888   Объявляет — const Index max_row = numext::mini(input_row + NumPerThread, num_coeffs_to_reduce);
889   Цикл — for (Index j = input_row; j < max_row; j++)
890     Объявляет — typename Self::CoeffReturnType val = input.m_impl.coeff(j * num_preserved_coeffs + input_col);
891     Вызывает reducer.reduce(val, &reduced_val)
893   Вызывает atomicReduce(&(output[input_col]), reduced_val, reducer)
```

<a id="sym-1804273"></a>

## Eigen::internal::OuterReducer::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 920 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::OuterReducer::run(const Self &,Op &,const Device &,OutputType *,typename Self::Index,typename Self::Index)
```

AST · строки 920–923

```
921 Вызывает gpu_assert(false && "Should only be called to reduce doubles or floats on a gpu device")
922 Возвращает true
```

<a id="sym-1804274"></a>

## Eigen::internal::OuterReducer::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionGpu.h, строка 925 · function

```
bool Eigen::internal::OuterReducer::run(const Self & self,Op & reducer,const GpuDevice & device,float * output,typename Self::Index num_coeffs_to_reduce,typename Self::Index num_preserved_vals)
```

AST · строки 925–957

```
926 Операция — typedef typename Self::Index Index;
929 Если (num_coeffs_to_reduce <= 32)
930   Возвращает true
933 Объявляет — const Index num_coeffs = num_coeffs_to_reduce * num_preserved_vals;
934 Объявляет — const int block_size = 256;
935 Объявляет — const int num_per_thread = 16;
936 Объявляет — const int dyn_blocks = divup<int>(num_coeffs, block_size * num_per_thread);
937 Объявляет — const int max_blocks = device.getNumGpuMultiProcessors() * device.maxGpuThreadsPerMultiProcessor() / block_size;
939 Объявляет — const int num_blocks = numext::mini<int>(max_blocks, dyn_blocks);
941 Если (num_blocks > 1)
944   Объявляет — const int dyn_blocks = divup<int>(num_preserved_vals, 1024);
945   Объявляет — const int max_blocks = device.getNumGpuMultiProcessors() * device.maxGpuThreadsPerMultiProcessor() / 1024;
947   Объявляет — const int num_blocks = numext::mini<int>(max_blocks, dyn_blocks);
948   Вызывает LAUNCH_GPU_KERNEL((ReductionInitKernel<float, Index>), num_blocks, 1024, 0, device, reducer.initialize(), num_preserved_vals, output)
953 Вызывает LAUNCH_GPU_KERNEL((OuterReductionKernel<num_per_thread, Self, Op, Index>), num_blocks, block_size, 0, device, reducer, self, num_coeffs_to_reduce, num_preserved_vals, output)
956 Возвращает false
```

<a id="sym-1804275"></a>

## Eigen::TensorSycl::internal::OpDefiner::get_op

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 38 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE type Eigen::TensorSycl::internal::OpDefiner::get_op(Op & op)
```

AST · строки 38–38

```
38 Возвращает op
```

<a id="sym-1804276"></a>

## Eigen::TensorSycl::internal::OpDefiner::finalise_op

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 40 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorSycl::internal::OpDefiner::finalise_op(const PacketReturnType & accumulator,const Index &)
```

AST · строки 40–43

```
42 Возвращает accumulator
```

<a id="sym-1804277"></a>

## Eigen::TensorSycl::internal::OpDefiner::get_op

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 49 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE type Eigen::TensorSycl::internal::OpDefiner::get_op(Eigen::internal::MeanReducer<CoeffReturnType> &)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–51

```
50 Возвращает type()
```

<a id="sym-1804278"></a>

## Eigen::TensorSycl::internal::OpDefiner::finalise_op

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 53 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorSycl::internal::OpDefiner::finalise_op(const CoeffReturnType & accumulator,const Index & scale)
```

AST · строки 53–57

```
55 Объявляет — ::Eigen::internal::scalar_quotient_op<CoeffReturnType> quotient_op;
56 Возвращает quotient_op(accumulator, CoeffReturnType(scale))
```

<a id="sym-1804279"></a>

## Eigen::TensorSycl::internal::OpDefiner::get_op

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 64 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE type Eigen::TensorSycl::internal::OpDefiner::get_op(Eigen::internal::MeanReducer<CoeffReturnType> &)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–66

```
65 Возвращает type()
```

<a id="sym-1804280"></a>

## Eigen::TensorSycl::internal::OpDefiner::finalise_op

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 68 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorSycl::internal::OpDefiner::finalise_op(const PacketReturnType & accumulator,const Index & scale)
```

AST · строки 68–71

```
70 Возвращает ::Eigen::internal::pdiv(accumulator, ::Eigen::internal::pset1<PacketReturnType>(CoeffReturnType(scale)))
```

<a id="sym-1804281"></a>

## Eigen::TensorSycl::internal::SecondStepFullReducer::SecondStepFullReducer

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 85 · function

```
Eigen::TensorSycl::internal::SecondStepFullReducer::SecondStepFullReducer(LocalAccessor scratch_,InputAccessor aI_,OutputAccessor outAcc_,OpType op_)
```

AST · строки 85–86

```
86 Инициализирует — : scratch(scratch_), aI(aI_), outAcc(outAcc_), op(OpDef::get_op(op_))
86 Пустое тело функции.
```

<a id="sym-1804282"></a>

## Eigen::TensorSycl::internal::SecondStepFullReducer::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 88 · function

```
void Eigen::TensorSycl::internal::SecondStepFullReducer::operator ()(cl::sycl::nd_item<1> itemID)
```

AST · строки 88–111

```
96 Объявляет — const Index localid = itemID.get_local_id(0);
97 Объявляет — auto aInPtr = aI.get_pointer() + localid;
98 Объявляет — auto aOutPtr = outAcc.get_pointer();
99 Объявляет — CoeffReturnType *scratchptr = scratch.get_pointer();
100 Объявляет — CoeffReturnType accumulator = *aInPtr;
102 Записывает в scratchptr[localid] значение op.finalize(accumulator)
103 Цикл — for (Index offset = itemID.get_local_range(0) / 2; offset > 0; offset /= 2)
104   Вызывает itemID.barrier(cl::sycl::access::fence_space::local_space)
105   Если (localid < offset)
106     Вызывает op.reduce(scratchptr[localid + offset], &accumulator)
107     Записывает в scratchptr[localid] значение op.finalize(accumulator)
110 Если (localid == 0)
110   Записывает в *aOutPtr значение op.finalize(accumulator)
```

<a id="sym-1804283"></a>

## Eigen::TensorSycl::internal::FullReductionKernelFunctor::FullReductionKernelFunctor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 139 · function

```
Eigen::TensorSycl::internal::FullReductionKernelFunctor::FullReductionKernelFunctor(LocalAccessor scratch_,Evaluator evaluator_,EvaluatorPointerType final_output_,Index rng_,OpType op_)
```

AST · строки 139–141

```
141 Инициализирует — : scratch(scratch_), evaluator(evaluator_), final_output(final_output_), rng(rng_), op(OpDef::get_op(op_))
141 Пустое тело функции.
```

<a id="sym-1804284"></a>

## Eigen::TensorSycl::internal::FullReductionKernelFunctor::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 143 · function

```
void Eigen::TensorSycl::internal::FullReductionKernelFunctor::operator ()(cl::sycl::nd_item<1> itemID)
```

Передаёт управление compute_reduction с аргументами itemID. Сам вызов записан как отдельная инструкция.

AST · строки 143–143

```
143 Вызывает compute_reduction(itemID)
```

<a id="sym-1804285"></a>

## Eigen::TensorSycl::internal::FullReductionKernelFunctor::compute_reduction

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 146 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename::Eigen::internal::enable_if<Vect>::type Eigen::TensorSycl::internal::FullReductionKernelFunctor::compute_reduction(const cl::sycl::nd_item<1> & itemID)
```

Границы Ctags с фрагментами · строки 146–182

```
148 Объявляет — auto output_ptr = final_output.get_pointer();
149 Объявляет — Index VectorizedRange = (rng / Evaluator::PacketSize) * Evaluator::PacketSize;
150 Объявляет — Index globalid = itemID.get_global_id(0);
151 Объявляет — Index localid = itemID.get_local_id(0);
152 Объявляет — Index step = Evaluator::PacketSize * itemID.get_global_range(0);
153 Объявляет — Index start = Evaluator::PacketSize * globalid;
155 Объявляет — PacketReturnType packetAccumulator = op.template initializePacket<PacketReturnType>();
156 Цикл — for (Index i = start; i < VectorizedRange; i += step)
157   Вызывает op.template reducePacket<PacketReturnType>(evaluator.impl().template packet<Unaligned>(i), &packetAccumulator)
159 Обновляет globalid операцией += с VectorizedRange
161 Цикл — for (Index i = globalid; i < rng; i += itemID.get_global_range(0))
162   Вызывает op.template reducePacket<PacketReturnType>( ::Eigen::TensorSycl::internal::PacketWrapper<PacketReturnType, Evaluator::PacketSize>::convert_to_packet_type( evaluator.impl().coeff(i), op.initialize()), &packetAccumulator)
167 Записывает в scratch[localid] значение packetAccumulator = OpDef::finalise_op(op.template finalizePacket<PacketReturnType>(packetAccumulator), rng)
170 Объявляет — EIGEN_UNROLL_LOOP for (Index offset = local_range / 2;
171 Операция — offset > 0
171 Фрагмент с неоднозначным синтаксисом — offset /= 2)
172 Вызывает itemID.barrier(cl::sycl::access::fence_space::local_space)
173 Если (localid < offset)
174   Вызывает op.template reducePacket<PacketReturnType>(scratch[localid + offset], &packetAccumulator)
175   Записывает в scratch[localid] значение op.template finalizePacket<PacketReturnType>(packetAccumulator)
178 Если (localid == 0)
179   Записывает в output_ptr[itemID.get_group(0)] значение op.finalizeBoth(op.initialize(), op.template finalizePacket<PacketReturnType>(packetAccumulator))
```

<a id="sym-1804286"></a>

## Eigen::TensorSycl::internal::FullReductionKernelFunctor::compute_reduction

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 185 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename::Eigen::internal::enable_if<!Vect>::type Eigen::TensorSycl::internal::FullReductionKernelFunctor::compute_reduction(const cl::sycl::nd_item<1> & itemID)
```

Границы Ctags с фрагментами · строки 185–210

```
187 Объявляет — auto output_ptr = final_output.get_pointer();
188 Объявляет — Index globalid = itemID.get_global_id(0);
189 Объявляет — Index localid = itemID.get_local_id(0);
191 Объявляет — CoeffReturnType accumulator = op.initialize();
193 Цикл — for (Index i = globalid; i < rng; i += itemID.get_global_range(0))
194   Вызывает op.reduce(evaluator.impl().coeff(i), &accumulator)
196 Записывает в scratch[localid] значение accumulator = OpDef::finalise_op(op.finalize(accumulator), rng)
199 Объявляет — EIGEN_UNROLL_LOOP for (Index offset = local_range / 2;
200 Операция — offset > 0
200 Фрагмент с неоднозначным синтаксисом — offset /= 2)
201 Вызывает itemID.barrier(cl::sycl::access::fence_space::local_space)
202 Если (localid < offset)
203   Вызывает op.reduce(scratch[localid + offset], &accumulator)
204   Записывает в scratch[localid] значение op.finalize(accumulator)
207 Если (localid == 0)
208   Записывает в output_ptr[itemID.get_group(0)] значение op.finalize(accumulator)
```

<a id="sym-1804287"></a>

## Eigen::TensorSycl::internal::GenericNondeterministicReducer::GenericNondeterministicReducer

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 222 · function

```
Eigen::TensorSycl::internal::GenericNondeterministicReducer::GenericNondeterministicReducer(Scratch,Evaluator evaluator_,EvaluatorPointerType output_accessor_,OpType functor_,Index range_,Index num_values_to_reduce_)
```

AST · строки 222–228

```
224 Инициализирует — : evaluator(evaluator_), output_accessor(output_accessor_), functor(OpDef::get_op(functor_)), range(range_), num_values_to_reduce(num_values_to_reduce_)
228 Пустое тело функции.
```

<a id="sym-1804288"></a>

## Eigen::TensorSycl::internal::GenericNondeterministicReducer::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 230 · function

```
void Eigen::TensorSycl::internal::GenericNondeterministicReducer::operator ()(cl::sycl::nd_item<1> itemID)
```

AST · строки 230–240

```
231 Объявляет — auto output_accessor_ptr = output_accessor.get_pointer();
233 Объявляет — Index globalid = static_cast<Index>(itemID.get_global_linear_id());
234 Если (globalid < range)
235   Объявляет — CoeffReturnType accum = functor.initialize();
236   Вызывает Eigen::internal::GenericDimReducer<Evaluator::NumReducedDims - 1, Evaluator, Op>::reduce( evaluator, evaluator.firstInput(globalid), functor, &accum)
238   Записывает в output_accessor_ptr[globalid] значение OpDef::finalise_op(functor.finalize(accum), num_values_to_reduce)
```

<a id="sym-1804289"></a>

## Eigen::TensorSycl::internal::PartialReductionKernel::PartialReductionKernel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 270 · function

```
Eigen::TensorSycl::internal::PartialReductionKernel::PartialReductionKernel(ScratchAcc scratch_,Evaluator evaluator_,EvaluatorPointerType output_accessor_,OpType op_,const Index preserve_elements_num_groups_,const Index reduce_elements_num_groups_,const Index num_coeffs_to_preserve_,const Index num_coeffs_to_reduce_)
```

AST · строки 270–280

```
273 Инициализирует — : scratch(scratch_), evaluator(evaluator_), output_accessor(output_accessor_), op(OpDef::get_op(op_)), preserve_elements_num_groups(preserve_elements_num_groups_), reduce_elements_num_groups(reduce_elements_num_groups_), num_coeffs_to_preserve(num_coeffs_to_preserve_), num_coeffs_to_reduce(num_coeffs_to_reduce_)
280 Пустое тело функции.
```

<a id="sym-1804290"></a>

## Eigen::TensorSycl::internal::PartialReductionKernel::element_wise_reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 282 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorSycl::internal::PartialReductionKernel::element_wise_reduce(Index globalRId,Index globalPId,CoeffReturnType & accumulator)
```

AST · строки 282–299

```
284 Если (globalPId >= num_coeffs_to_preserve)
285   Завершает вызов без значения
287 Объявляет — Index global_offset = rt == reduction_dim::outer_most ? globalPId + (globalRId * num_coeffs_to_preserve) : globalRId + (globalPId * num_coeffs_to_reduce);
289 Объявляет — Index localOffset = globalRId;
291 Объявляет — const Index per_thread_local_stride = PannelParameters::LocalThreadSizeR * reduce_elements_num_groups;
292 Объявляет — const Index per_thread_global_stride = rt == reduction_dim::outer_most ? num_coeffs_to_preserve * per_thread_local_stride : per_thread_local_stride;
294 Цикл — for (Index i = globalRId; i < num_coeffs_to_reduce; i += per_thread_local_stride)
295   Вызывает op.reduce(evaluator.impl().coeff(global_offset), &accumulator)
296   Обновляет localOffset операцией += с per_thread_local_stride
297   Обновляет global_offset операцией += с per_thread_global_stride
```

<a id="sym-1804291"></a>

## Eigen::TensorSycl::internal::PartialReductionKernel::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 300 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorSycl::internal::PartialReductionKernel::operator ()(cl::sycl::nd_item<1> itemID)
```

AST с фрагментами · строки 300–357

```
301 Объявляет — const Index linearLocalThreadId = itemID.get_local_id(0);
302 Объявляет — Index pLocalThreadId = rt == reduction_dim::outer_most ? linearLocalThreadId % PannelParameters::LocalThreadSizeP : linearLocalThreadId / PannelParameters::LocalThreadSizeR;
304 Объявляет — Index rLocalThreadId = rt == reduction_dim::outer_most ? linearLocalThreadId / PannelParameters::LocalThreadSizeP : linearLocalThreadId % PannelParameters::LocalThreadSizeR;
306 Объявляет — const Index pGroupId = rt == reduction_dim::outer_most ? itemID.get_group(0) % preserve_elements_num_groups : itemID.get_group(0) / reduce_elements_num_groups;
308 Объявляет — const Index rGroupId = rt == reduction_dim::outer_most ? itemID.get_group(0) / preserve_elements_num_groups : itemID.get_group(0) % reduce_elements_num_groups;
311 Объявляет — Index globalPId = pGroupId * PannelParameters::LocalThreadSizeP + pLocalThreadId;
312 Объявляет — const Index globalRId = rGroupId * PannelParameters::LocalThreadSizeR + rLocalThreadId;
313 Объявляет — auto scratchPtr = scratch.get_pointer().get();
314 Объявляет — auto outPtr = output_accessor.get_pointer() + (reduce_elements_num_groups > 1 ? rGroupId * num_coeffs_to_preserve : 0);
316 Объявляет — CoeffReturnType accumulator = op.initialize();
318 Вызывает element_wise_reduce(globalRId, globalPId, accumulator)
320 Записывает в accumulator значение OpDef::finalise_op(op.finalize(accumulator), num_coeffs_to_reduce)
321 Записывает в scratchPtr[pLocalThreadId + rLocalThreadId * (PannelParameters::LocalThreadSizeP + PannelParameters::BC)] значение accumulator
323 Если (rt == reduction_dim::inner_most)
324   Записывает в pLocalThreadId значение linearLocalThreadId % PannelParameters::LocalThreadSizeP
325   Записывает в rLocalThreadId значение linearLocalThreadId / PannelParameters::LocalThreadSizeP
326   Записывает в globalPId значение pGroupId * PannelParameters::LocalThreadSizeP + pLocalThreadId
331 Объявляет — auto out_scratch_ptr = scratchPtr + (pLocalThreadId + (rLocalThreadId * (PannelParameters::LocalThreadSizeP + PannelParameters::BC)));
333 Вызывает itemID.barrier(cl::sycl::access::fence_space::local_space)
334 Если (rt == reduction_dim::inner_most)
335   Записывает в accumulator значение *out_scratch_ptr
338 Объявляет — EIGEN_UNROLL_LOOP for (Index offset = PannelParameters::LocalThreadSizeR >> 1;
339 Операция — offset > 0
339 Фрагмент с неоднозначным синтаксисом — offset >>= 1)
340 Если (rLocalThreadId < offset)
341   Вызывает op.reduce(out_scratch_ptr[(PannelParameters::LocalThreadSizeP + PannelParameters::BC) * offset], &accumulator)
344   Записывает в *out_scratch_ptr значение op.finalize(accumulator)
351 Вызывает itemID.barrier(cl::sycl::access::fence_space::local_space)
354 Если (rLocalThreadId == 0 && (globalPId < num_coeffs_to_preserve))
355   Записывает в outPtr[globalPId] значение op.finalize(accumulator)
```

<a id="sym-1804292"></a>

## Eigen::TensorSycl::internal::SecondStepPartialReduction::SecondStepPartialReduction

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 372 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorSycl::internal::SecondStepPartialReduction::SecondStepPartialReduction(ScratchAccessor,InputAccessor input_accessor_,OutputAccessor output_accessor_,OpType op_,const Index num_coeffs_to_preserve_,const Index num_coeffs_to_reduce_)
```

Границы Ctags · строки 372–380

```
380 Пустое тело функции.
```

<a id="sym-1804293"></a>

## Eigen::TensorSycl::internal::SecondStepPartialReduction::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 382 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorSycl::internal::SecondStepPartialReduction::operator ()(cl::sycl::nd_item<1> itemID)
```

AST · строки 382–396

```
383 Объявляет — const Index globalId = itemID.get_global_id(0);
385 Если (globalId >= num_coeffs_to_preserve)
385   Завершает вызов без значения
387 Объявляет — auto in_ptr = input_accessor.get_pointer() + globalId;
389 Объявляет — OutScalar accumulator = op.initialize();
391 Цикл — for (Index i = 0; i < num_coeffs_to_reduce; i++)
392   Вызывает op.reduce(*in_ptr, &accumulator)
393   Обновляет in_ptr операцией += с num_coeffs_to_preserve
395 Записывает в output_accessor.get_pointer()[globalId] значение op.finalize(accumulator)
```

<a id="sym-1804294"></a>

## Eigen::TensorSycl::internal::PartialReducerLauncher::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 417 · function

```
bool Eigen::TensorSycl::internal::PartialReducerLauncher::run(const Self & self,const Op & reducer,const Eigen::SyclDevice & dev,EvaluatorPointerType output,Index num_coeffs_to_reduce,Index num_coeffs_to_preserve)
```

AST с фрагментами · строки 417–470

```
419 Объявляет — Index roundUpP = roundUp(num_coeffs_to_preserve, PannelParameters::LocalThreadSizeP);
424 Операция — static_assert(!((PannelParameters::LocalThreadSizeP * PannelParameters::LocalThreadSizeR) & (PannelParameters::LocalThreadSizeP * PannelParameters::LocalThreadSizeR - 1)), "The Local thread size must be a power of 2 for the reduction " "operation");
429 Объявляет — EIGEN_CONSTEXPR Index localRange = PannelParameters::LocalThreadSizeP * PannelParameters::LocalThreadSizeR;
437 Объявляет — const Index reductionPerThread = 64;
438 Объявляет — Index cu = dev.getPowerOfTwo(dev.getNumSyclMultiProcessors(), true);
439 Объявляет — const Index pNumGroups = roundUpP / PannelParameters::LocalThreadSizeP;
440 Объявляет — Index rGroups = (cu + pNumGroups - 1) / pNumGroups;
441 Объявляет — const Index rNumGroups = num_coeffs_to_reduce > reductionPerThread * localRange ? std::min(rGroups, localRange) : 1;
442 Объявляет — const Index globalRange = pNumGroups * rNumGroups * localRange;
444 Объявляет — EIGEN_CONSTEXPR Index scratchSize = PannelParameters::LocalThreadSizeR * (PannelParameters::LocalThreadSizeP + PannelParameters::BC);
446 Объявляет — auto thread_range = cl::sycl::nd_range<1>(cl::sycl::range<1>(globalRange), cl::sycl::range<1>(localRange));
447 Если (rNumGroups > 1)
448   Объявляет — CoeffReturnType *temp_pointer = static_cast<CoeffReturnType *>( dev.allocate_temp(num_coeffs_to_preserve * rNumGroups * sizeof(CoeffReturnType)));
450   Объявляет — EvaluatorPointerType temp_accessor = dev.get(temp_pointer);
451   Вызывает dev.template unary_kernel_launcher<CoeffReturnType, SyclReducerKerneType>( self, temp_accessor, thread_range, scratchSize, reducer, pNumGroups, rNumGroups, num_coeffs_to_preserve, num_coeffs_to_reduce)
455   Операция — typedef SecondStepPartialReduction<CoeffReturnType, Index, EvaluatorPointerType, EvaluatorPointerType, Op> SecondStepPartialReductionKernel;
458   Вызывает dev.template unary_kernel_launcher<CoeffReturnType, SecondStepPartialReductionKernel>( temp_accessor, output, cl::sycl::nd_range<1>(cl::sycl::range<1>(pNumGroups * localRange), cl::sycl::range<1>(localRange)), Index(1), reducer, num_coeffs_to_preserve, rNumGroups)
463   Вызывает self.device().deallocate_temp(temp_pointer)
464 Иначе
465   Вызывает dev.template unary_kernel_launcher<CoeffReturnType, SyclReducerKerneType>( self, output, thread_range, scratchSize, reducer, pNumGroups, rNumGroups, num_coeffs_to_preserve, num_coeffs_to_reduce)
469 Возвращает false
```

<a id="sym-1804295"></a>

## Eigen::internal::FullReducer::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 483 · function

```
void Eigen::internal::FullReducer::run(const Self & self,Op & reducer,const Eigen::SyclDevice & dev,EvaluatorPointerType data)
```

AST с фрагментами · строки 483–527

```
484 Операция — typedef typename conditional<Self::PacketAccess, typename Self::PacketReturnType, CoeffReturnType>::type OutType;
485 Операция — static_assert(!((EIGEN_SYCL_LOCAL_THREAD_DIM0 * EIGEN_SYCL_LOCAL_THREAD_DIM1) & (EIGEN_SYCL_LOCAL_THREAD_DIM0 * EIGEN_SYCL_LOCAL_THREAD_DIM1 - 1)), "The Local thread size must be a power of 2 for the reduction " "operation");
489 Объявляет — EIGEN_CONSTEXPR Index local_range = EIGEN_SYCL_LOCAL_THREAD_DIM0 * EIGEN_SYCL_LOCAL_THREAD_DIM1;
491 Объявляет — typename Self::Index inputSize = self.impl().dimensions().TotalSize();
495 Объявляет — const Index reductionPerThread = 2048;
497 Объявляет — Index reductionGroup = dev.getPowerOfTwo( (inputSize + (reductionPerThread * local_range - 1)) / (reductionPerThread * local_range), true);
499 Объявляет — const Index num_work_group = std::min(reductionGroup, local_range);
503 Объявляет — const Index global_range = num_work_group * local_range;
505 Объявляет — auto thread_range = cl::sycl::nd_range<1>(cl::sycl::range<1>(global_range), cl::sycl::range<1>(local_range));
506 Операция — typedef TensorSycl::internal::FullReductionKernelFunctor<Self, Op, local_range> reduction_kernel_t;
507 Если (num_work_group > 1)
508   Объявляет — CoeffReturnType *temp_pointer = static_cast<CoeffReturnType *>(dev.allocate_temp(num_work_group * sizeof(CoeffReturnType)));
510   Объявляет — typename Self::EvaluatorPointerType tmp_global_accessor = dev.get(temp_pointer);
511   Вызывает dev.template unary_kernel_launcher<OutType, reduction_kernel_t>(self, tmp_global_accessor, thread_range, local_range, inputSize, reducer)
514   Операция — typedef TensorSycl::internal::SecondStepFullReducer<CoeffReturnType, Op, EvaluatorPointerType, EvaluatorPointerType, Index, local_range> GenericRKernel;
517   Вызывает dev.template unary_kernel_launcher<CoeffReturnType, GenericRKernel>( tmp_global_accessor, data, cl::sycl::nd_range<1>(cl::sycl::range<1>(num_work_group), cl::sycl::range<1>(num_work_group)), num_work_group, reducer)
522   Вызывает dev.deallocate_temp(temp_pointer)
523 Иначе
524   Вызывает dev.template unary_kernel_launcher<OutType, reduction_kernel_t>(self, data, thread_range, local_range, inputSize, reducer)
```

<a id="sym-1804296"></a>

## Eigen::internal::OuterReducer::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 535 · function

```
bool Eigen::internal::OuterReducer::run(const Self & self,const Op & reducer,const Eigen::SyclDevice & dev,typename Self::EvaluatorPointerType output,typename Self::Index num_coeffs_to_reduce,typename Self::Index num_coeffs_to_preserve)
```

AST · строки 535–542

```
538 Возвращает ::Eigen::TensorSycl::internal::PartialReducerLauncher< Self, Op, ::Eigen::TensorSycl::internal::reduction_dim::outer_most>::run(self, reducer, dev, output, num_coeffs_to_reduce, num_coeffs_to_preserve)
```

<a id="sym-1804297"></a>

## Eigen::internal::InnerReducer::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 549 · function

```
bool Eigen::internal::InnerReducer::run(const Self & self,const Op & reducer,const Eigen::SyclDevice & dev,typename Self::EvaluatorPointerType output,typename Self::Index num_coeffs_to_reduce,typename Self::Index num_coeffs_to_preserve)
```

AST · строки 549–556

```
552 Возвращает ::Eigen::TensorSycl::internal::PartialReducerLauncher< Self, Op, ::Eigen::TensorSycl::internal::reduction_dim::inner_most>::run(self, reducer, dev, output, num_coeffs_to_reduce, num_coeffs_to_preserve)
```

<a id="sym-1804298"></a>

## Eigen::internal::GenericReducer::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReductionSycl.h, строка 565 · function

```
bool Eigen::internal::GenericReducer::run(const Self & self,const Op & reducer,const Eigen::SyclDevice & dev,typename Self::EvaluatorPointerType output,typename Self::Index num_values_to_reduce,typename Self::Index num_coeffs_to_preserve)
```

AST · строки 565–576

```
568 Объявляет — typename Self::Index range, GRange, tileSize;
569 Вызывает dev.parallel_for_setup(num_coeffs_to_preserve, tileSize, range, GRange)
571 Вызывает dev.template unary_kernel_launcher<typename Self::CoeffReturnType, TensorSycl::internal::GenericNondeterministicReducer<Self, Op>>( self, output, cl::sycl::nd_range<1>(cl::sycl::range<1>(GRange), cl::sycl::range<1>(tileSize)), Index(1), reducer, range, (num_values_to_reduce != 0) ? num_values_to_reduce : static_cast<Index>(1))
575 Возвращает false
```

<a id="sym-1804299"></a>

## Eigen::internal::TensorLazyBaseEvaluator::TensorLazyBaseEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 20 · function

```
Eigen::internal::TensorLazyBaseEvaluator::TensorLazyBaseEvaluator()
```

AST · строки 20–20

```
20 Инициализирует — : m_refcount(0)
20 Пустое тело функции.
```

<a id="sym-1804300"></a>

## Eigen::internal::TensorLazyBaseEvaluator::~TensorLazyBaseEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 21 · function

```
Eigen::internal::TensorLazyBaseEvaluator::~TensorLazyBaseEvaluator()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1804301"></a>

## Eigen::internal::TensorLazyBaseEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 23 · prototype

```
EIGEN_DEVICE_FUNC const Dimensions & Eigen::internal::TensorLazyBaseEvaluator::dimensions() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1804302"></a>

## Eigen::internal::TensorLazyBaseEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 24 · prototype

```
EIGEN_DEVICE_FUNC const Scalar * Eigen::internal::TensorLazyBaseEvaluator::data() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1804303"></a>

## Eigen::internal::TensorLazyBaseEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 26 · prototype

```
EIGEN_DEVICE_FUNC const Scalar Eigen::internal::TensorLazyBaseEvaluator::coeff(DenseIndex index) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1804304"></a>

## Eigen::internal::TensorLazyBaseEvaluator::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 27 · prototype

```
EIGEN_DEVICE_FUNC Scalar & Eigen::internal::TensorLazyBaseEvaluator::coeffRef(DenseIndex index)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1804305"></a>

## Eigen::internal::TensorLazyBaseEvaluator::incrRefCount

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 29 · function

```
void Eigen::internal::TensorLazyBaseEvaluator::incrRefCount()
```

AST · строки 29–29

```
29 Операция — ++m_refcount
```

<a id="sym-1804306"></a>

## Eigen::internal::TensorLazyBaseEvaluator::decrRefCount

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 30 · function

```
void Eigen::internal::TensorLazyBaseEvaluator::decrRefCount()
```

AST · строки 30–30

```
30 Операция — --m_refcount
```

<a id="sym-1804307"></a>

## Eigen::internal::TensorLazyBaseEvaluator::refCount

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 31 · function

```
int Eigen::internal::TensorLazyBaseEvaluator::refCount() const
```

AST · строки 31–31

```
31 Возвращает m_refcount
```

<a id="sym-1804308"></a>

## Eigen::internal::TensorLazyBaseEvaluator::TensorLazyBaseEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 35 · prototype

```
Eigen::internal::TensorLazyBaseEvaluator::TensorLazyBaseEvaluator(const TensorLazyBaseEvaluator & other)
```

Комментарий исходника

```
No copy, no assignment;
```

<a id="sym-1804309"></a>

## Eigen::internal::TensorLazyBaseEvaluator::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 36 · prototype

```
TensorLazyBaseEvaluator & Eigen::internal::TensorLazyBaseEvaluator::operator =(const TensorLazyBaseEvaluator & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804310"></a>

## Eigen::internal::TensorLazyEvaluatorReadOnly::TensorLazyEvaluatorReadOnly

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 51 · function

```
Eigen::internal::TensorLazyEvaluatorReadOnly::TensorLazyEvaluatorReadOnly(const Expr & expr,const Device & device)
```

AST · строки 51–54

```
51 Инициализирует — : m_impl(expr, device), m_dummy(Scalar(0))
52 Записывает в m_dims значение m_impl.dimensions()
53 Вызывает m_impl.evalSubExprsIfNeeded(NULL)
```

<a id="sym-1804311"></a>

## Eigen::internal::TensorLazyEvaluatorReadOnly::~TensorLazyEvaluatorReadOnly

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 55 · function

```
Eigen::internal::TensorLazyEvaluatorReadOnly::~TensorLazyEvaluatorReadOnly()
```

Передаёт управление m_impl.cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–57

```
56 Вызывает m_impl.cleanup()
```

<a id="sym-1804312"></a>

## Eigen::internal::TensorLazyEvaluatorReadOnly::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 59 · function

```
EIGEN_DEVICE_FUNC const Dimensions & Eigen::internal::TensorLazyEvaluatorReadOnly::dimensions() const
```

Границы Ctags · строки 59–61

```
60 Возвращает m_dims
```

<a id="sym-1804313"></a>

## Eigen::internal::TensorLazyEvaluatorReadOnly::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 62 · function

```
EIGEN_DEVICE_FUNC const Scalar * Eigen::internal::TensorLazyEvaluatorReadOnly::data() const
```

Возвращает результат m_impl.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–64

```
63 Возвращает m_impl.data()
```

<a id="sym-1804314"></a>

## Eigen::internal::TensorLazyEvaluatorReadOnly::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 66 · function

```
EIGEN_DEVICE_FUNC const Scalar Eigen::internal::TensorLazyEvaluatorReadOnly::coeff(DenseIndex index) const
```

Возвращает результат m_impl.coeff с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–68

```
67 Возвращает m_impl.coeff(index)
```

<a id="sym-1804315"></a>

## Eigen::internal::TensorLazyEvaluatorReadOnly::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 69 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::internal::TensorLazyEvaluatorReadOnly::coeffRef(DenseIndex)
```

Границы Ctags · строки 69–72

```
70 Вызывает eigen_assert(false && "can't reference the coefficient of a rvalue")
71 Возвращает m_dummy
```

<a id="sym-1804316"></a>

## Eigen::internal::TensorLazyEvaluatorWritable::TensorLazyEvaluatorWritable

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 88 · function

```
Eigen::internal::TensorLazyEvaluatorWritable::TensorLazyEvaluatorWritable(const Expr & expr,const Device & device)
```

AST · строки 88–89

```
88 Инициализирует — : Base(expr, device)
88 Пустое тело функции.
```

<a id="sym-1804317"></a>

## Eigen::internal::TensorLazyEvaluatorWritable::~TensorLazyEvaluatorWritable

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 90 · function

```
Eigen::internal::TensorLazyEvaluatorWritable::~TensorLazyEvaluatorWritable()
```

AST · строки 90–91

```
90 Пустое тело функции.
```

<a id="sym-1804318"></a>

## Eigen::internal::TensorLazyEvaluatorWritable::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 93 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::internal::TensorLazyEvaluatorWritable::coeffRef(DenseIndex index)
```

Возвращает результат this->m_impl.coeffRef с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 93–95

```
94 Возвращает this->m_impl.coeffRef(index)
```

<a id="sym-1804319"></a>

## Eigen::internal::TensorLazyEvaluator::TensorLazyEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 108 · function

```
Eigen::internal::TensorLazyEvaluator::TensorLazyEvaluator(const Expr & expr,const Device & device)
```

AST · строки 108–109

```
108 Инициализирует — : Base(expr, device)
108 Пустое тело функции.
```

<a id="sym-1804320"></a>

## Eigen::internal::TensorLazyEvaluator::~TensorLazyEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 110 · function

```
Eigen::internal::TensorLazyEvaluator::~TensorLazyEvaluator()
```

AST · строки 110–111

```
110 Пустое тело функции.
```

<a id="sym-1804321"></a>

## Eigen::TensorRef::TensorRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 155 · function

```
EIGEN_STRONG_INLINE Eigen::TensorRef::TensorRef()
```

Границы Ctags · строки 155–156

```
155 Пустое тело функции.
```

<a id="sym-1804322"></a>

## Eigen::TensorRef::TensorRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 159 · function

```
EIGEN_STRONG_INLINE Eigen::TensorRef::TensorRef(const Expression & expr)
```

Передаёт управление m_evaluator->incrRefCount без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 159–161

```
160 Вызывает m_evaluator->incrRefCount()
```

<a id="sym-1804323"></a>

## Eigen::TensorRef::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 164 · function

```
EIGEN_STRONG_INLINE TensorRef & Eigen::TensorRef::operator =(const Expression & expr)
```

Границы Ctags · строки 164–169

```
165 Вызывает unrefEvaluator()
166 Записывает в m_evaluator значение new internal::TensorLazyEvaluator<Dimensions, Expression, DefaultDevice>(expr, DefaultDevice())
167 Вызывает m_evaluator->incrRefCount()
168 Возвращает *this
```

<a id="sym-1804324"></a>

## Eigen::TensorRef::~TensorRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 171 · function

```
Eigen::TensorRef::~TensorRef()
```

Передаёт управление unrefEvaluator без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 171–173

```
172 Вызывает unrefEvaluator()
```

<a id="sym-1804325"></a>

## Eigen::TensorRef::TensorRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 175 · function

```
Eigen::TensorRef::TensorRef(const TensorRef & other)
```

AST · строки 175–178

```
175 Инициализирует — : m_evaluator(other.m_evaluator)
176 Вызывает eigen_assert(m_evaluator->refCount() > 0)
177 Вызывает m_evaluator->incrRefCount()
```

<a id="sym-1804326"></a>

## Eigen::TensorRef::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 180 · function

```
TensorRef & Eigen::TensorRef::operator =(const TensorRef & other)
```

Границы Ctags · строки 180–188

```
181 Если (this != &other)
182   Вызывает unrefEvaluator()
183   Записывает в m_evaluator значение other.m_evaluator
184   Вызывает eigen_assert(m_evaluator->refCount() > 0)
185   Вызывает m_evaluator->incrRefCount()
187 Возвращает *this
```

<a id="sym-1804327"></a>

## Eigen::TensorRef::rank

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 191 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorRef::rank() const
```

AST · строки 191–191

```
191 Возвращает m_evaluator->dimensions().size()
```

<a id="sym-1804328"></a>

## Eigen::TensorRef::dimension

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 193 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorRef::dimension(Index n) const
```

AST · строки 193–193

```
193 Возвращает m_evaluator->dimensions()[n]
```

<a id="sym-1804329"></a>

## Eigen::TensorRef::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 195 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorRef::dimensions() const
```

Возвращает результат m_evaluator->dimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 195–195

```
195 Возвращает m_evaluator->dimensions()
```

<a id="sym-1804330"></a>

## Eigen::TensorRef::size

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 197 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorRef::size() const
```

AST · строки 197–197

```
197 Возвращает m_evaluator->dimensions().TotalSize()
```

<a id="sym-1804331"></a>

## Eigen::TensorRef::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 199 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar * Eigen::TensorRef::data() const
```

Возвращает результат m_evaluator->data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает m_evaluator->data()
```

<a id="sym-1804332"></a>

## Eigen::TensorRef::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 202 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar Eigen::TensorRef::operator ()(Index index) const
```

Возвращает результат m_evaluator->coeff с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает m_evaluator->coeff(index)
```

<a id="sym-1804333"></a>

## Eigen::TensorRef::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 209 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar Eigen::TensorRef::operator ()(Index firstIndex,IndexTypes...otherIndices) const
```

AST · строки 209–214

```
211 Объявляет — const std::size_t num_indices = (sizeof...(otherIndices) + 1);
212 Объявляет — const array<Index, num_indices> indices{{firstIndex, otherIndices...}};
213 Возвращает coeff(indices)
```

<a id="sym-1804334"></a>

## Eigen::TensorRef::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 216 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorRef::coeffRef(Index firstIndex,IndexTypes...otherIndices)
```

Границы Ctags · строки 216–221

```
218 Объявляет — const std::size_t num_indices = (sizeof...(otherIndices) + 1);
219 Объявляет — const array<Index, num_indices> indices{{firstIndex, otherIndices...}};
220 Возвращает coeffRef(indices)
```

<a id="sym-1804335"></a>

## Eigen::TensorRef::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 225 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar Eigen::TensorRef::operator ()(Index i0,Index i1) const
```

AST · строки 225–231

```
227 Объявляет — array<Index, 2> indices;
228 Записывает в indices[0] значение i0
229 Записывает в indices[1] значение i1
230 Возвращает coeff(indices)
```

<a id="sym-1804336"></a>

## Eigen::TensorRef::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 233 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar Eigen::TensorRef::operator ()(Index i0,Index i1,Index i2) const
```

AST · строки 233–240

```
235 Объявляет — array<Index, 3> indices;
236 Записывает в indices[0] значение i0
237 Записывает в indices[1] значение i1
238 Записывает в indices[2] значение i2
239 Возвращает coeff(indices)
```

<a id="sym-1804337"></a>

## Eigen::TensorRef::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 242 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar Eigen::TensorRef::operator ()(Index i0,Index i1,Index i2,Index i3) const
```

AST · строки 242–250

```
244 Объявляет — array<Index, 4> indices;
245 Записывает в indices[0] значение i0
246 Записывает в indices[1] значение i1
247 Записывает в indices[2] значение i2
248 Записывает в indices[3] значение i3
249 Возвращает coeff(indices)
```

<a id="sym-1804338"></a>

## Eigen::TensorRef::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 252 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar Eigen::TensorRef::operator ()(Index i0,Index i1,Index i2,Index i3,Index i4) const
```

AST · строки 252–261

```
254 Объявляет — array<Index, 5> indices;
255 Записывает в indices[0] значение i0
256 Записывает в indices[1] значение i1
257 Записывает в indices[2] значение i2
258 Записывает в indices[3] значение i3
259 Записывает в indices[4] значение i4
260 Возвращает coeff(indices)
```

<a id="sym-1804339"></a>

## Eigen::TensorRef::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 263 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorRef::coeffRef(Index i0,Index i1)
```

Границы Ctags · строки 263–269

```
265 Объявляет — array<Index, 2> indices;
266 Записывает в indices[0] значение i0
267 Записывает в indices[1] значение i1
268 Возвращает coeffRef(indices)
```

<a id="sym-1804340"></a>

## Eigen::TensorRef::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 271 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorRef::coeffRef(Index i0,Index i1,Index i2)
```

Границы Ctags · строки 271–278

```
273 Объявляет — array<Index, 3> indices;
274 Записывает в indices[0] значение i0
275 Записывает в indices[1] значение i1
276 Записывает в indices[2] значение i2
277 Возвращает coeffRef(indices)
```

<a id="sym-1804341"></a>

## Eigen::TensorRef::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 280 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorRef::operator ()(Index i0,Index i1,Index i2,Index i3)
```

Границы Ctags · строки 280–288

```
282 Объявляет — array<Index, 4> indices;
283 Записывает в indices[0] значение i0
284 Записывает в indices[1] значение i1
285 Записывает в indices[2] значение i2
286 Записывает в indices[3] значение i3
287 Возвращает coeffRef(indices)
```

<a id="sym-1804342"></a>

## Eigen::TensorRef::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 290 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorRef::coeffRef(Index i0,Index i1,Index i2,Index i3,Index i4)
```

Границы Ctags · строки 290–299

```
292 Объявляет — array<Index, 5> indices;
293 Записывает в indices[0] значение i0
294 Записывает в indices[1] значение i1
295 Записывает в indices[2] значение i2
296 Записывает в indices[3] значение i3
297 Записывает в indices[4] значение i4
298 Возвращает coeffRef(indices)
```

<a id="sym-1804343"></a>

## Eigen::TensorRef::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 303 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar Eigen::TensorRef::coeff(const array<Index,NumIndices> & indices) const
```

AST · строки 303–319

```
305 Объявляет — const Dimensions& dims = this->dimensions();
306 Объявляет — Index index = 0;
307 Если (PlainObjectType::Options & RowMajor)
308   Обновляет index операцией += с indices[0]
309   Цикл — for (size_t i = 1; i < NumIndices; ++i)
310     Записывает в index значение index * dims[i] + indices[i]
312 Иначе
313   Обновляет index операцией += с indices[NumIndices-1]
314   Цикл — for (int i = NumIndices-2; i >= 0; --i)
315     Записывает в index значение index * dims[i] + indices[i]
318 Возвращает m_evaluator->coeff(index)
```

<a id="sym-1804344"></a>

## Eigen::TensorRef::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 321 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorRef::coeffRef(const array<Index,NumIndices> & indices)
```

Границы Ctags · строки 321–337

```
323 Объявляет — const Dimensions& dims = this->dimensions();
324 Объявляет — Index index = 0;
325 Если (PlainObjectType::Options & RowMajor)
326   Обновляет index операцией += с indices[0]
327   Цикл — for (size_t i = 1; i < NumIndices; ++i)
328     Записывает в index значение index * dims[i] + indices[i]
330 Иначе
331   Обновляет index операцией += с indices[NumIndices-1]
332   Цикл — for (int i = NumIndices-2; i >= 0; --i)
333     Записывает в index значение index * dims[i] + indices[i]
336 Возвращает m_evaluator->coeffRef(index)
```

<a id="sym-1804345"></a>

## Eigen::TensorRef::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 340 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar Eigen::TensorRef::coeff(Index index) const
```

Возвращает результат m_evaluator->coeff с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает m_evaluator->coeff(index)
```

<a id="sym-1804346"></a>

## Eigen::TensorRef::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 346 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorRef::coeffRef(Index index)
```

Возвращает результат m_evaluator->coeffRef с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 346–349

```
348 Возвращает m_evaluator->coeffRef(index)
```

<a id="sym-1804347"></a>

## Eigen::TensorRef::unrefEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 352 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorRef::unrefEvaluator()
```

AST · строки 352–359

```
353 Если (m_evaluator)
354   Вызывает m_evaluator->decrRefCount()
355   Если (m_evaluator->refCount() == 0)
356     Операция — delete m_evaluator
```

<a id="sym-1804348"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 391 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const TensorRef<Derived> & m,const Device &)
```

Границы Ctags · строки 391–393

```
393 Пустое тело функции.
```

<a id="sym-1804349"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 395 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Возвращает результат m_ref.dimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 395–395

```
395 Возвращает m_ref.dimensions()
```

<a id="sym-1804350"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 397 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 397–399

```
398 Возвращает true
```

<a id="sym-1804351"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 401 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

AST · строки 401–401

```
401 Пустое тело функции.
```

<a id="sym-1804352"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 403 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

Возвращает результат m_ref.coeff с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–405

```
404 Возвращает m_ref.coeff(index)
```

<a id="sym-1804353"></a>

## Eigen::TensorEvaluator::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 407 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorEvaluator::coeffRef(Index index)
```

Возвращает результат m_ref.coeffRef с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 407–409

```
408 Возвращает m_ref.coeffRef(index)
```

<a id="sym-1804354"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 411 · function

```
EIGEN_DEVICE_FUNC const Scalar * Eigen::TensorEvaluator::data() const
```

Возвращает результат m_ref.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–411

```
411 Возвращает m_ref.data()
```

<a id="sym-1804355"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 442 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(TensorRef<Derived> & m,const Device & d)
```

Границы Ctags · строки 442–443

```
443 Пустое тело функции.
```

<a id="sym-1804356"></a>

## Eigen::TensorEvaluator::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorRef.h, строка 445 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorEvaluator::coeffRef(Index index)
```

Возвращает результат this->m_ref.coeffRef с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 445–447

```
446 Возвращает this->m_ref.coeffRef(index)
```

<a id="sym-1804357"></a>

## Eigen::TensorReverseOp::TensorReverseOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 66 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorReverseOp::TensorReverseOp(const XprType & expr,const ReverseDimensions & reverse_dims)
```

Границы Ctags · строки 66–68

```
68 Пустое тело функции.
```

<a id="sym-1804358"></a>

## Eigen::TensorReverseOp::reverse

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 71 · function

```
EIGEN_DEVICE_FUNC const ReverseDimensions & Eigen::TensorReverseOp::reverse() const
```

Границы Ctags · строки 71–71

```
71 Возвращает m_reverse_dims
```

<a id="sym-1804359"></a>

## Eigen::TensorReverseOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 75 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorReverseOp::expression() const
```

AST · строки 75–75

```
75 Возвращает m_xpr
```

<a id="sym-1804360"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 124 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 124–147

```
130 Вызывает EIGEN_STATIC_ASSERT((NumDims > 0), YOU_MADE_A_PROGRAMMING_MISTAKE)
133 Записывает в m_dimensions значение m_impl.dimensions()
134 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
135   Записывает в m_strides[0] значение 1
136   Цикл — for (int i = 1; i < NumDims; ++i)
137     Записывает в m_strides[i] значение m_strides[i-1] * m_dimensions[i-1]
138     Если (m_strides[i] > 0)
138       Записывает в m_fastStrides[i] значение IndexDivisor(m_strides[i])
140 Иначе
141   Записывает в m_strides[NumDims-1] значение 1
142   Цикл — for (int i = NumDims - 2; i >= 0; --i)
143     Записывает в m_strides[i] значение m_strides[i+1] * m_dimensions[i+1]
144     Если (m_strides[i] > 0)
144       Записывает в m_fastStrides[i] значение IndexDivisor(m_strides[i])
```

<a id="sym-1804361"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 150 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 150–150

```
150 Возвращает m_dimensions
```

<a id="sym-1804362"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 152 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType)
```

AST · строки 152–155

```
153 Вызывает m_impl.evalSubExprsIfNeeded(NULL)
154 Возвращает true
```

<a id="sym-1804363"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 159 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::evalSubExprsIfNeededAsync(EvaluatorPointerType,EvalSubExprsCallback done)
```

AST · строки 159–162

```
161 Вызывает m_impl.evalSubExprsIfNeededAsync(nullptr, [done](bool) { done(true); })
```

<a id="sym-1804364"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anon848211b70202

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 161 · function

```
Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anon848211b70202(bool)
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — [done]
161 Вызывает done(true)
```

<a id="sym-1804365"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 165 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

Передаёт управление m_impl.cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 165–167

```
166 Вызывает m_impl.cleanup()
```

<a id="sym-1804366"></a>

## Eigen::TensorEvaluator::reverseIndex

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 169 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::reverseIndex(Index index) const
```

AST с фрагментами · строки 169–205

```
171 Вызывает eigen_assert(index < dimensions().TotalSize())
172 Объявляет — Index inputIndex = 0;
173 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
174   Объявляет — EIGEN_UNROLL_LOOP for (int i = NumDims - 1;
175   Операция — i > 0
175   Фрагмент с неоднозначным синтаксисом — --i)
176   Объявляет — Index idx = index / m_fastStrides[i];
177   Обновляет index операцией -= с idx * m_strides[i]
178   Если (m_reverse[i])
179     Записывает в idx значение m_dimensions[i] - idx - 1
181   Обновляет inputIndex операцией += с idx * m_strides[i]
183   Если (m_reverse[0])
184     Обновляет inputIndex операцией += с (m_dimensions[0] - index - 1)
185   Иначе
186     Обновляет inputIndex операцией += с index
188 Иначе
189   Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
190   Операция — i < NumDims - 1
190   Фрагмент с неоднозначным синтаксисом — ++i)
191   Объявляет — Index idx = index / m_fastStrides[i];
192   Обновляет index операцией -= с idx * m_strides[i]
193   Если (m_reverse[i])
194     Записывает в idx значение m_dimensions[i] - idx - 1
196   Обновляет inputIndex операцией += с idx * m_strides[i]
198   Если (m_reverse[NumDims-1])
199     Обновляет inputIndex операцией += с (m_dimensions[NumDims-1] - index - 1)
200   Иначе
201     Обновляет inputIndex операцией += с index
204 Возвращает inputIndex
```

<a id="sym-1804367"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 207 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST · строки 207–210

```
209 Возвращает m_impl.coeff(reverseIndex(index))
```

<a id="sym-1804368"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 214 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST с фрагментами · строки 214–229

```
216 Вызывает EIGEN_STATIC_ASSERT((PacketSize > 1), YOU_MADE_A_PROGRAMMING_MISTAKE)
217 Вызывает eigen_assert(index+PacketSize-1 < dimensions().TotalSize())
221 Объявляет — EIGEN_ALIGN_MAX typename internal::remove_const<CoeffReturnType>::type values[PacketSize];
223 Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
224 Операция — i < PacketSize
224 Фрагмент с неоднозначным синтаксисом — ++i)
225 Записывает в values[i] значение coeff(index+i)
227 Объявляет — PacketReturnType rslt = internal::pload<PacketReturnType>(values);
228 Возвращает rslt
```

<a id="sym-1804369"></a>

## Eigen::TensorEvaluator::getResourceRequirements

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 232 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE internal::TensorBlockResourceRequirements Eigen::TensorEvaluator::getResourceRequirements() const
```

AST · строки 232–239

```
233 Объявляет — const size_t target_size = m_device.lastLevelCacheSize();
236 Возвращает internal::TensorBlockResourceRequirements::skewed<Scalar>( target_size) .addCostPerCoeff({0, 0, 24})
```

<a id="sym-1804370"></a>

## Eigen::TensorEvaluator::block

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 242 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorBlock Eigen::TensorEvaluator::block(TensorBlockDesc & desc,TensorBlockScratch & scratch,bool=false) const
```

AST · строки 242–353

```
251 Объявляет — static const bool isColMajor = static_cast<int>(Layout) == static_cast<int>(ColMajor);
254 Объявляет — static const Index inner_dim_idx = isColMajor ? 0 : NumDims - 1;
255 Объявляет — const bool inner_dim_reversed = m_reverse[inner_dim_idx];
258 Объявляет — Index block_offset = 0;
261 Объявляет — Index input_offset = reverseIndex(desc.offset());
265 Объявляет — array<BlockIteratorState, NumDims> it;
266 Цикл — for (int i = 0; i < NumDims; ++i)
267   Объявляет — const int dim = isColMajor ? i : NumDims - 1 - i;
268   Записывает в it[i].size значение desc.dimension(dim)
269   Записывает в it[i].count значение 0
270   Записывает в it[i].reverse значение m_reverse[dim]
272   Записывает в it[i].block_stride значение i == 0 ? 1 : (it[i - 1].size * it[i - 1].block_stride)
274   Записывает в it[i].block_span значение it[i].block_stride * (it[i].size - 1)
276   Записывает в it[i].input_stride значение m_strides[dim]
277   Записывает в it[i].input_span значение it[i].input_stride * (it[i].size - 1)
279   Если (it[i].reverse)
280     Записывает в it[i].input_stride значение -1 * it[i].input_stride
281     Записывает в it[i].input_span значение -1 * it[i].input_span
287 Объявляет — int effective_inner_dim = 0;
288 Цикл — for (int i = 1; i < NumDims; ++i)
289   Если (it[i].reverse != it[effective_inner_dim].reverse)
289     Выходит из ближайшего цикла или switch — break;
290   Если (it[i].block_stride != it[effective_inner_dim].size)
290     Выходит из ближайшего цикла или switch — break;
291   Если (it[i].block_stride != numext::abs(it[i].input_stride))
291     Выходит из ближайшего цикла или switch — break;
293   Записывает в it[i].size значение it[effective_inner_dim].size * it[i].size
295   Записывает в it[i].block_stride значение 1
296   Записывает в it[i].input_stride значение (inner_dim_reversed ? -1 : 1)
298   Записывает в it[i].block_span значение it[i].block_stride * (it[i].size - 1)
299   Записывает в it[i].input_span значение it[i].input_stride * (it[i].size - 1)
301   Записывает в effective_inner_dim значение i
304 Вызывает eigen_assert(it[effective_inner_dim].block_stride == 1)
305 Вызывает eigen_assert(it[effective_inner_dim].input_stride == (inner_dim_reversed ? -1 : 1))
308 Объявляет — const Index inner_dim_size = it[effective_inner_dim].size;
311 Объявляет — const typename TensorBlock::Storage block_storage = TensorBlock::prepareStorage(desc, scratch);
313 Объявляет — CoeffReturnType* block_buffer = block_storage.data();
315 Цикл с условием — while (it[NumDims - 1].count < it[NumDims - 1].size)
317   Объявляет — Index dst = block_offset;
318   Объявляет — Index src = input_offset;
322   Если (inner_dim_reversed)
323     Цикл — for (Index i = 0; i < inner_dim_size; ++i)
324       Записывает в block_buffer[dst] значение m_impl.coeff(src)
325       Операция — ++dst
326       Операция — --src
328   Иначе
329     Цикл — for (Index i = 0; i < inner_dim_size; ++i)
330       Записывает в block_buffer[dst] значение m_impl.coeff(src)
331       Операция — ++dst
332       Операция — ++src
337   Если ((NumDims - effective_inner_dim) == 1)
337     Выходит из ближайшего цикла или switch — break;
340   Цикл — for (Index i = effective_inner_dim + 1; i < NumDims; ++i)
341     Если (++it[i].count < it[i].size)
342       Обновляет block_offset операцией += с it[i].block_stride
343       Обновляет input_offset операцией += с it[i].input_stride
344       Выходит из ближайшего цикла или switch — break;
346     Если (i != NumDims - 1)
346       Записывает в it[i].count значение 0
347     Обновляет block_offset операцией -= с it[i].block_span
348     Обновляет input_offset операцией -= с it[i].input_span
352 Возвращает block_storage.AsTensorMaterializedBlock()
```

<a id="sym-1804371"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 355 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 355–366

```
356 Объявляет — double compute_cost = NumDims * (2 * TensorOpCost::AddCost<Index>() + 2 * TensorOpCost::MulCost<Index>() + TensorOpCost::DivCost<Index>());
359 Цикл — for (int i = 0; i < NumDims; ++i)
360   Если (m_reverse[i])
361     Обновляет compute_cost операцией += с 2 * TensorOpCost::AddCost<Index>()
364 Возвращает m_impl.costPerCoeff(vectorized) + TensorOpCost(0, 0, compute_cost, false /* vectorized */, PacketSize)
```

<a id="sym-1804372"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 368 · function

```
EIGEN_DEVICE_FUNC typename Storage::Type Eigen::TensorEvaluator::data() const
```

Границы Ctags · строки 368–368

```
368 Возвращает NULL
```

<a id="sym-1804373"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 372 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_impl.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 372–374

```
373 Вызывает m_impl.bind(cgh)
```

<a id="sym-1804374"></a>

## Eigen::TensorEvaluator::BlockIteratorState::BlockIteratorState

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 387 · function

```
Eigen::TensorEvaluator::BlockIteratorState::BlockIteratorState()
```

AST · строки 387–394

```
388 Инициализирует — : size(0), count(0), reverse(false), block_stride(0), block_span(0), input_stride(0), input_span(0)
394 Пустое тело функции.
```

<a id="sym-1804375"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 428 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 428–429

```
429 Пустое тело функции.
```

<a id="sym-1804376"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 441 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 441–441

```
441 Возвращает this->m_dimensions
```

<a id="sym-1804377"></a>

## Eigen::TensorEvaluator::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 443 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorEvaluator::coeffRef(Index index)
```

Границы Ctags · строки 443–445

```
444 Возвращает this->m_impl.coeffRef(this->reverseIndex(index))
```

<a id="sym-1804378"></a>

## Eigen::TensorEvaluator::writePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorReverse.h, строка 448 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::writePacket(Index index,const PacketReturnType & x)
```

AST с фрагментами · строки 448–459

```
449 Вызывает EIGEN_STATIC_ASSERT((PacketSize > 1), YOU_MADE_A_PROGRAMMING_MISTAKE)
450 Вызывает eigen_assert(index+PacketSize-1 < dimensions().TotalSize())
453 Объявляет — EIGEN_ALIGN_MAX CoeffReturnType values[PacketSize];
454 Вызывает internal::pstore<CoeffReturnType, PacketReturnType>(values, x)
455 Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
456 Операция — i < PacketSize
456 Фрагмент с неоднозначным синтаксисом — ++i)
457 Записывает в this->coeffRef(index+i) значение values[i]
```

<a id="sym-1804379"></a>

## Eigen::TensorScanOp::TensorScanOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 60 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorScanOp::TensorScanOp(const XprType & expr,const Index & axis,bool exclusive=false,const Op & op=Op ())
```

Границы Ctags · строки 60–62

```
62 Пустое тело функции.
```

<a id="sym-1804380"></a>

## Eigen::TensorScanOp::axis

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 65 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Index Eigen::TensorScanOp::axis() const
```

AST · строки 65–65

```
65 Возвращает m_axis
```

<a id="sym-1804381"></a>

## Eigen::TensorScanOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 67 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const XprType & Eigen::TensorScanOp::expression() const
```

Границы Ctags · строки 67–67

```
67 Возвращает m_expr
```

<a id="sym-1804382"></a>

## Eigen::TensorScanOp::accumulator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 69 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Op Eigen::TensorScanOp::accumulator() const
```

AST · строки 69–69

```
69 Возвращает m_accumulator
```

<a id="sym-1804383"></a>

## Eigen::TensorScanOp::exclusive

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 71 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::TensorScanOp::exclusive() const
```

AST · строки 71–71

```
71 Возвращает m_exclusive
```

<a id="sym-1804384"></a>

## Eigen::internal::ReduceScalar

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 84 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ReduceScalar(Self & self,Index offset,typename Self::CoeffReturnType * data)
```

AST · строки 84–115

```
87 Объявляет — typename Self::CoeffReturnType accum = self.accumulator().initialize();
88 Если (self.stride() == 1)
89   Если (self.exclusive())
90     Цикл — for (Index curr = offset; curr < offset + self.size(); ++curr)
91       Записывает в data[curr] значение self.accumulator().finalize(accum)
92       Вызывает self.accumulator().reduce(self.inner().coeff(curr), &accum)
94   Иначе
95     Цикл — for (Index curr = offset; curr < offset + self.size(); ++curr)
96       Вызывает self.accumulator().reduce(self.inner().coeff(curr), &accum)
97       Записывает в data[curr] значение self.accumulator().finalize(accum)
100 Иначе
101   Если (self.exclusive())
102     Цикл — for (Index idx3 = 0; idx3 < self.size(); idx3++)
103       Объявляет — Index curr = offset + idx3 * self.stride();
104       Записывает в data[curr] значение self.accumulator().finalize(accum)
105       Вызывает self.accumulator().reduce(self.inner().coeff(curr), &accum)
107   Иначе
108     Цикл — for (Index idx3 = 0; idx3 < self.size(); idx3++)
109       Объявляет — Index curr = offset + idx3 * self.stride();
110       Вызывает self.accumulator().reduce(self.inner().coeff(curr), &accum)
111       Записывает в data[curr] значение self.accumulator().finalize(accum)
```

<a id="sym-1804385"></a>

## Eigen::internal::ReducePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 118 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ReducePacket(Self & self,Index offset,typename Self::CoeffReturnType * data)
```

AST · строки 118–151

```
120 Операция — using Scalar = typename Self::CoeffReturnType;
121 Операция — using Packet = typename Self::PacketReturnType;
123 Объявляет — Packet accum = self.accumulator().template initializePacket<Packet>();
124 Если (self.stride() == 1)
125   Если (self.exclusive())
126     Цикл — for (Index curr = offset; curr < offset + self.size(); ++curr)
127       Вызывает internal::pstoreu<Scalar, Packet>(data + curr, self.accumulator().finalizePacket(accum))
128       Вызывает self.accumulator().reducePacket(self.inner().template packet<Unaligned>(curr), &accum)
130   Иначе
131     Цикл — for (Index curr = offset; curr < offset + self.size(); ++curr)
132       Вызывает self.accumulator().reducePacket(self.inner().template packet<Unaligned>(curr), &accum)
133       Вызывает internal::pstoreu<Scalar, Packet>(data + curr, self.accumulator().finalizePacket(accum))
136 Иначе
137   Если (self.exclusive())
138     Цикл — for (Index idx3 = 0; idx3 < self.size(); idx3++)
139       Объявляет — const Index curr = offset + idx3 * self.stride();
140       Вызывает internal::pstoreu<Scalar, Packet>(data + curr, self.accumulator().finalizePacket(accum))
141       Вызывает self.accumulator().reducePacket(self.inner().template packet<Unaligned>(curr), &accum)
143   Иначе
144     Цикл — for (Index idx3 = 0; idx3 < self.size(); idx3++)
145       Объявляет — const Index curr = offset + idx3 * self.stride();
146       Вызывает self.accumulator().reducePacket(self.inner().template packet<Unaligned>(curr), &accum)
147       Вызывает internal::pstoreu<Scalar, Packet>(data + curr, self.accumulator().finalizePacket(accum))
```

<a id="sym-1804386"></a>

## Eigen::internal::ReduceBlock::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 155 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ReduceBlock::operator ()(Self & self,Index idx1,typename Self::CoeffReturnType * data)
```

AST · строки 155–162

```
157 Цикл — for (Index idx2 = 0; idx2 < self.stride(); idx2++)
159   Объявляет — Index offset = idx1 + idx2;
160   Вызывает ReduceScalar(self, offset, data)
```

<a id="sym-1804387"></a>

## Eigen::internal::ReduceBlock::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 168 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ReduceBlock::operator ()(Self & self,Index idx1,typename Self::CoeffReturnType * data)
```

AST · строки 168–183

```
170 Операция — using Packet = typename Self::PacketReturnType;
171 Объявляет — const int PacketSize = internal::unpacket_traits<Packet>::size;
172 Объявляет — Index idx2 = 0;
173 Цикл — for (; idx2 + PacketSize <= self.stride(); idx2 += PacketSize)
175   Объявляет — Index offset = idx1 + idx2;
176   Вызывает ReducePacket(self, offset, data)
178 Цикл — for (; idx2 < self.stride(); idx2++)
180   Объявляет — Index offset = idx1 + idx2;
181   Вызывает ReduceScalar(self, offset, data)
```

<a id="sym-1804388"></a>

## Eigen::internal::ScanLauncher::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 192 · function

```
void Eigen::internal::ScanLauncher::operator ()(Self & self,typename Self::CoeffReturnType * data)
```

AST · строки 192–203

```
193 Объявляет — Index total_size = internal::array_prod(self.dimensions());
199 Цикл — for (Index idx1 = 0; idx1 < total_size; idx1 += self.stride() * self.size())
200   Объявляет — ReduceBlock<Self, Vectorize, /*Parallel=*/false> block_reducer;
201   Вызывает block_reducer(self, idx1, data)
```

<a id="sym-1804389"></a>

## Eigen::internal::AdjustBlockSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 211 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::AdjustBlockSize(Index item_size,Index block_size)
```

AST с фрагментами · строки 211–216

```
212 Объявляет — EIGEN_CONSTEXPR Index kBlockAlignment = 128;
213 Объявляет — const Index items_per_cacheline = numext::maxi<Index>(1, kBlockAlignment / item_size);
215 Возвращает items_per_cacheline * divup(block_size, items_per_cacheline)
```

<a id="sym-1804390"></a>

## Eigen::internal::ReduceBlock::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 220 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ReduceBlock::operator ()(Self & self,Index idx1,typename Self::CoeffReturnType * data)
```

AST · строки 220–259

```
222 Операция — using Scalar = typename Self::CoeffReturnType;
223 Операция — using Packet = typename Self::PacketReturnType;
224 Объявляет — const int PacketSize = internal::unpacket_traits<Packet>::size;
225 Объявляет — Index num_scalars = self.stride();
226 Объявляет — Index num_packets = 0;
227 Если (self.stride() >= PacketSize)
228   Записывает в num_packets значение self.stride() / PacketSize
229   Вызывает self.device().parallelFor( num_packets, TensorOpCost(PacketSize * self.size(), PacketSize * self.size(), 16 * PacketSize * self.size(), true, PacketSize), // Make the shard size large enough that two neighboring threads // won't write to the same cacheline of `data`. [=](Index blk_size) { return AdjustBlockSize(PacketSize * sizeof(Scalar), blk_size); }, [&](Index first, Index last) { for (Index packet = first; packet < last; ++packet) { const Index idx2 = packet * PacketSize; ReducePacket(self, idx1 + idx2, data); } })
244   Обновляет num_scalars операцией -= с num_packets * PacketSize
246 Вызывает self.device().parallelFor( num_scalars, TensorOpCost(self.size(), self.size(), 16 * self.size()), // Make the shard size large enough that two neighboring threads // won't write to the same cacheline of `data`. [=](Index blk_size) { return AdjustBlockSize(sizeof(Scalar), blk_size); }, [&](Index first, Index last) { for (Index scalar = first; scalar < last; ++scalar) { const Index idx2 = num_packets * PacketSize + scalar; ReduceScalar(self, idx1 + idx2, data); } })
```

<a id="sym-1804391"></a>

## Eigen::internal::ReduceBlock::operator ()::__anon12e068600102

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 235 · function

```
Eigen::internal::ReduceBlock::operator ()::__anon12e068600102(Index blk_size)
```

Лямбда AST · строки 235–237

```
235 Захват лямбды — [=]
236 Возвращает AdjustBlockSize(PacketSize * sizeof(Scalar), blk_size)
```

<a id="sym-1804392"></a>

## Eigen::internal::ReduceBlock::operator ()::__anon12e068600202

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 238 · function

```
Eigen::internal::ReduceBlock::operator ()::__anon12e068600202(Index first, Index last)
```

Лямбда AST · строки 238–243

```
238 Захват лямбды — [&]
239 Цикл — for (Index packet = first; packet < last; ++packet)
240   Объявляет — const Index idx2 = packet * PacketSize;
241   Вызывает ReducePacket(self, idx1 + idx2, data)
```

<a id="sym-1804393"></a>

## Eigen::internal::ReduceBlock::operator ()::__anon12e068600302

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 250 · function

```
Eigen::internal::ReduceBlock::operator ()::__anon12e068600302(Index blk_size)
```

Лямбда AST · строки 250–252

```
250 Захват лямбды — [=]
251 Возвращает AdjustBlockSize(sizeof(Scalar), blk_size)
```

<a id="sym-1804394"></a>

## Eigen::internal::ReduceBlock::operator ()::__anon12e068600402

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 253 · function

```
Eigen::internal::ReduceBlock::operator ()::__anon12e068600402(Index first, Index last)
```

Лямбда AST · строки 253–258

```
253 Захват лямбды — [&]
254 Цикл — for (Index scalar = first; scalar < last; ++scalar)
255   Объявляет — const Index idx2 = num_packets * PacketSize + scalar;
256   Вызывает ReduceScalar(self, idx1 + idx2, data)
```

<a id="sym-1804395"></a>

## Eigen::internal::ReduceBlock::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 264 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ReduceBlock::operator ()(Self & self,Index idx1,typename Self::CoeffReturnType * data)
```

AST · строки 264–279

```
266 Операция — using Scalar = typename Self::CoeffReturnType;
267 Вызывает self.device().parallelFor( self.stride(), TensorOpCost(self.size(), self.size(), 16 * self.size()), // Make the shard size large enough that two neighboring threads // won't write to the same cacheline of `data`. [=](Index blk_size) { return AdjustBlockSize(sizeof(Scalar), blk_size); }, [&](Index first, Index last) { for (Index idx2 = first; idx2 < last; ++idx2) { ReduceScalar(self, idx1 + idx2, data); } })
```

<a id="sym-1804396"></a>

## Eigen::internal::ReduceBlock::operator ()::__anon12e068600502

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 271 · function

```
Eigen::internal::ReduceBlock::operator ()::__anon12e068600502(Index blk_size)
```

Лямбда AST · строки 271–273

```
271 Захват лямбды — [=]
272 Возвращает AdjustBlockSize(sizeof(Scalar), blk_size)
```

<a id="sym-1804397"></a>

## Eigen::internal::ReduceBlock::operator ()::__anon12e068600602

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 274 · function

```
Eigen::internal::ReduceBlock::operator ()::__anon12e068600602(Index first, Index last)
```

Лямбда AST · строки 274–278

```
274 Захват лямбды — [&]
275 Цикл — for (Index idx2 = first; idx2 < last; ++idx2)
276   Вызывает ReduceScalar(self, idx1 + idx2, data)
```

<a id="sym-1804398"></a>

## Eigen::internal::ScanLauncher::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 285 · function

```
void Eigen::internal::ScanLauncher::operator ()(Self & self,typename Self::CoeffReturnType * data)
```

AST · строки 285–326

```
286 Операция — using Scalar = typename Self::CoeffReturnType;
287 Операция — using Packet = typename Self::PacketReturnType;
288 Объявляет — const int PacketSize = internal::unpacket_traits<Packet>::size;
289 Объявляет — const Index total_size = internal::array_prod(self.dimensions());
290 Объявляет — const Index inner_block_size = self.stride() * self.size();
291 Объявляет — bool parallelize_by_outer_blocks = (total_size >= (self.stride() * inner_block_size));
293 Если ((parallelize_by_outer_blocks && total_size <= 4096) || (!parallelize_by_outer_blocks && self.stride() < PacketSize))
295   Объявляет — ScanLauncher<Self, Reducer, DefaultDevice, Vectorize> launcher;
296   Вызывает launcher(self, data)
297   Завершает вызов без значения
300 Если (parallelize_by_outer_blocks)
302   Объявляет — const Index num_outer_blocks = total_size / inner_block_size;
303   Вызывает self.device().parallelFor( num_outer_blocks, TensorOpCost(inner_block_size, inner_block_size, 16 * PacketSize * inner_block_size, Vectorize, PacketSize), [=](Index blk_size) { return AdjustBlockSize(inner_block_size * sizeof(Scalar), blk_size); }, [&](Index first, Index last) { for (Index idx1 = first; idx1 < last; ++idx1) { ReduceBlock<Self, Vectorize, /*Parallelize=*/false> block_reducer; block_reducer(self, idx1 * inner_block_size, data); } })
317 Иначе
320   Объявляет — ReduceBlock<Self, Vectorize, /*Parallelize=*/true> block_reducer;
321   Цикл — for (Index idx1 = 0; idx1 < total_size; idx1 += self.stride() * self.size())
323     Вызывает block_reducer(self, idx1, data)
```

<a id="sym-1804399"></a>

## Eigen::internal::ScanLauncher::operator ()::__anon12e068600702

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 308 · function

```
Eigen::internal::ScanLauncher::operator ()::__anon12e068600702(Index blk_size)
```

Лямбда AST · строки 308–310

```
308 Захват лямбды — [=]
309 Возвращает AdjustBlockSize(inner_block_size * sizeof(Scalar), blk_size)
```

<a id="sym-1804400"></a>

## Eigen::internal::ScanLauncher::operator ()::__anon12e068600802

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 311 · function

```
Eigen::internal::ScanLauncher::operator ()::__anon12e068600802(Index first, Index last)
```

Лямбда AST · строки 311–316

```
311 Захват лямбды — [&]
312 Цикл — for (Index idx1 = first; idx1 < last; ++idx1)
313   Объявляет — ReduceBlock<Self, Vectorize, /*Parallelize=*/false> block_reducer;
314   Вызывает block_reducer(self, idx1 * inner_block_size, data)
```

<a id="sym-1804401"></a>

## Eigen::internal::ScanKernel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 337 · function

```
__global__ EIGEN_HIP_LAUNCH_BOUNDS_1024 void Eigen::internal::ScanKernel(Self self,Index total_size,typename Self::CoeffReturnType * data)
```

AST · строки 337–358

```
339 Объявляет — Index val = threadIdx.x + blockIdx.x * blockDim.x;
340 Объявляет — Index offset = (val / self.stride()) * self.stride() * self.size() + val % self.stride();
342 Если (offset + (self.size() - 1) * self.stride() < total_size)
344   Объявляет — typename Self::CoeffReturnType accum = self.accumulator().initialize();
345   Цикл — for (Index idx = 0; idx < self.size(); idx++)
346     Объявляет — Index curr = offset + idx * self.stride();
347     Если (self.exclusive())
348       Записывает в data[curr] значение self.accumulator().finalize(accum)
349       Вызывает self.accumulator().reduce(self.inner().coeff(curr), &accum)
350     Иначе
351       Вызывает self.accumulator().reduce(self.inner().coeff(curr), &accum)
352       Записывает в data[curr] значение self.accumulator().finalize(accum)
356 Вызывает __syncthreads()
```

<a id="sym-1804402"></a>

## Eigen::internal::ScanLauncher::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 362 · function

```
void Eigen::internal::ScanLauncher::operator ()(const Self & self,typename Self::CoeffReturnType * data)
```

AST · строки 362–368

```
363 Объявляет — Index total_size = internal::array_prod(self.dimensions());
364 Объявляет — Index num_blocks = (total_size / self.size() + 63) / 64;
365 Объявляет — Index block_size = 64;
367 Вызывает LAUNCH_GPU_KERNEL((ScanKernel<Self, Reducer>), num_blocks, block_size, 0, self.device(), self, total_size, data)
```

<a id="sym-1804403"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 405 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 405–433

```
415 Вызывает EIGEN_STATIC_ASSERT((NumDims > 0), YOU_MADE_A_PROGRAMMING_MISTAKE)
416 Вызывает eigen_assert(op.axis() >= 0 && op.axis() < NumDims)
419 Объявляет — const Dimensions& dims = m_impl.dimensions();
420 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
421   Цикл — for (int i = 0; i < op.axis(); ++i)
422     Записывает в m_stride значение m_stride * dims[i]
424 Иначе
428   Объявляет — unsigned int axis = internal::convert_index<unsigned int>(op.axis());
429   Цикл — for (unsigned int i = NumDims - 1; i > axis; --i)
430     Записывает в m_stride значение m_stride * dims[i]
```

<a id="sym-1804404"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 435 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Возвращает результат m_impl.dimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 435–437

```
436 Возвращает m_impl.dimensions()
```

<a id="sym-1804405"></a>

## Eigen::TensorEvaluator::stride

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 439 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Index & Eigen::TensorEvaluator::stride() const
```

Границы Ctags · строки 439–441

```
440 Возвращает m_stride
```

<a id="sym-1804406"></a>

## Eigen::TensorEvaluator::consume_dim

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 443 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Index & Eigen::TensorEvaluator::consume_dim() const
```

Границы Ctags · строки 443–445

```
444 Возвращает m_consume_dim
```

<a id="sym-1804407"></a>

## Eigen::TensorEvaluator::size

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 447 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Index & Eigen::TensorEvaluator::size() const
```

Границы Ctags · строки 447–449

```
448 Возвращает m_size
```

<a id="sym-1804408"></a>

## Eigen::TensorEvaluator::accumulator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 451 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Op & Eigen::TensorEvaluator::accumulator() const
```

Границы Ctags · строки 451–453

```
452 Возвращает m_accumulator
```

<a id="sym-1804409"></a>

## Eigen::TensorEvaluator::exclusive

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 455 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::exclusive() const
```

AST · строки 455–457

```
456 Возвращает m_exclusive
```

<a id="sym-1804410"></a>

## Eigen::TensorEvaluator::inner

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 459 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const TensorEvaluator<ArgType,Device> & Eigen::TensorEvaluator::inner() const
```

Границы Ctags · строки 459–461

```
460 Возвращает m_impl
```

<a id="sym-1804411"></a>

## Eigen::TensorEvaluator::device

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 463 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Device & Eigen::TensorEvaluator::device() const
```

Границы Ctags · строки 463–465

```
464 Возвращает m_device
```

<a id="sym-1804412"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 467 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType data)
```

AST · строки 467–479

```
468 Вызывает m_impl.evalSubExprsIfNeeded(NULL)
469 Объявляет — internal::ScanLauncher<Self, Op, Device> launcher;
470 Если (data)
471   Вызывает launcher(*this, data)
472   Возвращает false
475 Объявляет — const Index total_size = internal::array_prod(dimensions());
476 Записывает в m_output значение static_cast<EvaluatorPointerType>(m_device.get((Scalar*) m_device.allocate_temp(total_size * sizeof(Scalar))))
477 Вызывает launcher(*this, m_output)
478 Возвращает true
```

<a id="sym-1804413"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 482 · function

```
EIGEN_DEVICE_FUNC PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST · строки 482–484

```
483 Возвращает internal::ploadt<PacketReturnType, LoadMode>(m_output + index)
```

<a id="sym-1804414"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 486 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 486–489

```
488 Возвращает m_output
```

<a id="sym-1804415"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 491 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

Возвращает результат индексирования m_output значением index. Проверка допустимости индекса внутри оператора [] зависит от типа m_output.

AST · строки 491–494

```
493 Возвращает m_output[index]
```

<a id="sym-1804416"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 496 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool) const
```

AST · строки 496–498

```
497 Возвращает TensorOpCost(sizeof(CoeffReturnType), 0, 0)
```

<a id="sym-1804417"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 500 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

AST · строки 500–506

```
501 Если (m_output)
502   Вызывает m_device.deallocate_temp(m_output)
503   Записывает в m_output значение NULL
505 Вызывает m_impl.cleanup()
```

<a id="sym-1804418"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScan.h, строка 510 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

AST · строки 510–513

```
511 Вызывает m_impl.bind(cgh)
512 Вызывает m_output.bind(cgh)
```

<a id="sym-1804419"></a>

## Eigen::TensorSycl::internal::ScanParameters::ScanParameters

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScanSycl.h, строка 64 · function

```
Eigen::TensorSycl::internal::ScanParameters::ScanParameters(index_t total_size_,index_t non_scan_size_,index_t scan_size_,index_t non_scan_stride_,index_t scan_stride_,index_t panel_threads_,index_t group_threads_,index_t block_threads_,index_t elements_per_group_,index_t elements_per_block_,index_t loop_range_)
```

AST · строки 64–77

```
67 Инициализирует — : total_size(total_size_), non_scan_size(non_scan_size_), scan_size(scan_size_), non_scan_stride(non_scan_stride_), scan_stride(scan_stride_), panel_threads(panel_threads_), group_threads(group_threads_), block_threads(block_threads_), elements_per_group(elements_per_group_), elements_per_block(elements_per_block_), loop_range(loop_range_)
77 Пустое тело функции.
```

<a id="sym-1804420"></a>

## Eigen::TensorSycl::internal::ScanKernelFunctor::ScanKernelFunctor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScanSycl.h, строка 95 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorSycl::internal::ScanKernelFunctor::ScanKernelFunctor(LocalAccessor scratch_,const Evaluator dev_eval_,OutAccessor out_accessor_,OutAccessor temp_accessor_,const ScanParameters<Index> scanParameters_,Op accumulator_,const bool inclusive_)
```

Границы Ctags · строки 95–105

```
105 Пустое тело функции.
```

<a id="sym-1804421"></a>

## Eigen::TensorSycl::internal::ScanKernelFunctor::read

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScanSycl.h, строка 110 · function

```
::Eigen::internal::enable_if<sst==scan_step::first,CoeffReturnType>::type EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorSycl::internal::ScanKernelFunctor::read(const Input & inpt,Index global_id)
```

Возвращает результат inpt.coeff с аргументами global_id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–112

```
111 Возвращает inpt.coeff(global_id)
```

<a id="sym-1804422"></a>

## Eigen::TensorSycl::internal::ScanKernelFunctor::read

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScanSycl.h, строка 117 · function

```
::Eigen::internal::enable_if<sst!=scan_step::first,CoeffReturnType>::type EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorSycl::internal::ScanKernelFunctor::read(const Input & inpt,Index global_id)
```

Возвращает результат индексирования inpt значением global_id. Проверка допустимости индекса внутри оператора [] зависит от типа inpt.

AST · строки 117–119

```
118 Возвращает inpt[global_id]
```

<a id="sym-1804423"></a>

## Eigen::TensorSycl::internal::ScanKernelFunctor::first_step_inclusive_Operation

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScanSycl.h, строка 123 · function

```
::Eigen::internal::enable_if<sst==scan_step::first>::type EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorSycl::internal::ScanKernelFunctor::first_step_inclusive_Operation(InclusiveOp inclusive_op)
```

Передаёт управление inclusive_op без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–125

```
124 Вызывает inclusive_op()
```

<a id="sym-1804424"></a>

## Eigen::TensorSycl::internal::ScanKernelFunctor::first_step_inclusive_Operation

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScanSycl.h, строка 129 · function

```
::Eigen::internal::enable_if<sst!=scan_step::first>::type EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorSycl::internal::ScanKernelFunctor::first_step_inclusive_Operation(InclusiveOp)
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-1804425"></a>

## Eigen::TensorSycl::internal::ScanKernelFunctor::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScanSycl.h, строка 131 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorSycl::internal::ScanKernelFunctor::operator ()(cl::sycl::nd_item<1> itemID)
```

AST с фрагментами · строки 131–287

```
132 Объявляет — auto out_ptr = out_accessor.get_pointer();
133 Объявляет — auto tmp_ptr = temp_accessor.get_pointer();
134 Объявляет — auto scratch_ptr = scratch.get_pointer().get();
136 Цикл — for (Index loop_offset = 0; loop_offset < scanParameters.loop_range; loop_offset++)
137   Объявляет — Index data_offset = (itemID.get_global_id(0) + (itemID.get_global_range(0) * loop_offset));
138   Объявляет — Index tmp = data_offset % scanParameters.panel_threads;
139   Объявляет — const Index panel_id = data_offset / scanParameters.panel_threads;
140   Объявляет — const Index group_id = tmp / scanParameters.group_threads;
141   Записывает в tmp значение tmp % scanParameters.group_threads
142   Объявляет — const Index block_id = tmp / scanParameters.block_threads;
143   Объявляет — const Index local_id = tmp % scanParameters.block_threads;
145   Объявляет — const Index scratch_stride = scanParameters.elements_per_block / PacketSize;
146   Объявляет — const Index scratch_offset = (itemID.get_local_id(0) / scanParameters.block_threads) * scratch_stride;
147   Объявляет — CoeffReturnType private_scan[ScanParameters<Index>::ScanPerThread];
148   Объявляет — CoeffReturnType inclusive_scan;
151   Объявляет — const Index panel_offset = panel_id * scanParameters.scan_size * scanParameters.non_scan_size;
152   Объявляет — const Index group_offset = group_id * scanParameters.non_scan_stride;
154   Объявляет — const Index block_offset = block_id * scanParameters.elements_per_block * scanParameters.scan_stride;
155   Объявляет — const Index thread_offset = (ScanParameters<Index>::ScanPerThread * local_id * scanParameters.scan_stride);
156   Объявляет — const Index global_offset = panel_offset + group_offset + block_offset + thread_offset;
157   Объявляет — Index next_elements = 0;
158   Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
159   Операция — i < ScanParameters<Index>::ScanPerThread
159   Фрагмент с неоднозначным синтаксисом — i++)
160   Объявляет — Index global_id = global_offset + next_elements;
161   Записывает в private_scan[i] значение ((((block_id * scanParameters.elements_per_block) + (ScanParameters<Index>::ScanPerThread * local_id) + i) < scanParameters.scan_size) && (global_id < scanParameters.total_size)) ? read(dev_eval, global_id) : accumulator.initialize()
166   Обновляет next_elements операцией += с scanParameters.scan_stride
168   Вызывает first_step_inclusive_Operation([&]() EIGEN_DEVICE_FUNC { if (inclusive) { inclusive_scan = private_scan[ScanParameters<Index>::ScanPerThread - 1]; } })
174   Объявляет — EIGEN_UNROLL_LOOP for (int packetIndex = 0;
175   Операция — packetIndex < ScanParameters<Index>::ScanPerThread
175   Фрагмент с неоднозначным синтаксисом — packetIndex += PacketSize)
176   Объявляет — Index private_offset = 1;
178   Объявляет — EIGEN_UNROLL_LOOP for (Index d = PacketSize >> 1;
179   Операция — d > 0
179   Фрагмент с неоднозначным синтаксисом — d >>= 1)
180   Объявляет — EIGEN_UNROLL_LOOP for (Index l = 0;
181   Операция — l < d
181   Фрагмент с неоднозначным синтаксисом — l++)
182   Объявляет — Index ai = private_offset * (2 * l + 1) - 1 + packetIndex;
183   Объявляет — Index bi = private_offset * (2 * l + 2) - 1 + packetIndex;
184   Объявляет — CoeffReturnType accum = accumulator.initialize();
185   Вызывает accumulator.reduce(private_scan[ai], &accum)
186   Вызывает accumulator.reduce(private_scan[bi], &accum)
187   Записывает в private_scan[bi] значение accumulator.finalize(accum)
189   Обновляет private_offset операцией *= с 2
191   Записывает в scratch_ptr[2 * local_id + (packetIndex / PacketSize) + scratch_offset] значение private_scan[PacketSize - 1 + packetIndex]
193   Записывает в private_scan[PacketSize - 1 + packetIndex] значение accumulator.initialize()
195   Объявляет — EIGEN_UNROLL_LOOP for (Index d = 1;
196   Операция — d < PacketSize
196   Фрагмент с неоднозначным синтаксисом — d *= 2)
197   Обновляет private_offset операцией >>= с 1
198   Объявляет — EIGEN_UNROLL_LOOP for (Index l = 0;
199   Операция — l < d
199   Фрагмент с неоднозначным синтаксисом — l++)
200   Объявляет — Index ai = private_offset * (2 * l + 1) - 1 + packetIndex;
201   Объявляет — Index bi = private_offset * (2 * l + 2) - 1 + packetIndex;
202   Объявляет — CoeffReturnType accum = accumulator.initialize();
203   Вызывает accumulator.reduce(private_scan[ai], &accum)
204   Вызывает accumulator.reduce(private_scan[bi], &accum)
205   Записывает в private_scan[ai] значение private_scan[bi]
206   Записывает в private_scan[bi] значение accumulator.finalize(accum)
211   Объявляет — Index offset = 1;
213   Цикл — for (Index d = scratch_stride >> 1; d > 0; d >>= 1)
215     Вызывает itemID.barrier(cl::sycl::access::fence_space::local_space)
216     Если (local_id < d)
217       Объявляет — Index ai = offset * (2 * local_id + 1) - 1 + scratch_offset;
218       Объявляет — Index bi = offset * (2 * local_id + 2) - 1 + scratch_offset;
219       Объявляет — CoeffReturnType accum = accumulator.initialize();
220       Вызывает accumulator.reduce(scratch_ptr[ai], &accum)
221       Вызывает accumulator.reduce(scratch_ptr[bi], &accum)
222       Записывает в scratch_ptr[bi] значение accumulator.finalize(accum)
224     Обновляет offset операцией *= с 2
227   Вызывает itemID.barrier(cl::sycl::access::fence_space::local_space)
229   Если (local_id == 0)
230     Если (((scanParameters.elements_per_group / scanParameters.elements_per_block) > 1))
231       Объявляет — const Index temp_id = panel_id * (scanParameters.elements_per_group / scanParameters.elements_per_block) * scanParameters.non_scan_size + group_id * (scanParameters.elements_per_group / scanParameters.elements_per_block) + block_id;
235       Записывает в tmp_ptr[temp_id] значение scratch_ptr[scratch_stride - 1 + scratch_offset]
238     Записывает в scratch_ptr[scratch_stride - 1 + scratch_offset] значение accumulator.initialize()
241   Цикл — for (Index d = 1; d < scratch_stride; d *= 2)
242     Обновляет offset операцией >>= с 1
244     Вызывает itemID.barrier(cl::sycl::access::fence_space::local_space)
245     Если (local_id < d)
246       Объявляет — Index ai = offset * (2 * local_id + 1) - 1 + scratch_offset;
247       Объявляет — Index bi = offset * (2 * local_id + 2) - 1 + scratch_offset;
248       Объявляет — CoeffReturnType accum = accumulator.initialize();
249       Вызывает accumulator.reduce(scratch_ptr[ai], &accum)
250       Вызывает accumulator.reduce(scratch_ptr[bi], &accum)
251       Записывает в scratch_ptr[ai] значение scratch_ptr[bi]
252       Записывает в scratch_ptr[bi] значение accumulator.finalize(accum)
256   Вызывает itemID.barrier(cl::sycl::access::fence_space::local_space)
258   Объявляет — EIGEN_UNROLL_LOOP for (int packetIndex = 0;
259   Операция — packetIndex < ScanParameters<Index>::ScanPerThread
259   Фрагмент с неоднозначным синтаксисом — packetIndex += PacketSize)
260   Объявляет — EIGEN_UNROLL_LOOP for (Index i = 0;
261   Операция — i < PacketSize
261   Фрагмент с неоднозначным синтаксисом — i++)
262   Объявляет — CoeffReturnType accum = private_scan[packetIndex + i];
263   Вызывает accumulator.reduce(scratch_ptr[2 * local_id + (packetIndex / PacketSize) + scratch_offset], &accum)
264   Записывает в private_scan[packetIndex + i] значение accumulator.finalize(accum)
267   Вызывает first_step_inclusive_Operation([&]() EIGEN_DEVICE_FUNC { if (inclusive) { accumulator.reduce(private_scan[ScanParameters<Index>::ScanPerThread - 1], &inclusive_scan); private_scan[0] = accumulator.finalize(inclusive_scan); } })
273   Записывает в next_elements значение 0
275   Объявляет — EIGEN_UNROLL_LOOP for (Index i = 0;
276   Операция — i < ScanParameters<Index>::ScanPerThread
276   Фрагмент с неоднозначным синтаксисом — i++)
277   Объявляет — Index global_id = global_offset + next_elements;
278   Если ((((block_id * scanParameters.elements_per_block) + (ScanParameters<Index>::ScanPerThread * local_id) + i) < scanParameters.scan_size) && (global_id < scanParameters.total_size))
281     Объявляет — Index private_id = (i * !inclusive) + (((i + 1) % ScanParameters<Index>::ScanPerThread) * (inclusive));
282     Записывает в out_ptr[global_id] значение private_scan[private_id]
284   Обновляет next_elements операцией += с scanParameters.scan_stride
```

<a id="sym-1804426"></a>

## Eigen::TensorSycl::internal::ScanKernelFunctor::operator ()::__anon3b58337b0102

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScanSycl.h, строка 168 · function

```
Eigen::TensorSycl::internal::ScanKernelFunctor::operator ()::__anon3b58337b0102()
```

Лямбда AST · строки 168–172

```
168 Захват лямбды — [&]
169 Если (inclusive)
170   Записывает в inclusive_scan значение private_scan[ScanParameters<Index>::ScanPerThread - 1]
```

<a id="sym-1804427"></a>

## Eigen::TensorSycl::internal::ScanKernelFunctor::operator ()::__anon3b58337b0202

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScanSycl.h, строка 267 · function

```
Eigen::TensorSycl::internal::ScanKernelFunctor::operator ()::__anon3b58337b0202()
```

Лямбда AST · строки 267–272

```
267 Захват лямбды — [&]
268 Если (inclusive)
269   Вызывает accumulator.reduce(private_scan[ScanParameters<Index>::ScanPerThread - 1], &inclusive_scan)
270   Записывает в private_scan[0] значение accumulator.finalize(inclusive_scan)
```

<a id="sym-1804428"></a>

## Eigen::TensorSycl::internal::ScanAdjustmentKernelFunctor::ScanAdjustmentKernelFunctor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScanSycl.h, строка 299 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorSycl::internal::ScanAdjustmentKernelFunctor::ScanAdjustmentKernelFunctor(LocalAccessor,InAccessor in_accessor_,OutAccessor out_accessor_,const ScanParameters<Index> scanParameters_,Op accumulator_)
```

Границы Ctags · строки 299–306

```
306 Пустое тело функции.
```

<a id="sym-1804429"></a>

## Eigen::TensorSycl::internal::ScanAdjustmentKernelFunctor::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScanSycl.h, строка 308 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorSycl::internal::ScanAdjustmentKernelFunctor::operator ()(cl::sycl::nd_item<1> itemID)
```

AST с фрагментами · строки 308–348

```
309 Объявляет — auto in_ptr = in_accessor.get_pointer();
310 Объявляет — auto out_ptr = out_accessor.get_pointer();
312 Цикл — for (Index loop_offset = 0; loop_offset < scanParameters.loop_range; loop_offset++)
313   Объявляет — Index data_offset = (itemID.get_global_id(0) + (itemID.get_global_range(0) * loop_offset));
314   Объявляет — Index tmp = data_offset % scanParameters.panel_threads;
315   Объявляет — const Index panel_id = data_offset / scanParameters.panel_threads;
316   Объявляет — const Index group_id = tmp / scanParameters.group_threads;
317   Записывает в tmp значение tmp % scanParameters.group_threads
318   Объявляет — const Index block_id = tmp / scanParameters.block_threads;
319   Объявляет — const Index local_id = tmp % scanParameters.block_threads;
323   Объявляет — const Index panel_offset = panel_id * scanParameters.scan_size * scanParameters.non_scan_size;
324   Объявляет — const Index group_offset = group_id * scanParameters.non_scan_stride;
326   Объявляет — const Index block_offset = block_id * scanParameters.elements_per_block * scanParameters.scan_stride;
327   Объявляет — const Index thread_offset = ScanParameters<Index>::ScanPerThread * local_id * scanParameters.scan_stride;
329   Объявляет — const Index global_offset = panel_offset + group_offset + block_offset + thread_offset;
330   Объявляет — const Index block_size = scanParameters.elements_per_group / scanParameters.elements_per_block;
331   Объявляет — const Index in_id = (panel_id * block_size * scanParameters.non_scan_size) + (group_id * block_size) + block_id;
332   Объявляет — CoeffReturnType adjust_val = in_ptr[in_id];
334   Объявляет — Index next_elements = 0;
335   Объявляет — EIGEN_UNROLL_LOOP for (Index i = 0;
336   Операция — i < ScanParameters<Index>::ScanPerThread
336   Фрагмент с неоднозначным синтаксисом — i++)
337   Объявляет — Index global_id = global_offset + next_elements;
338   Если ((((block_id * scanParameters.elements_per_block) + (ScanParameters<Index>::ScanPerThread * local_id) + i) < scanParameters.scan_size) && (global_id < scanParameters.total_size))
341     Объявляет — CoeffReturnType accum = adjust_val;
342     Вызывает accumulator.reduce(out_ptr[global_id], &accum)
343     Записывает в out_ptr[global_id] значение accumulator.finalize(accum)
345   Обновляет next_elements операцией += с scanParameters.scan_stride
```

<a id="sym-1804430"></a>

## Eigen::TensorSycl::internal::ScanInfo::ScanInfo

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScanSycl.h, строка 371 · function

```
EIGEN_STRONG_INLINE Eigen::TensorSycl::internal::ScanInfo::ScanInfo(const Index & total_size_,const Index & scan_size_,const Index & panel_size_,const Index & non_scan_size_,const Index & scan_stride_,const Index & non_scan_stride_,const Eigen::SyclDevice & dev_)
```

Границы Ctags · строки 371–403

```
382 Записывает в local_range значение std::min(Index(dev.getNearestPowerOfTwoWorkGroupSize()), Index(EIGEN_SYCL_LOCAL_THREAD_DIM0 * EIGEN_SYCL_LOCAL_THREAD_DIM1))
385 Записывает в max_elements_per_block значение local_range * ScanParameters<Index>::ScanPerThread
387 Записывает в elements_per_group значение dev.getPowerOfTwo(Index(roundUp(Index(scan_size), ScanParameters<Index>::ScanPerThread)), true)
389 Объявляет — const Index elements_per_panel = elements_per_group * non_scan_size;
390 Записывает в elements_per_block значение std::min(Index(elements_per_group), Index(max_elements_per_block))
391 Записывает в panel_threads значение elements_per_panel / ScanParameters<Index>::ScanPerThread
392 Записывает в group_threads значение elements_per_group / ScanParameters<Index>::ScanPerThread
393 Записывает в block_threads значение elements_per_block / ScanParameters<Index>::ScanPerThread
394 Записывает в block_size значение elements_per_group / elements_per_block
395 Ветка препроцессора — #ifdef EIGEN_SYCL_MAX_GLOBAL_RANGE
396   Объявляет — const Index max_threads = std::min(Index(panel_threads * panel_size), Index(EIGEN_SYCL_MAX_GLOBAL_RANGE));
397   Ветка препроцессора — #else
398     Объявляет — const Index max_threads = panel_threads * panel_size;
400 Записывает в global_range значение roundUp(max_threads, local_range)
401 Записывает в loop_range значение Index( std::ceil(double(elements_per_panel * panel_size) / (global_range * ScanParameters<Index>::ScanPerThread)))
```

<a id="sym-1804431"></a>

## Eigen::TensorSycl::internal::ScanInfo::get_scan_parameter

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScanSycl.h, строка 404 · function

```
ScanParameters<Index> Eigen::TensorSycl::internal::ScanInfo::get_scan_parameter()
```

AST · строки 404–407

```
405 Возвращает ScanParameters<Index>(total_size, non_scan_size, scan_size, non_scan_stride, scan_stride, panel_threads, group_threads, block_threads, elements_per_group, elements_per_block, loop_range)
```

<a id="sym-1804432"></a>

## Eigen::TensorSycl::internal::ScanInfo::get_thread_range

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScanSycl.h, строка 408 · function

```
cl::sycl::nd_range<1> Eigen::TensorSycl::internal::ScanInfo::get_thread_range()
```

AST · строки 408–410

```
409 Возвращает cl::sycl::nd_range<1>(cl::sycl::range<1>(global_range), cl::sycl::range<1>(local_range))
```

<a id="sym-1804433"></a>

## Eigen::TensorSycl::internal::SYCLAdjustBlockOffset::adjust_scan_block_offset

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScanSycl.h, строка 415 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorSycl::internal::SYCLAdjustBlockOffset::adjust_scan_block_offset(EvaluatorPointerType in_ptr,EvaluatorPointerType out_ptr,Reducer & accumulator,const Index total_size,const Index scan_size,const Index panel_size,const Index non_scan_size,const Index scan_stride,const Index non_scan_stride,const Eigen::SyclDevice & dev)
```

AST · строки 415–428

```
420 Объявляет — auto scan_info = ScanInfo<Index>(total_size, scan_size, panel_size, non_scan_size, scan_stride, non_scan_stride, dev);
423 Операция — typedef ScanAdjustmentKernelFunctor<CoeffReturnType, EvaluatorPointerType, EvaluatorPointerType, Reducer, Index> AdjustFuctor;
425 Вызывает dev.template unary_kernel_launcher<CoeffReturnType, AdjustFuctor>(in_ptr, out_ptr, scan_info.get_thread_range(), scan_info.max_elements_per_block, scan_info.get_scan_parameter(), accumulator)
```

<a id="sym-1804434"></a>

## Eigen::TensorSycl::internal::ScanLauncher_impl::scan_block

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScanSycl.h, строка 434 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorSycl::internal::ScanLauncher_impl::scan_block(Input in_ptr,EvaluatorPointerType out_ptr,Reducer & accumulator,const Index total_size,const Index scan_size,const Index panel_size,const Index non_scan_size,const Index scan_stride,const Index non_scan_stride,const bool inclusive,const Eigen::SyclDevice & dev)
```

AST · строки 434–462

```
439 Объявляет — auto scan_info = ScanInfo<Index>(total_size, scan_size, panel_size, non_scan_size, scan_stride, non_scan_stride, dev);
441 Объявляет — const Index temp_pointer_size = scan_info.block_size * non_scan_size * panel_size;
442 Объявляет — const Index scratch_size = scan_info.max_elements_per_block / (ScanParameters<Index>::ScanPerThread / 2);
443 Объявляет — CoeffReturnType *temp_pointer = static_cast<CoeffReturnType *>(dev.allocate_temp(temp_pointer_size * sizeof(CoeffReturnType)));
445 Объявляет — EvaluatorPointerType tmp_global_accessor = dev.get(temp_pointer);
447 Операция — typedef ScanKernelFunctor<Input, CoeffReturnType, EvaluatorPointerType, Reducer, Index, stp> ScanFunctor;
448 Вызывает dev.template binary_kernel_launcher<CoeffReturnType, ScanFunctor>( in_ptr, out_ptr, tmp_global_accessor, scan_info.get_thread_range(), scratch_size, scan_info.get_scan_parameter(), accumulator, inclusive)
452 Если (scan_info.block_size > 1)
453   Вызывает ScanLauncher_impl<CoeffReturnType, scan_step::second>::scan_block( tmp_global_accessor, tmp_global_accessor, accumulator, temp_pointer_size, scan_info.block_size, panel_size, non_scan_size, Index(1), scan_info.block_size, false, dev)
457   Вызывает SYCLAdjustBlockOffset<EvaluatorPointerType, CoeffReturnType, Reducer, Index>::adjust_scan_block_offset( tmp_global_accessor, out_ptr, accumulator, total_size, scan_size, panel_size, non_scan_size, scan_stride, non_scan_stride, dev)
461 Вызывает dev.deallocate_temp(temp_pointer)
```

<a id="sym-1804435"></a>

## Eigen::internal::ScanLauncher::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorScanSycl.h, строка 474 · function

```
void Eigen::internal::ScanLauncher::operator ()(Self & self,EvaluatorPointerType data)
```

AST · строки 474–508

```
475 Объявляет — const Index total_size = internal::array_prod(self.dimensions());
476 Объявляет — const Index scan_size = self.size();
477 Объявляет — const Index scan_stride = self.stride();
479 Объявляет — auto accumulator = self.accumulator();
480 Объявляет — auto inclusive = !self.exclusive();
481 Объявляет — auto consume_dim = self.consume_dim();
482 Объявляет — auto dev = self.device();
484 Объявляет — auto dims = self.inner().dimensions();
486 Объявляет — Index non_scan_size = 1;
487 Объявляет — Index panel_size = 1;
488 Если (static_cast<int>(Self::Layout) == static_cast<int>(ColMajor))
489   Цикл — for (int i = 0; i < consume_dim; i++)
490     Обновляет non_scan_size операцией *= с dims[i]
492   Цикл — for (int i = consume_dim + 1; i < Self::NumDims; i++)
493     Обновляет panel_size операцией *= с dims[i]
495 Иначе
496   Цикл — for (int i = Self::NumDims - 1; i > consume_dim; i--)
497     Обновляет non_scan_size операцией *= с dims[i]
499   Цикл — for (int i = consume_dim - 1; i >= 0; i--)
500     Обновляет panel_size операцией *= с dims[i]
503 Объявляет — const Index non_scan_stride = (scan_stride > 1) ? 1 : scan_size;
504 Объявляет — auto eval_impl = self.inner();
505 Вызывает TensorSycl::internal::ScanLauncher_impl<CoeffReturnType, TensorSycl::internal::scan_step::first>::scan_block( eval_impl, data, accumulator, total_size, scan_size, panel_size, non_scan_size, scan_stride, non_scan_stride, inclusive, dev)
```

<a id="sym-1804436"></a>

## Eigen::TensorShufflingOp::TensorShufflingOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 65 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorShufflingOp::TensorShufflingOp(const XprType & expr,const Shuffle & shfl)
```

Границы Ctags · строки 65–66

```
66 Пустое тело функции.
```

<a id="sym-1804437"></a>

## Eigen::TensorShufflingOp::shufflePermutation

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 69 · function

```
EIGEN_DEVICE_FUNC const Shuffle & Eigen::TensorShufflingOp::shufflePermutation() const
```

Границы Ctags · строки 69–69

```
69 Возвращает m_shuffle
```

<a id="sym-1804438"></a>

## Eigen::TensorShufflingOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 73 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorShufflingOp::expression() const
```

AST · строки 73–73

```
73 Возвращает m_xpr
```

<a id="sym-1804439"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 121 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 121–163

```
125 Объявляет — const typename TensorEvaluator<ArgType, Device>::Dimensions& input_dims = m_impl.dimensions();
126 Объявляет — const Shuffle& shuffle = op.shufflePermutation();
127 Записывает в m_is_identity значение true
128 Цикл — for (int i = 0; i < NumDims; ++i)
129   Записывает в m_shuffle[i] значение static_cast<int>(shuffle[i])
130   Записывает в m_dimensions[i] значение input_dims[shuffle[i]]
131   Записывает в m_inverseShuffle[shuffle[i]] значение i
132   Если (m_is_identity && shuffle[i] != i)
133     Записывает в m_is_identity значение false
137 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
138   Записывает в m_unshuffledInputStrides[0] значение 1
139   Записывает в m_outputStrides[0] значение 1
141   Цикл — for (int i = 1; i < NumDims; ++i)
142     Записывает в m_unshuffledInputStrides[i] значение m_unshuffledInputStrides[i - 1] * input_dims[i - 1]
144     Записывает в m_outputStrides[i] значение m_outputStrides[i - 1] * m_dimensions[i - 1]
145     Записывает в m_fastOutputStrides[i] значение internal::TensorIntDivisor<Index>( m_outputStrides[i] > 0 ? m_outputStrides[i] : Index(1))
148 Иначе
149   Записывает в m_unshuffledInputStrides[NumDims - 1] значение 1
150   Записывает в m_outputStrides[NumDims - 1] значение 1
151   Цикл — for (int i = NumDims - 2; i >= 0; --i)
152     Записывает в m_unshuffledInputStrides[i] значение m_unshuffledInputStrides[i + 1] * input_dims[i + 1]
154     Записывает в m_outputStrides[i] значение m_outputStrides[i + 1] * m_dimensions[i + 1]
155     Записывает в m_fastOutputStrides[i] значение internal::TensorIntDivisor<Index>( m_outputStrides[i] > 0 ? m_outputStrides[i] : Index(1))
160 Цикл — for (int i = 0; i < NumDims; ++i)
161   Записывает в m_inputStrides[i] значение m_unshuffledInputStrides[shuffle[i]]
```

<a id="sym-1804440"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 165 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 165–165

```
165 Возвращает m_dimensions
```

<a id="sym-1804441"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 167 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType)
```

AST · строки 167–170

```
168 Вызывает m_impl.evalSubExprsIfNeeded(NULL)
169 Возвращает true
```

<a id="sym-1804442"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 174 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::evalSubExprsIfNeededAsync(EvaluatorPointerType,EvalSubExprsCallback done)
```

AST · строки 174–177

```
176 Вызывает m_impl.evalSubExprsIfNeededAsync(nullptr, [done](bool) { done(true); })
```

<a id="sym-1804443"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anon0aebaee10202

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 176 · function

```
Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anon0aebaee10202(bool)
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — [done]
176 Вызывает done(true)
```

<a id="sym-1804444"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 180 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

Передаёт управление m_impl.cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–182

```
181 Вызывает m_impl.cleanup()
```

<a id="sym-1804445"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 184 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST · строки 184–191

```
186 Если (m_is_identity)
187   Возвращает m_impl.coeff(index)
188 Иначе
189   Возвращает m_impl.coeff(srcCoeff(index))
```

<a id="sym-1804446"></a>

## Eigen::TensorEvaluator::PacketLoader::Run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 196 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::PacketLoader::Run(const Self & self,Index index)
```

AST с фрагментами · строки 196–204

```
197 Объявляет — EIGEN_ALIGN_MAX typename internal::remove_const<CoeffReturnType>::type values[PacketSize];
198 Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
199 Операция — i < PacketSize
199 Фрагмент с неоднозначным синтаксисом — ++i)
200 Записывает в values[i] значение self.coeff(index + i)
202 Объявляет — PacketReturnType rslt = internal::pload<PacketReturnType>(values);
203 Возвращает rslt
```

<a id="sym-1804447"></a>

## Eigen::TensorEvaluator::PacketLoader::Run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 210 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::PacketLoader::Run(const Self & self,Index index)
```

AST с фрагментами · строки 210–222

```
211 Если (self.m_is_identity)
212   Возвращает self.m_impl.template packet<LoadMode>(index)
213 Иначе
214   Объявляет — EIGEN_ALIGN_MAX typename internal::remove_const<CoeffReturnType>::type values[PacketSize];
215   Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
216   Операция — i < PacketSize
216   Фрагмент с неоднозначным синтаксисом — ++i)
217   Записывает в values[i] значение self.coeff(index + i)
219   Объявляет — PacketReturnType rslt = internal::pload<PacketReturnType>(values);
220   Возвращает rslt
```

<a id="sym-1804448"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 226 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST с фрагментами · строки 226–231

```
228 Вызывает EIGEN_STATIC_ASSERT((PacketSize > 1), YOU_MADE_A_PROGRAMMING_MISTAKE)
229 Вызывает eigen_assert(index + PacketSize - 1 < dimensions().TotalSize())
230 Возвращает PacketLoader<LoadMode, Self, TensorEvaluator<ArgType, Device>::PacketAccess>::Run(*this, index)
```

<a id="sym-1804449"></a>

## Eigen::TensorEvaluator::getResourceRequirements

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 234 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE internal::TensorBlockResourceRequirements Eigen::TensorEvaluator::getResourceRequirements() const
```

AST · строки 234–253

```
235 Объявляет — static const int inner_dim = Layout == static_cast<int>(ColMajor) ? 0 : NumDims - 1;
238 Объявляет — const size_t target_size = m_device.firstLevelCacheSize();
239 Объявляет — const bool inner_dim_shuffled = m_shuffle[inner_dim] != inner_dim;
246 Операция — using BlockRequirements = internal::TensorBlockResourceRequirements;
247 Если (inner_dim_shuffled)
248   Возвращает BlockRequirements::uniform<Scalar>(target_size) .addCostPerCoeff({0, 0, NumDims * 28})
250 Иначе
251   Возвращает BlockRequirements::skewed<Scalar>(target_size)
```

<a id="sym-1804450"></a>

## Eigen::TensorEvaluator::block

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 256 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorBlock Eigen::TensorEvaluator::block(TensorBlockDesc & desc,TensorBlockScratch & scratch,bool root_of_expr_ast=false) const
```

AST · строки 256–279

```
258 Вызывает assert(m_impl.data() != NULL)
260 Операция — typedef internal::TensorBlockIO<ScalarNoConst, Index, NumDims, Layout> TensorBlockIO;
262 Операция — typedef typename TensorBlockIO::Dst TensorBlockIODst;
263 Операция — typedef typename TensorBlockIO::Src TensorBlockIOSrc;
265 Объявляет — const typename TensorBlock::Storage block_storage = TensorBlock::prepareStorage( desc, scratch, /*allow_strided_storage=*/root_of_expr_ast);
269 Объявляет — typename TensorBlockIO::Dimensions input_strides(m_unshuffledInputStrides);
270 Объявляет — TensorBlockIOSrc src(input_strides, m_impl.data(), srcCoeff(desc.offset()));
272 Объявляет — TensorBlockIODst dst(block_storage.dimensions(), block_storage.strides(), block_storage.data());
275 Объявляет — typename TensorBlockIO::DimensionsMap dst_to_src_dim_map(m_shuffle);
276 Вызывает TensorBlockIO::Copy(dst, src, dst_to_src_dim_map)
278 Возвращает block_storage.AsTensorMaterializedBlock()
```

<a id="sym-1804451"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 281 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 281–288

```
282 Объявляет — const double compute_cost = m_is_identity ? TensorOpCost::AddCost<Index>() : NumDims * (2 * TensorOpCost::AddCost<Index>() + 2 * TensorOpCost::MulCost<Index>() + TensorOpCost::DivCost<Index>());
286 Возвращает m_impl.costPerCoeff(vectorized) + TensorOpCost(0, 0, compute_cost, m_is_identity /* vectorized */, PacketSize)
```

<a id="sym-1804452"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 290 · function

```
EIGEN_DEVICE_FUNC typename Storage::Type Eigen::TensorEvaluator::data() const
```

Границы Ctags · строки 290–290

```
290 Возвращает NULL
```

<a id="sym-1804453"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 294 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_impl.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 294–296

```
295 Вызывает m_impl.bind(cgh)
```

<a id="sym-1804454"></a>

## Eigen::TensorEvaluator::GetBlockOutputIndex

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 299 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::GetBlockOutputIndex(Index input_index,const DSizes<Index,NumDims> & input_block_strides,const DSizes<Index,NumDims> & output_block_strides,const DSizes<internal::TensorIntDivisor<Index>,NumDims> & fast_input_block_strides) const
```

AST · строки 299–322

```
304 Объявляет — Index output_index = 0;
305 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
306   Цикл — for (int i = NumDims - 1; i > 0; --i)
307     Объявляет — const Index idx = input_index / fast_input_block_strides[i];
308     Обновляет output_index операцией += с idx * output_block_strides[m_inverseShuffle[i]]
309     Обновляет input_index операцией -= с idx * input_block_strides[i]
311   Возвращает output_index + input_index * output_block_strides[m_inverseShuffle[0]]
313 Иначе
314   Цикл — for (int i = 0; i < NumDims - 1; ++i)
315     Объявляет — const Index idx = input_index / fast_input_block_strides[i];
316     Обновляет output_index операцией += с idx * output_block_strides[m_inverseShuffle[i]]
317     Обновляет input_index операцией -= с idx * input_block_strides[i]
319   Возвращает output_index + input_index * output_block_strides[m_inverseShuffle[NumDims - 1]]
```

<a id="sym-1804455"></a>

## Eigen::TensorEvaluator::srcCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 324 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::srcCoeff(Index index) const
```

AST · строки 324–341

```
325 Объявляет — Index inputIndex = 0;
326 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
327   Цикл — for (int i = NumDims - 1; i > 0; --i)
328     Объявляет — const Index idx = index / m_fastOutputStrides[i];
329     Обновляет inputIndex операцией += с idx * m_inputStrides[i]
330     Обновляет index операцией -= с idx * m_outputStrides[i]
332   Возвращает inputIndex + index * m_inputStrides[0]
333 Иначе
334   Цикл — for (int i = 0; i < NumDims - 1; ++i)
335     Объявляет — const Index idx = index / m_fastOutputStrides[i];
336     Обновляет inputIndex операцией += с idx * m_inputStrides[i]
337     Обновляет index операцией -= с idx * m_outputStrides[i]
339   Возвращает inputIndex + index * m_inputStrides[NumDims - 1]
```

<a id="sym-1804456"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 388 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 388–390

```
390 Пустое тело функции.
```

<a id="sym-1804457"></a>

## Eigen::TensorEvaluator::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 392 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType & Eigen::TensorEvaluator::coeffRef(Index index)
```

Границы Ctags · строки 392–395

```
394 Возвращает this->m_impl.coeffRef(this->srcCoeff(index))
```

<a id="sym-1804458"></a>

## Eigen::TensorEvaluator::writePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 398 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::writePacket(Index index,const PacketReturnType & x)
```

AST с фрагментами · строки 398–408

```
400 Фрагмент с неоднозначным синтаксисом — EIGEN_STATIC_ASSERT((PacketSize > 1), YOU_MADE_A_PROGRAMMING_MISTAKE) EIGEN_ALIGN_MAX
402 Объявляет — typename internal::remove_const<CoeffReturnType>::type values[PacketSize];
403 Вызывает internal::pstore<CoeffReturnType, PacketReturnType>(values, x)
404 Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
405 Операция — i < PacketSize
405 Фрагмент с неоднозначным синтаксисом — ++i)
406 Записывает в this->coeffRef(index+i) значение values[i]
```

<a id="sym-1804459"></a>

## Eigen::TensorEvaluator::writeBlock

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorShuffling.h, строка 411 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::writeBlock(const TensorBlockDesc & desc,const TensorBlock & block)
```

AST · строки 411–465

```
413 Вызывает eigen_assert(this->m_impl.data() != NULL)
415 Операция — typedef internal::TensorBlockIO<ScalarNoConst, Index, NumDims, Layout> TensorBlockIO;
417 Операция — typedef typename TensorBlockIO::Dst TensorBlockIODst;
418 Операция — typedef typename TensorBlockIO::Src TensorBlockIOSrc;
420 Объявляет — const Scalar* block_buffer = block.data();
424 Объявляет — void* mem = NULL;
425 Если (block_buffer == NULL)
426   Записывает в mem значение this->m_device.allocate(desc.size() * sizeof(Scalar))
427   Объявляет — ScalarNoConst* buf = static_cast<ScalarNoConst*>(mem);
429   Операция — typedef internal::TensorBlockAssignment< ScalarNoConst, NumDims, typename TensorBlock::XprType, Index> TensorBlockAssignment;
433   Вызывает TensorBlockAssignment::Run( TensorBlockAssignment::target( desc.dimensions(), internal::strides<Layout>(desc.dimensions()), buf), block.expr())
439   Записывает в block_buffer значение buf
443 Объявляет — TensorBlockIOSrc src(internal::strides<Layout>(desc.dimensions()), block_buffer);
447 Объявляет — typename TensorBlockIO::Dimensions output_strides( this->m_unshuffledInputStrides);
449 Объявляет — typename TensorBlockIO::Dimensions output_dimensions;
450 Цикл — for (int i = 0; i < NumDims; ++i)
451   Записывает в output_dimensions[this->m_shuffle[i]] значение desc.dimension(i)
453 Объявляет — TensorBlockIODst dst(output_dimensions, output_strides, this->m_impl.data(), this->srcCoeff(desc.offset()));
457 Объявляет — typename TensorBlockIO::DimensionsMap dst_to_src_dim_map;
458 Цикл — for (int i = 0; i < NumDims; ++i)
459   Записывает в dst_to_src_dim_map[i] значение static_cast<int>(this->m_inverseShuffle[i])
461 Вызывает TensorBlockIO::Copy(dst, src, dst_to_src_dim_map)
464 Если (mem != NULL)
464   Вызывает this->m_device.deallocate(mem)
```

<a id="sym-1804460"></a>

## Eigen::TensorStorage::TensorStorage

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStorage.h, строка 50 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorStorage::TensorStorage()
```

AST · строки 50–51

```
50 Пустое тело функции.
```

<a id="sym-1804461"></a>

## Eigen::TensorStorage::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStorage.h, строка 54 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T * Eigen::TensorStorage::data()
```

AST · строки 54–54

```
54 Возвращает m_data
```

<a id="sym-1804462"></a>

## Eigen::TensorStorage::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStorage.h, строка 56 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const T * Eigen::TensorStorage::data() const
```

AST · строки 56–56

```
56 Возвращает m_data
```

<a id="sym-1804463"></a>

## Eigen::TensorStorage::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStorage.h, строка 59 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const FixedDimensions & Eigen::TensorStorage::dimensions()
```

Границы Ctags · строки 59–63

```
61 Объявляет — static const FixedDimensions* singleton_dimensions = new FixedDimensions();
62 Возвращает *singleton_dimensions
```

<a id="sym-1804464"></a>

## Eigen::TensorStorage::size

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStorage.h, строка 66 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE DenseIndex Eigen::TensorStorage::size() const
```

AST · строки 66–66

```
66 Возвращает Size
```

<a id="sym-1804465"></a>

## Eigen::TensorStorage::TensorStorage

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStorage.h, строка 78 · function

```
EIGEN_DEVICE_FUNC Eigen::TensorStorage::TensorStorage()
```

Границы Ctags · строки 78–82

```
79 Если (NumIndices_ == 0)
80   Записывает в m_data значение internal::conditional_aligned_new_auto<T,(Options_&DontAlign)==0>(1)
```

<a id="sym-1804466"></a>

## Eigen::TensorStorage::TensorStorage

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStorage.h, строка 83 · function

```
EIGEN_DEVICE_FUNC Eigen::TensorStorage::TensorStorage(internal::constructor_without_unaligned_array_assert)
```

Границы Ctags · строки 83–84

```
84 Пустое тело функции.
```

<a id="sym-1804467"></a>

## Eigen::TensorStorage::TensorStorage

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStorage.h, строка 85 · function

```
EIGEN_DEVICE_FUNC Eigen::TensorStorage::TensorStorage(Index size,const array<Index,NumIndices_> & dimensions)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1804467)

<a id="sym-1804468"></a>

## Eigen::TensorStorage::TensorStorage

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStorage.h, строка 91 · function

```
EIGEN_DEVICE_FUNC Eigen::TensorStorage::TensorStorage(DenseIndex...indices)
```

Границы Ctags · строки 91–93

```
92 Записывает в m_data значение internal::conditional_aligned_new_auto<T,(Options_&DontAlign)==0>(internal::array_prod(m_dimensions))
```

<a id="sym-1804469"></a>

## Eigen::TensorStorage::TensorStorage

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStorage.h, строка 96 · function

```
EIGEN_DEVICE_FUNC Eigen::TensorStorage::TensorStorage(const Self & other)
```

Границы Ctags · строки 96–101

```
100 Вызывает internal::smart_copy(other.m_data, other.m_data+internal::array_prod(other.m_dimensions), m_data)
```

<a id="sym-1804470"></a>

## Eigen::TensorStorage::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStorage.h, строка 102 · function

```
EIGEN_DEVICE_FUNC Self & Eigen::TensorStorage::operator =(const Self & other)
```

Границы Ctags · строки 102–109

```
104 Если (this != &other)
105   Объявляет — Self tmp(other);
106   Вызывает this->swap(tmp)
108 Возвращает *this
```

<a id="sym-1804471"></a>

## Eigen::TensorStorage::TensorStorage

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStorage.h, строка 112 · function

```
EIGEN_DEVICE_FUNC Eigen::TensorStorage::TensorStorage(Self && other)
```

AST · строки 112–115

```
114 Записывает в *this значение std::move(other)
```

<a id="sym-1804472"></a>

## Eigen::TensorStorage::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStorage.h, строка 117 · function

```
EIGEN_DEVICE_FUNC Self & Eigen::TensorStorage::operator =(Self && other)
```

Границы Ctags · строки 117–122

```
119 Вызывает numext::swap(m_data, other.m_data)
120 Вызывает numext::swap(m_dimensions, other.m_dimensions)
121 Возвращает *this
```

<a id="sym-1804473"></a>

## Eigen::TensorStorage::~TensorStorage

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStorage.h, строка 125 · function

```
EIGEN_DEVICE_FUNC Eigen::TensorStorage::~TensorStorage()
```

AST · строки 125–125

```
125 Вызывает internal::conditional_aligned_delete_auto<T,(Options_&DontAlign)==0>(m_data, internal::array_prod(m_dimensions))
```

<a id="sym-1804474"></a>

## Eigen::TensorStorage::swap

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStorage.h, строка 126 · function

```
EIGEN_DEVICE_FUNC void Eigen::TensorStorage::swap(Self & other)
```

AST · строки 126–127

```
127 Вызывает numext::swap(m_data,other.m_data)
127 Вызывает numext::swap(m_dimensions,other.m_dimensions)
```

<a id="sym-1804475"></a>

## Eigen::TensorStorage::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStorage.h, строка 129 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorStorage::dimensions() const
```

Границы Ctags · строки 129–129

```
129 Возвращает m_dimensions
```

<a id="sym-1804476"></a>

## Eigen::TensorStorage::resize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStorage.h, строка 131 · function

```
EIGEN_DEVICE_FUNC void Eigen::TensorStorage::resize(Index size,const array<Index,NumIndices_> & nbDimensions)
```

AST с фрагментами · строки 131–147

```
133 Объявляет — const Index currentSz = internal::array_prod(m_dimensions);
134 Если (size != currentSz)
136   Вызывает internal::conditional_aligned_delete_auto<T,(Options_&DontAlign)==0>(m_data, currentSz)
137   Если (size)
138     Записывает в m_data значение internal::conditional_aligned_new_auto<T,(Options_&DontAlign)==0>(size)
139   Иначе
139     Если (NumIndices_ == 0)
140       Записывает в m_data значение internal::conditional_aligned_new_auto<T,(Options_&DontAlign)==0>(1)
142     Иначе
143       Записывает в m_data значение 0
144   Вызывает EIGEN_INTERNAL_DENSE_STORAGE_CTOR_PLUGIN({})
146 Записывает в m_dimensions значение nbDimensions
```

<a id="sym-1804477"></a>

## Eigen::TensorStorage::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStorage.h, строка 149 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T * Eigen::TensorStorage::data()
```

AST · строки 149–149

```
149 Возвращает m_data
```

<a id="sym-1804478"></a>

## Eigen::TensorStorage::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStorage.h, строка 150 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const T * Eigen::TensorStorage::data() const
```

AST · строки 150–150

```
150 Возвращает m_data
```

<a id="sym-1804479"></a>

## Eigen::TensorStorage::size

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStorage.h, строка 152 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorStorage::size() const
```

Возвращает результат m_dimensions.TotalSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает m_dimensions.TotalSize()
```

<a id="sym-1804480"></a>

## Eigen::TensorStridingOp::TensorStridingOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStriding.h, строка 65 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorStridingOp::TensorStridingOp(const XprType & expr,const Strides & dims)
```

Границы Ctags · строки 65–66

```
66 Пустое тело функции.
```

<a id="sym-1804481"></a>

## Eigen::TensorStridingOp::strides

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStriding.h, строка 69 · function

```
EIGEN_DEVICE_FUNC const Strides & Eigen::TensorStridingOp::strides() const
```

Границы Ctags · строки 69–69

```
69 Возвращает m_dims
```

<a id="sym-1804482"></a>

## Eigen::TensorStridingOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStriding.h, строка 73 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorStridingOp::expression() const
```

AST · строки 73–73

```
73 Возвращает m_xpr
```

<a id="sym-1804483"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStriding.h, строка 112 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 112–140

```
115 Записывает в m_dimensions значение m_impl.dimensions()
116 Цикл — for (int i = 0; i < NumDims; ++i)
117   Записывает в m_dimensions[i] значение Eigen::numext::ceil(static_cast<float>(m_dimensions[i]) / op.strides()[i])
120 Объявляет — const typename TensorEvaluator<ArgType, Device>::Dimensions& input_dims = m_impl.dimensions();
121 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
122   Записывает в m_outputStrides[0] значение 1
123   Записывает в m_inputStrides[0] значение 1
124   Цикл — for (int i = 1; i < NumDims; ++i)
125     Записывает в m_outputStrides[i] значение m_outputStrides[i-1] * m_dimensions[i-1]
126     Записывает в m_inputStrides[i] значение m_inputStrides[i-1] * input_dims[i-1]
127     Обновляет m_inputStrides[i-1] операцией *= с op.strides()[i-1]
129   Обновляет m_inputStrides[NumDims-1] операцией *= с op.strides()[NumDims-1]
130 Иначе
131   Записывает в m_outputStrides[NumDims-1] значение 1
132   Записывает в m_inputStrides[NumDims-1] значение 1
133   Цикл — for (int i = NumDims - 2; i >= 0; --i)
134     Записывает в m_outputStrides[i] значение m_outputStrides[i+1] * m_dimensions[i+1]
135     Записывает в m_inputStrides[i] значение m_inputStrides[i+1] * input_dims[i+1]
136     Обновляет m_inputStrides[i+1] операцией *= с op.strides()[i+1]
138   Обновляет m_inputStrides[0] операцией *= с op.strides()[0]
```

<a id="sym-1804484"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStriding.h, строка 143 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 143–143

```
143 Возвращает m_dimensions
```

<a id="sym-1804485"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStriding.h, строка 145 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType)
```

AST · строки 145–148

```
146 Вызывает m_impl.evalSubExprsIfNeeded(NULL)
147 Возвращает true
```

<a id="sym-1804486"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStriding.h, строка 149 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

Передаёт управление m_impl.cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 149–151

```
150 Вызывает m_impl.cleanup()
```

<a id="sym-1804487"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStriding.h, строка 153 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST · строки 153–156

```
155 Возвращает m_impl.coeff(srcCoeff(index))
```

<a id="sym-1804488"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStriding.h, строка 159 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST с фрагментами · строки 159–206

```
161 Вызывает EIGEN_STATIC_ASSERT((PacketSize > 1), YOU_MADE_A_PROGRAMMING_MISTAKE)
162 Вызывает eigen_assert(index+PacketSize-1 < dimensions().TotalSize())
164 Объявляет — Index inputIndices[] = {0, 0};
165 Объявляет — Index indices[] = {index, index + PacketSize - 1};
166 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
167   Объявляет — EIGEN_UNROLL_LOOP for (int i = NumDims - 1;
168   Операция — i > 0
168   Фрагмент с неоднозначным синтаксисом — --i)
169   Объявляет — const Index idx0 = indices[0] / m_outputStrides[i];
170   Объявляет — const Index idx1 = indices[1] / m_outputStrides[i];
171   Обновляет inputIndices[0] операцией += с idx0 * m_inputStrides[i]
172   Обновляет inputIndices[1] операцией += с idx1 * m_inputStrides[i]
173   Обновляет indices[0] операцией -= с idx0 * m_outputStrides[i]
174   Обновляет indices[1] операцией -= с idx1 * m_outputStrides[i]
176   Обновляет inputIndices[0] операцией += с indices[0] * m_inputStrides[0]
177   Обновляет inputIndices[1] операцией += с indices[1] * m_inputStrides[0]
178 Иначе
179   Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
180   Операция — i < NumDims - 1
180   Фрагмент с неоднозначным синтаксисом — ++i)
181   Объявляет — const Index idx0 = indices[0] / m_outputStrides[i];
182   Объявляет — const Index idx1 = indices[1] / m_outputStrides[i];
183   Обновляет inputIndices[0] операцией += с idx0 * m_inputStrides[i]
184   Обновляет inputIndices[1] операцией += с idx1 * m_inputStrides[i]
185   Обновляет indices[0] операцией -= с idx0 * m_outputStrides[i]
186   Обновляет indices[1] операцией -= с idx1 * m_outputStrides[i]
188   Обновляет inputIndices[0] операцией += с indices[0] * m_inputStrides[NumDims-1]
189   Обновляет inputIndices[1] операцией += с indices[1] * m_inputStrides[NumDims-1]
191 Если (inputIndices[1] - inputIndices[0] == PacketSize - 1)
192   Объявляет — PacketReturnType rslt = m_impl.template packet<Unaligned>(inputIndices[0]);
193   Возвращает rslt
195 Иначе
196   Объявляет — EIGEN_ALIGN_MAX typename internal::remove_const<CoeffReturnType>::type values[PacketSize];
197   Записывает в values[0] значение m_impl.coeff(inputIndices[0])
198   Записывает в values[PacketSize-1] значение m_impl.coeff(inputIndices[1])
199   Объявляет — EIGEN_UNROLL_LOOP for (int i = 1;
200   Операция — i < PacketSize-1
200   Фрагмент с неоднозначным синтаксисом — ++i)
201   Записывает в values[i] значение coeff(index+i)
203   Объявляет — PacketReturnType rslt = internal::pload<PacketReturnType>(values);
204   Возвращает rslt
```

<a id="sym-1804489"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStriding.h, строка 208 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 208–220

```
209 Объявляет — double compute_cost = (NumDims - 1) * (TensorOpCost::AddCost<Index>() + TensorOpCost::MulCost<Index>() + TensorOpCost::DivCost<Index>()) + TensorOpCost::MulCost<Index>();
213 Если (vectorized)
214   Обновляет compute_cost операцией *= с 2
216 Объявляет — const int innerDim = (static_cast<int>(Layout) == static_cast<int>(ColMajor)) ? 0 : (NumDims - 1);
217 Возвращает m_impl.costPerCoeff(vectorized && m_inputStrides[innerDim] == 1) + // Computation is not vectorized per se, but it is done once per packet. TensorOpCost(0, 0, compute_cost, vectorized, PacketSize)
```

<a id="sym-1804490"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStriding.h, строка 222 · function

```
EIGEN_DEVICE_FUNC typename Storage::Type Eigen::TensorEvaluator::data() const
```

Границы Ctags · строки 222–222

```
222 Возвращает NULL
```

<a id="sym-1804491"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStriding.h, строка 226 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_impl.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 226–228

```
227 Вызывает m_impl.bind(cgh)
```

<a id="sym-1804492"></a>

## Eigen::TensorEvaluator::srcCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStriding.h, строка 231 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::srcCoeff(Index index) const
```

AST с фрагментами · строки 231–252

```
233 Объявляет — Index inputIndex = 0;
234 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
235   Объявляет — EIGEN_UNROLL_LOOP for (int i = NumDims - 1;
236   Операция — i > 0
236   Фрагмент с неоднозначным синтаксисом — --i)
237   Объявляет — const Index idx = index / m_outputStrides[i];
238   Обновляет inputIndex операцией += с idx * m_inputStrides[i]
239   Обновляет index операцией -= с idx * m_outputStrides[i]
241   Обновляет inputIndex операцией += с index * m_inputStrides[0]
242 Иначе
243   Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
244   Операция — i < NumDims - 1
244   Фрагмент с неоднозначным синтаксисом — ++i)
245   Объявляет — const Index idx = index / m_outputStrides[i];
246   Обновляет inputIndex операцией += с idx * m_inputStrides[i]
247   Обновляет index операцией -= с idx * m_outputStrides[i]
249   Обновляет inputIndex операцией += с index * m_inputStrides[NumDims-1]
251 Возвращает inputIndex
```

<a id="sym-1804493"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStriding.h, строка 280 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 280–281

```
281 Пустое тело функции.
```

<a id="sym-1804494"></a>

## Eigen::TensorEvaluator::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStriding.h, строка 289 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorEvaluator::coeffRef(Index index)
```

Границы Ctags · строки 289–292

```
291 Возвращает this->m_impl.coeffRef(this->srcCoeff(index))
```

<a id="sym-1804495"></a>

## Eigen::TensorEvaluator::writePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorStriding.h, строка 295 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::writePacket(Index index,const PacketReturnType & x)
```

AST с фрагментами · строки 295–340

```
297 Вызывает EIGEN_STATIC_ASSERT((PacketSize > 1), YOU_MADE_A_PROGRAMMING_MISTAKE)
298 Вызывает eigen_assert(index+PacketSize-1 < this->dimensions().TotalSize())
300 Объявляет — Index inputIndices[] = {0, 0};
301 Объявляет — Index indices[] = {index, index + PacketSize - 1};
302 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
303   Объявляет — EIGEN_UNROLL_LOOP for (int i = NumDims - 1;
304   Операция — i > 0
304   Фрагмент с неоднозначным синтаксисом — --i)
305   Объявляет — const Index idx0 = indices[0] / this->m_outputStrides[i];
306   Объявляет — const Index idx1 = indices[1] / this->m_outputStrides[i];
307   Обновляет inputIndices[0] операцией += с idx0 * this->m_inputStrides[i]
308   Обновляет inputIndices[1] операцией += с idx1 * this->m_inputStrides[i]
309   Обновляет indices[0] операцией -= с idx0 * this->m_outputStrides[i]
310   Обновляет indices[1] операцией -= с idx1 * this->m_outputStrides[i]
312   Обновляет inputIndices[0] операцией += с indices[0] * this->m_inputStrides[0]
313   Обновляет inputIndices[1] операцией += с indices[1] * this->m_inputStrides[0]
314 Иначе
315   Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
316   Операция — i < NumDims - 1
316   Фрагмент с неоднозначным синтаксисом — ++i)
317   Объявляет — const Index idx0 = indices[0] / this->m_outputStrides[i];
318   Объявляет — const Index idx1 = indices[1] / this->m_outputStrides[i];
319   Обновляет inputIndices[0] операцией += с idx0 * this->m_inputStrides[i]
320   Обновляет inputIndices[1] операцией += с idx1 * this->m_inputStrides[i]
321   Обновляет indices[0] операцией -= с idx0 * this->m_outputStrides[i]
322   Обновляет indices[1] операцией -= с idx1 * this->m_outputStrides[i]
324   Обновляет inputIndices[0] операцией += с indices[0] * this->m_inputStrides[NumDims-1]
325   Обновляет inputIndices[1] операцией += с indices[1] * this->m_inputStrides[NumDims-1]
327 Если (inputIndices[1] - inputIndices[0] == PacketSize - 1)
328   Вызывает this->m_impl.template writePacket<Unaligned>(inputIndices[0], x)
330 Иначе
331   Объявляет — EIGEN_ALIGN_MAX Scalar values[PacketSize];
332   Вызывает internal::pstore<Scalar, PacketReturnType>(values, x)
333   Записывает в this->m_impl.coeffRef(inputIndices[0]) значение values[0]
334   Записывает в this->m_impl.coeffRef(inputIndices[1]) значение values[PacketSize-1]
335   Объявляет — EIGEN_UNROLL_LOOP for (int i = 1;
336   Операция — i < PacketSize-1
336   Фрагмент с неоднозначным синтаксисом — ++i)
337   Записывает в this->coeffRef(index+i) значение values[i]
```

<a id="sym-1804496"></a>

## Eigen::TensorTraceOp::TensorTraceOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorTrace.h, строка 64 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorTraceOp::TensorTraceOp(const XprType & expr,const Dims & dims)
```

Границы Ctags · строки 64–66

```
65 Пустое тело функции.
```

<a id="sym-1804497"></a>

## Eigen::TensorTraceOp::dims

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorTrace.h, строка 69 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dims & Eigen::TensorTraceOp::dims() const
```

Границы Ctags · строки 69–69

```
69 Возвращает m_dims
```

<a id="sym-1804498"></a>

## Eigen::TensorTraceOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorTrace.h, строка 72 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorTraceOp::expression() const
```

Границы Ctags · строки 72–72

```
72 Возвращает m_xpr
```

<a id="sym-1804499"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorTrace.h, строка 111 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 111–208

```
115 Вызывает EIGEN_STATIC_ASSERT((NumOutputDims >= 0), YOU_MADE_A_PROGRAMMING_MISTAKE)
116 Вызывает EIGEN_STATIC_ASSERT((NumReducedDims >= 2) || ((NumReducedDims == 0) && (NumInputDims == 0)), YOU_MADE_A_PROGRAMMING_MISTAKE)
118 Цикл — for (int i = 0; i < NumInputDims; ++i)
119   Записывает в m_reduced[i] значение false
122 Объявляет — const Dims& op_dims = op.dims();
123 Цикл — for (int i = 0; i < NumReducedDims; ++i)
124   Вызывает eigen_assert(op_dims[i] >= 0)
125   Вызывает eigen_assert(op_dims[i] < NumInputDims)
126   Записывает в m_reduced[op_dims[i]] значение true
130 Объявляет — int num_distinct_reduce_dims = 0;
131 Цикл — for (int i = 0; i < NumInputDims; ++i)
132   Если (m_reduced[i])
133     Операция — ++num_distinct_reduce_dims
137 Вызывает eigen_assert(num_distinct_reduce_dims == NumReducedDims)
140 Объявляет — const typename TensorEvaluator<ArgType, Device>::Dimensions& input_dims = m_impl.dimensions();
142 Объявляет — int output_index = 0;
143 Объявляет — int reduced_index = 0;
144 Цикл — for (int i = 0; i < NumInputDims; ++i)
145   Если (m_reduced[i])
146     Записывает в m_reducedDims[reduced_index] значение input_dims[i]
147     Если (reduced_index > 0)
149       Вызывает eigen_assert(m_reducedDims[0] == m_reducedDims[reduced_index])
151     Операция — ++reduced_index
153   Иначе
154     Записывает в m_dimensions[output_index] значение input_dims[i]
155     Операция — ++output_index
159 Если (NumReducedDims != 0)
160   Записывает в m_traceDim значение m_reducedDims[0]
164 Если (NumOutputDims > 0)
165   Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
166     Записывает в m_outputStrides[0] значение 1
167     Цикл — for (int i = 1; i < NumOutputDims; ++i)
168       Записывает в m_outputStrides[i] значение m_outputStrides[i - 1] * m_dimensions[i - 1]
171   Иначе
172     Записывает в m_outputStrides.back() значение 1
173     Цикл — for (int i = NumOutputDims - 2; i >= 0; --i)
174       Записывает в m_outputStrides[i] значение m_outputStrides[i + 1] * m_dimensions[i + 1]
180 Если (NumInputDims > 0)
181   Объявляет — array<Index, NumInputDims> input_strides;
182   Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
183     Записывает в input_strides[0] значение 1
184     Цикл — for (int i = 1; i < NumInputDims; ++i)
185       Записывает в input_strides[i] значение input_strides[i - 1] * input_dims[i - 1]
188   Иначе
189     Записывает в input_strides.back() значение 1
190     Цикл — for (int i = NumInputDims - 2; i >= 0; --i)
191       Записывает в input_strides[i] значение input_strides[i + 1] * input_dims[i + 1]
195   Записывает в output_index значение 0
196   Записывает в reduced_index значение 0
197   Цикл — for (int i = 0; i < NumInputDims; ++i)
198     Если (m_reduced[i])
199       Записывает в m_reducedStrides[reduced_index] значение input_strides[i]
200       Операция — ++reduced_index
202     Иначе
203       Записывает в m_preservedStrides[output_index] значение input_strides[i]
204       Операция — ++output_index
```

<a id="sym-1804500"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorTrace.h, строка 210 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 210–212

```
211 Возвращает m_dimensions
```

<a id="sym-1804501"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorTrace.h, строка 214 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType)
```

AST · строки 214–217

```
215 Вызывает m_impl.evalSubExprsIfNeeded(NULL)
216 Возвращает true
```

<a id="sym-1804502"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorTrace.h, строка 219 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

Передаёт управление m_impl.cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 219–221

```
220 Вызывает m_impl.cleanup()
```

<a id="sym-1804503"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorTrace.h, строка 223 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST · строки 223–242

```
226 Объявляет — CoeffReturnType result = internal::cast<int, CoeffReturnType>(0);
227 Объявляет — Index index_stride = 0;
228 Цикл — for (int i = 0; i < NumReducedDims; ++i)
229   Обновляет index_stride операцией += с m_reducedStrides[i]
233 Объявляет — Index cur_index = 0;
234 Если (NumOutputDims != 0)
235   Записывает в cur_index значение firstInput(index)
236 Цикл — for (Index i = 0; i < m_traceDim; ++i)
237   Обновляет result операцией += с m_impl.coeff(cur_index)
238   Обновляет cur_index операцией += с index_stride
241 Возвращает result
```

<a id="sym-1804504"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorTrace.h, строка 245 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST с фрагментами · строки 245–256

```
247 Вызывает EIGEN_STATIC_ASSERT((PacketSize > 1), YOU_MADE_A_PROGRAMMING_MISTAKE)
248 Вызывает eigen_assert(index + PacketSize - 1 < dimensions().TotalSize())
250 Объявляет — EIGEN_ALIGN_MAX typename internal::remove_const<CoeffReturnType>::type values[PacketSize];
251 Цикл — for (int i = 0; i < PacketSize; ++i)
252   Записывает в values[i] значение coeff(index + i)
254 Объявляет — PacketReturnType result = internal::ploadt<PacketReturnType, LoadMode>(values);
255 Возвращает result
```

<a id="sym-1804505"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorTrace.h, строка 260 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_impl.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 260–262

```
261 Вызывает m_impl.bind(cgh)
```

<a id="sym-1804506"></a>

## Eigen::TensorEvaluator::firstInput

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorTrace.h, строка 267 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::firstInput(Index index) const
```

AST · строки 267–286

```
268 Объявляет — Index startInput = 0;
269 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
270   Цикл — for (int i = NumOutputDims - 1; i > 0; --i)
271     Объявляет — const Index idx = index / m_outputStrides[i];
272     Обновляет startInput операцией += с idx * m_preservedStrides[i]
273     Обновляет index операцией -= с idx * m_outputStrides[i]
275   Обновляет startInput операцией += с index * m_preservedStrides[0]
277 Иначе
278   Цикл — for (int i = 0; i < NumOutputDims - 1; ++i)
279     Объявляет — const Index idx = index / m_outputStrides[i];
280     Обновляет startInput операцией += с idx * m_preservedStrides[i]
281     Обновляет index операцией -= с idx * m_outputStrides[i]
283   Обновляет startInput операцией += с index * m_preservedStrides[NumOutputDims - 1]
285 Возвращает startInput
```

<a id="sym-1804507"></a>

## Eigen::internal::static_val::operator uint64_t

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorUInt128.h, строка 20 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Eigen::internal::static_val::operator uint64_t() const
```

Границы Ctags · строки 20–20

```
20 Возвращает n
```

<a id="sym-1804508"></a>

## Eigen::internal::static_val::static_val

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorUInt128.h, строка 22 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Eigen::internal::static_val::static_val()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1804509"></a>

## Eigen::internal::static_val::static_val

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorUInt128.h, строка 25 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Eigen::internal::static_val::static_val(const T & v)
```

AST · строки 25–28

```
26 Вызывает EIGEN_UNUSED_VARIABLE(v)
27 Вызывает eigen_assert(v == n)
```

<a id="sym-1804510"></a>

## Eigen::internal::TensorUInt128::TensorUInt128

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorUInt128.h, строка 40 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Eigen::internal::TensorUInt128::TensorUInt128(const TensorUInt128<OTHER_HIGH,OTHER_LOW> & other)
```

AST · строки 40–43

```
40 Инициализирует — : high(other.high), low(other.low)
41 Вызывает EIGEN_STATIC_ASSERT(sizeof(OTHER_HIGH) <= sizeof(HIGH), YOU_MADE_A_PROGRAMMING_MISTAKE)
42 Вызывает EIGEN_STATIC_ASSERT(sizeof(OTHER_LOW) <= sizeof(LOW), YOU_MADE_A_PROGRAMMING_MISTAKE)
```

<a id="sym-1804511"></a>

## Eigen::internal::TensorUInt128::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorUInt128.h, строка 47 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE TensorUInt128 & Eigen::internal::TensorUInt128::operator =(const TensorUInt128<OTHER_HIGH,OTHER_LOW> & other)
```

Границы Ctags · строки 47–53

```
48 Вызывает EIGEN_STATIC_ASSERT(sizeof(OTHER_HIGH) <= sizeof(HIGH), YOU_MADE_A_PROGRAMMING_MISTAKE)
49 Вызывает EIGEN_STATIC_ASSERT(sizeof(OTHER_LOW) <= sizeof(LOW), YOU_MADE_A_PROGRAMMING_MISTAKE)
50 Записывает в high значение other.high
51 Записывает в low значение other.low
52 Возвращает *this
```

<a id="sym-1804512"></a>

## Eigen::internal::TensorUInt128::TensorUInt128

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorUInt128.h, строка 57 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Eigen::internal::TensorUInt128::TensorUInt128(const T & x)
```

AST · строки 57–60

```
57 Инициализирует — : high(0), low(x)
58 Вызывает eigen_assert((static_cast<typename conditional<sizeof(T) == 8, uint64_t, uint32_t>::type>(x) <= NumTraits<uint64_t>::highest()))
59 Вызывает eigen_assert(x >= 0)
```

<a id="sym-1804513"></a>

## Eigen::internal::TensorUInt128::TensorUInt128

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorUInt128.h, строка 63 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Eigen::internal::TensorUInt128::TensorUInt128(HIGH y,LOW x)
```

AST · строки 63–63

```
63 Инициализирует — : high(y), low(x)
63 Пустое тело функции.
```

<a id="sym-1804514"></a>

## Eigen::internal::TensorUInt128::operator LOW

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorUInt128.h, строка 65 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Eigen::internal::TensorUInt128::operator LOW() const
```

Границы Ctags · строки 65–67

```
66 Возвращает low
```

<a id="sym-1804515"></a>

## Eigen::internal::TensorUInt128::lower

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorUInt128.h, строка 68 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE LOW Eigen::internal::TensorUInt128::lower() const
```

AST · строки 68–70

```
69 Возвращает low
```

<a id="sym-1804516"></a>

## Eigen::internal::TensorUInt128::upper

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorUInt128.h, строка 71 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE HIGH Eigen::internal::TensorUInt128::upper() const
```

AST · строки 71–73

```
72 Возвращает high
```

<a id="sym-1804517"></a>

## Eigen::internal::operator ==

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorUInt128.h, строка 79 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::operator ==(const TensorUInt128<HL,LL> & lhs,const TensorUInt128<HR,LR> & rhs)
```

AST · строки 79–82

```
81 Возвращает (lhs.high == rhs.high) & (lhs.low == rhs.low)
```

<a id="sym-1804518"></a>

## Eigen::internal::operator !=

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorUInt128.h, строка 86 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::operator !=(const TensorUInt128<HL,LL> & lhs,const TensorUInt128<HR,LR> & rhs)
```

AST · строки 86–89

```
88 Возвращает (lhs.high != rhs.high) | (lhs.low != rhs.low)
```

<a id="sym-1804519"></a>

## Eigen::internal::operator >=

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorUInt128.h, строка 93 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::operator >=(const TensorUInt128<HL,LL> & lhs,const TensorUInt128<HR,LR> & rhs)
```

AST · строки 93–99

```
95 Если (lhs.high != rhs.high)
96   Возвращает lhs.high > rhs.high
98 Возвращает lhs.low >= rhs.low
```

<a id="sym-1804520"></a>

## Eigen::internal::operator <

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorUInt128.h, строка 103 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::operator <(const TensorUInt128<HL,LL> & lhs,const TensorUInt128<HR,LR> & rhs)
```

AST · строки 103–109

```
105 Если (lhs.high != rhs.high)
106   Возвращает lhs.high < rhs.high
108 Возвращает lhs.low < rhs.low
```

<a id="sym-1804521"></a>

## Eigen::internal::operator +

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorUInt128.h, строка 113 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE TensorUInt128<uint64_t,uint64_t> Eigen::internal::operator +(const TensorUInt128<HL,LL> & lhs,const TensorUInt128<HR,LR> & rhs)
```

AST · строки 113–120

```
115 Объявляет — TensorUInt128<uint64_t, uint64_t> result(lhs.high + rhs.high, lhs.low + rhs.low);
116 Если (result.low < rhs.low)
117   Обновляет result.high операцией += с 1
119 Возвращает result
```

<a id="sym-1804522"></a>

## Eigen::internal::operator -

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorUInt128.h, строка 124 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE TensorUInt128<uint64_t,uint64_t> Eigen::internal::operator -(const TensorUInt128<HL,LL> & lhs,const TensorUInt128<HR,LR> & rhs)
```

AST · строки 124–131

```
126 Объявляет — TensorUInt128<uint64_t, uint64_t> result(lhs.high - rhs.high, lhs.low - rhs.low);
127 Если (result.low > lhs.low)
128   Обновляет result.high операцией -= с 1
130 Возвращает result
```

<a id="sym-1804523"></a>

## Eigen::internal::operator *

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorUInt128.h, строка 136 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorUInt128<uint64_t,uint64_t> Eigen::internal::operator *(const TensorUInt128<HL,LL> & lhs,const TensorUInt128<HR,LR> & rhs)
```

AST · строки 136–207

```
149 Объявляет — const uint64_t LOW = 0x00000000FFFFFFFFLL;
150 Объявляет — const uint64_t HIGH = 0xFFFFFFFF00000000LL;
152 Объявляет — uint64_t d = lhs.low & LOW;
153 Объявляет — uint64_t c = (lhs.low & HIGH) >> 32LL;
154 Объявляет — uint64_t b = lhs.high & LOW;
155 Объявляет — uint64_t a = (lhs.high & HIGH) >> 32LL;
157 Объявляет — uint64_t h = rhs.low & LOW;
158 Объявляет — uint64_t g = (rhs.low & HIGH) >> 32LL;
159 Объявляет — uint64_t f = rhs.high & LOW;
160 Объявляет — uint64_t e = (rhs.high & HIGH) >> 32LL;
163 Объявляет — uint64_t acc = d * h;
164 Объявляет — uint64_t low = acc & LOW;
166 Обновляет acc операцией >>= с 32LL
167 Объявляет — uint64_t carry = 0;
168 Объявляет — uint64_t acc2 = acc + c * h;
169 Если (acc2 < acc)
170   Операция — carry++
172 Записывает в acc значение acc2 + d * g
173 Если (acc < acc2)
174   Операция — carry++
176 Обновляет low операцией |= с (acc << 32LL)
180 Записывает в acc2 значение (acc >> 32LL) | (carry << 32LL)
181 Записывает в carry значение 0
183 Записывает в acc значение acc2 + b * h
184 Если (acc < acc2)
185   Операция — carry++
187 Записывает в acc2 значение acc + c * g
188 Если (acc2 < acc)
189   Операция — carry++
191 Записывает в acc значение acc2 + d * f
192 Если (acc < acc2)
193   Операция — carry++
195 Объявляет — uint64_t high = acc & LOW;
198 Записывает в acc2 значение (acc >> 32LL) | (carry << 32LL)
200 Записывает в acc значение acc2 + a * h
201 Записывает в acc2 значение acc + b * g
202 Записывает в acc значение acc2 + c * f
203 Записывает в acc2 значение acc + d * e
204 Обновляет high операцией |= с (acc2 << 32LL)
206 Возвращает TensorUInt128<uint64_t, uint64_t>(high, low)
```

<a id="sym-1804524"></a>

## Eigen::internal::operator /

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorUInt128.h, строка 211 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorUInt128<uint64_t,uint64_t> Eigen::internal::operator /(const TensorUInt128<HL,LL> & lhs,const TensorUInt128<HR,LR> & rhs)
```

AST · строки 211–242

```
213 Если (rhs == TensorUInt128<static_val<0>, static_val<1> >(1))
214   Возвращает TensorUInt128<uint64_t, uint64_t>(lhs.high, lhs.low)
215 Иначе
215   Если (lhs < rhs)
216     Возвращает TensorUInt128<uint64_t, uint64_t>(0)
217   Иначе
219     Объявляет — TensorUInt128<uint64_t, uint64_t> power2(1);
220     Объявляет — TensorUInt128<uint64_t, uint64_t> d(rhs);
221     Объявляет — TensorUInt128<uint64_t, uint64_t> tmp(lhs - d);
222     Цикл с условием — while (lhs >= d)
223       Записывает в tmp значение tmp - d
224       Записывает в d значение d + d
225       Записывает в power2 значение power2 + power2
228     Записывает в tmp значение TensorUInt128<uint64_t, uint64_t>(lhs.high, lhs.low)
229     Объявляет — TensorUInt128<uint64_t, uint64_t> result(0);
230     Цикл с условием — while (power2 != TensorUInt128<static_val<0>, static_val<0> >(0))
231       Если (tmp >= d)
232         Записывает в tmp значение tmp - d
233         Записывает в result значение result + power2
236       Записывает в power2 значение TensorUInt128<uint64_t, uint64_t>(power2.high >> 1, (power2.low >> 1) | (power2.high << 63))
237       Записывает в d значение TensorUInt128<uint64_t, uint64_t>(d.high >> 1, (d.low >> 1) | (d.high << 63))
240     Возвращает result
```

<a id="sym-1804525"></a>

## Eigen::TensorVolumePatchOp::TensorVolumePatchOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 66 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorVolumePatchOp::TensorVolumePatchOp(const XprType & expr,DenseIndex patch_planes,DenseIndex patch_rows,DenseIndex patch_cols,DenseIndex plane_strides,DenseIndex row_strides,DenseIndex col_strides,DenseIndex in_plane_strides,DenseIndex in_row_strides,DenseIndex in_col_strides,DenseIndex plane_inflate_strides,DenseIndex row_inflate_strides,DenseIndex col_inflate_strides,PaddingType padding_type,Scalar padding_value)
```

Границы Ctags · строки 66–76

```
76 Пустое тело функции.
```

<a id="sym-1804526"></a>

## Eigen::TensorVolumePatchOp::TensorVolumePatchOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 78 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorVolumePatchOp::TensorVolumePatchOp(const XprType & expr,DenseIndex patch_planes,DenseIndex patch_rows,DenseIndex patch_cols,DenseIndex plane_strides,DenseIndex row_strides,DenseIndex col_strides,DenseIndex in_plane_strides,DenseIndex in_row_strides,DenseIndex in_col_strides,DenseIndex plane_inflate_strides,DenseIndex row_inflate_strides,DenseIndex col_inflate_strides,DenseIndex padding_top_z,DenseIndex padding_bottom_z,DenseIndex padding_top,DenseIndex padding_bottom,DenseIndex padding_left,DenseIndex padding_right,Scalar padding_value)
```

Границы Ctags · строки 78–92

```
92 Пустое тело функции.
```

<a id="sym-1804527"></a>

## Eigen::TensorVolumePatchOp::patch_planes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 95 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorVolumePatchOp::patch_planes() const
```

AST · строки 95–95

```
95 Возвращает m_patch_planes
```

<a id="sym-1804528"></a>

## Eigen::TensorVolumePatchOp::patch_rows

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 97 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorVolumePatchOp::patch_rows() const
```

AST · строки 97–97

```
97 Возвращает m_patch_rows
```

<a id="sym-1804529"></a>

## Eigen::TensorVolumePatchOp::patch_cols

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 99 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorVolumePatchOp::patch_cols() const
```

AST · строки 99–99

```
99 Возвращает m_patch_cols
```

<a id="sym-1804530"></a>

## Eigen::TensorVolumePatchOp::plane_strides

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 101 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorVolumePatchOp::plane_strides() const
```

AST · строки 101–101

```
101 Возвращает m_plane_strides
```

<a id="sym-1804531"></a>

## Eigen::TensorVolumePatchOp::row_strides

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 103 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorVolumePatchOp::row_strides() const
```

AST · строки 103–103

```
103 Возвращает m_row_strides
```

<a id="sym-1804532"></a>

## Eigen::TensorVolumePatchOp::col_strides

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 105 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorVolumePatchOp::col_strides() const
```

AST · строки 105–105

```
105 Возвращает m_col_strides
```

<a id="sym-1804533"></a>

## Eigen::TensorVolumePatchOp::in_plane_strides

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 107 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorVolumePatchOp::in_plane_strides() const
```

AST · строки 107–107

```
107 Возвращает m_in_plane_strides
```

<a id="sym-1804534"></a>

## Eigen::TensorVolumePatchOp::in_row_strides

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 109 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorVolumePatchOp::in_row_strides() const
```

AST · строки 109–109

```
109 Возвращает m_in_row_strides
```

<a id="sym-1804535"></a>

## Eigen::TensorVolumePatchOp::in_col_strides

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 111 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorVolumePatchOp::in_col_strides() const
```

AST · строки 111–111

```
111 Возвращает m_in_col_strides
```

<a id="sym-1804536"></a>

## Eigen::TensorVolumePatchOp::plane_inflate_strides

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 113 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorVolumePatchOp::plane_inflate_strides() const
```

AST · строки 113–113

```
113 Возвращает m_plane_inflate_strides
```

<a id="sym-1804537"></a>

## Eigen::TensorVolumePatchOp::row_inflate_strides

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 115 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorVolumePatchOp::row_inflate_strides() const
```

AST · строки 115–115

```
115 Возвращает m_row_inflate_strides
```

<a id="sym-1804538"></a>

## Eigen::TensorVolumePatchOp::col_inflate_strides

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 117 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorVolumePatchOp::col_inflate_strides() const
```

AST · строки 117–117

```
117 Возвращает m_col_inflate_strides
```

<a id="sym-1804539"></a>

## Eigen::TensorVolumePatchOp::padding_explicit

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 119 · function

```
EIGEN_DEVICE_FUNC bool Eigen::TensorVolumePatchOp::padding_explicit() const
```

AST · строки 119–119

```
119 Возвращает m_padding_explicit
```

<a id="sym-1804540"></a>

## Eigen::TensorVolumePatchOp::padding_top_z

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 121 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorVolumePatchOp::padding_top_z() const
```

AST · строки 121–121

```
121 Возвращает m_padding_top_z
```

<a id="sym-1804541"></a>

## Eigen::TensorVolumePatchOp::padding_bottom_z

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 123 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorVolumePatchOp::padding_bottom_z() const
```

AST · строки 123–123

```
123 Возвращает m_padding_bottom_z
```

<a id="sym-1804542"></a>

## Eigen::TensorVolumePatchOp::padding_top

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 125 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorVolumePatchOp::padding_top() const
```

AST · строки 125–125

```
125 Возвращает m_padding_top
```

<a id="sym-1804543"></a>

## Eigen::TensorVolumePatchOp::padding_bottom

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 127 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorVolumePatchOp::padding_bottom() const
```

AST · строки 127–127

```
127 Возвращает m_padding_bottom
```

<a id="sym-1804544"></a>

## Eigen::TensorVolumePatchOp::padding_left

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 129 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorVolumePatchOp::padding_left() const
```

AST · строки 129–129

```
129 Возвращает m_padding_left
```

<a id="sym-1804545"></a>

## Eigen::TensorVolumePatchOp::padding_right

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 131 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorVolumePatchOp::padding_right() const
```

AST · строки 131–131

```
131 Возвращает m_padding_right
```

<a id="sym-1804546"></a>

## Eigen::TensorVolumePatchOp::padding_type

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 133 · function

```
EIGEN_DEVICE_FUNC PaddingType Eigen::TensorVolumePatchOp::padding_type() const
```

AST · строки 133–133

```
133 Возвращает m_padding_type
```

<a id="sym-1804547"></a>

## Eigen::TensorVolumePatchOp::padding_value

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 135 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::TensorVolumePatchOp::padding_value() const
```

AST · строки 135–135

```
135 Возвращает m_padding_value
```

<a id="sym-1804548"></a>

## Eigen::TensorVolumePatchOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 139 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorVolumePatchOp::expression() const
```

AST · строки 139–139

```
139 Возвращает m_xpr
```

<a id="sym-1804549"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 197 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 197–351

```
200 Вызывает EIGEN_STATIC_ASSERT((NumDims >= 5), YOU_MADE_A_PROGRAMMING_MISTAKE)
202 Записывает в m_paddingValue значение op.padding_value()
204 Объявляет — const typename TensorEvaluator<ArgType, Device>::Dimensions& input_dims = m_impl.dimensions();
207 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
208   Записывает в m_inputDepth значение input_dims[0]
209   Записывает в m_inputPlanes значение input_dims[1]
210   Записывает в m_inputRows значение input_dims[2]
211   Записывает в m_inputCols значение input_dims[3]
212 Иначе
213   Записывает в m_inputDepth значение input_dims[NumInputDims-1]
214   Записывает в m_inputPlanes значение input_dims[NumInputDims-2]
215   Записывает в m_inputRows значение input_dims[NumInputDims-3]
216   Записывает в m_inputCols значение input_dims[NumInputDims-4]
219 Записывает в m_plane_strides значение op.plane_strides()
220 Записывает в m_row_strides значение op.row_strides()
221 Записывает в m_col_strides значение op.col_strides()
224 Записывает в m_in_plane_strides значение op.in_plane_strides()
225 Записывает в m_in_row_strides значение op.in_row_strides()
226 Записывает в m_in_col_strides значение op.in_col_strides()
227 Записывает в m_plane_inflate_strides значение op.plane_inflate_strides()
228 Записывает в m_row_inflate_strides значение op.row_inflate_strides()
229 Записывает в m_col_inflate_strides значение op.col_inflate_strides()
232 Записывает в m_input_planes_eff значение (m_inputPlanes - 1) * m_plane_inflate_strides + 1
233 Записывает в m_input_rows_eff значение (m_inputRows - 1) * m_row_inflate_strides + 1
234 Записывает в m_input_cols_eff значение (m_inputCols - 1) * m_col_inflate_strides + 1
235 Записывает в m_patch_planes_eff значение op.patch_planes() + (op.patch_planes() - 1) * (m_in_plane_strides - 1)
236 Записывает в m_patch_rows_eff значение op.patch_rows() + (op.patch_rows() - 1) * (m_in_row_strides - 1)
237 Записывает в m_patch_cols_eff значение op.patch_cols() + (op.patch_cols() - 1) * (m_in_col_strides - 1)
239 Если (op.padding_explicit())
240   Записывает в m_outputPlanes значение numext::ceil((m_input_planes_eff + op.padding_top_z() + op.padding_bottom_z() - m_patch_planes_eff + 1.f) / static_cast<float>(m_plane_strides))
241   Записывает в m_outputRows значение numext::ceil((m_input_rows_eff + op.padding_top() + op.padding_bottom() - m_patch_rows_eff + 1.f) / static_cast<float>(m_row_strides))
242   Записывает в m_outputCols значение numext::ceil((m_input_cols_eff + op.padding_left() + op.padding_right() - m_patch_cols_eff + 1.f) / static_cast<float>(m_col_strides))
243   Записывает в m_planePaddingTop значение op.padding_top_z()
244   Записывает в m_rowPaddingTop значение op.padding_top()
245   Записывает в m_colPaddingLeft значение op.padding_left()
246 Иначе
248   Выбор ветви — switch (op.padding_type())
249     Ветка PADDING_VALID
250       Записывает в m_outputPlanes значение numext::ceil((m_input_planes_eff - m_patch_planes_eff + 1.f) / static_cast<float>(m_plane_strides))
251       Записывает в m_outputRows значение numext::ceil((m_input_rows_eff - m_patch_rows_eff + 1.f) / static_cast<float>(m_row_strides))
252       Записывает в m_outputCols значение numext::ceil((m_input_cols_eff - m_patch_cols_eff + 1.f) / static_cast<float>(m_col_strides))
253       Записывает в m_planePaddingTop значение 0
254       Записывает в m_rowPaddingTop значение 0
255       Записывает в m_colPaddingLeft значение 0
256       Выходит из ближайшего цикла или switch — break;
257     Ветка PADDING_SAME
258       Записывает в m_outputPlanes значение numext::ceil(m_input_planes_eff / static_cast<float>(m_plane_strides))
259       Записывает в m_outputRows значение numext::ceil(m_input_rows_eff / static_cast<float>(m_row_strides))
260       Записывает в m_outputCols значение numext::ceil(m_input_cols_eff / static_cast<float>(m_col_strides))
261       Объявляет — const Index dz = (m_outputPlanes - 1) * m_plane_strides + m_patch_planes_eff - m_input_planes_eff;
262       Объявляет — const Index dy = (m_outputRows - 1) * m_row_strides + m_patch_rows_eff - m_input_rows_eff;
263       Объявляет — const Index dx = (m_outputCols - 1) * m_col_strides + m_patch_cols_eff - m_input_cols_eff;
264       Записывает в m_planePaddingTop значение dz / 2
265       Записывает в m_rowPaddingTop значение dy / 2
266       Записывает в m_colPaddingLeft значение dx / 2
267       Выходит из ближайшего цикла или switch — break;
269     Ветка default
270       Вызывает eigen_assert(false && "unexpected padding")
273 Вызывает eigen_assert(m_outputRows > 0)
274 Вызывает eigen_assert(m_outputCols > 0)
275 Вызывает eigen_assert(m_outputPlanes > 0)
278 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
286   Записывает в m_dimensions[0] значение input_dims[0]
287   Записывает в m_dimensions[1] значение op.patch_planes()
288   Записывает в m_dimensions[2] значение op.patch_rows()
289   Записывает в m_dimensions[3] значение op.patch_cols()
290   Записывает в m_dimensions[4] значение m_outputPlanes * m_outputRows * m_outputCols
291   Цикл — for (int i = 5; i < NumDims; ++i)
292     Записывает в m_dimensions[i] значение input_dims[i-1]
294 Иначе
302   Записывает в m_dimensions[NumDims-1] значение input_dims[NumInputDims-1]
303   Записывает в m_dimensions[NumDims-2] значение op.patch_planes()
304   Записывает в m_dimensions[NumDims-3] значение op.patch_rows()
305   Записывает в m_dimensions[NumDims-4] значение op.patch_cols()
306   Записывает в m_dimensions[NumDims-5] значение m_outputPlanes * m_outputRows * m_outputCols
307   Цикл — for (int i = NumDims-6; i >= 0; --i)
308     Записывает в m_dimensions[i] значение input_dims[i]
313 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
314   Записывает в m_rowStride значение m_dimensions[1]
315   Записывает в m_colStride значение m_dimensions[2] * m_rowStride
316   Записывает в m_patchStride значение m_colStride * m_dimensions[3] * m_dimensions[0]
317   Записывает в m_otherStride значение m_patchStride * m_dimensions[4]
318 Иначе
319   Записывает в m_rowStride значение m_dimensions[NumDims-2]
320   Записывает в m_colStride значение m_dimensions[NumDims-3] * m_rowStride
321   Записывает в m_patchStride значение m_colStride * m_dimensions[NumDims-4] * m_dimensions[NumDims-1]
322   Записывает в m_otherStride значение m_patchStride * m_dimensions[NumDims-5]
326 Записывает в m_planeInputStride значение m_inputDepth
327 Записывает в m_rowInputStride значение m_inputDepth * m_inputPlanes
328 Записывает в m_colInputStride значение m_inputDepth * m_inputRows * m_inputPlanes
329 Записывает в m_otherInputStride значение m_inputDepth * m_inputRows * m_inputCols * m_inputPlanes
331 Записывает в m_outputPlanesRows значение m_outputPlanes * m_outputRows
334 Записывает в m_fastOtherStride значение internal::TensorIntDivisor<Index>(m_otherStride)
336 Записывает в m_fastPatchStride значение internal::TensorIntDivisor<Index>(m_patchStride)
337 Записывает в m_fastColStride значение internal::TensorIntDivisor<Index>(m_colStride)
338 Записывает в m_fastRowStride значение internal::TensorIntDivisor<Index>(m_rowStride)
339 Записывает в m_fastInputRowStride значение internal::TensorIntDivisor<Index>(m_row_inflate_strides)
340 Записывает в m_fastInputColStride значение internal::TensorIntDivisor<Index>(m_col_inflate_strides)
341 Записывает в m_fastInputPlaneStride значение internal::TensorIntDivisor<Index>(m_plane_inflate_strides)
342 Записывает в m_fastInputColsEff значение internal::TensorIntDivisor<Index>(m_input_cols_eff)
343 Записывает в m_fastOutputPlanes значение internal::TensorIntDivisor<Index>(m_outputPlanes)
344 Записывает в m_fastOutputPlanesRows значение internal::TensorIntDivisor<Index>(m_outputPlanesRows)
346 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
347   Записывает в m_fastOutputDepth значение internal::TensorIntDivisor<Index>(m_dimensions[0])
348 Иначе
349   Записывает в m_fastOutputDepth значение internal::TensorIntDivisor<Index>(m_dimensions[NumDims-1])
```

<a id="sym-1804550"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 353 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 353–353

```
353 Возвращает m_dimensions
```

<a id="sym-1804551"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 355 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType)
```

AST · строки 355–358

```
356 Вызывает m_impl.evalSubExprsIfNeeded(NULL)
357 Возвращает true
```

<a id="sym-1804552"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 360 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

Передаёт управление m_impl.cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 360–362

```
361 Вызывает m_impl.cleanup()
```

<a id="sym-1804553"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 364 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST · строки 364–417

```
367 Объявляет — const Index patchIndex = index / m_fastPatchStride;
371 Объявляет — const Index patchOffset = (index - patchIndex * m_patchStride) / m_fastOutputDepth;
374 Объявляет — const Index otherIndex = (NumDims == 5) ? 0 : index / m_fastOtherStride;
375 Объявляет — const Index patch3DIndex = (NumDims == 5) ? patchIndex : (index - otherIndex * m_otherStride) / m_fastPatchStride;
378 Объявляет — const Index colIndex = patch3DIndex / m_fastOutputPlanesRows;
379 Объявляет — const Index colOffset = patchOffset / m_fastColStride;
380 Объявляет — const Index inputCol = colIndex * m_col_strides + colOffset * m_in_col_strides - m_colPaddingLeft;
381 Объявляет — const Index origInputCol = (m_col_inflate_strides == 1) ? inputCol : ((inputCol >= 0) ? (inputCol / m_fastInputColStride) : 0);
382 Если (inputCol < 0 || inputCol >= m_input_cols_eff || ((m_col_inflate_strides != 1) && (inputCol != origInputCol * m_col_inflate_strides)))
384   Возвращает Scalar(m_paddingValue)
388 Объявляет — const Index rowIndex = (patch3DIndex - colIndex * m_outputPlanesRows) / m_fastOutputPlanes;
389 Объявляет — const Index rowOffset = (patchOffset - colOffset * m_colStride) / m_fastRowStride;
390 Объявляет — const Index inputRow = rowIndex * m_row_strides + rowOffset * m_in_row_strides - m_rowPaddingTop;
391 Объявляет — const Index origInputRow = (m_row_inflate_strides == 1) ? inputRow : ((inputRow >= 0) ? (inputRow / m_fastInputRowStride) : 0);
392 Если (inputRow < 0 || inputRow >= m_input_rows_eff || ((m_row_inflate_strides != 1) && (inputRow != origInputRow * m_row_inflate_strides)))
394   Возвращает Scalar(m_paddingValue)
398 Объявляет — const Index planeIndex = (patch3DIndex - m_outputPlanes * (colIndex * m_outputRows + rowIndex));
399 Объявляет — const Index planeOffset = patchOffset - colOffset * m_colStride - rowOffset * m_rowStride;
400 Объявляет — const Index inputPlane = planeIndex * m_plane_strides + planeOffset * m_in_plane_strides - m_planePaddingTop;
401 Объявляет — const Index origInputPlane = (m_plane_inflate_strides == 1) ? inputPlane : ((inputPlane >= 0) ? (inputPlane / m_fastInputPlaneStride) : 0);
402 Если (inputPlane < 0 || inputPlane >= m_input_planes_eff || ((m_plane_inflate_strides != 1) && (inputPlane != origInputPlane * m_plane_inflate_strides)))
404   Возвращает Scalar(m_paddingValue)
407 Объявляет — const int depth_index = static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 0 : NumDims - 1;
408 Объявляет — const Index depth = index - (index / m_fastOutputDepth) * m_dimensions[depth_index];
410 Объявляет — const Index inputIndex = depth + origInputRow * m_rowInputStride + origInputCol * m_colInputStride + origInputPlane * m_planeInputStride + otherIndex * m_otherInputStride;
416 Возвращает m_impl.coeff(inputIndex)
```

<a id="sym-1804554"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 420 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST с фрагментами · строки 420–506

```
422 Вызывает EIGEN_STATIC_ASSERT((PacketSize > 1), YOU_MADE_A_PROGRAMMING_MISTAKE)
423 Вызывает eigen_assert(index+PacketSize-1 < dimensions().TotalSize())
425 Если (m_in_row_strides != 1 || m_in_col_strides != 1 || m_row_inflate_strides != 1 || m_col_inflate_strides != 1 || m_in_plane_strides != 1 || m_plane_inflate_strides != 1)
427   Возвращает packetWithPossibleZero(index)
430 Объявляет — const Index indices[2] = {index, index + PacketSize - 1};
431 Объявляет — const Index patchIndex = indices[0] / m_fastPatchStride;
432 Если (patchIndex != indices[1] / m_fastPatchStride)
433   Возвращает packetWithPossibleZero(index)
435 Объявляет — const Index otherIndex = (NumDims == 5) ? 0 : indices[0] / m_fastOtherStride;
436 Вызывает eigen_assert(otherIndex == indices[1] / m_fastOtherStride)
439 Объявляет — const Index patchOffsets[2] = {(indices[0] - patchIndex * m_patchStride) / m_fastOutputDepth, (indices[1] - patchIndex * m_patchStride) / m_fastOutputDepth};
442 Объявляет — const Index patch3DIndex = (NumDims == 5) ? patchIndex : (indices[0] - otherIndex * m_otherStride) / m_fastPatchStride;
443 Вызывает eigen_assert(patch3DIndex == (indices[1] - otherIndex * m_otherStride) / m_fastPatchStride)
445 Объявляет — const Index colIndex = patch3DIndex / m_fastOutputPlanesRows;
446 Объявляет — const Index colOffsets[2] = { patchOffsets[0] / m_fastColStride, patchOffsets[1] / m_fastColStride};
451 Объявляет — const Index inputCols[2] = { colIndex * m_col_strides + colOffsets[0] - m_colPaddingLeft, colIndex * m_col_strides + colOffsets[1] - m_colPaddingLeft};
454 Если (inputCols[1] < 0 || inputCols[0] >= m_inputCols)
455   Возвращает internal::pset1<PacketReturnType>(Scalar(m_paddingValue))
458 Если (inputCols[0] != inputCols[1])
459   Возвращает packetWithPossibleZero(index)
462 Объявляет — const Index rowIndex = (patch3DIndex - colIndex * m_outputPlanesRows) / m_fastOutputPlanes;
463 Объявляет — const Index rowOffsets[2] = { (patchOffsets[0] - colOffsets[0] * m_colStride) / m_fastRowStride, (patchOffsets[1] - colOffsets[1] * m_colStride) / m_fastRowStride};
466 Вызывает eigen_assert(rowOffsets[0] <= rowOffsets[1])
468 Объявляет — const Index inputRows[2] = { rowIndex * m_row_strides + rowOffsets[0] - m_rowPaddingTop, rowIndex * m_row_strides + rowOffsets[1] - m_rowPaddingTop};
472 Если (inputRows[1] < 0 || inputRows[0] >= m_inputRows)
473   Возвращает internal::pset1<PacketReturnType>(Scalar(m_paddingValue))
476 Если (inputRows[0] != inputRows[1])
477   Возвращает packetWithPossibleZero(index)
480 Объявляет — const Index planeIndex = (patch3DIndex - m_outputPlanes * (colIndex * m_outputRows + rowIndex));
481 Объявляет — const Index planeOffsets[2] = { patchOffsets[0] - colOffsets[0] * m_colStride - rowOffsets[0] * m_rowStride, patchOffsets[1] - colOffsets[1] * m_colStride - rowOffsets[1] * m_rowStride};
484 Вызывает eigen_assert(planeOffsets[0] <= planeOffsets[1])
485 Объявляет — const Index inputPlanes[2] = { planeIndex * m_plane_strides + planeOffsets[0] - m_planePaddingTop, planeIndex * m_plane_strides + planeOffsets[1] - m_planePaddingTop};
489 Если (inputPlanes[1] < 0 || inputPlanes[0] >= m_inputPlanes)
490   Возвращает internal::pset1<PacketReturnType>(Scalar(m_paddingValue))
493 Если (inputPlanes[0] >= 0 && inputPlanes[1] < m_inputPlanes)
495   Объявляет — const int depth_index = static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 0 : NumDims - 1;
496   Объявляет — const Index depth = index - (index / m_fastOutputDepth) * m_dimensions[depth_index];
497   Объявляет — const Index inputIndex = depth + inputRows[0] * m_rowInputStride + inputCols[0] * m_colInputStride + m_planeInputStride * inputPlanes[0] + otherIndex * m_otherInputStride;
502   Возвращает m_impl.template packet<Unaligned>(inputIndex)
505 Возвращает packetWithPossibleZero(index)
```

<a id="sym-1804555"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 509 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 509–514

```
510 Объявляет — const double compute_cost = 10 * TensorOpCost::DivCost<Index>() + 21 * TensorOpCost::MulCost<Index>() + 8 * TensorOpCost::AddCost<Index>();
513 Возвращает TensorOpCost(0, 0, compute_cost, vectorized, PacketSize)
```

<a id="sym-1804556"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 516 · function

```
EIGEN_DEVICE_FUNC EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 516–516

```
516 Возвращает NULL
```

<a id="sym-1804557"></a>

## Eigen::TensorEvaluator::impl

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 518 · function

```
const TensorEvaluator<ArgType,Device> & Eigen::TensorEvaluator::impl() const
```

Границы Ctags · строки 518–518

```
518 Возвращает m_impl
```

<a id="sym-1804558"></a>

## Eigen::TensorEvaluator::planePaddingTop

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 521 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::planePaddingTop() const
```

AST · строки 521–521

```
521 Возвращает m_planePaddingTop
```

<a id="sym-1804559"></a>

## Eigen::TensorEvaluator::rowPaddingTop

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 522 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::rowPaddingTop() const
```

AST · строки 522–522

```
522 Возвращает m_rowPaddingTop
```

<a id="sym-1804560"></a>

## Eigen::TensorEvaluator::colPaddingLeft

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 523 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::colPaddingLeft() const
```

AST · строки 523–523

```
523 Возвращает m_colPaddingLeft
```

<a id="sym-1804561"></a>

## Eigen::TensorEvaluator::outputPlanes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 524 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::outputPlanes() const
```

AST · строки 524–524

```
524 Возвращает m_outputPlanes
```

<a id="sym-1804562"></a>

## Eigen::TensorEvaluator::outputRows

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 525 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::outputRows() const
```

AST · строки 525–525

```
525 Возвращает m_outputRows
```

<a id="sym-1804563"></a>

## Eigen::TensorEvaluator::outputCols

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 526 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::outputCols() const
```

AST · строки 526–526

```
526 Возвращает m_outputCols
```

<a id="sym-1804564"></a>

## Eigen::TensorEvaluator::userPlaneStride

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 527 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::userPlaneStride() const
```

AST · строки 527–527

```
527 Возвращает m_plane_strides
```

<a id="sym-1804565"></a>

## Eigen::TensorEvaluator::userRowStride

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 528 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::userRowStride() const
```

AST · строки 528–528

```
528 Возвращает m_row_strides
```

<a id="sym-1804566"></a>

## Eigen::TensorEvaluator::userColStride

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 529 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::userColStride() const
```

AST · строки 529–529

```
529 Возвращает m_col_strides
```

<a id="sym-1804567"></a>

## Eigen::TensorEvaluator::userInPlaneStride

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 530 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::userInPlaneStride() const
```

AST · строки 530–530

```
530 Возвращает m_in_plane_strides
```

<a id="sym-1804568"></a>

## Eigen::TensorEvaluator::userInRowStride

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 531 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::userInRowStride() const
```

AST · строки 531–531

```
531 Возвращает m_in_row_strides
```

<a id="sym-1804569"></a>

## Eigen::TensorEvaluator::userInColStride

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 532 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::userInColStride() const
```

AST · строки 532–532

```
532 Возвращает m_in_col_strides
```

<a id="sym-1804570"></a>

## Eigen::TensorEvaluator::planeInflateStride

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 533 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::planeInflateStride() const
```

AST · строки 533–533

```
533 Возвращает m_plane_inflate_strides
```

<a id="sym-1804571"></a>

## Eigen::TensorEvaluator::rowInflateStride

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 534 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::rowInflateStride() const
```

AST · строки 534–534

```
534 Возвращает m_row_inflate_strides
```

<a id="sym-1804572"></a>

## Eigen::TensorEvaluator::colInflateStride

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 535 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::colInflateStride() const
```

AST · строки 535–535

```
535 Возвращает m_col_inflate_strides
```

<a id="sym-1804573"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 539 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_impl.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 539–541

```
540 Вызывает m_impl.bind(cgh)
```

<a id="sym-1804574"></a>

## Eigen::TensorEvaluator::packetWithPossibleZero

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorVolumePatch.h, строка 544 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packetWithPossibleZero(Index index) const
```

AST с фрагментами · строки 544–553

```
546 Объявляет — EIGEN_ALIGN_MAX typename internal::remove_const<CoeffReturnType>::type values[PacketSize];
547 Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
548 Операция — i < PacketSize
548 Фрагмент с неоднозначным синтаксисом — ++i)
549 Записывает в values[i] значение coeff(index+i)
551 Объявляет — PacketReturnType rslt = internal::pload<PacketReturnType>(values);
552 Возвращает rslt
```

<a id="sym-1804575"></a>

## Eigen::DynamicSGroup::DynamicSGroup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 18 · function

```
Eigen::DynamicSGroup::DynamicSGroup()
```

AST · строки 18–18

```
18 Инициализирует — : m_numIndices(1), m_elements(), m_generators(), m_globalFlags(0)
18 Вызывает m_elements.push_back(ge(Generator(0, 0, 0)))
```

<a id="sym-1804576"></a>

## Eigen::DynamicSGroup::DynamicSGroup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 19 · function

```
Eigen::DynamicSGroup::DynamicSGroup(const DynamicSGroup & o)
```

AST · строки 19–19

```
19 Инициализирует — : m_numIndices(o.m_numIndices), m_elements(o.m_elements), m_generators(o.m_generators), m_globalFlags(o.m_globalFlags)
19 Пустое тело функции.
```

<a id="sym-1804577"></a>

## Eigen::DynamicSGroup::DynamicSGroup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 20 · function

```
Eigen::DynamicSGroup::DynamicSGroup(DynamicSGroup && o)
```

AST · строки 20–20

```
20 Инициализирует — : m_numIndices(o.m_numIndices), m_elements(), m_generators(o.m_generators), m_globalFlags(o.m_globalFlags)
20 Вызывает std::swap(m_elements, o.m_elements)
```

<a id="sym-1804578"></a>

## Eigen::DynamicSGroup::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 21 · function

```
DynamicSGroup & Eigen::DynamicSGroup::operator =(const DynamicSGroup & o)
```

Границы Ctags · строки 21–21

```
21 Записывает в m_numIndices значение o.m_numIndices
21 Записывает в m_elements значение o.m_elements
21 Записывает в m_generators значение o.m_generators
21 Записывает в m_globalFlags значение o.m_globalFlags
21 Возвращает *this
```

<a id="sym-1804579"></a>

## Eigen::DynamicSGroup::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 22 · function

```
DynamicSGroup & Eigen::DynamicSGroup::operator =(DynamicSGroup && o)
```

Границы Ctags · строки 22–22

```
22 Записывает в m_numIndices значение o.m_numIndices
22 Вызывает std::swap(m_elements, o.m_elements)
22 Записывает в m_generators значение o.m_generators
22 Записывает в m_globalFlags значение o.m_globalFlags
22 Возвращает *this
```

<a id="sym-1804580"></a>

## Eigen::DynamicSGroup::add

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 24 · prototype

```
void Eigen::DynamicSGroup::add(int one,int two,int flags=0)
```

[Разбор связанной реализации](symbols-1805.md#sym-1804611)

<a id="sym-1804581"></a>

## Eigen::DynamicSGroup::add

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 27 · function

```
void Eigen::DynamicSGroup::add(Gen_)
```

Передаёт управление add с аргументами Gen_::One, Gen_::Two, Gen_::Flags. Сам вызов записан как отдельная инструкция.

AST · строки 27–27

```
27 Вызывает add(Gen_::One, Gen_::Two, Gen_::Flags)
```

<a id="sym-1804582"></a>

## Eigen::DynamicSGroup::addSymmetry

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 28 · function

```
void Eigen::DynamicSGroup::addSymmetry(int one,int two)
```

Передаёт управление add с аргументами one, two, 0. Сам вызов записан как отдельная инструкция.

AST · строки 28–28

```
28 Вызывает add(one, two, 0)
```

<a id="sym-1804583"></a>

## Eigen::DynamicSGroup::addAntiSymmetry

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 29 · function

```
void Eigen::DynamicSGroup::addAntiSymmetry(int one,int two)
```

Передаёт управление add с аргументами one, two, NegationFlag. Сам вызов записан как отдельная инструкция.

AST · строки 29–29

```
29 Вызывает add(one, two, NegationFlag)
```

<a id="sym-1804584"></a>

## Eigen::DynamicSGroup::addHermiticity

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 30 · function

```
void Eigen::DynamicSGroup::addHermiticity(int one,int two)
```

Передаёт управление add с аргументами one, two, ConjugationFlag. Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает add(one, two, ConjugationFlag)
```

<a id="sym-1804585"></a>

## Eigen::DynamicSGroup::addAntiHermiticity

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 31 · function

```
void Eigen::DynamicSGroup::addAntiHermiticity(int one,int two)
```

Передаёт управление add с аргументами one, two, NegationFlag | ConjugationFlag. Сам вызов записан как отдельная инструкция.

AST · строки 31–31

```
31 Вызывает add(one, two, NegationFlag | ConjugationFlag)
```

<a id="sym-1804586"></a>

## Eigen::DynamicSGroup::apply

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 34 · function

```
RV Eigen::DynamicSGroup::apply(const std::array<Index,N> & idx,RV initial,Args &&...args) const
```

AST с фрагментами · строки 34–40

```
36 Вызывает eigen_assert(N >= m_numIndices && "Can only apply symmetry group to objects that have at least the required amount of indices.")
37 Цикл — for (std::size_t i = 0; i < size(); i++)
38   Записывает в initial значение Op::run(h_permute(i, idx, typename internal::gen_numeric_list<int, N>::type()), m_elements[i].flags, initial, std::forward<Args>(args)...)
39 Возвращает initial
```

<a id="sym-1804587"></a>

## Eigen::DynamicSGroup::apply

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 43 · function

```
RV Eigen::DynamicSGroup::apply(const std::vector<Index> & idx,RV initial,Args &&...args) const
```

AST · строки 43–49

```
45 Вызывает eigen_assert(idx.size() >= m_numIndices && "Can only apply symmetry group to objects that have at least the required amount of indices.")
46 Цикл — for (std::size_t i = 0; i < size(); i++)
47   Записывает в initial значение Op::run(h_permute(i, idx), m_elements[i].flags, initial, std::forward<Args>(args)...)
48 Возвращает initial
```

<a id="sym-1804588"></a>

## Eigen::DynamicSGroup::globalFlags

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 51 · function

```
int Eigen::DynamicSGroup::globalFlags() const
```

AST · строки 51–51

```
51 Возвращает m_globalFlags
```

<a id="sym-1804589"></a>

## Eigen::DynamicSGroup::size

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 52 · function

```
std::size_t Eigen::DynamicSGroup::size() const
```

Возвращает результат m_elements.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает m_elements.size()
```

<a id="sym-1804590"></a>

## Eigen::DynamicSGroup::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 55 · function

```
internal::tensor_symmetry_value_setter<Tensor_,DynamicSGroup> Eigen::DynamicSGroup::operator ()(Tensor_ & tensor,typename Tensor_::Index firstIndex,IndexTypes...otherIndices) const
```

AST · строки 55–59

```
57 Операция — static_assert(sizeof...(otherIndices) + 1 == Tensor_::NumIndices, "Number of indices used to access a tensor coefficient must be equal to the rank of the tensor.");
58 Возвращает operator()(tensor, std::array<typename Tensor_::Index, Tensor_::NumIndices>{{firstIndex, otherIndices...}})
```

<a id="sym-1804591"></a>

## Eigen::DynamicSGroup::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 62 · function

```
internal::tensor_symmetry_value_setter<Tensor_,DynamicSGroup> Eigen::DynamicSGroup::operator ()(Tensor_ & tensor,std::array<typename Tensor_::Index,Tensor_::NumIndices> const & indices) const
```

AST · строки 62–65

```
64 Возвращает internal::tensor_symmetry_value_setter<Tensor_, DynamicSGroup>(tensor, *this, indices)
```

<a id="sym-1804592"></a>

## Eigen::DynamicSGroup::GroupElement::isId

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 70 · function

```
bool Eigen::DynamicSGroup::GroupElement::isId() const
```

AST · строки 70–76

```
72 Цикл — for (std::size_t i = 0; i < representation.size(); i++)
73   Если (i != (size_t)representation[i])
74     Возвращает false
75 Возвращает true
```

<a id="sym-1804593"></a>

## Eigen::DynamicSGroup::Generator::Generator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 82 · function

```
Eigen::DynamicSGroup::Generator::Generator(int one_,int two_,int flags_)
```

AST · строки 82–82

```
82 Инициализирует — : one(one_), two(two_), flags(flags_)
82 Пустое тело функции.
```

<a id="sym-1804594"></a>

## Eigen::DynamicSGroup::h_permute

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 91 · function

```
std::array<Index,N> Eigen::DynamicSGroup::h_permute(std::size_t which,const std::array<Index,N> & idx,internal::numeric_list<int,n...>) const
```

AST · строки 91–94

```
93 Возвращает std::array<Index, N>{{ idx[n >= m_numIndices ? n : m_elements[which].representation[n]]... }}
```

<a id="sym-1804595"></a>

## Eigen::DynamicSGroup::h_permute

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 97 · function

```
std::vector<Index> Eigen::DynamicSGroup::h_permute(std::size_t which,std::vector<Index> idx) const
```

AST · строки 97–106

```
99 Объявляет — std::vector<Index> result;
100 Вызывает result.reserve(idx.size())
101 Перебор — for (auto k : m_elements[which].representation)
102   Вызывает result.push_back(idx[k])
103 Цикл — for (std::size_t i = m_numIndices; i < idx.size(); i++)
104   Вызывает result.push_back(idx[i])
105 Возвращает result
```

<a id="sym-1804596"></a>

## Eigen::DynamicSGroup::ge

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 108 · function

```
GroupElement Eigen::DynamicSGroup::ge(Generator const & g) const
```

AST · строки 108–122

```
110 Объявляет — GroupElement result;
111 Вызывает result.representation.reserve(m_numIndices)
112 Записывает в result.flags значение g.flags
113 Цикл — for (std::size_t k = 0; k < m_numIndices; k++)
114   Если (k == (std::size_t)g.one)
115     Вызывает result.representation.push_back(g.two)
116   Иначе
116     Если (k == (std::size_t)g.two)
117       Вызывает result.representation.push_back(g.one)
118     Иначе
119       Вызывает result.representation.push_back(int(k))
121 Возвращает result
```

<a id="sym-1804597"></a>

## Eigen::DynamicSGroup::mul

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 124 · prototype

```
GroupElement Eigen::DynamicSGroup::mul(GroupElement,GroupElement) const
```

[Разбор связанной реализации](symbols-1805.md#sym-1804610)

<a id="sym-1804598"></a>

## Eigen::DynamicSGroup::mul

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 125 · function

```
GroupElement Eigen::DynamicSGroup::mul(Generator g1,GroupElement g2) const
```

AST · строки 125–128

```
127 Возвращает mul(ge(g1), g2)
```

<a id="sym-1804599"></a>

## Eigen::DynamicSGroup::mul

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 130 · function

```
GroupElement Eigen::DynamicSGroup::mul(GroupElement g1,Generator g2) const
```

AST · строки 130–133

```
132 Возвращает mul(g1, ge(g2))
```

<a id="sym-1804600"></a>

## Eigen::DynamicSGroup::mul

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 135 · function

```
GroupElement Eigen::DynamicSGroup::mul(Generator g1,Generator g2) const
```

AST · строки 135–138

```
137 Возвращает mul(ge(g1), ge(g2))
```

<a id="sym-1804601"></a>

## Eigen::DynamicSGroup::findElement

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 140 · function

```
int Eigen::DynamicSGroup::findElement(GroupElement e) const
```

AST · строки 140–147

```
142 Перебор — for (auto ee : m_elements)
143   Если (ee.representation == e.representation)
144     Возвращает ee.flags ^ e.flags
146 Возвращает -1
```

<a id="sym-1804602"></a>

## Eigen::DynamicSGroup::updateGlobalFlags

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 149 · prototype

```
void Eigen::DynamicSGroup::updateGlobalFlags(int flagDiffOfSameGenerator)
```

[Разбор связанной реализации](symbols-1805.md#sym-1804612)

<a id="sym-1804603"></a>

## Eigen::DynamicSGroupFromTemplateArgs::DynamicSGroupFromTemplateArgs

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 157 · function

```
Eigen::DynamicSGroupFromTemplateArgs::DynamicSGroupFromTemplateArgs()
```

AST · строки 157–160

```
157 Инициализирует — : DynamicSGroup()
159 Вызывает add_all(internal::type_list<Gen...>())
```

<a id="sym-1804604"></a>

## Eigen::DynamicSGroupFromTemplateArgs::DynamicSGroupFromTemplateArgs

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 161 · function

```
Eigen::DynamicSGroupFromTemplateArgs::DynamicSGroupFromTemplateArgs(DynamicSGroupFromTemplateArgs const & other)
```

AST · строки 161–161

```
161 Инициализирует — : DynamicSGroup(other)
161 Пустое тело функции.
```

<a id="sym-1804605"></a>

## Eigen::DynamicSGroupFromTemplateArgs::DynamicSGroupFromTemplateArgs

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 162 · function

```
Eigen::DynamicSGroupFromTemplateArgs::DynamicSGroupFromTemplateArgs(DynamicSGroupFromTemplateArgs && other)
```

AST · строки 162–162

```
162 Инициализирует — : DynamicSGroup(other)
162 Пустое тело функции.
```

<a id="sym-1804606"></a>

## Eigen::DynamicSGroupFromTemplateArgs::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 163 · function

```
DynamicSGroupFromTemplateArgs<Gen...> & Eigen::DynamicSGroupFromTemplateArgs::operator =(const DynamicSGroupFromTemplateArgs<Gen...> & o)
```

Границы Ctags · строки 163–163

```
163 Вызывает DynamicSGroup::operator=(o)
163 Возвращает *this
```

<a id="sym-1804607"></a>

## Eigen::DynamicSGroupFromTemplateArgs::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 164 · function

```
DynamicSGroupFromTemplateArgs<Gen...> & Eigen::DynamicSGroupFromTemplateArgs::operator =(DynamicSGroupFromTemplateArgs<Gen...> && o)
```

Границы Ctags · строки 164–164

```
164 Вызывает DynamicSGroup::operator=(o)
164 Возвращает *this
```

<a id="sym-1804608"></a>

## Eigen::DynamicSGroupFromTemplateArgs::add_all

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 168 · function

```
void Eigen::DynamicSGroupFromTemplateArgs::add_all(internal::type_list<Gen1,GenNext...>)
```

AST · строки 168–172

```
170 Вызывает add(Gen1())
171 Вызывает add_all(internal::type_list<GenNext...>())
```

<a id="sym-1804609"></a>

## Eigen::DynamicSGroupFromTemplateArgs::add_all

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 174 · function

```
void Eigen::DynamicSGroupFromTemplateArgs::add_all(internal::type_list<>)
```

AST · строки 174–176

```
175 Пустое тело функции.
```

<a id="sym-1804610"></a>

## Eigen::DynamicSGroup::mul

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 179 · function

```
DynamicSGroup::GroupElement Eigen::DynamicSGroup::mul(GroupElement g1,GroupElement g2) const
```

AST · строки 179–193

```
181 Вызывает eigen_internal_assert(g1.representation.size() == m_numIndices)
182 Вызывает eigen_internal_assert(g2.representation.size() == m_numIndices)
184 Объявляет — GroupElement result;
185 Вызывает result.representation.reserve(m_numIndices)
186 Цикл — for (std::size_t i = 0; i < m_numIndices; i++)
187   Объявляет — int v = g2.representation[g1.representation[i]];
188   Вызывает eigen_assert(v >= 0)
189   Вызывает result.representation.push_back(v)
191 Записывает в result.flags значение g1.flags ^ g2.flags
192 Возвращает result
```

<a id="sym-1804611"></a>

## Eigen::DynamicSGroup::add

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 195 · function

```
void Eigen::DynamicSGroup::add(int one,int two,int flags)
```

AST · строки 195–258

```
197 Вызывает eigen_assert(one >= 0)
198 Вызывает eigen_assert(two >= 0)
199 Вызывает eigen_assert(one != two)
201 Если ((std::size_t)one >= m_numIndices || (std::size_t)two >= m_numIndices)
202   Объявляет — std::size_t newNumIndices = (one > two) ? one : two + 1;
203   Перебор — for (auto& gelem : m_elements)
204     Вызывает gelem.representation.reserve(newNumIndices)
205     Цикл — for (std::size_t i = m_numIndices; i < newNumIndices; i++)
206       Вызывает gelem.representation.push_back(i)
208   Записывает в m_numIndices значение newNumIndices
211 Объявляет — Generator g{one, two, flags};
212 Объявляет — GroupElement e = ge(g);
215 Если (m_elements.size() == 1)
216   Цикл с условием — while (!e.isId())
217     Вызывает m_elements.push_back(e)
218     Записывает в e значение mul(e, g)
221   Если (e.flags > 0)
222     Вызывает updateGlobalFlags(e.flags)
225   Если (m_elements.size() > 1)
226     Вызывает m_generators.push_back(g)
227   Завершает вызов без значения
230 Объявляет — int p = findElement(e);
231 Если (p >= 0)
232   Вызывает updateGlobalFlags(p)
233   Завершает вызов без значения
236 Объявляет — std::size_t coset_order = m_elements.size();
237 Вызывает m_elements.push_back(e)
238 Цикл — for (std::size_t i = 1; i < coset_order; i++)
239   Вызывает m_elements.push_back(mul(m_elements[i], e))
240 Вызывает m_generators.push_back(g)
242 Объявляет — std::size_t coset_rep = coset_order;
243 Тело цикла — do
244   Перебор — for (auto g : m_generators)
245     Записывает в e значение mul(m_elements[coset_rep], g)
246     Записывает в p значение findElement(e)
247     Если (p < 0)
249       Вызывает m_elements.push_back(e)
250       Цикл — for (std::size_t i = 1; i < coset_order; i++)
251         Вызывает m_elements.push_back(mul(m_elements[i], e))
252     Иначе
252       Если (p > 0)
253         Вызывает updateGlobalFlags(p)
256   Обновляет coset_rep операцией += с coset_order
243 Условие продолжения — (coset_rep < m_elements.size())
```

<a id="sym-1804612"></a>

## Eigen::DynamicSGroup::updateGlobalFlags

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/DynamicSymmetry.h, строка 260 · function

```
void Eigen::DynamicSGroup::updateGlobalFlags(int flagDiffOfSameGenerator)
```

AST · строки 260–285

```
262 Выбор ветви — switch (flagDiffOfSameGenerator)
263   Ветка 0
264   Ветка default
266     Выходит из ближайшего цикла или switch — break;
267   Ветка NegationFlag
269     Обновляет m_globalFlags операцией |= с GlobalZeroFlag
270     Выходит из ближайшего цикла или switch — break;
271   Ветка ConjugationFlag
273     Обновляет m_globalFlags операцией |= с GlobalRealFlag
274     Выходит из ближайшего цикла или switch — break;
275   Ветка (NegationFlag | ConjugationFlag)
277     Обновляет m_globalFlags операцией |= с GlobalImagFlag
278     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1804613"></a>

## Eigen::internal::tensor_static_symgroup_permutate::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/StaticSymmetry.h, строка 25 · function

```
std::array<T,N> Eigen::internal::tensor_static_symgroup_permutate::run(const std::array<T,N> & indices)
```

AST · строки 25–28

```
27 Возвращает {{indices[nn]...}}
```

<a id="sym-1804614"></a>

## Eigen::internal::tensor_static_symgroup_multiply_helper::helper

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/StaticSymmetry.h, строка 60 · function

```
numeric_list<int,get<iia,iib>::value...> Eigen::internal::tensor_static_symgroup_multiply_helper::helper(numeric_list<int,iia...>)
```

AST · строки 60–62

```
61 Возвращает numeric_list<int, get<iia, iib>::value...>()
```

<a id="sym-1804615"></a>

## Eigen::internal::tensor_static_symgroup_index_permute

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/StaticSymmetry.h, строка 122 · function

```
std::array<Index,N> Eigen::internal::tensor_static_symgroup_index_permute(std::array<Index,N> idx,internal::numeric_list<int,ii...>,internal::numeric_list<int,jj...>)
```

AST · строки 122–125

```
124 Возвращает {{ idx[ii]..., idx[jj]... }}
```

<a id="sym-1804616"></a>

## Eigen::internal::tensor_static_symgroup_index_permute

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/StaticSymmetry.h, строка 128 · function

```
std::vector<Index> Eigen::internal::tensor_static_symgroup_index_permute(std::vector<Index> idx,internal::numeric_list<int,ii...>)
```

AST · строки 128–135

```
130 Объявляет — std::vector<Index> result{{ idx[ii]... }};
131 Объявляет — std::size_t target_size = idx.size();
132 Цикл — for (std::size_t i = result.size(); i < target_size; i++)
133   Вызывает result.push_back(idx[i])
134 Возвращает result
```

<a id="sym-1804617"></a>

## Eigen::internal::tensor_static_symgroup_do_apply::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/StaticSymmetry.h, строка 143 · function

```
RV Eigen::internal::tensor_static_symgroup_do_apply::run(const std::array<Index,NumIndices> & idx,RV initial,Args &&...args)
```

AST с фрагментами · строки 143–149

```
145 Операция — static_assert(NumIndices >= SGNumIndices, "Can only apply symmetry group to objects that have at least the required amount of indices.");
146 Операция — typedef typename internal::gen_numeric_list<int, NumIndices - SGNumIndices, SGNumIndices>::type remaining_indices;
147 Записывает в initial значение Op::run(tensor_static_symgroup_index_permute(idx, typename first::indices(), remaining_indices()), first::flags, initial, std::forward<Args>(args)...)
148 Возвращает tensor_static_symgroup_do_apply<internal::type_list<next...>>::template run<Op, RV, SGNumIndices>(idx, initial, args...)
```

<a id="sym-1804618"></a>

## Eigen::internal::tensor_static_symgroup_do_apply::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/StaticSymmetry.h, строка 152 · function

```
RV Eigen::internal::tensor_static_symgroup_do_apply::run(const std::vector<Index> & idx,RV initial,Args &&...args)
```

AST с фрагментами · строки 152–157

```
154 Вызывает eigen_assert(idx.size() >= SGNumIndices && "Can only apply symmetry group to objects that have at least the required amount of indices.")
155 Записывает в initial значение Op::run(tensor_static_symgroup_index_permute(idx, typename first::indices()), first::flags, initial, std::forward<Args>(args)...)
156 Возвращает tensor_static_symgroup_do_apply<internal::type_list<next...>>::template run<Op, RV, SGNumIndices>(idx, initial, args...)
```

<a id="sym-1804619"></a>

## Eigen::internal::tensor_static_symgroup_do_apply::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/StaticSymmetry.h, строка 164 · function

```
RV Eigen::internal::tensor_static_symgroup_do_apply::run(const std::array<Index,NumIndices> &,RV initial,Args &&...)
```

AST · строки 164–168

```
167 Возвращает initial
```

<a id="sym-1804620"></a>

## Eigen::internal::tensor_static_symgroup_do_apply::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/StaticSymmetry.h, строка 171 · function

```
RV Eigen::internal::tensor_static_symgroup_do_apply::run(const std::vector<Index> &,RV initial,Args &&...)
```

AST · строки 171–175

```
174 Возвращает initial
```

<a id="sym-1804621"></a>

## Eigen::StaticSGroup::StaticSGroup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/StaticSymmetry.h, строка 192 · function

```
Eigen::StaticSGroup::StaticSGroup()
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-1804622"></a>

## Eigen::StaticSGroup::StaticSGroup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/StaticSymmetry.h, строка 193 · function

```
Eigen::StaticSGroup::StaticSGroup(const StaticSGroup<Gen...> &)
```

AST · строки 193–193

```
193 Пустое тело функции.
```

<a id="sym-1804623"></a>

## Eigen::StaticSGroup::StaticSGroup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/StaticSymmetry.h, строка 194 · function

```
Eigen::StaticSGroup::StaticSGroup(StaticSGroup<Gen...> &&)
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-1804624"></a>

## Eigen::StaticSGroup::apply

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/StaticSymmetry.h, строка 197 · function

```
RV Eigen::StaticSGroup::apply(const std::array<Index,N> & idx,RV initial,Args &&...args)
```

AST · строки 197–200

```
199 Возвращает internal::tensor_static_symgroup_do_apply<ge>::template run<Op, RV, NumIndices>(idx, initial, args...)
```

<a id="sym-1804625"></a>

## Eigen::StaticSGroup::apply

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/StaticSymmetry.h, строка 203 · function

```
RV Eigen::StaticSGroup::apply(const std::vector<Index> & idx,RV initial,Args &&...args)
```

AST · строки 203–207

```
205 Вызывает eigen_assert(idx.size() == NumIndices)
206 Возвращает internal::tensor_static_symgroup_do_apply<ge>::template run<Op, RV, NumIndices>(idx, initial, args...)
```

<a id="sym-1804626"></a>

## Eigen::StaticSGroup::size

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/StaticSymmetry.h, строка 211 · function

```
std::size_t Eigen::StaticSGroup::size()
```

AST · строки 211–213

```
212 Возвращает ge::count
```

<a id="sym-1804627"></a>

## Eigen::StaticSGroup::globalFlags

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/StaticSymmetry.h, строка 214 · function

```
int Eigen::StaticSGroup::globalFlags()
```

AST · строки 214–214

```
214 Возвращает group_elements::global_flags
```

<a id="sym-1804628"></a>

## Eigen::StaticSGroup::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/StaticSymmetry.h, строка 217 · function

```
internal::tensor_symmetry_value_setter<Tensor_,StaticSGroup<Gen...>> Eigen::StaticSGroup::operator ()(Tensor_ & tensor,typename Tensor_::Index firstIndex,IndexTypes...otherIndices) const
```

AST · строки 217–221

```
219 Операция — static_assert(sizeof...(otherIndices) + 1 == Tensor_::NumIndices, "Number of indices used to access a tensor coefficient must be equal to the rank of the tensor.");
220 Возвращает operator()(tensor, std::array<typename Tensor_::Index, Tensor_::NumIndices>{{firstIndex, otherIndices...}})
```

<a id="sym-1804629"></a>

## Eigen::StaticSGroup::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/StaticSymmetry.h, строка 224 · function

```
internal::tensor_symmetry_value_setter<Tensor_,StaticSGroup<Gen...>> Eigen::StaticSGroup::operator ()(Tensor_ & tensor,std::array<typename Tensor_::Index,Tensor_::NumIndices> const & indices) const
```

AST · строки 224–227

```
226 Возвращает internal::tensor_symmetry_value_setter<Tensor_, StaticSGroup<Gen...>>(tensor, *this, indices)
```

<a id="sym-1804630"></a>

## Eigen::SGroup::SGroup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/Symmetry.h, строка 143 · function

```
Eigen::SGroup::SGroup()
```

AST · строки 143–143

```
143 Инициализирует — : Base()
143 Пустое тело функции.
```

<a id="sym-1804631"></a>

## Eigen::SGroup::SGroup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/Symmetry.h, строка 144 · function

```
Eigen::SGroup::SGroup(const SGroup<Gen...> & other)
```

AST · строки 144–144

```
144 Инициализирует — : Base(other)
144 Пустое тело функции.
```

<a id="sym-1804632"></a>

## Eigen::SGroup::SGroup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/Symmetry.h, строка 145 · function

```
Eigen::SGroup::SGroup(SGroup<Gen...> && other)
```

AST · строки 145–145

```
145 Инициализирует — : Base(other)
145 Пустое тело функции.
```

<a id="sym-1804633"></a>

## Eigen::SGroup::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/Symmetry.h, строка 146 · function

```
SGroup<Gen...> & Eigen::SGroup::operator =(const SGroup<Gen...> & other)
```

Границы Ctags · строки 146–146

```
146 Вызывает Base::operator=(other)
146 Возвращает *this
```

<a id="sym-1804634"></a>

## Eigen::SGroup::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/Symmetry.h, строка 147 · function

```
SGroup<Gen...> & Eigen::SGroup::operator =(SGroup<Gen...> && other)
```

Границы Ctags · строки 147–147

```
147 Вызывает Base::operator=(other)
147 Возвращает *this
```

<a id="sym-1804635"></a>

## Eigen::internal::tensor_symmetry_assign_value::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/Symmetry.h, строка 264 · function

```
int Eigen::internal::tensor_symmetry_assign_value::run(const std::array<Index,NumIndices> & transformed_indices,int transformation_flags,int dummy,Tensor_ & tensor,const Scalar & value_)
```

AST · строки 264–273

```
266 Объявляет — Scalar value(value_);
267 Если (transformation_flags & ConjugationFlag)
268   Записывает в value значение numext::conj(value)
269 Если (transformation_flags & NegationFlag)
270   Записывает в value значение -value
271 Записывает в tensor.coeffRef(transformed_indices) значение value
272 Возвращает dummy
```

<a id="sym-1804636"></a>

## Eigen::internal::tensor_symmetry_calculate_flags::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/Symmetry.h, строка 282 · function

```
int Eigen::internal::tensor_symmetry_calculate_flags::run(const std::array<Index,NumIndices> & transformed_indices,int transform_flags,int current_flags,const std::array<Index,NumIndices> & orig_indices)
```

AST · строки 282–293

```
284 Если (transformed_indices == orig_indices)
285   Если (transform_flags & (ConjugationFlag | NegationFlag))
286     Возвращает current_flags | GlobalImagFlag
287   Иначе
287     Если (transform_flags & ConjugationFlag)
288       Возвращает current_flags | GlobalRealFlag
289     Иначе
289       Если (transform_flags & NegationFlag)
290         Возвращает current_flags | GlobalZeroFlag
292 Возвращает current_flags
```

<a id="sym-1804637"></a>

## Eigen::internal::tensor_symmetry_value_setter::tensor_symmetry_value_setter

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/Symmetry.h, строка 304 · function

```
Eigen::internal::tensor_symmetry_value_setter::tensor_symmetry_value_setter(Tensor_ & tensor,Symmetry_ const & symmetry,std::array<Index,NumIndices> const & indices)
```

AST · строки 304–305

```
305 Инициализирует — : m_tensor(tensor), m_symmetry(symmetry), m_indices(indices)
305 Пустое тело функции.
```

<a id="sym-1804638"></a>

## Eigen::internal::tensor_symmetry_value_setter::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/Symmetry.h, строка 307 · function

```
tensor_symmetry_value_setter<Tensor_,Symmetry_,Flags> & Eigen::internal::tensor_symmetry_value_setter::operator =(Scalar const & value)
```

Границы Ctags · строки 307–311

```
309 Вызывает doAssign(value)
310 Возвращает *this
```

<a id="sym-1804639"></a>

## Eigen::internal::tensor_symmetry_value_setter::doAssign

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/TensorSymmetry/Symmetry.h, строка 317 · function

```
void Eigen::internal::tensor_symmetry_value_setter::doAssign(Scalar const & value)
```

AST · строки 317–327

```
319 Ветка препроцессора — #ifdef EIGEN_TENSOR_SYMMETRY_CHECK_VALUES
320   Объявляет — int value_flags = m_symmetry.template apply<internal::tensor_symmetry_calculate_flags<Tensor_>, int>(m_indices, m_symmetry.globalFlags(), m_indices);
321   Если (value_flags & GlobalRealFlag)
322     Вызывает eigen_assert(numext::imag(value) == 0)
323   Если (value_flags & GlobalImagFlag)
324     Вызывает eigen_assert(numext::real(value) == 0)
326 Вызывает m_symmetry.template apply<internal::tensor_symmetry_assign_value<Tensor_>, int>(m_indices, 0, m_tensor, value)
```

<a id="sym-1804640"></a>

## Eigen::Barrier::Barrier

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/Barrier.h, строка 20 · function

```
Eigen::Barrier::Barrier(unsigned int count)
```

AST · строки 20–22

```
20 Инициализирует — : state_(count << 1), notified_(false)
21 Вызывает eigen_plain_assert(((count << 1) >> 1) == count)
```

<a id="sym-1804641"></a>

## Eigen::Barrier::~Barrier

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/Barrier.h, строка 23 · function

```
Eigen::Barrier::~Barrier()
```

AST · строки 23–23

```
23 Вызывает eigen_plain_assert((state_ >> 1) == 0)
```

<a id="sym-1804642"></a>

## Eigen::Barrier::Notify

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/Barrier.h, строка 25 · function

```
void Eigen::Barrier::Notify()
```

AST · строки 25–38

```
26 Объявляет — unsigned int v = state_.fetch_sub(2, std::memory_order_acq_rel) - 2;
27 Если (v != 1)
31   Вызывает eigen_plain_assert(((v + 2) & ~1) != 0)
32   Завершает вызов без значения
34 Объявляет — std::unique_lock<std::mutex> l(mu_);
35 Вызывает eigen_plain_assert(!notified_)
36 Записывает в notified_ значение true
37 Вызывает cv_.notify_all()
```

<a id="sym-1804643"></a>

## Eigen::Barrier::Wait

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/Barrier.h, строка 40 · function

```
void Eigen::Barrier::Wait()
```

AST · строки 40–47

```
41 Объявляет — unsigned int v = state_.fetch_or(1, std::memory_order_acq_rel);
42 Если ((v >> 1) == 0)
42   Завершает вызов без значения
43 Объявляет — std::unique_lock<std::mutex> l(mu_);
44 Цикл с условием — while (!notified_)
45   Вызывает cv_.wait(l)
```

<a id="sym-1804644"></a>

## Eigen::Notification::Notification

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/Barrier.h, строка 62 · function

```
Eigen::Notification::Notification()
```

AST · строки 62–62

```
62 Инициализирует — : Barrier(1)
62 Пустое тело функции.
```

<a id="sym-1804645"></a>

## Eigen::EventCount::EventCount

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/EventCount.h, строка 53 · function

```
Eigen::EventCount::EventCount(MaxSizeVector<Waiter> & waiters)
```

AST · строки 53–56

```
54 Инициализирует — : state_(kStackMask), waiters_(waiters)
55 Вызывает eigen_plain_assert(waiters.size() < (1 << kWaiterBits) - 1)
```

<a id="sym-1804646"></a>

## Eigen::EventCount::~EventCount

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/EventCount.h, строка 58 · function

```
Eigen::EventCount::~EventCount()
```

AST · строки 58–61

```
60 Вызывает eigen_plain_assert(state_.load() == kStackMask)
```

<a id="sym-1804647"></a>

## Eigen::EventCount::Prewait

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/EventCount.h, строка 66 · function

```
void Eigen::EventCount::Prewait()
```

AST · строки 66–76

```
67 Объявляет — uint64_t state = state_.load(std::memory_order_relaxed);
68 Цикл — for (;;)
69   Вызывает CheckState(state)
70   Объявляет — uint64_t newstate = state + kWaiterInc;
71   Вызывает CheckState(newstate)
72   Если (state_.compare_exchange_weak(state, newstate, std::memory_order_seq_cst))
74     Завершает вызов без значения
```

<a id="sym-1804648"></a>

## Eigen::EventCount::CommitWait

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/EventCount.h, строка 79 · function

```
void Eigen::EventCount::CommitWait(Waiter * w)
```

AST · строки 79–106

```
80 Вызывает eigen_plain_assert((w->epoch & ~kEpochMask) == 0)
81 Записывает в w->state значение Waiter::kNotSignaled
82 Объявляет — const uint64_t me = (w - &waiters_[0]) | w->epoch;
83 Объявляет — uint64_t state = state_.load(std::memory_order_seq_cst);
84 Цикл — for (;;)
85   Вызывает CheckState(state, true)
86   Объявляет — uint64_t newstate;
87   Если ((state & kSignalMask) != 0)
89     Записывает в newstate значение state - kWaiterInc - kSignalInc
90   Иначе
92     Записывает в newstate значение ((state & kWaiterMask) - kWaiterInc) | me
93     Вызывает w->next.store(state & (kStackMask | kEpochMask), std::memory_order_relaxed)
96   Вызывает CheckState(newstate)
97   Если (state_.compare_exchange_weak(state, newstate, std::memory_order_acq_rel))
99     Если ((state & kSignalMask) == 0)
100       Обновляет w->epoch операцией += с kEpochInc
101       Вызывает Park(w)
103     Завершает вызов без значения
```

<a id="sym-1804649"></a>

## Eigen::EventCount::CancelWait

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/EventCount.h, строка 109 · function

```
void Eigen::EventCount::CancelWait()
```

AST · строки 109–126

```
110 Объявляет — uint64_t state = state_.load(std::memory_order_relaxed);
111 Цикл — for (;;)
112   Вызывает CheckState(state, true)
113   Объявляет — uint64_t newstate = state - kWaiterInc;
118   Если (((state & kWaiterMask) >> kWaiterShift) == ((state & kSignalMask) >> kSignalShift))
120     Обновляет newstate операцией -= с kSignalInc
121   Вызывает CheckState(newstate)
122   Если (state_.compare_exchange_weak(state, newstate, std::memory_order_acq_rel))
124     Завершает вызов без значения
```

<a id="sym-1804650"></a>

## Eigen::EventCount::Notify

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/EventCount.h, строка 130 · function

```
void Eigen::EventCount::Notify(bool notifyAll)
```

AST · строки 130–165

```
131 Вызывает std::atomic_thread_fence(std::memory_order_seq_cst)
132 Объявляет — uint64_t state = state_.load(std::memory_order_acquire);
133 Цикл — for (;;)
134   Вызывает CheckState(state)
135   Объявляет — const uint64_t waiters = (state & kWaiterMask) >> kWaiterShift;
136   Объявляет — const uint64_t signals = (state & kSignalMask) >> kSignalShift;
138   Если ((state & kStackMask) == kStackMask && waiters == signals)
138     Завершает вызов без значения
139   Объявляет — uint64_t newstate;
140   Если (notifyAll)
142     Записывает в newstate значение (state & kWaiterMask) | (waiters << kSignalShift) | kStackMask
144   Иначе
144     Если (signals < waiters)
146       Записывает в newstate значение state + kSignalInc
147     Иначе
149       Объявляет — Waiter* w = &waiters_[state & kStackMask];
150       Объявляет — uint64_t next = w->next.load(std::memory_order_relaxed);
151       Записывает в newstate значение (state & (kWaiterMask | kSignalMask)) | next
153   Вызывает CheckState(newstate)
154   Если (state_.compare_exchange_weak(state, newstate, std::memory_order_acq_rel))
156     Если (!notifyAll && (signals < waiters))
157       Завершает вызов без значения
158     Если ((state & kStackMask) == kStackMask)
158       Завершает вызов без значения
159     Объявляет — Waiter* w = &waiters_[state & kStackMask];
160     Если (!notifyAll)
160       Вызывает w->next.store(kStackMask, std::memory_order_relaxed)
161     Вызывает Unpark(w)
162     Завершает вызов без значения
```

<a id="sym-1804651"></a>

## Eigen::EventCount::CheckState

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/EventCount.h, строка 209 · function

```
void Eigen::EventCount::CheckState(uint64_t state,bool waiter=false)
```

AST · строки 209–218

```
210 Операция — static_assert(kEpochBits >= 20, "not enough bits to prevent ABA problem");
211 Объявляет — const uint64_t waiters = (state & kWaiterMask) >> kWaiterShift;
212 Объявляет — const uint64_t signals = (state & kSignalMask) >> kSignalShift;
213 Вызывает eigen_plain_assert(waiters >= signals)
214 Вызывает eigen_plain_assert(waiters < (1 << kWaiterBits) - 1)
215 Вызывает eigen_plain_assert(!waiter || waiters > 0)
216 Операция — (void)waiters
217 Операция — (void)signals
```

<a id="sym-1804652"></a>

## Eigen::EventCount::Park

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/EventCount.h, строка 220 · function

```
void Eigen::EventCount::Park(Waiter * w)
```

AST · строки 220–226

```
221 Объявляет — std::unique_lock<std::mutex> lock(w->mu);
222 Цикл с условием — while (w->state != Waiter::kSignaled)
223   Записывает в w->state значение Waiter::kWaiting
224   Вызывает w->cv.wait(lock)
```

<a id="sym-1804653"></a>

## Eigen::EventCount::Unpark

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/EventCount.h, строка 228 · function

```
void Eigen::EventCount::Unpark(Waiter * w)
```

AST · строки 228–241

```
229 Цикл — for (Waiter* next; w; w = next)
230   Объявляет — uint64_t wnext = w->next.load(std::memory_order_relaxed) & kStackMask;
231   Записывает в next значение wnext == kStackMask ? nullptr : &waiters_[wnext]
232   Объявляет — unsigned state;
234   Объявляет — std::unique_lock<std::mutex> lock(w->mu);
235   Записывает в state значение w->state
236   Записывает в w->state значение Waiter::kSignaled
239   Если (state == Waiter::kWaiting)
239     Вызывает w->cv.notify_one()
```

<a id="sym-1804654"></a>

## Eigen::EventCount::EventCount

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/EventCount.h, строка 243 · prototype

```
Eigen::EventCount::EventCount(const EventCount &)
```

Явное объявление · строки 243–243

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1804655"></a>

## Eigen::EventCount::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/EventCount.h, строка 244 · prototype

```
void Eigen::EventCount::operator =(const EventCount &)
```

Явное объявление · строки 244–244

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1804656"></a>

## Eigen::ThreadPoolTempl::ThreadPoolTempl

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 21 · function

```
Eigen::ThreadPoolTempl::ThreadPoolTempl(int num_threads,Environment env=Environment ())
```

AST · строки 21–22

```
22 Инициализирует — : ThreadPoolTempl(num_threads, true, env)
22 Пустое тело функции.
```

<a id="sym-1804657"></a>

## Eigen::ThreadPoolTempl::ThreadPoolTempl

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 24 · function

```
Eigen::ThreadPoolTempl::ThreadPoolTempl(int num_threads,bool allow_spinning,Environment env=Environment ())
```

AST · строки 24–65

```
26 Инициализирует — : env_(env), num_threads_(num_threads), allow_spinning_(allow_spinning), thread_data_(num_threads), all_coprimes_(num_threads), waiters_(num_threads), global_steal_partition_(EncodePartition(0, num_threads_)), blocked_(0), spinning_(0), done_(false), cancelled_(false), ec_(waiters_)
38 Вызывает waiters_.resize(num_threads_)
46 Вызывает eigen_plain_assert(num_threads_ < kMaxThreads)
47 Цикл — for (int i = 1; i <= num_threads_; ++i)
48   Вызывает all_coprimes_.emplace_back(i)
49   Вызывает ComputeCoprimes(i, &all_coprimes_.back())
51 Ветка препроцессора — #ifndef EIGEN_THREAD_LOCAL
52   Вызывает init_barrier_.reset(new Barrier(num_threads_))
54 Вызывает thread_data_.resize(num_threads_)
55 Цикл — for (int i = 0; i < num_threads_; i++)
56   Вызывает SetStealPartition(i, EncodePartition(0, num_threads_))
57   Вызывает thread_data_[i].thread.reset( env_.CreateThread([this, i]() { WorkerLoop(i); }))
60 Ветка препроцессора — #ifndef EIGEN_THREAD_LOCAL
63   Вызывает init_barrier_->Wait()
```

<a id="sym-1804658"></a>

## Eigen::ThreadPoolTempl::ThreadPoolTempl::__anone71e46bd0102

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 58 · function

```
Eigen::ThreadPoolTempl::ThreadPoolTempl::__anone71e46bd0102()
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — [this, i]
58 Вызывает WorkerLoop(i)
```

<a id="sym-1804659"></a>

## Eigen::ThreadPoolTempl::~ThreadPoolTempl

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 67 · function

```
Eigen::ThreadPoolTempl::~ThreadPoolTempl()
```

AST · строки 67–86

```
68 Записывает в done_ значение true
73 Если (!cancelled_)
74   Вызывает ec_.Notify(true)
75 Иначе
78   Цикл — for (size_t i = 0; i < thread_data_.size(); i++)
79     Вызывает thread_data_[i].queue.Flush()
84 Цикл — for (size_t i = 0; i < thread_data_.size(); ++i)
85   Вызывает thread_data_[i].thread.reset()
```

<a id="sym-1804660"></a>

## Eigen::ThreadPoolTempl::SetStealPartitions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 88 · function

```
void Eigen::ThreadPoolTempl::SetStealPartitions(const std::vector<std::pair<unsigned,unsigned>> & partitions)
```

AST · строки 88–99

```
89 Вызывает eigen_plain_assert(partitions.size() == static_cast<std::size_t>(num_threads_))
92 Цикл — for (int i = 0; i < num_threads_; i++)
93   Объявляет — const auto& pair = partitions[i];
94   Объявляет — unsigned start = pair.first, end = pair.second;
95   Вызывает AssertBounds(start, end)
96   Объявляет — unsigned val = EncodePartition(start, end);
97   Вызывает SetStealPartition(i, val)
```

<a id="sym-1804661"></a>

## Eigen::ThreadPoolTempl::Schedule

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 101 · function

```
void Eigen::ThreadPoolTempl::Schedule(std::function<void ()> fn)
```

AST · строки 101–103

```
102 Вызывает ScheduleWithHint(std::move(fn), 0, num_threads_)
```

<a id="sym-1804662"></a>

## Eigen::ThreadPoolTempl::ScheduleWithHint

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 105 · function

```
void Eigen::ThreadPoolTempl::ScheduleWithHint(std::function<void ()> fn,int start,int limit)
```

AST · строки 105–136

```
107 Объявляет — Task t = env_.CreateTask(std::move(fn));
108 Объявляет — PerThread* pt = GetPerThread();
109 Если (pt->pool == this)
111   Объявляет — Queue& q = thread_data_[pt->thread_id].queue;
112   Записывает в t значение q.PushFront(std::move(t))
113 Иначе
116   Вызывает eigen_plain_assert(start < limit)
117   Вызывает eigen_plain_assert(limit <= num_threads_)
118   Объявляет — int num_queues = limit - start;
119   Объявляет — int rnd = Rand(&pt->rand) % num_queues;
120   Вызывает eigen_plain_assert(start + rnd < limit)
121   Объявляет — Queue& q = thread_data_[start + rnd].queue;
122   Записывает в t значение q.PushBack(std::move(t))
131 Если (!t.f)
132   Вызывает ec_.Notify(false)
133 Иначе
134   Вызывает env_.ExecuteTask(t)
```

<a id="sym-1804663"></a>

## Eigen::ThreadPoolTempl::Cancel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 138 · function

```
void Eigen::ThreadPoolTempl::Cancel()
```

Границы Ctags · строки 138–151

```
139 Записывает в cancelled_ значение true
140 Записывает в done_ значение true
143 Ветка препроцессора — #ifdef EIGEN_THREAD_ENV_SUPPORTS_CANCELLATION
144   Цикл — for (size_t i = 0; i < thread_data_.size(); i++)
145     Вызывает thread_data_[i].thread->OnCancel()
150 Вызывает ec_.Notify(true)
```

<a id="sym-1804664"></a>

## Eigen::ThreadPoolTempl::NumThreads

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 153 · function

```
int Eigen::ThreadPoolTempl::NumThreads() const
```

AST · строки 153–153

```
153 Возвращает num_threads_
```

<a id="sym-1804665"></a>

## Eigen::ThreadPoolTempl::CurrentThreadId

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 155 · function

```
int Eigen::ThreadPoolTempl::CurrentThreadId() const
```

AST · строки 155–162

```
156 Объявляет — const PerThread* pt = const_cast<ThreadPoolTempl*>(this)->GetPerThread();
157 Если (pt->pool == this)
158   Возвращает pt->thread_id
159 Иначе
160   Возвращает -1
```

<a id="sym-1804666"></a>

## Eigen::ThreadPoolTempl::EncodePartition

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 175 · function

```
unsigned Eigen::ThreadPoolTempl::EncodePartition(unsigned start,unsigned limit)
```

AST · строки 175–177

```
176 Возвращает (start << kMaxPartitionBits) | limit
```

<a id="sym-1804667"></a>

## Eigen::ThreadPoolTempl::DecodePartition

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 179 · function

```
void Eigen::ThreadPoolTempl::DecodePartition(unsigned val,unsigned * start,unsigned * limit)
```

AST · строки 179–183

```
180 Записывает в *limit значение val & (kMaxThreads - 1)
181 Обновляет val операцией >>= с kMaxPartitionBits
182 Записывает в *start значение val
```

<a id="sym-1804668"></a>

## Eigen::ThreadPoolTempl::AssertBounds

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 185 · function

```
void Eigen::ThreadPoolTempl::AssertBounds(int start,int end)
```

AST · строки 185–189

```
186 Вызывает eigen_plain_assert(start >= 0)
187 Вызывает eigen_plain_assert(start < end)
188 Вызывает eigen_plain_assert(end <= num_threads_)
```

<a id="sym-1804669"></a>

## Eigen::ThreadPoolTempl::SetStealPartition

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 191 · function

```
void Eigen::ThreadPoolTempl::SetStealPartition(size_t i,unsigned val)
```

AST · строки 191–193

```
192 Вызывает thread_data_[i].steal_partition.store(val, std::memory_order_relaxed)
```

<a id="sym-1804670"></a>

## Eigen::ThreadPoolTempl::GetStealPartition

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 195 · function

```
unsigned Eigen::ThreadPoolTempl::GetStealPartition(int i)
```

AST · строки 195–197

```
196 Возвращает thread_data_[i].steal_partition.load(std::memory_order_relaxed)
```

<a id="sym-1804671"></a>

## Eigen::ThreadPoolTempl::ComputeCoprimes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 199 · function

```
void Eigen::ThreadPoolTempl::ComputeCoprimes(int N,MaxSizeVector<unsigned> * coprimes)
```

AST · строки 199–213

```
200 Цикл — for (int i = 1; i <= N; i++)
201   Объявляет — unsigned a = i;
202   Объявляет — unsigned b = N;
204   Цикл с условием — while (b != 0)
205     Объявляет — unsigned tmp = a;
206     Записывает в a значение b
207     Записывает в b значение tmp % b
209   Если (a == 1)
210     Вызывает coprimes->push_back(i)
```

<a id="sym-1804672"></a>

## Eigen::ThreadPoolTempl::PerThread::PerThread

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 218 · function

```
Eigen::ThreadPoolTempl::PerThread::PerThread()
```

AST · строки 218–218

```
218 Инициализирует — : pool(NULL), rand(0), thread_id(-1)
218 Пустое тело функции.
```

<a id="sym-1804673"></a>

## Eigen::ThreadPoolTempl::ThreadData::ThreadData

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 229 · function

```
Eigen::ThreadPoolTempl::ThreadData::ThreadData()
```

AST · строки 229–229

```
229 Инициализирует — : thread(), steal_partition(0), queue()
229 Пустое тело функции.
```

<a id="sym-1804674"></a>

## Eigen::ThreadPoolTempl::WorkerLoop

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 254 · function

```
void Eigen::ThreadPoolTempl::WorkerLoop(int thread_id)
```

AST · строки 254–332

```
255 Ветка препроцессора — #ifndef EIGEN_THREAD_LOCAL
256   Объявляет — std::unique_ptr<PerThread> new_pt(new PerThread());
257   Вызывает per_thread_map_mutex_.lock()
258   Объявляет — bool insertOK = per_thread_map_.emplace(GlobalThreadIdHash(), std::move(new_pt)).second;
259   Вызывает eigen_plain_assert(insertOK)
260   Вызывает EIGEN_UNUSED_VARIABLE(insertOK)
261   Вызывает per_thread_map_mutex_.unlock()
262   Вызывает init_barrier_->Notify()
263   Вызывает init_barrier_->Wait()
265 Объявляет — PerThread* pt = GetPerThread();
266 Записывает в pt->pool значение this
267 Записывает в pt->rand значение GlobalThreadIdHash()
268 Записывает в pt->thread_id значение thread_id
269 Объявляет — Queue& q = thread_data_[thread_id].queue;
270 Объявляет — EventCount::Waiter* waiter = &waiters_[thread_id];
275 Объявляет — const int spin_count = allow_spinning_ && num_threads_ > 0 ? 5000 / num_threads_ : 0;
277 Если (num_threads_ == 1)
284   Цикл с условием — while (!cancelled_)
285     Объявляет — Task t = q.PopFront();
286     Цикл — for (int i = 0; i < spin_count && !t.f; i++)
287       Если (!cancelled_.load(std::memory_order_relaxed))
288         Записывает в t значение q.PopFront()
291     Если (!t.f)
292       Если (!WaitForWork(waiter, &t))
293         Завершает вызов без значения
296     Если (t.f)
297       Вызывает env_.ExecuteTask(t)
300 Иначе
301   Цикл с условием — while (!cancelled_)
302     Объявляет — Task t = q.PopFront();
303     Если (!t.f)
304       Записывает в t значение LocalSteal()
305       Если (!t.f)
306         Записывает в t значение GlobalSteal()
307         Если (!t.f)
309           Если (allow_spinning_ && !spinning_ && !spinning_.exchange(true))
310             Цикл — for (int i = 0; i < spin_count && !t.f; i++)
311               Если (!cancelled_.load(std::memory_order_relaxed))
312                 Записывает в t значение GlobalSteal()
313               Иначе
314                 Завершает вызов без значения
317             Записывает в spinning_ значение false
319           Если (!t.f)
320             Если (!WaitForWork(waiter, &t))
321               Завершает вызов без значения
327     Если (t.f)
328       Вызывает env_.ExecuteTask(t)
```

<a id="sym-1804675"></a>

## Eigen::ThreadPoolTempl::Steal

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 336 · function

```
Task Eigen::ThreadPoolTempl::Steal(unsigned start,unsigned limit)
```

AST · строки 336–359

```
337 Объявляет — PerThread* pt = GetPerThread();
338 Объявляет — const size_t size = limit - start;
339 Объявляет — unsigned r = Rand(&pt->rand);
342 Вызывает eigen_plain_assert(all_coprimes_[size - 1].size() < (1<<30))
343 Объявляет — unsigned victim = ((uint64_t)r * (uint64_t)size) >> 32;
344 Объявляет — unsigned index = ((uint64_t) all_coprimes_[size - 1].size() * (uint64_t)r) >> 32;
345 Объявляет — unsigned inc = all_coprimes_[size - 1][index];
347 Цикл — for (unsigned i = 0; i < size; i++)
348   Вызывает eigen_plain_assert(start + victim < limit)
349   Объявляет — Task t = thread_data_[start + victim].queue.PopBack();
350   Если (t.f)
351     Возвращает t
353   Обновляет victim операцией += с inc
354   Если (victim >= size)
355     Обновляет victim операцией -= с size
358 Возвращает Task()
```

<a id="sym-1804676"></a>

## Eigen::ThreadPoolTempl::LocalSteal

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 362 · function

```
Task Eigen::ThreadPoolTempl::LocalSteal()
```

AST · строки 362–373

```
363 Объявляет — PerThread* pt = GetPerThread();
364 Объявляет — unsigned partition = GetStealPartition(pt->thread_id);
367 Если (global_steal_partition_ == partition)
367   Возвращает Task()
368 Объявляет — unsigned start, limit;
369 Вызывает DecodePartition(partition, &start, &limit)
370 Вызывает AssertBounds(start, limit)
372 Возвращает Steal(start, limit)
```

<a id="sym-1804677"></a>

## Eigen::ThreadPoolTempl::GlobalSteal

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 376 · function

```
Task Eigen::ThreadPoolTempl::GlobalSteal()
```

Возвращает результат Steal с аргументами 0, num_threads_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–378

```
377 Возвращает Steal(0, num_threads_)
```

<a id="sym-1804678"></a>

## Eigen::ThreadPoolTempl::WaitForWork

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 384 · function

```
bool Eigen::ThreadPoolTempl::WaitForWork(EventCount::Waiter * waiter,Task * t)
```

AST · строки 384–429

```
385 Вызывает eigen_plain_assert(!t->f)
388 Вызывает ec_.Prewait()
390 Объявляет — int victim = NonEmptyQueueIndex();
391 Если (victim != -1)
392   Вызывает ec_.CancelWait()
393   Если (cancelled_)
394     Возвращает false
395   Иначе
396     Записывает в *t значение thread_data_[victim].queue.PopBack()
397     Возвращает true
403 Операция — blocked_++
405 Если (done_ && blocked_ == static_cast<unsigned>(num_threads_))
406   Вызывает ec_.CancelWait()
412   Если (NonEmptyQueueIndex() != -1)
419     Операция — blocked_--
420     Возвращает true
423   Вызывает ec_.Notify(true)
424   Возвращает false
426 Вызывает ec_.CommitWait(waiter)
427 Операция — blocked_--
428 Возвращает true
```

<a id="sym-1804679"></a>

## Eigen::ThreadPoolTempl::NonEmptyQueueIndex

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 431 · function

```
int Eigen::ThreadPoolTempl::NonEmptyQueueIndex()
```

AST · строки 431–450

```
432 Объявляет — PerThread* pt = GetPerThread();
436 Объявляет — const size_t size = thread_data_.size();
437 Объявляет — unsigned r = Rand(&pt->rand);
438 Объявляет — unsigned inc = all_coprimes_[size - 1][r % all_coprimes_[size - 1].size()];
439 Объявляет — unsigned victim = r % size;
440 Цикл — for (unsigned i = 0; i < size; i++)
441   Если (!thread_data_[victim].queue.Empty())
442     Возвращает victim
444   Обновляет victim операцией += с inc
445   Если (victim >= size)
446     Обновляет victim операцией -= с size
449 Возвращает -1
```

<a id="sym-1804680"></a>

## Eigen::ThreadPoolTempl::GlobalThreadIdHash

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 452 · function

```
EIGEN_STRONG_INLINE uint64_t Eigen::ThreadPoolTempl::GlobalThreadIdHash()
```

AST · строки 452–454

```
453 Возвращает std::hash<std::thread::id>()(std::this_thread::get_id())
```

<a id="sym-1804681"></a>

## Eigen::ThreadPoolTempl::GetPerThread

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 456 · function

```
EIGEN_STRONG_INLINE PerThread * Eigen::ThreadPoolTempl::GetPerThread()
```

AST с фрагментами · строки 456–470

```
457 Ветка препроцессора — #ifndef EIGEN_THREAD_LOCAL
458   Объявляет — static PerThread dummy;
459   Объявляет — auto it = per_thread_map_.find(GlobalThreadIdHash());
460   Если (it == per_thread_map_.end())
461     Возвращает &dummy
462   Иначе
463     Возвращает it->second.get()
465   Ветка препроцессора — #else
466     Объявляет — EIGEN_THREAD_LOCAL PerThread per_thread_;
467     Объявляет — PerThread* pt = &per_thread_;
468     Возвращает pt
```

<a id="sym-1804682"></a>

## Eigen::ThreadPoolTempl::Rand

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/NonBlockingThreadPool.h, строка 472 · function

```
EIGEN_STRONG_INLINE unsigned Eigen::ThreadPoolTempl::Rand(uint64_t * state)
```

AST · строки 472–479

```
473 Объявляет — uint64_t current = *state;
475 Записывает в *state значение current * 6364136223846793005ULL + 0xda3e39cb94b95bdbULL
477 Возвращает static_cast<unsigned>((current ^ (current >> 22)) >> (22 + (current >> 61)))
```

<a id="sym-1804683"></a>

## Eigen::RunQueue::RunQueue

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/RunQueue.h, строка 40 · function

```
Eigen::RunQueue::RunQueue()
```

AST · строки 40–47

```
40 Инициализирует — : front_(0), back_(0)
42 Вызывает eigen_plain_assert((kSize & (kSize - 1)) == 0)
43 Вызывает eigen_plain_assert(kSize > 2)
44 Вызывает eigen_plain_assert(kSize <= (64 << 10))
45 Цикл — for (unsigned i = 0; i < kSize; i++)
46   Вызывает array_[i].state.store(kEmpty, std::memory_order_relaxed)
```

<a id="sym-1804684"></a>

## Eigen::RunQueue::~RunQueue

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/RunQueue.h, строка 49 · function

```
Eigen::RunQueue::~RunQueue()
```

AST · строки 49–49

```
49 Вызывает eigen_plain_assert(Size() == 0)
```

<a id="sym-1804685"></a>

## Eigen::RunQueue::PushFront

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/RunQueue.h, строка 53 · function

```
Work Eigen::RunQueue::PushFront(Work w)
```

AST · строки 53–64

```
54 Объявляет — unsigned front = front_.load(std::memory_order_relaxed);
55 Объявляет — Elem* e = &array_[front & kMask];
56 Объявляет — uint8_t s = e->state.load(std::memory_order_relaxed);
57 Если (s != kEmpty || !e->state.compare_exchange_strong(s, kBusy, std::memory_order_acquire))
59   Возвращает w
60 Вызывает front_.store(front + 1 + (kSize << 1), std::memory_order_relaxed)
61 Записывает в e->w значение std::move(w)
62 Вызывает e->state.store(kReady, std::memory_order_release)
63 Возвращает Work()
```

<a id="sym-1804686"></a>

## Eigen::RunQueue::PopFront

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/RunQueue.h, строка 68 · function

```
Work Eigen::RunQueue::PopFront()
```

AST · строки 68–80

```
69 Объявляет — unsigned front = front_.load(std::memory_order_relaxed);
70 Объявляет — Elem* e = &array_[(front - 1) & kMask];
71 Объявляет — uint8_t s = e->state.load(std::memory_order_relaxed);
72 Если (s != kReady || !e->state.compare_exchange_strong(s, kBusy, std::memory_order_acquire))
74   Возвращает Work()
75 Объявляет — Work w = std::move(e->w);
76 Вызывает e->state.store(kEmpty, std::memory_order_release)
77 Записывает в front значение ((front - 1) & kMask2) | (front & ~kMask2)
78 Вызывает front_.store(front, std::memory_order_relaxed)
79 Возвращает w
```

<a id="sym-1804687"></a>

## Eigen::RunQueue::PushBack

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/RunQueue.h, строка 84 · function

```
Work Eigen::RunQueue::PushBack(Work w)
```

AST · строки 84–97

```
85 Объявляет — std::unique_lock<std::mutex> lock(mutex_);
86 Объявляет — unsigned back = back_.load(std::memory_order_relaxed);
87 Объявляет — Elem* e = &array_[(back - 1) & kMask];
88 Объявляет — uint8_t s = e->state.load(std::memory_order_relaxed);
89 Если (s != kEmpty || !e->state.compare_exchange_strong(s, kBusy, std::memory_order_acquire))
91   Возвращает w
92 Записывает в back значение ((back - 1) & kMask2) | (back & ~kMask2)
93 Вызывает back_.store(back, std::memory_order_relaxed)
94 Записывает в e->w значение std::move(w)
95 Вызывает e->state.store(kReady, std::memory_order_release)
96 Возвращает Work()
```

<a id="sym-1804688"></a>

## Eigen::RunQueue::PopBack

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/RunQueue.h, строка 100 · function

```
Work Eigen::RunQueue::PopBack()
```

AST · строки 100–113

```
101 Если (Empty())
101   Возвращает Work()
102 Объявляет — std::unique_lock<std::mutex> lock(mutex_);
103 Объявляет — unsigned back = back_.load(std::memory_order_relaxed);
104 Объявляет — Elem* e = &array_[back & kMask];
105 Объявляет — uint8_t s = e->state.load(std::memory_order_relaxed);
106 Если (s != kReady || !e->state.compare_exchange_strong(s, kBusy, std::memory_order_acquire))
108   Возвращает Work()
109 Объявляет — Work w = std::move(e->w);
110 Вызывает e->state.store(kEmpty, std::memory_order_release)
111 Вызывает back_.store(back + 1 + (kSize << 1), std::memory_order_relaxed)
112 Возвращает w
```

<a id="sym-1804689"></a>

## Eigen::RunQueue::PopBackHalf

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/RunQueue.h, строка 117 · function

```
unsigned Eigen::RunQueue::PopBackHalf(std::vector<Work> * result)
```

AST · строки 117–146

```
118 Если (Empty())
118   Возвращает 0
119 Объявляет — std::unique_lock<std::mutex> lock(mutex_);
120 Объявляет — unsigned back = back_.load(std::memory_order_relaxed);
121 Объявляет — unsigned size = Size();
122 Объявляет — unsigned mid = back;
123 Если (size > 1)
123   Записывает в mid значение back + (size - 1) / 2
124 Объявляет — unsigned n = 0;
125 Объявляет — unsigned start = 0;
126 Цикл — for (; static_cast<int>(mid - back) >= 0; mid--)
127   Объявляет — Elem* e = &array_[mid & kMask];
128   Объявляет — uint8_t s = e->state.load(std::memory_order_relaxed);
129   Если (n == 0)
130     Если (s != kReady || !e->state.compare_exchange_strong( s, kBusy, std::memory_order_acquire))
132       Переходит к следующей итерации — continue;
133     Записывает в start значение mid
134   Иначе
137     Вызывает eigen_plain_assert(s == kReady)
139   Вызывает result->push_back(std::move(e->w))
140   Вызывает e->state.store(kEmpty, std::memory_order_release)
141   Операция — n++
143 Если (n != 0)
144   Вызывает back_.store(start + 1 + (kSize << 1), std::memory_order_relaxed)
145 Возвращает n
```

<a id="sym-1804690"></a>

## Eigen::RunQueue::Size

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/RunQueue.h, строка 150 · function

```
unsigned Eigen::RunQueue::Size() const
```

AST · строки 150–150

```
150 Возвращает SizeOrNotEmpty<true>()
```

<a id="sym-1804691"></a>

## Eigen::RunQueue::Empty

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/RunQueue.h, строка 154 · function

```
bool Eigen::RunQueue::Empty() const
```

AST · строки 154–154

```
154 Возвращает SizeOrNotEmpty<false>() == 0
```

<a id="sym-1804692"></a>

## Eigen::RunQueue::Flush

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/RunQueue.h, строка 157 · function

```
void Eigen::RunQueue::Flush()
```

AST · строки 157–161

```
158 Цикл с условием — while (!Empty())
159   Вызывает PopFront()
```

<a id="sym-1804693"></a>

## Eigen::RunQueue::SizeOrNotEmpty

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/RunQueue.h, строка 191 · function

```
unsigned Eigen::RunQueue::SizeOrNotEmpty() const
```

AST · строки 191–215

```
194 Объявляет — unsigned front = front_.load(std::memory_order_acquire);
195 Цикл — for (;;)
197   Объявляет — unsigned back = back_.load(std::memory_order_acquire);
198   Объявляет — unsigned front1 = front_.load(std::memory_order_relaxed);
199   Если (front != front1)
200     Записывает в front значение front1
201     Вызывает std::atomic_thread_fence(std::memory_order_acquire)
202     Переходит к следующей итерации — continue;
204   Если (NeedSizeEstimate)
205     Возвращает CalculateSize(front, back)
206   Иначе
208     Объявляет — unsigned maybe_zero = ((front ^ back) & kMask2);
211     Вызывает eigen_assert((CalculateSize(front, back) == 0) == (maybe_zero == 0))
212     Возвращает maybe_zero
```

<a id="sym-1804694"></a>

## Eigen::RunQueue::CalculateSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/RunQueue.h, строка 218 · function

```
EIGEN_ALWAYS_INLINE unsigned Eigen::RunQueue::CalculateSize(unsigned front,unsigned back) const
```

AST · строки 218–228

```
219 Объявляет — int size = (front & kMask2) - (back & kMask2);
221 Если (size < 0)
221   Обновляет size операцией += с 2 * kSize
226 Если (size > static_cast<int>(kSize))
226   Записывает в size значение kSize
227 Возвращает static_cast<unsigned>(size)
```

<a id="sym-1804695"></a>

## Eigen::RunQueue::RunQueue

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/RunQueue.h, строка 230 · prototype

```
Eigen::RunQueue::RunQueue(const RunQueue &)
```

Явное объявление · строки 230–230

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1804696"></a>

## Eigen::RunQueue::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/RunQueue.h, строка 231 · prototype

```
void Eigen::RunQueue::operator =(const RunQueue &)
```

Явное объявление · строки 231–231

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1804697"></a>

## Eigen::StlThreadEnvironment::EnvThread::EnvThread

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadEnvironment.h, строка 24 · function

```
Eigen::StlThreadEnvironment::EnvThread::EnvThread(std::function<void ()> f)
```

AST · строки 24–24

```
24 Инициализирует — : thr_(std::move(f))
24 Пустое тело функции.
```

<a id="sym-1804698"></a>

## Eigen::StlThreadEnvironment::EnvThread::~EnvThread

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadEnvironment.h, строка 25 · function

```
Eigen::StlThreadEnvironment::EnvThread::~EnvThread()
```

Передаёт управление thr_.join без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–25

```
25 Вызывает thr_.join()
```

<a id="sym-1804699"></a>

## Eigen::StlThreadEnvironment::EnvThread::OnCancel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadEnvironment.h, строка 27 · function

```
void Eigen::StlThreadEnvironment::EnvThread::OnCancel()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1804700"></a>

## Eigen::StlThreadEnvironment::CreateThread

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadEnvironment.h, строка 33 · function

```
EnvThread * Eigen::StlThreadEnvironment::CreateThread(std::function<void ()> f)
```

AST · строки 33–33

```
33 Возвращает new EnvThread(std::move(f))
```

<a id="sym-1804701"></a>

## Eigen::StlThreadEnvironment::CreateTask

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadEnvironment.h, строка 34 · function

```
Task Eigen::StlThreadEnvironment::CreateTask(std::function<void ()> f)
```

AST · строки 34–34

```
34 Возвращает Task{std::move(f)}
```

<a id="sym-1804702"></a>

## Eigen::StlThreadEnvironment::ExecuteTask

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadEnvironment.h, строка 35 · function

```
void Eigen::StlThreadEnvironment::ExecuteTask(const Task & t)
```

Передаёт управление t.f без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает t.f()
```

<a id="sym-1804703"></a>

## Eigen::internal::ThreadLocalNoOpInitialize::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadLocal.h, строка 70 · function

```
void Eigen::internal::ThreadLocalNoOpInitialize::operator ()(T &) const
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1804704"></a>

## Eigen::internal::ThreadLocalNoOpRelease::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadLocal.h, строка 75 · function

```
void Eigen::internal::ThreadLocalNoOpRelease::operator ()(T &) const
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1804705"></a>

## Eigen::ThreadLocal::ThreadLocal

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadLocal.h, строка 121 · function

```
Eigen::ThreadLocal::ThreadLocal(int capacity)
```

AST · строки 121–123

```
122 Инициализирует — : ThreadLocal(capacity, internal::ThreadLocalNoOpInitialize<T>(), internal::ThreadLocalNoOpRelease<T>())
123 Пустое тело функции.
```

<a id="sym-1804706"></a>

## Eigen::ThreadLocal::ThreadLocal

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadLocal.h, строка 125 · function

```
Eigen::ThreadLocal::ThreadLocal(int capacity,Initialize initialize)
```

AST · строки 125–127

```
126 Инициализирует — : ThreadLocal(capacity, std::move(initialize), internal::ThreadLocalNoOpRelease<T>())
127 Пустое тело функции.
```

<a id="sym-1804707"></a>

## Eigen::ThreadLocal::ThreadLocal

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadLocal.h, строка 129 · function

```
Eigen::ThreadLocal::ThreadLocal(int capacity,Initialize initialize,Release release)
```

AST · строки 129–141

```
130 Инициализирует — : initialize_(std::move(initialize)), release_(std::move(release)), capacity_(capacity), data_(capacity_), ptr_(capacity_), filled_records_(0)
136 Вызывает eigen_assert(capacity_ >= 0)
137 Вызывает data_.resize(capacity_)
138 Цикл — for (int i = 0; i < capacity_; ++i)
139   Вызывает ptr_.emplace_back(nullptr)
```

<a id="sym-1804708"></a>

## Eigen::ThreadLocal::local

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadLocal.h, строка 143 · function

```
T & Eigen::ThreadLocal::local()
```

Границы Ctags · строки 143–214

```
144 Объявляет — std::thread::id this_thread = std::this_thread::get_id();
145 Если (capacity_ == 0)
145   Возвращает SpilledLocal(this_thread)
147 Объявляет — std::size_t h = std::hash<std::thread::id>()(this_thread);
148 Объявляет — const int start_idx = h % capacity_;
158 Объявляет — int idx = start_idx;
159 Цикл с условием — while (ptr_[idx].load() != nullptr)
160   Объявляет — ThreadIdAndValue& record = *(ptr_[idx].load());
161   Если (record.thread_id == this_thread)
161     Возвращает record.value
163   Обновляет idx операцией += с 1
164   Если (idx >= capacity_)
164     Обновляет idx операцией -= с capacity_
165   Если (idx == start_idx)
165     Выходит из ближайшего цикла или switch — break;
172 Если (filled_records_.load() >= capacity_)
172   Возвращает SpilledLocal(this_thread)
178 Объявляет — int insertion_index = filled_records_.fetch_add(1, std::memory_order_relaxed);
180 Если (insertion_index >= capacity_)
180   Возвращает SpilledLocal(this_thread)
184 Записывает в data_[insertion_index].thread_id значение this_thread
185 Вызывает initialize_(data_[insertion_index].value)
188 Объявляет — ThreadIdAndValue* inserted = &data_[insertion_index];
191 Объявляет — ThreadIdAndValue* empty = nullptr;
197 Объявляет — const int insertion_idx = idx;
199 Тело цикла — do
201   Записывает в idx значение insertion_idx
202   Цикл с условием — while (ptr_[idx].load() != nullptr)
203     Обновляет idx операцией += с 1
204     Если (idx >= capacity_)
204       Обновляет idx операцией -= с capacity_
207     Вызывает eigen_assert(idx != insertion_idx)
199 Условие продолжения — (!ptr_[idx].compare_exchange_weak(empty, inserted))
213 Возвращает inserted->value
```

<a id="sym-1804709"></a>

## Eigen::ThreadLocal::ForEach

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadLocal.h, строка 217 · function

```
void Eigen::ThreadLocal::ForEach(std::function<void (std::thread::id,T &)> f)
```

AST · строки 217–234

```
220 Перебор — for (auto& ptr : ptr_)
221   Объявляет — ThreadIdAndValue* record = ptr.load();
222   Если (record == nullptr)
222     Переходит к следующей итерации — continue;
223   Вызывает f(record->thread_id, record->value)
227 Если (filled_records_.load(std::memory_order_relaxed) < capacity_)
227   Завершает вызов без значения
230 Объявляет — std::unique_lock<std::mutex> lock(mu_);
231 Перебор — for (auto& kv : per_thread_map_)
232   Вызывает f(kv.first, kv.second)
```

<a id="sym-1804710"></a>

## Eigen::ThreadLocal::~ThreadLocal

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadLocal.h, строка 237 · function

```
Eigen::ThreadLocal::~ThreadLocal()
```

AST · строки 237–254

```
240 Перебор — for (auto& ptr : ptr_)
241   Объявляет — ThreadIdAndValue* record = ptr.load();
242   Если (record == nullptr)
242     Переходит к следующей итерации — continue;
243   Вызывает release_(record->value)
247 Если (filled_records_.load(std::memory_order_relaxed) < capacity_)
247   Завершает вызов без значения
250 Объявляет — std::unique_lock<std::mutex> lock(mu_);
251 Перебор — for (auto& kv : per_thread_map_)
252   Вызывает release_(kv.second)
```

<a id="sym-1804711"></a>

## Eigen::ThreadLocal::SpilledLocal

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadLocal.h, строка 263 · function

```
T & Eigen::ThreadLocal::SpilledLocal(std::thread::id this_thread)
```

Границы Ctags · строки 263–275

```
264 Объявляет — std::unique_lock<std::mutex> lock(mu_);
266 Объявляет — auto it = per_thread_map_.find(this_thread);
267 Если (it == per_thread_map_.end())
268   Объявляет — auto result = per_thread_map_.emplace(this_thread, T());
269   Вызывает eigen_assert(result.second)
270   Вызывает initialize_((*result.first).second)
271   Возвращает (*result.first).second
272 Иначе
273   Возвращает it->second
```

<a id="sym-1804712"></a>

## Eigen::ThreadPoolInterface::Schedule

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadPoolInterface.h, строка 20 · prototype

```
void Eigen::ThreadPoolInterface::Schedule(std::function<void ()> fn)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1804713"></a>

## Eigen::ThreadPoolInterface::ScheduleWithHint

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadPoolInterface.h, строка 24 · function

```
void Eigen::ThreadPoolInterface::ScheduleWithHint(std::function<void ()> fn,int,int)
```

Передаёт управление Schedule с аргументами fn. Сам вызов записан как отдельная инструкция.

AST · строки 24–29

```
28 Вызывает Schedule(fn)
```

<a id="sym-1804714"></a>

## Eigen::ThreadPoolInterface::Cancel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadPoolInterface.h, строка 34 · function

```
void Eigen::ThreadPoolInterface::Cancel()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1804715"></a>

## Eigen::ThreadPoolInterface::NumThreads

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadPoolInterface.h, строка 37 · prototype

```
int Eigen::ThreadPoolInterface::NumThreads() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1804716"></a>

## Eigen::ThreadPoolInterface::CurrentThreadId

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadPoolInterface.h, строка 41 · prototype

```
int Eigen::ThreadPoolInterface::CurrentThreadId() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1804717"></a>

## Eigen::ThreadPoolInterface::~ThreadPoolInterface

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/ThreadPool/ThreadPoolInterface.h, строка 43 · function

```
Eigen::ThreadPoolInterface::~ThreadPoolInterface()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1804718"></a>

## Eigen::internal::h_skip::helper

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 104 · function

```
EIGEN_STRONG_INLINE typename h_skip_helper_numeric<T,n,ii...>::type Eigen::internal::h_skip::helper(numeric_list<T,ii...>)
```

AST с фрагментами · строки 104–104

```
104 Возвращает typename h_skip_helper_numeric<T, n, ii...>::type()
```

<a id="sym-1804719"></a>

## Eigen::internal::h_skip::helper

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 106 · function

```
EIGEN_STRONG_INLINE typename h_skip_helper_type<n,tt...>::type Eigen::internal::h_skip::helper(type_list<tt...>)
```

AST с фрагментами · строки 106–106

```
106 Возвращает typename h_skip_helper_type<n, tt...>::type()
```

<a id="sym-1804720"></a>

## Eigen::internal::array_get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 123 · function

```
T Eigen::internal::array_get(const numeric_list<T,a,as...> &)
```

AST · строки 123–125

```
124 Возвращает get<(int)n, numeric_list<T, a, as...>>::value
```

<a id="sym-1804721"></a>

## Eigen::internal::h_apply_op::helper

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 160 · function

```
h_apply_op_helper<from_left,op,additional_param,values...>::type Eigen::internal::h_apply_op::helper(type_list<values...>)
```

AST с фрагментами · строки 160–161

```
161 Возвращает typename h_apply_op_helper<from_left, op, additional_param, values...>::type()
```

<a id="sym-1804722"></a>

## Eigen::internal::reduce::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 268 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE int Eigen::internal::reduce::run()
```

AST · строки 268–268

```
268 Возвращает Reducer::Identity
```

<a id="sym-1804723"></a>

## Eigen::internal::reduce::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 276 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE A Eigen::internal::reduce::run(A a)
```

AST · строки 276–276

```
276 Возвращает a
```

<a id="sym-1804724"></a>

## Eigen::internal::reduce::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 285 · function

```
decltype(Reducer::run (a,reduce<Reducer,Ts...>::run (ts...))) Eigen::internal::reduce::run(A a,Ts...ts)
```

AST · строки 285–287

```
286 Возвращает Reducer::run(a, reduce<Reducer, Ts...>::run(ts...))
```

<a id="sym-1804725"></a>

## Eigen::internal::sum_op::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 293 · function

```
decltype(a+b) Eigen::internal::sum_op::run(A a,B b)
```

AST · строки 293–293

```
293 Возвращает a + b
```

<a id="sym-1804726"></a>

## Eigen::internal::product_op::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 297 · function

```
decltype(a * b) Eigen::internal::product_op::run(A a,B b)
```

AST · строки 297–297

```
297 Возвращает a * b
```

<a id="sym-1804727"></a>

## Eigen::internal::logical_and_op::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 301 · function

```
decltype(a && b) Eigen::internal::logical_and_op::run(A a,B b)
```

AST · строки 301–301

```
301 Возвращает a && b
```

<a id="sym-1804728"></a>

## Eigen::internal::logical_or_op::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 302 · function

```
decltype(a||b) Eigen::internal::logical_or_op::run(A a,B b)
```

AST · строки 302–302

```
302 Возвращает a || b
```

<a id="sym-1804729"></a>

## Eigen::internal::equal_op::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 304 · function

```
decltype(a==b) Eigen::internal::equal_op::run(A a,B b)
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 304–304

```
304 Возвращает a == b
```

<a id="sym-1804730"></a>

## Eigen::internal::not_equal_op::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 305 · function

```
decltype(a!=b) Eigen::internal::not_equal_op::run(A a,B b)
```

Результат определяет оператор != для левого операнда a и правого операнда b.

AST · строки 305–305

```
305 Возвращает a != b
```

<a id="sym-1804731"></a>

## Eigen::internal::lesser_op::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 306 · function

```
decltype(a<b) Eigen::internal::lesser_op::run(A a,B b)
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 306–306

```
306 Возвращает a < b
```

<a id="sym-1804732"></a>

## Eigen::internal::lesser_equal_op::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 307 · function

```
decltype(a<=b) Eigen::internal::lesser_equal_op::run(A a,B b)
```

Результат определяет оператор <= для левого операнда a и правого операнда b.

AST · строки 307–307

```
307 Возвращает a <= b
```

<a id="sym-1804733"></a>

## Eigen::internal::greater_op::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 308 · function

```
decltype(a> b) Eigen::internal::greater_op::run(A a,B b)
```

Результат определяет оператор > для левого операнда a и правого операнда b.

AST · строки 308–308

```
308 Возвращает a > b
```

<a id="sym-1804734"></a>

## Eigen::internal::greater_equal_op::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 309 · function

```
decltype(a>=b) Eigen::internal::greater_equal_op::run(A a,B b)
```

Результат определяет оператор >= для левого операнда a и правого операнда b.

AST · строки 309–309

```
309 Возвращает a >= b
```

<a id="sym-1804735"></a>

## Eigen::internal::not_op::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 313 · function

```
decltype(!a) Eigen::internal::not_op::run(A a)
```

Возвращает результат применения оператора ! к a.

AST · строки 313–313

```
313 Возвращает !a
```

<a id="sym-1804736"></a>

## Eigen::internal::negation_op::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 314 · function

```
decltype(-a) Eigen::internal::negation_op::run(A a)
```

AST · строки 314–314

```
314 Возвращает -a
```

<a id="sym-1804737"></a>

## Eigen::internal::greater_equal_zero_op::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 315 · function

```
decltype(a>=0) Eigen::internal::greater_equal_zero_op::run(A a)
```

Результат определяет оператор >= для левого операнда a и правого операнда 0.

AST · строки 315–315

```
315 Возвращает a >= 0
```

<a id="sym-1804738"></a>

## Eigen::internal::arg_prod

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 324 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE decltype(reduce<product_op,Ts...>::run ((* ((Ts *)0))...)) Eigen::internal::arg_prod(Ts...ts)
```

Границы Ctags · строки 324–327

```
326 Возвращает reduce<product_op, Ts...>::run(ts...)
```

<a id="sym-1804739"></a>

## Eigen::internal::arg_sum

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 330 · function

```
EIGEN_STRONG_INLINE decltype(reduce<sum_op,Ts...>::run ((* ((Ts *)0))...)) Eigen::internal::arg_sum(Ts...ts)
```

AST · строки 330–333

```
332 Возвращает reduce<sum_op, Ts...>::run(ts...)
```

<a id="sym-1804740"></a>

## Eigen::internal::h_array_reverse

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 338 · function

```
EIGEN_STRONG_INLINE Array Eigen::internal::h_array_reverse(Array arr,numeric_list<int,n...>)
```

AST · строки 338–341

```
340 Возвращает {{array_get<sizeof...(n) - n - 1>(arr)...}}
```

<a id="sym-1804741"></a>

## Eigen::internal::array_reverse

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 344 · function

```
EIGEN_STRONG_INLINE array<T,N> Eigen::internal::array_reverse(array<T,N> arr)
```

AST с фрагментами · строки 344–347

```
346 Возвращает h_array_reverse(arr, typename gen_numeric_list<int, N>::type())
```

<a id="sym-1804742"></a>

## Eigen::internal::h_array_reduce::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 359 · function

```
decltype(Reducer::run (h_array_reduce<Reducer,T,N,n-1>::run (arr,identity),array_get<n> (arr))) Eigen::internal::h_array_reduce::run(array<T,N> arr,T identity)
```

AST · строки 359–362

```
361 Возвращает Reducer::run(h_array_reduce<Reducer, T, N, n - 1>::run(arr, identity), array_get<n>(arr))
```

<a id="sym-1804743"></a>

## Eigen::internal::h_array_reduce::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 368 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::h_array_reduce::run(const array<T,N> & arr,T)
```

AST · строки 368–371

```
370 Возвращает array_get<0>(arr)
```

<a id="sym-1804744"></a>

## Eigen::internal::h_array_reduce::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 377 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::h_array_reduce::run(const array<T,0> &,T identity)
```

AST · строки 377–380

```
379 Возвращает identity
```

<a id="sym-1804745"></a>

## Eigen::internal::array_reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 384 · function

```
decltype(h_array_reduce<Reducer,T,N>::run (arr,identity)) Eigen::internal::array_reduce(const array<T,N> & arr,T identity)
```

AST · строки 384–387

```
386 Возвращает h_array_reduce<Reducer, T, N>::run(arr, identity)
```

<a id="sym-1804746"></a>

## Eigen::internal::array_sum

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 392 · function

```
decltype(array_reduce<sum_op,T,N> (arr,static_cast<T> (0))) Eigen::internal::array_sum(const array<T,N> & arr)
```

AST · строки 392–395

```
394 Возвращает array_reduce<sum_op, T, N>(arr, static_cast<T>(0))
```

<a id="sym-1804747"></a>

## Eigen::internal::array_prod

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 398 · function

```
decltype(array_reduce<product_op,T,N> (arr,static_cast<T> (1))) Eigen::internal::array_prod(const array<T,N> & arr)
```

AST · строки 398–401

```
400 Возвращает array_reduce<product_op, T, N>(arr, static_cast<T>(1))
```

<a id="sym-1804748"></a>

## Eigen::internal::array_prod

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 404 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE t Eigen::internal::array_prod(const std::vector<t> & a)
```

AST · строки 404–409

```
405 Вызывает eigen_assert(a.size() > 0)
406 Объявляет — t prod = 1;
407 Цикл — for (size_t i = 0; i < a.size(); ++i)
407   Обновляет prod операцией *= с a[i]
408 Возвращает prod
```

<a id="sym-1804749"></a>

## Eigen::internal::h_array_zip

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 414 · function

```
EIGEN_STRONG_INLINE array<decltype(Op::run (A (),B ())) ,N> Eigen::internal::h_array_zip(array<A,N> a,array<B,N> b,numeric_list<int,n...>)
```

AST · строки 414–417

```
416 Возвращает array<decltype(Op::run(A(), B())),N>{{ Op::run(array_get<n>(a), array_get<n>(b))... }}
```

<a id="sym-1804750"></a>

## Eigen::internal::array_zip

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 420 · function

```
EIGEN_STRONG_INLINE array<decltype(Op::run (A (),B ())) ,N> Eigen::internal::array_zip(array<A,N> a,array<B,N> b)
```

AST с фрагментами · строки 420–423

```
422 Возвращает h_array_zip<Op>(a, b, typename gen_numeric_list<int, N>::type())
```

<a id="sym-1804751"></a>

## Eigen::internal::h_array_zip_and_reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 428 · function

```
decltype(reduce<Reducer,typename id_numeric<int,n,decltype(Op::run (A (),B ())) >::type...>::run (Op::run (array_get<n> (a),array_get<n> (b))...)) Eigen::internal::h_array_zip_and_reduce(array<A,N> a,array<B,N> b,numeric_list<int,n...>)
```

AST · строки 428–431

```
430 Возвращает reduce<Reducer, typename id_numeric<int,n,decltype(Op::run(A(), B()))>::type...>::run(Op::run(array_get<n>(a), array_get<n>(b))...)
```

<a id="sym-1804752"></a>

## Eigen::internal::array_zip_and_reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 434 · function

```
decltype(h_array_zip_and_reduce<Reducer,Op,A,B,N> (a,b,typename gen_numeric_list<int,N>::type ())) Eigen::internal::array_zip_and_reduce(array<A,N> a,array<B,N> b)
```

AST с фрагментами · строки 434–437

```
436 Возвращает h_array_zip_and_reduce<Reducer, Op, A, B, N>(a, b, typename gen_numeric_list<int, N>::type())
```

<a id="sym-1804753"></a>

## Eigen::internal::h_array_apply

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 442 · function

```
EIGEN_STRONG_INLINE array<decltype(Op::run (A ())) ,N> Eigen::internal::h_array_apply(array<A,N> a,numeric_list<int,n...>)
```

AST · строки 442–445

```
444 Возвращает array<decltype(Op::run(A())),N>{{ Op::run(array_get<n>(a))... }}
```

<a id="sym-1804754"></a>

## Eigen::internal::array_apply

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 448 · function

```
EIGEN_STRONG_INLINE array<decltype(Op::run (A ())) ,N> Eigen::internal::array_apply(array<A,N> a)
```

AST с фрагментами · строки 448–451

```
450 Возвращает h_array_apply<Op>(a, typename gen_numeric_list<int, N>::type())
```

<a id="sym-1804755"></a>

## Eigen::internal::h_array_apply_and_reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 456 · function

```
decltype(reduce<Reducer,typename id_numeric<int,n,decltype(Op::run (A ())) >::type...>::run (Op::run (array_get<n> (arr))...)) Eigen::internal::h_array_apply_and_reduce(array<A,N> arr,numeric_list<int,n...>)
```

AST · строки 456–459

```
458 Возвращает reduce<Reducer, typename id_numeric<int,n,decltype(Op::run(A()))>::type...>::run(Op::run(array_get<n>(arr))...)
```

<a id="sym-1804756"></a>

## Eigen::internal::array_apply_and_reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 462 · function

```
decltype(h_array_apply_and_reduce<Reducer,Op,A,N> (a,typename gen_numeric_list<int,N>::type ())) Eigen::internal::array_apply_and_reduce(array<A,N> a)
```

AST с фрагментами · строки 462–465

```
464 Возвращает h_array_apply_and_reduce<Reducer, Op, A, N>(a, typename gen_numeric_list<int, N>::type())
```

<a id="sym-1804757"></a>

## Eigen::internal::h_repeat::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 476 · function

```
EIGEN_STRONG_INLINE array<t,n> Eigen::internal::h_repeat::run(t v,numeric_list<int,ii...>)
```

AST с фрагментами · строки 476–479

```
478 Возвращает {{ typename id_numeric<int, ii, t>::type(v)... }}
```

<a id="sym-1804758"></a>

## Eigen::internal::repeat

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 483 · function

```
array<t,n> Eigen::internal::repeat(t v)
```

AST с фрагментами · строки 483–483

```
483 Возвращает h_repeat<n>::run(v, typename gen_numeric_list<int, n>::type())
```

<a id="sym-1804759"></a>

## Eigen::internal::h_instantiate_by_c_array::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 492 · function

```
InstType Eigen::internal::h_instantiate_by_c_array::run(ArrType * arr,Ps...args)
```

AST · строки 492–495

```
494 Возвращает h_instantiate_by_c_array<InstType, ArrType, N - 1, false, Ps..., ArrType>::run(arr + 1, args..., arr[0])
```

<a id="sym-1804760"></a>

## Eigen::internal::h_instantiate_by_c_array::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 501 · function

```
InstType Eigen::internal::h_instantiate_by_c_array::run(ArrType * arr,Ps...args)
```

AST · строки 501–504

```
503 Возвращает h_instantiate_by_c_array<InstType, ArrType, N - 1, false, ArrType, Ps...>::run(arr + 1, arr[0], args...)
```

<a id="sym-1804761"></a>

## Eigen::internal::h_instantiate_by_c_array::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 510 · function

```
InstType Eigen::internal::h_instantiate_by_c_array::run(ArrType * arr,Ps...args)
```

AST · строки 510–514

```
512 Операция — (void)arr
513 Возвращает InstType(args...)
```

<a id="sym-1804762"></a>

## Eigen::internal::h_instantiate_by_c_array::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 520 · function

```
InstType Eigen::internal::h_instantiate_by_c_array::run(ArrType * arr,Ps...args)
```

AST · строки 520–524

```
522 Операция — (void)arr
523 Возвращает InstType(args...)
```

<a id="sym-1804763"></a>

## Eigen::internal::instantiate_by_c_array

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Meta.h, строка 528 · function

```
InstType Eigen::internal::instantiate_by_c_array(ArrType * arr)
```

AST · строки 528–531

```
530 Возвращает h_instantiate_by_c_array<InstType, ArrType, N, Reverse>::run(arr)
```

<a id="sym-1804764"></a>

## Eigen::internal::array_get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Workarounds.h, строка 50 · function

```
T & Eigen::internal::array_get(std::vector<T> & a)
```

Возвращает результат индексирования a значением I_. Проверка допустимости индекса внутри оператора [] зависит от типа a.

Границы Ctags · строки 50–50

```
50 Возвращает a[I_]
```

<a id="sym-1804765"></a>

## Eigen::internal::array_get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Workarounds.h, строка 51 · function

```
T && Eigen::internal::array_get(std::vector<T> && a)
```

Возвращает результат индексирования a значением I_. Проверка допустимости индекса внутри оператора [] зависит от типа a.

Границы Ctags · строки 51–51

```
51 Возвращает a[I_]
```

<a id="sym-1804766"></a>

## Eigen::internal::array_get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/CXX11Workarounds.h, строка 52 · function

```
T const & Eigen::internal::array_get(std::vector<T> const & a)
```

Возвращает результат индексирования a значением I_. Проверка допустимости индекса внутри оператора [] зависит от типа a.

Границы Ctags · строки 52–52

```
52 Возвращает a[I_]
```

<a id="sym-1804767"></a>

## Eigen::array::operator [] 

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 24 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T & Eigen::array::operator [] (size_t index)
```

Границы Ctags · строки 24–24

```
24 Вызывает eigen_internal_assert(index < size())
24 Возвращает values[index]
```

<a id="sym-1804768"></a>

## Eigen::array::operator [] 

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 26 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const T & Eigen::array::operator [] (size_t index) const
```

Границы Ctags · строки 26–26

```
26 Вызывает eigen_internal_assert(index < size())
26 Возвращает values[index]
```

<a id="sym-1804769"></a>

## Eigen::array::at

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 29 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T & Eigen::array::at(size_t index)
```

Границы Ctags · строки 29–29

```
29 Вызывает eigen_assert(index < size())
29 Возвращает values[index]
```

<a id="sym-1804770"></a>

## Eigen::array::at

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 31 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const T & Eigen::array::at(size_t index) const
```

Границы Ctags · строки 31–31

```
31 Вызывает eigen_assert(index < size())
31 Возвращает values[index]
```

<a id="sym-1804771"></a>

## Eigen::array::front

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 34 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T & Eigen::array::front()
```

Возвращает результат индексирования values значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа values.

Границы Ctags · строки 34–34

```
34 Возвращает values[0]
```

<a id="sym-1804772"></a>

## Eigen::array::front

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 36 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const T & Eigen::array::front() const
```

Возвращает результат индексирования values значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа values.

Границы Ctags · строки 36–36

```
36 Возвращает values[0]
```

<a id="sym-1804773"></a>

## Eigen::array::back

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 39 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T & Eigen::array::back()
```

Границы Ctags · строки 39–39

```
39 Возвращает values[n-1]
```

<a id="sym-1804774"></a>

## Eigen::array::back

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 41 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const T & Eigen::array::back() const
```

Границы Ctags · строки 41–41

```
41 Возвращает values[n-1]
```

<a id="sym-1804775"></a>

## Eigen::array::size

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 44 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE std::size_t Eigen::array::size()
```

AST · строки 44–44

```
44 Возвращает n
```

<a id="sym-1804776"></a>

## Eigen::array::array

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 49 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::array::array()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1804777"></a>

## Eigen::array::array

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 51 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::array::array(const T & v)
```

AST с фрагментами · строки 51–54

```
52 Записывает в EIGEN_STATIC_ASSERT(n==1, YOU_MADE_A_PROGRAMMING_MISTAKE) values[0] значение v
```

<a id="sym-1804778"></a>

## Eigen::array::array

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 56 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::array::array(const T & v1,const T & v2)
```

AST с фрагментами · строки 56–60

```
57 Записывает в EIGEN_STATIC_ASSERT(n==2, YOU_MADE_A_PROGRAMMING_MISTAKE) values[0] значение v1
59 Записывает в values[1] значение v2
```

<a id="sym-1804779"></a>

## Eigen::array::array

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 62 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::array::array(const T & v1,const T & v2,const T & v3)
```

AST с фрагментами · строки 62–67

```
63 Записывает в EIGEN_STATIC_ASSERT(n==3, YOU_MADE_A_PROGRAMMING_MISTAKE) values[0] значение v1
65 Записывает в values[1] значение v2
66 Записывает в values[2] значение v3
```

<a id="sym-1804780"></a>

## Eigen::array::array

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 69 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::array::array(const T & v1,const T & v2,const T & v3,const T & v4)
```

AST с фрагментами · строки 69–76

```
71 Записывает в EIGEN_STATIC_ASSERT(n==4, YOU_MADE_A_PROGRAMMING_MISTAKE) values[0] значение v1
73 Записывает в values[1] значение v2
74 Записывает в values[2] значение v3
75 Записывает в values[3] значение v4
```

<a id="sym-1804781"></a>

## Eigen::array::array

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 78 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::array::array(const T & v1,const T & v2,const T & v3,const T & v4,const T & v5)
```

AST с фрагментами · строки 78–86

```
80 Записывает в EIGEN_STATIC_ASSERT(n==5, YOU_MADE_A_PROGRAMMING_MISTAKE) values[0] значение v1
82 Записывает в values[1] значение v2
83 Записывает в values[2] значение v3
84 Записывает в values[3] значение v4
85 Записывает в values[4] значение v5
```

<a id="sym-1804782"></a>

## Eigen::array::array

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 88 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::array::array(const T & v1,const T & v2,const T & v3,const T & v4,const T & v5,const T & v6)
```

AST с фрагментами · строки 88–97

```
90 Записывает в EIGEN_STATIC_ASSERT(n==6, YOU_MADE_A_PROGRAMMING_MISTAKE) values[0] значение v1
92 Записывает в values[1] значение v2
93 Записывает в values[2] значение v3
94 Записывает в values[3] значение v4
95 Записывает в values[4] значение v5
96 Записывает в values[5] значение v6
```

<a id="sym-1804783"></a>

## Eigen::array::array

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 99 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::array::array(const T & v1,const T & v2,const T & v3,const T & v4,const T & v5,const T & v6,const T & v7)
```

AST с фрагментами · строки 99–109

```
101 Записывает в EIGEN_STATIC_ASSERT(n==7, YOU_MADE_A_PROGRAMMING_MISTAKE) values[0] значение v1
103 Записывает в values[1] значение v2
104 Записывает в values[2] значение v3
105 Записывает в values[3] значение v4
106 Записывает в values[4] значение v5
107 Записывает в values[5] значение v6
108 Записывает в values[6] значение v7
```

<a id="sym-1804784"></a>

## Eigen::array::array

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 111 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::array::array(const T & v1,const T & v2,const T & v3,const T & v4,const T & v5,const T & v6,const T & v7,const T & v8)
```

AST с фрагментами · строки 111–123

```
114 Записывает в EIGEN_STATIC_ASSERT(n==8, YOU_MADE_A_PROGRAMMING_MISTAKE) values[0] значение v1
116 Записывает в values[1] значение v2
117 Записывает в values[2] значение v3
118 Записывает в values[3] значение v4
119 Записывает в values[4] значение v5
120 Записывает в values[5] значение v6
121 Записывает в values[6] значение v7
122 Записывает в values[7] значение v8
```

<a id="sym-1804785"></a>

## Eigen::array::array

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 127 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::array::array(std::initializer_list<T> l)
```

AST · строки 127–130

```
128 Вызывает eigen_assert(l.size() == n)
129 Вызывает internal::smart_copy(l.begin(), l.end(), values)
```

<a id="sym-1804786"></a>

## Eigen::array::operator [] 

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 139 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T & Eigen::array::operator [] (size_t)
```

Границы Ctags · строки 139–142

```
140 Вызывает eigen_assert(false && "Can't index a zero size array")
141 Возвращает dummy
```

<a id="sym-1804787"></a>

## Eigen::array::operator [] 

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 144 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const T & Eigen::array::operator [] (size_t) const
```

Границы Ctags · строки 144–147

```
145 Вызывает eigen_assert(false && "Can't index a zero size array")
146 Возвращает dummy
```

<a id="sym-1804788"></a>

## Eigen::array::front

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 150 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T & Eigen::array::front()
```

Границы Ctags · строки 150–153

```
151 Вызывает eigen_assert(false && "Can't index a zero size array")
152 Возвращает dummy
```

<a id="sym-1804789"></a>

## Eigen::array::front

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 155 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const T & Eigen::array::front() const
```

Границы Ctags · строки 155–158

```
156 Вызывает eigen_assert(false && "Can't index a zero size array")
157 Возвращает dummy
```

<a id="sym-1804790"></a>

## Eigen::array::back

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 160 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T & Eigen::array::back()
```

Границы Ctags · строки 160–163

```
161 Вызывает eigen_assert(false && "Can't index a zero size array")
162 Возвращает dummy
```

<a id="sym-1804791"></a>

## Eigen::array::back

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 165 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const T & Eigen::array::back() const
```

Границы Ctags · строки 165–168

```
166 Вызывает eigen_assert(false && "Can't index a zero size array")
167 Возвращает dummy
```

<a id="sym-1804792"></a>

## Eigen::array::size

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 170 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE std::size_t Eigen::array::size()
```

Границы Ctags · строки 170–170

```
170 Возвращает 0
```

<a id="sym-1804793"></a>

## Eigen::array::array

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 173 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::array::array()
```

Границы Ctags · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-1804794"></a>

## Eigen::array::array

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 176 · function

```
EIGEN_DEVICE_FUNC Eigen::array::array(std::initializer_list<T> l)
```

Границы Ctags · строки 176–179

```
177 Вызывает EIGEN_UNUSED_VARIABLE(l)
178 Вызывает eigen_assert(l.size() == 0)
```

<a id="sym-1804795"></a>

## Eigen::operator ==

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 189 · function

```
EIGEN_DEVICE_FUNC bool Eigen::operator ==(const array<T,N> & lhs,const array<T,N> & rhs)
```

AST · строки 189–196

```
190 Цикл — for (std::size_t i = 0; i < N; ++i)
191   Если (lhs[i] != rhs[i])
192     Возвращает false
195 Возвращает true
```

<a id="sym-1804796"></a>

## Eigen::internal::array_get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 201 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T & Eigen::internal::array_get(array<T,N> & a)
```

Возвращает результат индексирования a значением I_. Проверка допустимости индекса внутри оператора [] зависит от типа a.

Границы Ctags · строки 201–203

```
202 Возвращает a[I_]
```

<a id="sym-1804797"></a>

## Eigen::internal::array_get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 205 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const T & Eigen::internal::array_get(const array<T,N> & a)
```

Возвращает результат индексирования a значением I_. Проверка допустимости индекса внутри оператора [] зависит от типа a.

Границы Ctags · строки 205–207

```
206 Возвращает a[I_]
```

<a id="sym-1804798"></a>

## Eigen::internal::array_get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 255 · function

```
T & Eigen::internal::array_get(std::array<T,N> & a)
```

Границы Ctags · строки 255–255

```
255 Возвращает (T&) STD_GET_ARR_HACK
```

<a id="sym-1804799"></a>

## Eigen::internal::array_get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 256 · function

```
T && Eigen::internal::array_get(std::array<T,N> && a)
```

Границы Ctags · строки 256–256

```
256 Возвращает (T&&) STD_GET_ARR_HACK
```

<a id="sym-1804800"></a>

## Eigen::internal::array_get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/EmulateArray.h, строка 257 · function

```
T const & Eigen::internal::array_get(std::array<T,N> const & a)
```

Границы Ctags · строки 257–257

```
257 Возвращает (T const&) STD_GET_ARR_HACK
```

<a id="sym-1804801"></a>

## Eigen::MaxSizeVector::MaxSizeVector

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/MaxSizeVector.h, строка 36 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::MaxSizeVector::MaxSizeVector(size_t n)
```

AST · строки 36–39

```
37 Инициализирует — : reserve_(n), size_(0), data_(static_cast<T*>(internal::handmade_aligned_malloc(n * sizeof(T), alignment)))
38 Пустое тело функции.
```

<a id="sym-1804802"></a>

## Eigen::MaxSizeVector::MaxSizeVector

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/MaxSizeVector.h, строка 44 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::MaxSizeVector::MaxSizeVector(size_t n,const T & init)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1804802)

<a id="sym-1804803"></a>

## Eigen::MaxSizeVector::~MaxSizeVector

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/MaxSizeVector.h, строка 62 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::MaxSizeVector::~MaxSizeVector()
```

AST · строки 62–67

```
63 Цикл — for (size_t i = size_; i > 0; --i)
64   Вызывает data_[i-1].~T()
66 Вызывает internal::handmade_aligned_free(data_)
```

<a id="sym-1804804"></a>

## Eigen::MaxSizeVector::resize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/MaxSizeVector.h, строка 69 · function

```
void Eigen::MaxSizeVector::resize(size_t n)
```

AST · строки 69–78

```
70 Вызывает eigen_assert(n <= reserve_)
71 Цикл — for (; size_ < n; ++size_)
72   Операция — new (&data_[size_]) T
74 Цикл — for (; size_ > n; --size_)
75   Вызывает data_[size_-1].~T()
77 Вызывает eigen_assert(size_ == n)
```

<a id="sym-1804805"></a>

## Eigen::MaxSizeVector::push_back

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/MaxSizeVector.h, строка 82 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::MaxSizeVector::push_back(const T & t)
```

AST · строки 82–85

```
83 Вызывает eigen_assert(size_ < reserve_)
84 Операция — new (&data_[size_++]) T(t)
```

<a id="sym-1804806"></a>

## Eigen::MaxSizeVector::emplace_back

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/MaxSizeVector.h, строка 90 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::MaxSizeVector::emplace_back(const X & x)
```

AST · строки 90–93

```
91 Вызывает eigen_assert(size_ < reserve_)
92 Операция — new (&data_[size_++]) T(x)
```

<a id="sym-1804807"></a>

## Eigen::MaxSizeVector::operator [] 

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/MaxSizeVector.h, строка 97 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const T & Eigen::MaxSizeVector::operator [] (size_t i) const
```

Границы Ctags · строки 97–100

```
98 Вызывает eigen_assert(i < size_)
99 Возвращает data_[i]
```

<a id="sym-1804808"></a>

## Eigen::MaxSizeVector::operator [] 

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/MaxSizeVector.h, строка 103 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T & Eigen::MaxSizeVector::operator [] (size_t i)
```

Границы Ctags · строки 103–106

```
104 Вызывает eigen_assert(i < size_)
105 Возвращает data_[i]
```

<a id="sym-1804809"></a>

## Eigen::MaxSizeVector::back

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/MaxSizeVector.h, строка 109 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T & Eigen::MaxSizeVector::back()
```

Границы Ctags · строки 109–112

```
110 Вызывает eigen_assert(size_ > 0)
111 Возвращает data_[size_ - 1]
```

<a id="sym-1804810"></a>

## Eigen::MaxSizeVector::back

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/MaxSizeVector.h, строка 115 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const T & Eigen::MaxSizeVector::back() const
```

Границы Ctags · строки 115–118

```
116 Вызывает eigen_assert(size_ > 0)
117 Возвращает data_[size_ - 1]
```

<a id="sym-1804811"></a>

## Eigen::MaxSizeVector::pop_back

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/MaxSizeVector.h, строка 121 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::MaxSizeVector::pop_back()
```

AST · строки 121–124

```
122 Вызывает eigen_assert(size_ > 0)
123 Вызывает data_[--size_].~T()
```

<a id="sym-1804812"></a>

## Eigen::MaxSizeVector::size

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/MaxSizeVector.h, строка 127 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE size_t Eigen::MaxSizeVector::size() const
```

AST · строки 127–127

```
127 Возвращает size_
```

<a id="sym-1804813"></a>

## Eigen::MaxSizeVector::empty

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/MaxSizeVector.h, строка 130 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::MaxSizeVector::empty() const
```

Результат определяет оператор == для левого операнда size_ и правого операнда 0.

AST · строки 130–130

```
130 Возвращает size_ == 0
```

<a id="sym-1804814"></a>

## Eigen::MaxSizeVector::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/MaxSizeVector.h, строка 133 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T * Eigen::MaxSizeVector::data()
```

AST · строки 133–133

```
133 Возвращает data_
```

<a id="sym-1804815"></a>

## Eigen::MaxSizeVector::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/MaxSizeVector.h, строка 136 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const T * Eigen::MaxSizeVector::data() const
```

AST · строки 136–136

```
136 Возвращает data_
```

<a id="sym-1804816"></a>

## Eigen::MaxSizeVector::begin

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/MaxSizeVector.h, строка 139 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T * Eigen::MaxSizeVector::begin()
```

AST · строки 139–139

```
139 Возвращает data_
```

<a id="sym-1804817"></a>

## Eigen::MaxSizeVector::end

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/MaxSizeVector.h, строка 142 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T * Eigen::MaxSizeVector::end()
```

AST · строки 142–142

```
142 Возвращает data_ + size_
```

<a id="sym-1804818"></a>

## Eigen::MaxSizeVector::begin

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/MaxSizeVector.h, строка 145 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const T * Eigen::MaxSizeVector::begin() const
```

AST · строки 145–145

```
145 Возвращает data_
```

<a id="sym-1804819"></a>

## Eigen::MaxSizeVector::end

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/util/MaxSizeVector.h, строка 148 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const T * Eigen::MaxSizeVector::end() const
```

AST · строки 148–148

```
148 Возвращает data_ + size_
```

<a id="sym-1804820"></a>

## Eigen::AutoDiffJacobian::AutoDiffJacobian

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffJacobian.h, строка 19 · function

```
Eigen::AutoDiffJacobian::AutoDiffJacobian()
```

AST · строки 19–19

```
19 Инициализирует — : Functor()
19 Пустое тело функции.
```

<a id="sym-1804821"></a>

## Eigen::AutoDiffJacobian::AutoDiffJacobian

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffJacobian.h, строка 20 · function

```
Eigen::AutoDiffJacobian::AutoDiffJacobian(const Functor & f)
```

AST · строки 20–20

```
20 Инициализирует — : Functor(f)
20 Пустое тело функции.
```

<a id="sym-1804822"></a>

## Eigen::AutoDiffJacobian::AutoDiffJacobian

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffJacobian.h, строка 25 · function

```
Eigen::AutoDiffJacobian::AutoDiffJacobian(const T &...Values)
```

AST · строки 25–25

```
25 Инициализирует — : Functor(Values...)
25 Пустое тело функции.
```

<a id="sym-1804823"></a>

## Eigen::AutoDiffJacobian::AutoDiffJacobian

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffJacobian.h, строка 28 · function

```
Eigen::AutoDiffJacobian::AutoDiffJacobian(const T0 & a0)
```

AST · строки 28–28

```
28 Инициализирует — : Functor(a0)
28 Пустое тело функции.
```

<a id="sym-1804824"></a>

## Eigen::AutoDiffJacobian::AutoDiffJacobian

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffJacobian.h, строка 30 · function

```
Eigen::AutoDiffJacobian::AutoDiffJacobian(const T0 & a0,const T1 & a1)
```

AST · строки 30–30

```
30 Инициализирует — : Functor(a0, a1)
30 Пустое тело функции.
```

<a id="sym-1804825"></a>

## Eigen::AutoDiffJacobian::AutoDiffJacobian

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffJacobian.h, строка 32 · function

```
Eigen::AutoDiffJacobian::AutoDiffJacobian(const T0 & a0,const T1 & a1,const T2 & a2)
```

AST · строки 32–32

```
32 Инициализирует — : Functor(a0, a1, a2)
32 Пустое тело функции.
```

<a id="sym-1804826"></a>

## Eigen::AutoDiffJacobian::operator () 

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffJacobian.h, строка 57 · function

```
EIGEN_STRONG_INLINE void Eigen::AutoDiffJacobian::operator () (const InputType & x,ValueType * v) const
```

AST с фрагментами · строки 57–60

```
59 Вызывает this->operator()(x, v, 0)
```

<a id="sym-1804827"></a>

## Eigen::AutoDiffJacobian::operator () 

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffJacobian.h, строка 62 · function

```
void Eigen::AutoDiffJacobian::operator () (const InputType & x,ValueType * v,JacobianType * _jac,const ParamsType &...Params) const
```

AST · строки 62–103

```
68 Вызывает eigen_assert(v!=0)
70 Если (!_jac)
72   Ветка препроцессора — #if EIGEN_HAS_VARIADIC_TEMPLATES
73     Вызывает Functor::operator()(x, v, Params...)
74     Ветка препроцессора — #else
75       Вызывает Functor::operator()(x, v)
77   Завершает вызов без значения
80 Объявляет — JacobianType& jac = *_jac;
82 Объявляет — ActiveInput ax = x.template cast<ActiveScalar>();
83 Объявляет — ActiveValue av(jac.rows());
85 Если (InputsAtCompileTime==Dynamic)
86   Цикл — for (Index j=0; j<jac.rows(); j++)
87     Вызывает av[j].derivatives().resize(x.rows())
89 Цикл — for (Index i=0; i<jac.cols(); i++)
90   Записывает в ax[i].derivatives() значение DerivativeType::Unit(x.rows(),i)
92 Ветка препроцессора — #if EIGEN_HAS_VARIADIC_TEMPLATES
93   Вызывает Functor::operator()(ax, &av, Params...)
94   Ветка препроцессора — #else
95     Вызывает Functor::operator()(ax, &av)
98 Цикл — for (Index i=0; i<jac.rows(); i++)
100   Записывает в (*v)[i] значение av[i].value()
101   Записывает в jac.row(i) значение av[i].derivatives()
```

<a id="sym-1804828"></a>

## Eigen::internal::make_coherent_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 19 · function

```
void Eigen::internal::make_coherent_impl::run(A &,B &)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1804829"></a>

## Eigen::internal::make_coherent

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 24 · function

```
void Eigen::internal::make_coherent(const A & a,const B & b)
```

AST · строки 24–27

```
26 Вызывает make_coherent_impl<A,B>::run(a.const_cast_derived(), b.const_cast_derived())
```

<a id="sym-1804830"></a>

## Eigen::MakeAutoDiffScalar

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 36 · function

```
AutoDiffScalar<NewDerType> Eigen::MakeAutoDiffScalar(const typename NewDerType::Scalar & value,const NewDerType & der)
```

AST · строки 36–38

```
37 Возвращает AutoDiffScalar<NewDerType>(value,der)
```

<a id="sym-1804831"></a>

## Eigen::AutoDiffScalar::AutoDiffScalar

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 84 · function

```
Eigen::AutoDiffScalar::AutoDiffScalar()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1804832"></a>

## Eigen::AutoDiffScalar::AutoDiffScalar

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 88 · function

```
Eigen::AutoDiffScalar::AutoDiffScalar(const Scalar & value,int nbDer,int derNumber)
```

AST · строки 88–92

```
89 Инициализирует — : m_value(value), m_derivatives(DerType::Zero(nbDer))
91 Записывает в m_derivatives.coeffRef(derNumber) значение Scalar(1)
```

<a id="sym-1804833"></a>

## Eigen::AutoDiffScalar::AutoDiffScalar

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 96 · function

```
Eigen::AutoDiffScalar::AutoDiffScalar(const Real & value)
```

AST · строки 96–101

```
97 Инициализирует — : m_value(value)
99 Если (m_derivatives.size()>0)
100   Вызывает m_derivatives.setZero()
```

<a id="sym-1804834"></a>

## Eigen::AutoDiffScalar::AutoDiffScalar

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 104 · function

```
Eigen::AutoDiffScalar::AutoDiffScalar(const Scalar & value,const DerType & der)
```

AST · строки 104–106

```
105 Инициализирует — : m_value(value), m_derivatives(der)
106 Пустое тело функции.
```

<a id="sym-1804835"></a>

## Eigen::AutoDiffScalar::AutoDiffScalar

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 109 · function

```
Eigen::AutoDiffScalar::AutoDiffScalar(const AutoDiffScalar<OtherDerType> & other,typename internal::enable_if<internal::is_same<Scalar,typename internal::traits<typename internal::remove_all<OtherDerType>::type>::Scalar>::value && internal::is_convertible<OtherDerType,DerType>::value,void * >::type=0)
```

AST · строки 109–117

```
116 Инициализирует — : m_value(other.value()), m_derivatives(other.derivatives())
117 Пустое тело функции.
```

<a id="sym-1804836"></a>

## Eigen::operator <<

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 119 · function

```
std::ostream & Eigen::operator <<(std::ostream & s,const AutoDiffScalar & a)
```

Границы Ctags · строки 119–122

```
121 Возвращает s << a.value()
```

<a id="sym-1804837"></a>

## Eigen::AutoDiffScalar::AutoDiffScalar

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 124 · function

```
Eigen::AutoDiffScalar::AutoDiffScalar(const AutoDiffScalar & other)
```

AST · строки 124–126

```
125 Инициализирует — : m_value(other.value()), m_derivatives(other.derivatives())
126 Пустое тело функции.
```

<a id="sym-1804838"></a>

## Eigen::AutoDiffScalar::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 129 · function

```
AutoDiffScalar & Eigen::AutoDiffScalar::operator =(const AutoDiffScalar<OtherDerType> & other)
```

Границы Ctags · строки 129–134

```
131 Записывает в m_value значение other.value()
132 Записывает в m_derivatives значение other.derivatives()
133 Возвращает *this
```

<a id="sym-1804839"></a>

## Eigen::AutoDiffScalar::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 136 · function

```
AutoDiffScalar & Eigen::AutoDiffScalar::operator =(const AutoDiffScalar & other)
```

Границы Ctags · строки 136–141

```
138 Записывает в m_value значение other.value()
139 Записывает в m_derivatives значение other.derivatives()
140 Возвращает *this
```

<a id="sym-1804840"></a>

## Eigen::AutoDiffScalar::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 143 · function

```
AutoDiffScalar & Eigen::AutoDiffScalar::operator =(const Scalar & other)
```

Границы Ctags · строки 143–149

```
145 Записывает в m_value значение other
146 Если (m_derivatives.size()>0)
147   Вызывает m_derivatives.setZero()
148 Возвращает *this
```

<a id="sym-1804841"></a>

## Eigen::AutoDiffScalar::value

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 154 · function

```
const Scalar & Eigen::AutoDiffScalar::value() const
```

Границы Ctags · строки 154–154

```
154 Возвращает m_value
```

<a id="sym-1804842"></a>

## Eigen::AutoDiffScalar::value

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 155 · function

```
Scalar & Eigen::AutoDiffScalar::value()
```

Границы Ctags · строки 155–155

```
155 Возвращает m_value
```

<a id="sym-1804843"></a>

## Eigen::AutoDiffScalar::derivatives

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 157 · function

```
const DerType & Eigen::AutoDiffScalar::derivatives() const
```

Границы Ctags · строки 157–157

```
157 Возвращает m_derivatives
```

<a id="sym-1804844"></a>

## Eigen::AutoDiffScalar::derivatives

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 158 · function

```
DerType & Eigen::AutoDiffScalar::derivatives()
```

Границы Ctags · строки 158–158

```
158 Возвращает m_derivatives
```

<a id="sym-1804845"></a>

## Eigen::AutoDiffScalar::operator <

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 160 · function

```
bool Eigen::AutoDiffScalar::operator <(const Scalar & other) const
```

Результат определяет оператор < для левого операнда m_value и правого операнда other.

AST · строки 160–160

```
160 Возвращает m_value < other
```

<a id="sym-1804846"></a>

## Eigen::AutoDiffScalar::operator <=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 161 · function

```
bool Eigen::AutoDiffScalar::operator <=(const Scalar & other) const
```

Результат определяет оператор <= для левого операнда m_value и правого операнда other.

AST · строки 161–161

```
161 Возвращает m_value <= other
```

<a id="sym-1804847"></a>

## Eigen::AutoDiffScalar::operator >

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 162 · function

```
bool Eigen::AutoDiffScalar::operator >(const Scalar & other) const
```

Результат определяет оператор > для левого операнда m_value и правого операнда other.

AST · строки 162–162

```
162 Возвращает m_value > other
```

<a id="sym-1804848"></a>

## Eigen::AutoDiffScalar::operator >=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 163 · function

```
bool Eigen::AutoDiffScalar::operator >=(const Scalar & other) const
```

Результат определяет оператор >= для левого операнда m_value и правого операнда other.

AST · строки 163–163

```
163 Возвращает m_value >= other
```

<a id="sym-1804849"></a>

## Eigen::AutoDiffScalar::operator ==

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 164 · function

```
bool Eigen::AutoDiffScalar::operator ==(const Scalar & other) const
```

Результат определяет оператор == для левого операнда m_value и правого операнда other.

AST · строки 164–164

```
164 Возвращает m_value == other
```

<a id="sym-1804850"></a>

## Eigen::AutoDiffScalar::operator !=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 165 · function

```
bool Eigen::AutoDiffScalar::operator !=(const Scalar & other) const
```

Результат определяет оператор != для левого операнда m_value и правого операнда other.

AST · строки 165–165

```
165 Возвращает m_value != other
```

<a id="sym-1804851"></a>

## Eigen::operator <

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 167 · function

```
bool Eigen::operator <(const Scalar & a,const AutoDiffScalar & b)
```

AST · строки 167–167

```
167 Возвращает a < b.value()
```

<a id="sym-1804852"></a>

## Eigen::operator <=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 168 · function

```
bool Eigen::operator <=(const Scalar & a,const AutoDiffScalar & b)
```

AST · строки 168–168

```
168 Возвращает a <= b.value()
```

<a id="sym-1804853"></a>

## Eigen::operator >

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 169 · function

```
bool Eigen::operator >(const Scalar & a,const AutoDiffScalar & b)
```

AST · строки 169–169

```
169 Возвращает a > b.value()
```

<a id="sym-1804854"></a>

## Eigen::operator >=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 170 · function

```
bool Eigen::operator >=(const Scalar & a,const AutoDiffScalar & b)
```

AST · строки 170–170

```
170 Возвращает a >= b.value()
```

<a id="sym-1804855"></a>

## Eigen::operator ==

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 171 · function

```
bool Eigen::operator ==(const Scalar & a,const AutoDiffScalar & b)
```

AST · строки 171–171

```
171 Возвращает a == b.value()
```

<a id="sym-1804856"></a>

## Eigen::operator !=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 172 · function

```
bool Eigen::operator !=(const Scalar & a,const AutoDiffScalar & b)
```

AST · строки 172–172

```
172 Возвращает a != b.value()
```

<a id="sym-1804857"></a>

## Eigen::AutoDiffScalar::operator <

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 174 · function

```
bool Eigen::AutoDiffScalar::operator <(const AutoDiffScalar<OtherDerType> & b) const
```

AST · строки 174–174

```
174 Возвращает m_value < b.value()
```

<a id="sym-1804858"></a>

## Eigen::AutoDiffScalar::operator <=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 175 · function

```
bool Eigen::AutoDiffScalar::operator <=(const AutoDiffScalar<OtherDerType> & b) const
```

AST · строки 175–175

```
175 Возвращает m_value <= b.value()
```

<a id="sym-1804859"></a>

## Eigen::AutoDiffScalar::operator >

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 176 · function

```
bool Eigen::AutoDiffScalar::operator >(const AutoDiffScalar<OtherDerType> & b) const
```

AST · строки 176–176

```
176 Возвращает m_value > b.value()
```

<a id="sym-1804860"></a>

## Eigen::AutoDiffScalar::operator >=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 177 · function

```
bool Eigen::AutoDiffScalar::operator >=(const AutoDiffScalar<OtherDerType> & b) const
```

AST · строки 177–177

```
177 Возвращает m_value >= b.value()
```

<a id="sym-1804861"></a>

## Eigen::AutoDiffScalar::operator ==

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 178 · function

```
bool Eigen::AutoDiffScalar::operator ==(const AutoDiffScalar<OtherDerType> & b) const
```

AST · строки 178–178

```
178 Возвращает m_value == b.value()
```

<a id="sym-1804862"></a>

## Eigen::AutoDiffScalar::operator !=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 179 · function

```
bool Eigen::AutoDiffScalar::operator !=(const AutoDiffScalar<OtherDerType> & b) const
```

AST · строки 179–179

```
179 Возвращает m_value != b.value()
```

<a id="sym-1804863"></a>

## Eigen::AutoDiffScalar::operator +

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 181 · function

```
const AutoDiffScalar<DerType &> Eigen::AutoDiffScalar::operator +(const Scalar & other) const
```

AST · строки 181–184

```
183 Возвращает AutoDiffScalar<DerType&>(m_value + other, m_derivatives)
```

<a id="sym-1804864"></a>

## Eigen::operator +

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 186 · function

```
const AutoDiffScalar<DerType &> Eigen::operator +(const Scalar & a,const AutoDiffScalar & b)
```

AST · строки 186–189

```
188 Возвращает AutoDiffScalar<DerType&>(a + b.value(), b.derivatives())
```

<a id="sym-1804865"></a>

## Eigen::AutoDiffScalar::operator +=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 201 · function

```
AutoDiffScalar & Eigen::AutoDiffScalar::operator +=(const Scalar & other)
```

Границы Ctags · строки 201–205

```
203 Обновляет value() операцией += с other
204 Возвращает *this
```

<a id="sym-1804866"></a>

## Eigen::AutoDiffScalar::operator +

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 209 · function

```
const AutoDiffScalar<CwiseBinaryOp<internal::scalar_sum_op<Scalar>,const DerType,const typename internal::remove_all<OtherDerType>::type>> Eigen::AutoDiffScalar::operator +(const AutoDiffScalar<OtherDerType> & other) const
```

AST · строки 209–215

```
211 Вызывает internal::make_coherent(m_derivatives, other.derivatives())
212 Возвращает AutoDiffScalar<CwiseBinaryOp<internal::scalar_sum_op<Scalar>,const DerType,const typename internal::remove_all<OtherDerType>::type> >( m_value + other.value(), m_derivatives + other.derivatives())
```

<a id="sym-1804867"></a>

## Eigen::AutoDiffScalar::operator +=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 219 · function

```
AutoDiffScalar & Eigen::AutoDiffScalar::operator +=(const AutoDiffScalar<OtherDerType> & other)
```

AST · строки 219–223

```
221 Записывает в (*this) значение (*this) + other
222 Возвращает *this
```

<a id="sym-1804868"></a>

## Eigen::AutoDiffScalar::operator -

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 225 · function

```
const AutoDiffScalar<DerType &> Eigen::AutoDiffScalar::operator -(const Scalar & b) const
```

AST · строки 225–228

```
227 Возвращает AutoDiffScalar<DerType&>(m_value - b, m_derivatives)
```

<a id="sym-1804869"></a>

## Eigen::operator -

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 231 · function

```
const AutoDiffScalar<CwiseUnaryOp<internal::scalar_opposite_op<Scalar>,const DerType>> Eigen::operator -(const Scalar & a,const AutoDiffScalar & b)
```

AST · строки 231–235

```
233 Возвращает AutoDiffScalar<CwiseUnaryOp<internal::scalar_opposite_op<Scalar>, const DerType> > (a - b.value(), -b.derivatives())
```

<a id="sym-1804870"></a>

## Eigen::AutoDiffScalar::operator -=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 237 · function

```
AutoDiffScalar & Eigen::AutoDiffScalar::operator -=(const Scalar & other)
```

Границы Ctags · строки 237–241

```
239 Обновляет value() операцией -= с other
240 Возвращает *this
```

<a id="sym-1804871"></a>

## Eigen::AutoDiffScalar::operator -

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 245 · function

```
const AutoDiffScalar<CwiseBinaryOp<internal::scalar_difference_op<Scalar>,const DerType,const typename internal::remove_all<OtherDerType>::type>> Eigen::AutoDiffScalar::operator -(const AutoDiffScalar<OtherDerType> & other) const
```

AST · строки 245–251

```
247 Вызывает internal::make_coherent(m_derivatives, other.derivatives())
248 Возвращает AutoDiffScalar<CwiseBinaryOp<internal::scalar_difference_op<Scalar>, const DerType,const typename internal::remove_all<OtherDerType>::type> >( m_value - other.value(), m_derivatives - other.derivatives())
```

<a id="sym-1804872"></a>

## Eigen::AutoDiffScalar::operator -=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 255 · function

```
AutoDiffScalar & Eigen::AutoDiffScalar::operator -=(const AutoDiffScalar<OtherDerType> & other)
```

AST · строки 255–259

```
257 Записывает в *this значение *this - other
258 Возвращает *this
```

<a id="sym-1804873"></a>

## Eigen::AutoDiffScalar::operator -

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 262 · function

```
const AutoDiffScalar<CwiseUnaryOp<internal::scalar_opposite_op<Scalar>,const DerType>> Eigen::AutoDiffScalar::operator -() const
```

AST · строки 262–267

```
264 Возвращает AutoDiffScalar<CwiseUnaryOp<internal::scalar_opposite_op<Scalar>, const DerType> >( -m_value, -m_derivatives)
```

<a id="sym-1804874"></a>

## Eigen::AutoDiffScalar::operator *

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 270 · function

```
const AutoDiffScalar<EIGEN_EXPR_BINARYOP_SCALAR_RETURN_TYPE (DerType,Scalar,product)> Eigen::AutoDiffScalar::operator *(const Scalar & other) const
```

Возвращает результат MakeAutoDiffScalar с аргументами m_value * other, m_derivatives * other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает MakeAutoDiffScalar(m_value * other, m_derivatives * other)
```

<a id="sym-1804875"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 276 · function

```
const AutoDiffScalar<EIGEN_EXPR_BINARYOP_SCALAR_RETURN_TYPE (DerType,Scalar,product)> Eigen::operator *(const Scalar & other,const AutoDiffScalar & a)
```

AST · строки 276–279

```
278 Возвращает MakeAutoDiffScalar(a.value() * other, a.derivatives() * other)
```

<a id="sym-1804876"></a>

## Eigen::AutoDiffScalar::operator /

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 298 · function

```
const AutoDiffScalar<EIGEN_EXPR_BINARYOP_SCALAR_RETURN_TYPE (DerType,Scalar,product)> Eigen::AutoDiffScalar::operator /(const Scalar & other) const
```

AST · строки 298–301

```
300 Возвращает MakeAutoDiffScalar(m_value / other, (m_derivatives * (Scalar(1)/other)))
```

<a id="sym-1804877"></a>

## Eigen::operator /

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 304 · function

```
const AutoDiffScalar<EIGEN_EXPR_BINARYOP_SCALAR_RETURN_TYPE (DerType,Scalar,product)> Eigen::operator /(const Scalar & other,const AutoDiffScalar & a)
```

AST · строки 304–307

```
306 Возвращает MakeAutoDiffScalar(other / a.value(), a.derivatives() * (Scalar(-other) / (a.value()*a.value())))
```

<a id="sym-1804878"></a>

## Eigen::AutoDiffScalar::operator /

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 330 · function

```
const AutoDiffScalar<EIGEN_EXPR_BINARYOP_SCALAR_RETURN_TYPE (CwiseBinaryOp<internal::scalar_difference_op<Scalar> EIGEN_COMMA const EIGEN_EXPR_BINARYOP_SCALAR_RETURN_TYPE (DerType,Scalar,product)EIGEN_COMMA const EIGEN_EXPR_BINARYOP_SCALAR_RETURN_TYPE (typename internal::remove_all<OtherDerType>::type,Scalar,product)>,Scalar,product)> Eigen::AutoDiffScalar::operator /(const AutoDiffScalar<OtherDerType> & other) const
```

AST · строки 330–337

```
332 Вызывает internal::make_coherent(m_derivatives, other.derivatives())
333 Возвращает MakeAutoDiffScalar( m_value / other.value(), ((m_derivatives * other.value()) - (other.derivatives() * m_value)) * (Scalar(1)/(other.value()*other.value())))
```

<a id="sym-1804879"></a>

## Eigen::AutoDiffScalar::operator *

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 343 · function

```
const AutoDiffScalar<CwiseBinaryOp<internal::scalar_sum_op<Scalar>,const EIGEN_EXPR_BINARYOP_SCALAR_RETURN_TYPE (DerType,Scalar,product),const EIGEN_EXPR_BINARYOP_SCALAR_RETURN_TYPE (typename internal::remove_all<OtherDerType>::type,Scalar,product)>> Eigen::AutoDiffScalar::operator *(const AutoDiffScalar<OtherDerType> & other) const
```

AST · строки 343–349

```
345 Вызывает internal::make_coherent(m_derivatives, other.derivatives())
346 Возвращает MakeAutoDiffScalar( m_value * other.value(), (m_derivatives * other.value()) + (other.derivatives() * m_value))
```

<a id="sym-1804880"></a>

## Eigen::AutoDiffScalar::operator *=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 351 · function

```
AutoDiffScalar & Eigen::AutoDiffScalar::operator *=(const Scalar & other)
```

Границы Ctags · строки 351–355

```
353 Записывает в *this значение *this * other
354 Возвращает *this
```

<a id="sym-1804881"></a>

## Eigen::AutoDiffScalar::operator *=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 358 · function

```
AutoDiffScalar & Eigen::AutoDiffScalar::operator *=(const AutoDiffScalar<OtherDerType> & other)
```

Границы Ctags · строки 358–362

```
360 Записывает в *this значение *this * other
361 Возвращает *this
```

<a id="sym-1804882"></a>

## Eigen::AutoDiffScalar::operator /=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 364 · function

```
AutoDiffScalar & Eigen::AutoDiffScalar::operator /=(const Scalar & other)
```

Границы Ctags · строки 364–368

```
366 Записывает в *this значение *this / other
367 Возвращает *this
```

<a id="sym-1804883"></a>

## Eigen::AutoDiffScalar::operator /=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 371 · function

```
AutoDiffScalar & Eigen::AutoDiffScalar::operator /=(const AutoDiffScalar<OtherDerType> & other)
```

Границы Ctags · строки 371–375

```
373 Записывает в *this значение *this / other
374 Возвращает *this
```

<a id="sym-1804884"></a>

## Eigen::internal::auto_diff_special_op::derived

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 404 · function

```
const AutoDiffScalar<DerivativeType> & Eigen::internal::auto_diff_special_op::derived() const
```

Границы Ctags · строки 404–404

```
404 Возвращает *static_cast<const AutoDiffScalar<DerivativeType>*>(this)
```

<a id="sym-1804885"></a>

## Eigen::internal::auto_diff_special_op::derived

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 405 · function

```
AutoDiffScalar<DerivativeType> & Eigen::internal::auto_diff_special_op::derived()
```

Границы Ctags · строки 405–405

```
405 Возвращает *static_cast<AutoDiffScalar<DerivativeType>*>(this)
```

<a id="sym-1804886"></a>

## Eigen::internal::auto_diff_special_op::operator +

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 408 · function

```
const AutoDiffScalar<DerType &> Eigen::internal::auto_diff_special_op::operator +(const Real & other) const
```

AST · строки 408–411

```
410 Возвращает AutoDiffScalar<DerType&>(derived().value() + other, derived().derivatives())
```

<a id="sym-1804887"></a>

## Eigen::internal::operator +

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 413 · function

```
const AutoDiffScalar<DerType &> Eigen::internal::operator +(const Real & a,const AutoDiffScalar<DerivativeType> & b)
```

AST · строки 413–416

```
415 Возвращает AutoDiffScalar<DerType&>(a + b.value(), b.derivatives())
```

<a id="sym-1804888"></a>

## Eigen::internal::auto_diff_special_op::operator +=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 418 · function

```
AutoDiffScalar<DerivativeType> & Eigen::internal::auto_diff_special_op::operator +=(const Real & other)
```

Границы Ctags · строки 418–422

```
420 Обновляет derived().value() операцией += с other
421 Возвращает derived()
```

<a id="sym-1804889"></a>

## Eigen::internal::auto_diff_special_op::operator *

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 426 · function

```
const AutoDiffScalar<typename CwiseUnaryOp<bind2nd_op<scalar_product_op<Scalar,Real>>,DerType>::Type> Eigen::internal::auto_diff_special_op::operator *(const Real & other) const
```

AST · строки 426–431

```
428 Возвращает AutoDiffScalar<typename CwiseUnaryOp<bind2nd_op<scalar_product_op<Scalar,Real> >, DerType>::Type >( derived().value() * other, derived().derivatives() * other)
```

<a id="sym-1804890"></a>

## Eigen::internal::operator *

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 434 · function

```
const AutoDiffScalar<typename CwiseUnaryOp<bind1st_op<scalar_product_op<Real,Scalar>>,DerType>::Type> Eigen::internal::operator *(const Real & other,const AutoDiffScalar<DerivativeType> & a)
```

AST · строки 434–439

```
436 Возвращает AutoDiffScalar<typename CwiseUnaryOp<bind1st_op<scalar_product_op<Real,Scalar> >, DerType>::Type >( a.value() * other, a.derivatives() * other)
```

<a id="sym-1804891"></a>

## Eigen::internal::auto_diff_special_op::operator *=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 441 · function

```
AutoDiffScalar<DerivativeType> & Eigen::internal::auto_diff_special_op::operator *=(const Scalar & other)
```

Границы Ctags · строки 441–445

```
443 Записывает в *this значение *this * other
444 Возвращает derived()
```

<a id="sym-1804892"></a>

## Eigen::internal::auto_diff_special_op::operator *

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 451 · prototype

```
void Eigen::internal::auto_diff_special_op::operator *() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1804893"></a>

## Eigen::internal::auto_diff_special_op::operator -

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 452 · prototype

```
void Eigen::internal::auto_diff_special_op::operator -() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1804894"></a>

## Eigen::internal::auto_diff_special_op::operator +

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 453 · prototype

```
void Eigen::internal::auto_diff_special_op::operator +() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1804895"></a>

## Eigen::internal::make_coherent_expression

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 457 · function

```
void Eigen::internal::make_coherent_expression(CwiseBinaryOp<BinOp,A,B> xpr,const RefType & ref)
```

AST · строки 457–461

```
459 Вызывает make_coherent(xpr.const_cast_derived().lhs(), ref)
460 Вызывает make_coherent(xpr.const_cast_derived().rhs(), ref)
```

<a id="sym-1804896"></a>

## Eigen::internal::make_coherent_expression

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 464 · function

```
void Eigen::internal::make_coherent_expression(const CwiseUnaryOp<UnaryOp,A> & xpr,const RefType & ref)
```

AST · строки 464–467

```
466 Вызывает make_coherent(xpr.nestedExpression().const_cast_derived(), ref)
```

<a id="sym-1804897"></a>

## Eigen::internal::make_coherent_expression

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 471 · function

```
void Eigen::internal::make_coherent_expression(const CwiseNullaryOp<UnaryOp,A> &,const RefType &)
```

AST · строки 471–472

```
472 Пустое тело функции.
```

<a id="sym-1804898"></a>

## Eigen::internal::make_coherent_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 477 · function

```
void Eigen::internal::make_coherent_impl::run(A & a,B & b)
```

AST · строки 477–487

```
478 Если ((A_Rows==Dynamic || A_Cols==Dynamic) && (a.size()==0))
480   Вызывает a.resize(b.size())
481   Вызывает a.setZero()
483 Иначе
483   Если (B::SizeAtCompileTime==Dynamic && a.size()!=0 && b.size()==0)
485     Вызывает make_coherent_expression(b,a)
```

<a id="sym-1804899"></a>

## Eigen::internal::make_coherent_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 493 · function

```
void Eigen::internal::make_coherent_impl::run(A & a,B & b)
```

AST · строки 493–503

```
494 Если ((B_Rows==Dynamic || B_Cols==Dynamic) && (b.size()==0))
496   Вызывает b.resize(a.size())
497   Вызывает b.setZero()
499 Иначе
499   Если (A::SizeAtCompileTime==Dynamic && b.size()!=0 && a.size()==0)
501     Вызывает make_coherent_expression(a,b)
```

<a id="sym-1804900"></a>

## Eigen::internal::make_coherent_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 512 · function

```
void Eigen::internal::make_coherent_impl::run(A & a,B & b)
```

AST · строки 512–523

```
513 Если ((A_Rows==Dynamic || A_Cols==Dynamic) && (a.size()==0))
515   Вызывает a.resize(b.size())
516   Вызывает a.setZero()
518 Иначе
518   Если ((B_Rows==Dynamic || B_Cols==Dynamic) && (b.size()==0))
520     Вызывает b.resize(a.size())
521     Вызывает b.setZero()
```

<a id="sym-1804901"></a>

## Eigen::conj

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 574 · function

```
const AutoDiffScalar<DerType> & Eigen::conj(const AutoDiffScalar<DerType> & x)
```

Границы Ctags · строки 574–574

```
574 Возвращает x
```

<a id="sym-1804902"></a>

## Eigen::real

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 576 · function

```
const AutoDiffScalar<DerType> & Eigen::real(const AutoDiffScalar<DerType> & x)
```

Границы Ctags · строки 576–576

```
576 Возвращает x
```

<a id="sym-1804903"></a>

## Eigen::imag

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 578 · function

```
DerType::Scalar Eigen::imag(const AutoDiffScalar<DerType> &)
```

AST · строки 578–578

```
578 Возвращает 0.
```

<a id="sym-1804904"></a>

## Eigen::CleanedUpDerType::type

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 580 · function

```
meta:typename Eigen::CleanedUpDerType::type(min)
```

Границы Ctags · строки 580–583

```
581 Операция — typedef typename CleanedUpDerType<DerType>::type ADS;
582 Возвращает (x <= y ? ADS(x) : ADS(y))
```

<a id="sym-1804905"></a>

## Eigen::CleanedUpDerType::type

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 585 · function

```
meta:typename Eigen::CleanedUpDerType::type(max)
```

Границы Ctags · строки 585–588

```
586 Операция — typedef typename CleanedUpDerType<DerType>::type ADS;
587 Возвращает (x >= y ? ADS(x) : ADS(y))
```

<a id="sym-1804906"></a>

## Eigen::CleanedUpDerType::type

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 590 · function

```
meta:typename Eigen::CleanedUpDerType::type(min)
```

Границы Ctags · строки 590–593

```
591 Операция — typedef typename CleanedUpDerType<DerType>::type ADS;
592 Возвращает (x < y ? ADS(x) : ADS(y))
```

<a id="sym-1804907"></a>

## Eigen::CleanedUpDerType::type

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 595 · function

```
meta:typename Eigen::CleanedUpDerType::type(max)
```

Границы Ctags · строки 595–598

```
596 Операция — typedef typename CleanedUpDerType<DerType>::type ADS;
597 Возвращает (x > y ? ADS(x) : ADS(y))
```

<a id="sym-1804908"></a>

## Eigen::CleanedUpDerType::type

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 600 · function

```
meta:typename Eigen::CleanedUpDerType::type(min)
```

Границы Ctags · строки 600–602

```
601 Возвращает (x.value() < y.value() ? x : y)
```

<a id="sym-1804909"></a>

## Eigen::CleanedUpDerType::type

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 604 · function

```
meta:typename Eigen::CleanedUpDerType::type(max)
```

Границы Ctags · строки 604–606

```
605 Возвращает (x.value() >= y.value() ? x : y)
```

<a id="sym-1804910"></a>

## Eigen::EIGEN_AUTODIFF_DECLARE_GLOBAL_UNARY

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 617 · function

```
Eigen::EIGEN_AUTODIFF_DECLARE_GLOBAL_UNARY(sqrt,using std::sqrt;Scalar sqrtx=sqrt (x.value ());return Eigen::MakeAutoDiffScalar (sqrtx,x.derivatives ()* (Scalar (0.5)/sqrtx));)
```

Границы Ctags · строки 617–649

```
646 Объявляет — using namespace Eigen;
647 Объявляет — using std::pow;
648 Возвращает Eigen::MakeAutoDiffScalar(pow(x.value(),y), x.derivatives() * (y * pow(x.value(),y-1)))
```

<a id="sym-1804911"></a>

## Eigen::atan2

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffScalar.h, строка 654 · function

```
const AutoDiffScalar<Matrix<typename internal::traits<typename internal::remove_all<DerTypeA>::type>::Scalar,Dynamic,1>> Eigen::atan2(const AutoDiffScalar<DerTypeA> & a,const AutoDiffScalar<DerTypeB> & b)
```

AST · строки 654–668

```
656 Объявляет — using std::atan2;
657 Операция — typedef typename internal::traits<typename internal::remove_all<DerTypeA>::type>::Scalar Scalar;
658 Операция — typedef AutoDiffScalar<Matrix<Scalar,Dynamic,1> > PlainADS;
659 Объявляет — PlainADS ret;
660 Записывает в ret.value() значение atan2(a.value(), b.value())
662 Объявляет — Scalar squared_hypot = a.value() * a.value() + b.value() * b.value();
665 Записывает в ret.derivatives() значение (a.derivatives() * b.value() - a.value() * b.derivatives()) / squared_hypot
667 Возвращает ret
```

<a id="sym-1804912"></a>

## Eigen::AutoDiffVector::AutoDiffVector

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 43 · function

```
Eigen::AutoDiffVector::AutoDiffVector()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1804913"></a>

## Eigen::AutoDiffVector::AutoDiffVector

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 45 · function

```
Eigen::AutoDiffVector::AutoDiffVector(const ValueType & values)
```

AST · строки 45–49

```
46 Инициализирует — : m_values(values)
48 Вызывает m_jacobian.setZero()
```

<a id="sym-1804914"></a>

## Eigen::AutoDiffVector::operator [] 

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 52 · function

```
CoeffType Eigen::AutoDiffVector::operator [] (Index i)
```

AST · строки 52–52

```
52 Возвращает CoeffType(m_values[i], m_jacobian.col(i))
```

<a id="sym-1804915"></a>

## Eigen::AutoDiffVector::operator [] 

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 53 · function

```
const CoeffType Eigen::AutoDiffVector::operator [] (Index i) const
```

AST · строки 53–53

```
53 Возвращает CoeffType(m_values[i], m_jacobian.col(i))
```

<a id="sym-1804916"></a>

## Eigen::AutoDiffVector::operator () 

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 55 · function

```
CoeffType Eigen::AutoDiffVector::operator () (Index i)
```

AST · строки 55–55

```
55 Возвращает CoeffType(m_values[i], m_jacobian.col(i))
```

<a id="sym-1804917"></a>

## Eigen::AutoDiffVector::operator () 

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 56 · function

```
const CoeffType Eigen::AutoDiffVector::operator () (Index i) const
```

AST · строки 56–56

```
56 Возвращает CoeffType(m_values[i], m_jacobian.col(i))
```

<a id="sym-1804918"></a>

## Eigen::AutoDiffVector::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 58 · function

```
CoeffType Eigen::AutoDiffVector::coeffRef(Index i)
```

AST · строки 58–58

```
58 Возвращает CoeffType(m_values[i], m_jacobian.col(i))
```

<a id="sym-1804919"></a>

## Eigen::AutoDiffVector::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 59 · function

```
const CoeffType Eigen::AutoDiffVector::coeffRef(Index i) const
```

AST · строки 59–59

```
59 Возвращает CoeffType(m_values[i], m_jacobian.col(i))
```

<a id="sym-1804920"></a>

## Eigen::AutoDiffVector::size

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 61 · function

```
Index Eigen::AutoDiffVector::size() const
```

Возвращает результат m_values.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает m_values.size()
```

<a id="sym-1804921"></a>

## Eigen::AutoDiffVector::sum

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 64 · function

```
Scalar Eigen::AutoDiffVector::sum() const
```

AST · строки 64–64

```
64 Возвращает Scalar(m_values.sum(), m_jacobian.rowwise().sum())
```

<a id="sym-1804922"></a>

## Eigen::AutoDiffVector::AutoDiffVector

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 67 · function

```
Eigen::AutoDiffVector::AutoDiffVector(const ValueType & values,const JacobianType & jac)
```

AST · строки 67–69

```
68 Инициализирует — : m_values(values), m_jacobian(jac)
69 Пустое тело функции.
```

<a id="sym-1804923"></a>

## Eigen::AutoDiffVector::AutoDiffVector

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 72 · function

```
Eigen::AutoDiffVector::AutoDiffVector(const AutoDiffVector<OtherValueType,OtherJacobianType> & other)
```

AST · строки 72–74

```
73 Инициализирует — : m_values(other.values()), m_jacobian(other.jacobian())
74 Пустое тело функции.
```

<a id="sym-1804924"></a>

## Eigen::AutoDiffVector::AutoDiffVector

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 76 · function

```
Eigen::AutoDiffVector::AutoDiffVector(const AutoDiffVector & other)
```

AST · строки 76–78

```
77 Инициализирует — : m_values(other.values()), m_jacobian(other.jacobian())
78 Пустое тело функции.
```

<a id="sym-1804925"></a>

## Eigen::AutoDiffVector::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 81 · function

```
AutoDiffVector & Eigen::AutoDiffVector::operator =(const AutoDiffVector<OtherValueType,OtherJacobianType> & other)
```

Границы Ctags · строки 81–86

```
83 Записывает в m_values значение other.values()
84 Записывает в m_jacobian значение other.jacobian()
85 Возвращает *this
```

<a id="sym-1804926"></a>

## Eigen::AutoDiffVector::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 88 · function

```
AutoDiffVector & Eigen::AutoDiffVector::operator =(const AutoDiffVector & other)
```

Границы Ctags · строки 88–93

```
90 Записывает в m_values значение other.values()
91 Записывает в m_jacobian значение other.jacobian()
92 Возвращает *this
```

<a id="sym-1804927"></a>

## Eigen::AutoDiffVector::values

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 95 · function

```
const ValueType & Eigen::AutoDiffVector::values() const
```

Границы Ctags · строки 95–95

```
95 Возвращает m_values
```

<a id="sym-1804928"></a>

## Eigen::AutoDiffVector::values

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 96 · function

```
ValueType & Eigen::AutoDiffVector::values()
```

Границы Ctags · строки 96–96

```
96 Возвращает m_values
```

<a id="sym-1804929"></a>

## Eigen::AutoDiffVector::jacobian

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 98 · function

```
const JacobianType & Eigen::AutoDiffVector::jacobian() const
```

Границы Ctags · строки 98–98

```
98 Возвращает m_jacobian
```

<a id="sym-1804930"></a>

## Eigen::AutoDiffVector::jacobian

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 99 · function

```
JacobianType & Eigen::AutoDiffVector::jacobian()
```

Границы Ctags · строки 99–99

```
99 Возвращает m_jacobian
```

<a id="sym-1804931"></a>

## Eigen::AutoDiffVector::operator +

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 105 · function

```
Eigen::AutoDiffVector::operator +(const AutoDiffVector<OtherValueType,OtherJacobianType> & other) const
```

AST · строки 105–112

```
107 Возвращает AutoDiffVector< typename MakeCwiseBinaryOp<internal::scalar_sum_op<BaseScalar>,ValueType,OtherValueType>::Type, typename MakeCwiseBinaryOp<internal::scalar_sum_op<BaseScalar>,JacobianType,OtherJacobianType>::Type >( m_values + other.values(), m_jacobian + other.jacobian())
```

<a id="sym-1804932"></a>

## Eigen::AutoDiffVector::operator +=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 116 · function

```
AutoDiffVector & Eigen::AutoDiffVector::operator +=(const AutoDiffVector<OtherValueType,OtherJacobianType> & other)
```

AST · строки 116–121

```
118 Обновляет m_values операцией += с other.values()
119 Обновляет m_jacobian операцией += с other.jacobian()
120 Возвращает *this
```

<a id="sym-1804933"></a>

## Eigen::AutoDiffVector::operator -

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 127 · function

```
Eigen::AutoDiffVector::operator -(const AutoDiffVector<OtherValueType,OtherJacobianType> & other) const
```

AST · строки 127–134

```
129 Возвращает AutoDiffVector< typename MakeCwiseBinaryOp<internal::scalar_difference_op<Scalar>,ValueType,OtherValueType>::Type, typename MakeCwiseBinaryOp<internal::scalar_difference_op<Scalar>,JacobianType,OtherJacobianType>::Type >( m_values - other.values(), m_jacobian - other.jacobian())
```

<a id="sym-1804934"></a>

## Eigen::AutoDiffVector::operator -=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 138 · function

```
AutoDiffVector & Eigen::AutoDiffVector::operator -=(const AutoDiffVector<OtherValueType,OtherJacobianType> & other)
```

AST · строки 138–143

```
140 Обновляет m_values операцией -= с other.values()
141 Обновляет m_jacobian операцией -= с other.jacobian()
142 Возвращает *this
```

<a id="sym-1804935"></a>

## Eigen::AutoDiffVector::operator -

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 148 · function

```
Eigen::AutoDiffVector::operator -() const
```

AST · строки 148–155

```
150 Возвращает AutoDiffVector< typename MakeCwiseUnaryOp<internal::scalar_opposite_op<Scalar>, ValueType>::Type, typename MakeCwiseUnaryOp<internal::scalar_opposite_op<Scalar>, JacobianType>::Type >( -m_values, -m_jacobian)
```

<a id="sym-1804936"></a>

## Eigen::AutoDiffVector::operator *

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 160 · function

```
Eigen::AutoDiffVector::operator *(const BaseScalar & other) const
```

AST · строки 160–167

```
162 Возвращает AutoDiffVector< typename MakeCwiseUnaryOp<internal::scalar_multiple_op<Scalar>, ValueType>::Type, typename MakeCwiseUnaryOp<internal::scalar_multiple_op<Scalar>, JacobianType>::Type >( m_values * other, m_jacobian * other)
```

<a id="sym-1804937"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 172 · function

```
Eigen::operator *(const Scalar & other,const AutoDiffVector & v)
```

AST · строки 172–179

```
174 Возвращает AutoDiffVector< typename MakeCwiseUnaryOp<internal::scalar_multiple_op<Scalar>, ValueType>::Type, typename MakeCwiseUnaryOp<internal::scalar_multiple_op<Scalar>, JacobianType>::Type >( v.values() * other, v.jacobian() * other)
```

<a id="sym-1804938"></a>

## Eigen::AutoDiffVector::operator *=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 198 · function

```
AutoDiffVector & Eigen::AutoDiffVector::operator *=(const Scalar & other)
```

Границы Ctags · строки 198–203

```
200 Обновляет m_values операцией *= с other
201 Обновляет m_jacobian операцией *= с other
202 Возвращает *this
```

<a id="sym-1804939"></a>

## Eigen::AutoDiffVector::operator *=

Source/ThirdParty/Eigen/unsupported/Eigen/src/AutoDiff/AutoDiffVector.h, строка 206 · function

```
AutoDiffVector & Eigen::AutoDiffVector::operator *=(const AutoDiffVector<OtherValueType,OtherJacobianType> & other)
```

Границы Ctags · строки 206–210

```
208 Записывает в *this значение *this * other
209 Возвращает *this
```

<a id="sym-1804940"></a>

## Eigen::internal::intersect_helper

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 19 · function

```
bool Eigen::internal::intersect_helper(const BVH & tree,Intersector & intersector,typename BVH::Index root)
```

AST · строки 19–43

```
21 Операция — typedef typename BVH::Index Index;
22 Операция — typedef typename BVH::VolumeIterator VolIter;
23 Операция — typedef typename BVH::ObjectIterator ObjIter;
25 Объявляет — VolIter vBegin = VolIter(), vEnd = VolIter();
26 Объявляет — ObjIter oBegin = ObjIter(), oEnd = ObjIter();
28 Объявляет — std::vector<Index> todo(1, root);
30 Цикл с условием — while(!todo.empty())
31   Вызывает tree.getChildren(todo.back(), vBegin, vEnd, oBegin, oEnd)
32   Вызывает todo.pop_back()
34   Цикл — for(; vBegin != vEnd; ++vBegin) //go through child volumes
35     Если (intersector.intersectVolume(tree.getVolume(*vBegin)))
36       Вызывает todo.push_back(*vBegin)
38   Цикл — for(; oBegin != oEnd; ++oBegin) //go through child objects
39     Если (intersector.intersectObject(*oBegin))
40       Возвращает true
42 Возвращает false
```

<a id="sym-1804941"></a>

## Eigen::internal::intersector_helper1::intersector_helper1

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 49 · function

```
Eigen::internal::intersector_helper1::intersector_helper1(const Object2 & inStored,Intersector & in)
```

AST · строки 49–49

```
49 Инициализирует — : stored(inStored), intersector(in)
49 Пустое тело функции.
```

<a id="sym-1804942"></a>

## Eigen::internal::intersector_helper1::intersectVolume

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 50 · function

```
bool Eigen::internal::intersector_helper1::intersectVolume(const Volume1 & vol)
```

Возвращает результат intersector.intersectVolumeObject с аргументами vol, stored. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает intersector.intersectVolumeObject(vol, stored)
```

<a id="sym-1804943"></a>

## Eigen::internal::intersector_helper1::intersectObject

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 51 · function

```
bool Eigen::internal::intersector_helper1::intersectObject(const Object1 & obj)
```

Возвращает результат intersector.intersectObjectObject с аргументами obj, stored. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает intersector.intersectObjectObject(obj, stored)
```

<a id="sym-1804944"></a>

## Eigen::internal::intersector_helper1::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 55 · prototype

```
intersector_helper1 & Eigen::internal::intersector_helper1::operator =(const intersector_helper1 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804945"></a>

## Eigen::internal::intersector_helper2::intersector_helper2

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 61 · function

```
Eigen::internal::intersector_helper2::intersector_helper2(const Object1 & inStored,Intersector & in)
```

AST · строки 61–61

```
61 Инициализирует — : stored(inStored), intersector(in)
61 Пустое тело функции.
```

<a id="sym-1804946"></a>

## Eigen::internal::intersector_helper2::intersectVolume

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 62 · function

```
bool Eigen::internal::intersector_helper2::intersectVolume(const Volume2 & vol)
```

Возвращает результат intersector.intersectObjectVolume с аргументами stored, vol. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает intersector.intersectObjectVolume(stored, vol)
```

<a id="sym-1804947"></a>

## Eigen::internal::intersector_helper2::intersectObject

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 63 · function

```
bool Eigen::internal::intersector_helper2::intersectObject(const Object2 & obj)
```

Возвращает результат intersector.intersectObjectObject с аргументами stored, obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает intersector.intersectObjectObject(stored, obj)
```

<a id="sym-1804948"></a>

## Eigen::internal::intersector_helper2::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 67 · prototype

```
intersector_helper2 & Eigen::internal::intersector_helper2::operator =(const intersector_helper2 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804949"></a>

## Eigen::BVIntersect

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 79 · function

```
void Eigen::BVIntersect(const BVH & tree,Intersector & intersector)
```

AST · строки 79–82

```
81 Вызывает internal::intersect_helper(tree, intersector, tree.getRootIndex())
```

<a id="sym-1804950"></a>

## Eigen::BVIntersect

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 93 · function

```
void Eigen::BVIntersect(const BVH1 & tree1,const BVH2 & tree2,Intersector & intersector)
```

AST · строки 93–143

```
95 Операция — typedef typename BVH1::Index Index1;
96 Операция — typedef typename BVH2::Index Index2;
97 Операция — typedef internal::intersector_helper1<typename BVH1::Volume, typename BVH1::Object, typename BVH2::Object, Intersector> Helper1;
98 Операция — typedef internal::intersector_helper2<typename BVH2::Volume, typename BVH2::Object, typename BVH1::Object, Intersector> Helper2;
99 Операция — typedef typename BVH1::VolumeIterator VolIter1;
100 Операция — typedef typename BVH1::ObjectIterator ObjIter1;
101 Операция — typedef typename BVH2::VolumeIterator VolIter2;
102 Операция — typedef typename BVH2::ObjectIterator ObjIter2;
104 Объявляет — VolIter1 vBegin1 = VolIter1(), vEnd1 = VolIter1();
105 Объявляет — ObjIter1 oBegin1 = ObjIter1(), oEnd1 = ObjIter1();
106 Объявляет — VolIter2 vBegin2 = VolIter2(), vEnd2 = VolIter2(), vCur2 = VolIter2();
107 Объявляет — ObjIter2 oBegin2 = ObjIter2(), oEnd2 = ObjIter2(), oCur2 = ObjIter2();
109 Объявляет — std::vector<std::pair<Index1, Index2> > todo(1, std::make_pair(tree1.getRootIndex(), tree2.getRootIndex()));
111 Цикл с условием — while(!todo.empty())
112   Вызывает tree1.getChildren(todo.back().first, vBegin1, vEnd1, oBegin1, oEnd1)
113   Вызывает tree2.getChildren(todo.back().second, vBegin2, vEnd2, oBegin2, oEnd2)
114   Вызывает todo.pop_back()
116   Цикл — for(; vBegin1 != vEnd1; ++vBegin1)
117     Объявляет — const typename BVH1::Volume &vol1 = tree1.getVolume(*vBegin1);
118     Цикл — for(vCur2 = vBegin2; vCur2 != vEnd2; ++vCur2)
119       Если (intersector.intersectVolumeVolume(vol1, tree2.getVolume(*vCur2)))
120         Вызывает todo.push_back(std::make_pair(*vBegin1, *vCur2))
123     Цикл — for(oCur2 = oBegin2; oCur2 != oEnd2; ++oCur2)
124       Объявляет — Helper1 helper(*oCur2, intersector);
125       Если (internal::intersect_helper(tree1, helper, *vBegin1))
126         Завершает вызов без значения
130   Цикл — for(; oBegin1 != oEnd1; ++oBegin1)
131     Цикл — for(vCur2 = vBegin2; vCur2 != vEnd2; ++vCur2)
132       Объявляет — Helper2 helper(*oBegin1, intersector);
133       Если (internal::intersect_helper(tree2, helper, *vCur2))
134         Завершает вызов без значения
137     Цикл — for(oCur2 = oBegin2; oCur2 != oEnd2; ++oCur2)
138       Если (intersector.intersectObjectObject(*oBegin1, *oCur2))
139         Завершает вызов без значения
```

<a id="sym-1804951"></a>

## Eigen::internal::minimize_helper

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 149 · function

```
Minimizer::Scalar Eigen::internal::minimize_helper(const BVH & tree,Minimizer & minimizer,typename BVH::Index root,typename Minimizer::Scalar minimum)
```

AST · строки 149–178

```
151 Операция — typedef typename Minimizer::Scalar Scalar;
152 Операция — typedef typename BVH::Index Index;
153 Операция — typedef std::pair<Scalar, Index> QueueElement;
154 Операция — typedef typename BVH::VolumeIterator VolIter;
155 Операция — typedef typename BVH::ObjectIterator ObjIter;
157 Объявляет — VolIter vBegin = VolIter(), vEnd = VolIter();
158 Объявляет — ObjIter oBegin = ObjIter(), oEnd = ObjIter();
159 Объявляет — std::priority_queue<QueueElement, std::vector<QueueElement>, std::greater<QueueElement> > todo;
161 Вызывает todo.push(std::make_pair(Scalar(), root))
163 Цикл с условием — while(!todo.empty())
164   Вызывает tree.getChildren(todo.top().second, vBegin, vEnd, oBegin, oEnd)
165   Вызывает todo.pop()
167   Цикл — for(; oBegin != oEnd; ++oBegin) //go through child objects
168     Записывает в minimum значение (std::min)(minimum, minimizer.minimumOnObject(*oBegin))
170   Цикл — for(; vBegin != vEnd; ++vBegin)
171     Объявляет — Scalar val = minimizer.minimumOnVolume(tree.getVolume(*vBegin));
172     Если (val < minimum)
173       Вызывает todo.push(std::make_pair(val, *vBegin))
177 Возвращает minimum
```

<a id="sym-1804952"></a>

## Eigen::internal::minimizer_helper1::minimizer_helper1

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 186 · function

```
Eigen::internal::minimizer_helper1::minimizer_helper1(const Object2 & inStored,Minimizer & m)
```

AST · строки 186–186

```
186 Инициализирует — : stored(inStored), minimizer(m)
186 Пустое тело функции.
```

<a id="sym-1804953"></a>

## Eigen::internal::minimizer_helper1::minimumOnVolume

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 187 · function

```
Scalar Eigen::internal::minimizer_helper1::minimumOnVolume(const Volume1 & vol)
```

Возвращает результат minimizer.minimumOnVolumeObject с аргументами vol, stored. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает minimizer.minimumOnVolumeObject(vol, stored)
```

<a id="sym-1804954"></a>

## Eigen::internal::minimizer_helper1::minimumOnObject

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 188 · function

```
Scalar Eigen::internal::minimizer_helper1::minimumOnObject(const Object1 & obj)
```

Возвращает результат minimizer.minimumOnObjectObject с аргументами obj, stored. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает minimizer.minimumOnObjectObject(obj, stored)
```

<a id="sym-1804955"></a>

## Eigen::internal::minimizer_helper1::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 192 · prototype

```
minimizer_helper1 & Eigen::internal::minimizer_helper1::operator =(const minimizer_helper1 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804956"></a>

## Eigen::internal::minimizer_helper2::minimizer_helper2

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 199 · function

```
Eigen::internal::minimizer_helper2::minimizer_helper2(const Object1 & inStored,Minimizer & m)
```

AST · строки 199–199

```
199 Инициализирует — : stored(inStored), minimizer(m)
199 Пустое тело функции.
```

<a id="sym-1804957"></a>

## Eigen::internal::minimizer_helper2::minimumOnVolume

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 200 · function

```
Scalar Eigen::internal::minimizer_helper2::minimumOnVolume(const Volume2 & vol)
```

Возвращает результат minimizer.minimumOnObjectVolume с аргументами stored, vol. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает minimizer.minimumOnObjectVolume(stored, vol)
```

<a id="sym-1804958"></a>

## Eigen::internal::minimizer_helper2::minimumOnObject

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 201 · function

```
Scalar Eigen::internal::minimizer_helper2::minimumOnObject(const Object2 & obj)
```

Возвращает результат minimizer.minimumOnObjectObject с аргументами stored, obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает minimizer.minimumOnObjectObject(stored, obj)
```

<a id="sym-1804959"></a>

## Eigen::internal::minimizer_helper2::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 205 · prototype

```
minimizer_helper2 & Eigen::internal::minimizer_helper2::operator =(const minimizer_helper2 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804960"></a>

## Eigen::BVMinimize

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 219 · function

```
Minimizer::Scalar Eigen::BVMinimize(const BVH & tree,Minimizer & minimizer)
```

AST · строки 219–222

```
221 Возвращает internal::minimize_helper(tree, minimizer, tree.getRootIndex(), (std::numeric_limits<typename Minimizer::Scalar>::max)())
```

<a id="sym-1804961"></a>

## Eigen::BVMinimize

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/BVAlgorithms.h, строка 235 · function

```
Minimizer::Scalar Eigen::BVMinimize(const BVH1 & tree1,const BVH2 & tree2,Minimizer & minimizer)
```

AST · строки 235–289

```
237 Операция — typedef typename Minimizer::Scalar Scalar;
238 Операция — typedef typename BVH1::Index Index1;
239 Операция — typedef typename BVH2::Index Index2;
240 Операция — typedef internal::minimizer_helper1<typename BVH1::Volume, typename BVH1::Object, typename BVH2::Object, Minimizer> Helper1;
241 Операция — typedef internal::minimizer_helper2<typename BVH2::Volume, typename BVH2::Object, typename BVH1::Object, Minimizer> Helper2;
242 Операция — typedef std::pair<Scalar, std::pair<Index1, Index2> > QueueElement;
243 Операция — typedef typename BVH1::VolumeIterator VolIter1;
244 Операция — typedef typename BVH1::ObjectIterator ObjIter1;
245 Операция — typedef typename BVH2::VolumeIterator VolIter2;
246 Операция — typedef typename BVH2::ObjectIterator ObjIter2;
248 Объявляет — VolIter1 vBegin1 = VolIter1(), vEnd1 = VolIter1();
249 Объявляет — ObjIter1 oBegin1 = ObjIter1(), oEnd1 = ObjIter1();
250 Объявляет — VolIter2 vBegin2 = VolIter2(), vEnd2 = VolIter2(), vCur2 = VolIter2();
251 Объявляет — ObjIter2 oBegin2 = ObjIter2(), oEnd2 = ObjIter2(), oCur2 = ObjIter2();
252 Объявляет — std::priority_queue<QueueElement, std::vector<QueueElement>, std::greater<QueueElement> > todo;
254 Объявляет — Scalar minimum = (std::numeric_limits<Scalar>::max)();
255 Вызывает todo.push(std::make_pair(Scalar(), std::make_pair(tree1.getRootIndex(), tree2.getRootIndex())))
257 Цикл с условием — while(!todo.empty())
258   Вызывает tree1.getChildren(todo.top().second.first, vBegin1, vEnd1, oBegin1, oEnd1)
259   Вызывает tree2.getChildren(todo.top().second.second, vBegin2, vEnd2, oBegin2, oEnd2)
260   Вызывает todo.pop()
262   Цикл — for(; oBegin1 != oEnd1; ++oBegin1)
263     Цикл — for(oCur2 = oBegin2; oCur2 != oEnd2; ++oCur2)
264       Записывает в minimum значение (std::min)(minimum, minimizer.minimumOnObjectObject(*oBegin1, *oCur2))
267     Цикл — for(vCur2 = vBegin2; vCur2 != vEnd2; ++vCur2)
268       Объявляет — Helper2 helper(*oBegin1, minimizer);
269       Записывает в minimum значение (std::min)(minimum, internal::minimize_helper(tree2, helper, *vCur2, minimum))
273   Цикл — for(; vBegin1 != vEnd1; ++vBegin1)
274     Объявляет — const typename BVH1::Volume &vol1 = tree1.getVolume(*vBegin1);
276     Цикл — for(oCur2 = oBegin2; oCur2 != oEnd2; ++oCur2)
277       Объявляет — Helper1 helper(*oCur2, minimizer);
278       Записывает в minimum значение (std::min)(minimum, internal::minimize_helper(tree1, helper, *vBegin1, minimum))
281     Цикл — for(vCur2 = vBegin2; vCur2 != vEnd2; ++vCur2)
282       Объявляет — Scalar val = minimizer.minimumOnVolumeVolume(vol1, tree2.getVolume(*vCur2));
283       Если (val < minimum)
284         Вызывает todo.push(std::make_pair(val, std::make_pair(*vBegin1, *vCur2)))
288 Возвращает minimum
```

<a id="sym-1804962"></a>

## Eigen::internal::vector_int_pair::vector_int_pair

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/KdBVH.h, строка 24 · function

```
Eigen::internal::vector_int_pair::vector_int_pair(const VectorType & v,int i)
```

AST · строки 24–24

```
24 Инициализирует — : first(v), second(i)
24 Пустое тело функции.
```

<a id="sym-1804963"></a>

## Eigen::internal::get_boxes_helper::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/KdBVH.h, строка 34 · function

```
void Eigen::internal::get_boxes_helper::operator ()(const ObjectList & objects,BoxIter boxBegin,BoxIter boxEnd,VolumeList & outBoxes)
```

AST · строки 34–39

```
36 Вызывает outBoxes.insert(outBoxes.end(), boxBegin, boxEnd)
37 Вызывает eigen_assert(outBoxes.size() == objects.size())
38 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(objects)
```

<a id="sym-1804964"></a>

## Eigen::internal::get_boxes_helper::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/KdBVH.h, строка 44 · function

```
void Eigen::internal::get_boxes_helper::operator ()(const ObjectList & objects,int,int,VolumeList & outBoxes)
```

AST · строки 44–49

```
46 Вызывает outBoxes.reserve(objects.size())
47 Цикл — for(int i = 0; i < (int)objects.size(); ++i)
48   Вызывает outBoxes.push_back(bounding_box(objects[i]))
```

<a id="sym-1804965"></a>

## Eigen::KdBVH::KdBVH

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/KdBVH.h, строка 81 · function

```
Eigen::KdBVH::KdBVH()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1804966"></a>

## Eigen::KdBVH::KdBVH

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/KdBVH.h, строка 84 · function

```
Eigen::KdBVH::KdBVH(Iter begin,Iter end)
```

Передаёт управление init с аргументами begin, end, 0, 0. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает init(begin, end, 0, 0)
```

<a id="sym-1804967"></a>

## Eigen::KdBVH::KdBVH

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/KdBVH.h, строка 87 · function

```
Eigen::KdBVH::KdBVH(OIter begin,OIter end,BIter boxBegin,BIter boxEnd)
```

Передаёт управление init с аргументами begin, end, boxBegin, boxEnd. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает init(begin, end, boxBegin, boxEnd)
```

<a id="sym-1804968"></a>

## Eigen::KdBVH::init

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/KdBVH.h, строка 91 · function

```
void Eigen::KdBVH::init(Iter begin,Iter end)
```

Передаёт управление init с аргументами begin, end, 0, 0. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает init(begin, end, 0, 0)
```

<a id="sym-1804969"></a>

## Eigen::KdBVH::init

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/KdBVH.h, строка 95 · function

```
void Eigen::KdBVH::init(OIter begin,OIter end,BIter boxBegin,BIter boxEnd)
```

AST · строки 95–126

```
97 Вызывает objects.clear()
98 Вызывает boxes.clear()
99 Вызывает children.clear()
101 Вызывает objects.insert(objects.end(), begin, end)
102 Объявляет — int n = static_cast<int>(objects.size());
104 Если (n < 2)
105   Завершает вызов без значения
107 Объявляет — VolumeList objBoxes;
108 Объявляет — VIPairList objCenters;
111 Вызывает internal::get_boxes_helper<ObjectList, VolumeList, BIter>()(objects, boxBegin, boxEnd, objBoxes)
113 Вызывает objCenters.reserve(n)
114 Вызывает boxes.reserve(n - 1)
115 Вызывает children.reserve(2 * n - 2)
117 Цикл — for(int i = 0; i < n; ++i)
118   Вызывает objCenters.push_back(VIPair(objBoxes[i].center(), i))
120 Вызывает build(objCenters, 0, n, objBoxes, 0)
122 Объявляет — ObjectList tmp(n);
123 Вызывает tmp.swap(objects)
124 Цикл — for(int i = 0; i < n; ++i)
125   Записывает в objects[i] значение tmp[objCenters[i].second]
```

<a id="sym-1804970"></a>

## Eigen::KdBVH::getRootIndex

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/KdBVH.h, строка 129 · function

```
Index Eigen::KdBVH::getRootIndex() const
```

AST · строки 129–129

```
129 Возвращает (int)boxes.size() - 1
```

<a id="sym-1804971"></a>

## Eigen::KdBVH::getChildren

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/KdBVH.h, строка 133 · function

```
EIGEN_STRONG_INLINE void Eigen::KdBVH::getChildren(Index index,VolumeIterator & outVBegin,VolumeIterator & outVEnd,ObjectIterator & outOBegin,ObjectIterator & outOEnd) const
```

AST · строки 133–162

```
136 Если (index < 0)
137   Записывает в outVBegin значение outVEnd
138   Если (!objects.empty())
139     Записывает в outOBegin значение &(objects[0])
140   Записывает в outOEnd значение outOBegin + objects.size()
141   Завершает вызов без значения
144 Объявляет — int numBoxes = static_cast<int>(boxes.size());
146 Объявляет — int idx = index * 2;
147 Если (children[idx + 1] < numBoxes)
148   Записывает в outVBegin значение &(children[idx])
149   Записывает в outVEnd значение outVBegin + 2
150   Записывает в outOBegin значение outOEnd
152 Иначе
152   Если (children[idx] >= numBoxes)
153     Записывает в outVBegin значение outVEnd
154     Записывает в outOBegin значение &(objects[children[idx] - numBoxes])
155     Записывает в outOEnd значение outOBegin + 2
156   Иначе
157     Записывает в outVBegin значение &(children[idx])
158     Записывает в outVEnd значение outVBegin + 1
159     Записывает в outOBegin значение &(objects[children[idx + 1] - numBoxes])
160     Записывает в outOEnd значение outOBegin + 1
```

<a id="sym-1804972"></a>

## Eigen::KdBVH::getVolume

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/KdBVH.h, строка 165 · function

```
const Volume & Eigen::KdBVH::getVolume(Index index) const
```

Возвращает результат индексирования boxes значением index. Проверка допустимости индекса внутри оператора [] зависит от типа boxes.

Границы Ctags · строки 165–168

```
167 Возвращает boxes[index]
```

<a id="sym-1804973"></a>

## Eigen::KdBVH::VectorComparator::VectorComparator

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/KdBVH.h, строка 176 · function

```
Eigen::KdBVH::VectorComparator::VectorComparator(int inDim)
```

AST · строки 176–176

```
176 Инициализирует — : dim(inDim)
176 Пустое тело функции.
```

<a id="sym-1804974"></a>

## Eigen::KdBVH::VectorComparator::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/KdBVH.h, строка 177 · function

```
bool Eigen::KdBVH::VectorComparator::operator ()(const VIPair & v1,const VIPair & v2) const
```

AST · строки 177–177

```
177 Возвращает v1.first[dim] < v2.first[dim]
```

<a id="sym-1804975"></a>

## Eigen::KdBVH::build

Source/ThirdParty/Eigen/unsupported/Eigen/src/BVH/KdBVH.h, строка 184 · function

```
void Eigen::KdBVH::build(VIPairList & objCenters,int from,int to,const VolumeList & objBoxes,int dim)
```

AST · строки 184–214

```
186 Вызывает eigen_assert(to - from > 1)
187 Если (to - from == 2)
188   Вызывает boxes.push_back(objBoxes[objCenters[from].second].merged(objBoxes[objCenters[from + 1].second]))
189   Вызывает children.push_back(from + (int)objects.size() - 1)
190   Вызывает children.push_back(from + (int)objects.size())
192 Иначе
192   Если (to - from == 3)
193     Объявляет — int mid = from + 2;
194     Вызывает std::nth_element(objCenters.begin() + from, objCenters.begin() + mid, objCenters.begin() + to, VectorComparator(dim))
196     Вызывает build(objCenters, from, mid, objBoxes, (dim + 1) % Dim)
197     Объявляет — int idx1 = (int)boxes.size() - 1;
198     Вызывает boxes.push_back(boxes[idx1].merged(objBoxes[objCenters[mid].second]))
199     Вызывает children.push_back(idx1)
200     Вызывает children.push_back(mid + (int)objects.size() - 1)
202   Иначе
203     Объявляет — int mid = from + (to - from) / 2;
204     Вызывает nth_element(objCenters.begin() + from, objCenters.begin() + mid, objCenters.begin() + to, VectorComparator(dim))
206     Вызывает build(objCenters, from, mid, objBoxes, (dim + 1) % Dim)
207     Объявляет — int idx1 = (int)boxes.size() - 1;
208     Вызывает build(objCenters, mid, to, objBoxes, (dim + 1) % Dim)
209     Объявляет — int idx2 = (int)boxes.size() - 1;
210     Вызывает boxes.push_back(boxes[idx1].merged(boxes[idx2]))
211     Вызывает children.push_back(idx1)
212     Вызывает children.push_back(idx2)
```

<a id="sym-1804976"></a>

## Eigen::ArpackGeneralizedSelfAdjointEigenSolver::ArpackGeneralizedSelfAdjointEigenSolver

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 55 · function

```
Eigen::ArpackGeneralizedSelfAdjointEigenSolver::ArpackGeneralizedSelfAdjointEigenSolver()
```

AST · строки 55–62

```
56 Инициализирует — : m_eivec(), m_eivalues(), m_isInitialized(false), m_eigenvectorsOk(false), m_nbrConverged(0), m_nbrIterations(0)
62 Пустое тело функции.
```

<a id="sym-1804977"></a>

## Eigen::ArpackGeneralizedSelfAdjointEigenSolver::ArpackGeneralizedSelfAdjointEigenSolver

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 86 · function

```
Eigen::ArpackGeneralizedSelfAdjointEigenSolver::ArpackGeneralizedSelfAdjointEigenSolver(const MatrixType & A,const MatrixType & B,Index nbrEigenvalues,std::string eigs_sigma="LM",int options=ComputeEigenvectors,RealScalar tol=0.0)
```

AST · строки 86–97

```
89 Инициализирует — : m_eivec(), m_eivalues(), m_isInitialized(false), m_eigenvectorsOk(false), m_nbrConverged(0), m_nbrIterations(0)
96 Вызывает compute(A, B, nbrEigenvalues, eigs_sigma, options, tol)
```

<a id="sym-1804978"></a>

## Eigen::ArpackGeneralizedSelfAdjointEigenSolver::ArpackGeneralizedSelfAdjointEigenSolver

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 121 · function

```
Eigen::ArpackGeneralizedSelfAdjointEigenSolver::ArpackGeneralizedSelfAdjointEigenSolver(const MatrixType & A,Index nbrEigenvalues,std::string eigs_sigma="LM",int options=ComputeEigenvectors,RealScalar tol=0.0)
```

AST · строки 121–132

```
124 Инициализирует — : m_eivec(), m_eivalues(), m_isInitialized(false), m_eigenvectorsOk(false), m_nbrConverged(0), m_nbrIterations(0)
131 Вызывает compute(A, nbrEigenvalues, eigs_sigma, options, tol)
```

<a id="sym-1804979"></a>

## Eigen::ArpackGeneralizedSelfAdjointEigenSolver::compute

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 158 · prototype

```
ArpackGeneralizedSelfAdjointEigenSolver & Eigen::ArpackGeneralizedSelfAdjointEigenSolver::compute(const MatrixType & A,const MatrixType & B,Index nbrEigenvalues,std::string eigs_sigma="LM",int options=ComputeEigenvectors,RealScalar tol=0.0)
```

Комментарий исходника

```
\brief Computes generalized eigenvalues / eigenvectors of given matrix using the external ARPACK library.

\param[in]  A  Selfadjoint matrix whose eigendecomposition is to be computed.
\param[in]  B  Selfadjoint matrix for generalized eigenvalues.
\param[in] nbrEigenvalues The number of eigenvalues / eigenvectors to compute.
   Must be less than the size of the input matrix, or an error is returned.
\param[in] eigs_sigma String containing either "LM", "SM", "LA", or "SA", with
   respective meanings to find the largest magnitude , smallest magnitude,
   largest algebraic, or smallest algebraic eigenvalues. Alternatively, this
   value can contain floating point value in string form, in which case the
   eigenvalues closest to this value will be found.
\param[in]  options Can be #ComputeEigenvectors (default) or #EigenvaluesOnly.
\param[in] tol What tolerance to find the eigenvalues to. Default is 0, which
   means machine precision.

\returns    Reference to \c *this

This function computes the generalized eigenvalues of \p A with respect to \p B using ARPACK.  The eigenvalues()
function can be used to retrieve them.  If \p options equals #ComputeEigenvectors,
then the eigenvectors are also computed and can be retrieved by
calling eigenvectors().
```

<a id="sym-1804980"></a>

## Eigen::ArpackGeneralizedSelfAdjointEigenSolver::compute

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 184 · prototype

```
ArpackGeneralizedSelfAdjointEigenSolver & Eigen::ArpackGeneralizedSelfAdjointEigenSolver::compute(const MatrixType & A,Index nbrEigenvalues,std::string eigs_sigma="LM",int options=ComputeEigenvectors,RealScalar tol=0.0)
```

Комментарий исходника

```
\brief Computes eigenvalues / eigenvectors of given matrix using the external ARPACK library.

\param[in]  A  Selfadjoint matrix whose eigendecomposition is to be computed.
\param[in] nbrEigenvalues The number of eigenvalues / eigenvectors to compute.
   Must be less than the size of the input matrix, or an error is returned.
\param[in] eigs_sigma String containing either "LM", "SM", "LA", or "SA", with
   respective meanings to find the largest magnitude , smallest magnitude,
   largest algebraic, or smallest algebraic eigenvalues. Alternatively, this
   value can contain floating point value in string form, in which case the
   eigenvalues closest to this value will be found.
\param[in]  options Can be #ComputeEigenvectors (default) or #EigenvaluesOnly.
\param[in] tol What tolerance to find the eigenvalues to. Default is 0, which
   means machine precision.

\returns    Reference to \c *this

This function computes the eigenvalues of \p A using ARPACK.  The eigenvalues()
function can be used to retrieve them.  If \p options equals #ComputeEigenvectors,
then the eigenvectors are also computed and can be retrieved by
calling eigenvectors().
```

<a id="sym-1804981"></a>

## Eigen::ArpackGeneralizedSelfAdjointEigenSolver::eigenvectors

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 208 · function

```
const Matrix<Scalar,Dynamic,Dynamic> & Eigen::ArpackGeneralizedSelfAdjointEigenSolver::eigenvectors() const
```

Границы Ctags · строки 208–213

```
210 Вызывает eigen_assert(m_isInitialized && "ArpackGeneralizedSelfAdjointEigenSolver is not initialized.")
211 Вызывает eigen_assert(m_eigenvectorsOk && "The eigenvectors have not been computed together with the eigenvalues.")
212 Возвращает m_eivec
```

<a id="sym-1804982"></a>

## Eigen::ArpackGeneralizedSelfAdjointEigenSolver::eigenvalues

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 230 · function

```
const Matrix<Scalar,Dynamic,1> & Eigen::ArpackGeneralizedSelfAdjointEigenSolver::eigenvalues() const
```

Границы Ctags · строки 230–234

```
232 Вызывает eigen_assert(m_isInitialized && "ArpackGeneralizedSelfAdjointEigenSolver is not initialized.")
233 Возвращает m_eivalues
```

<a id="sym-1804983"></a>

## Eigen::ArpackGeneralizedSelfAdjointEigenSolver::operatorSqrt

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 254 · function

```
Matrix<Scalar,Dynamic,Dynamic> Eigen::ArpackGeneralizedSelfAdjointEigenSolver::operatorSqrt() const
```

AST · строки 254–259

```
256 Вызывает eigen_assert(m_isInitialized && "SelfAdjointEigenSolver is not initialized.")
257 Вызывает eigen_assert(m_eigenvectorsOk && "The eigenvectors have not been computed together with the eigenvalues.")
258 Возвращает m_eivec * m_eivalues.cwiseSqrt().asDiagonal() * m_eivec.adjoint()
```

<a id="sym-1804984"></a>

## Eigen::ArpackGeneralizedSelfAdjointEigenSolver::operatorInverseSqrt

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 279 · function

```
Matrix<Scalar,Dynamic,Dynamic> Eigen::ArpackGeneralizedSelfAdjointEigenSolver::operatorInverseSqrt() const
```

AST · строки 279–284

```
281 Вызывает eigen_assert(m_isInitialized && "SelfAdjointEigenSolver is not initialized.")
282 Вызывает eigen_assert(m_eigenvectorsOk && "The eigenvectors have not been computed together with the eigenvalues.")
283 Возвращает m_eivec * m_eivalues.cwiseInverse().cwiseSqrt().asDiagonal() * m_eivec.adjoint()
```

<a id="sym-1804985"></a>

## Eigen::ArpackGeneralizedSelfAdjointEigenSolver::info

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 290 · function

```
ComputationInfo Eigen::ArpackGeneralizedSelfAdjointEigenSolver::info() const
```

AST · строки 290–294

```
292 Вызывает eigen_assert(m_isInitialized && "ArpackGeneralizedSelfAdjointEigenSolver is not initialized.")
293 Возвращает m_info
```

<a id="sym-1804986"></a>

## Eigen::ArpackGeneralizedSelfAdjointEigenSolver::getNbrConvergedEigenValues

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 296 · function

```
size_t Eigen::ArpackGeneralizedSelfAdjointEigenSolver::getNbrConvergedEigenValues() const
```

AST · строки 296–297

```
297 Возвращает m_nbrConverged
```

<a id="sym-1804987"></a>

## Eigen::ArpackGeneralizedSelfAdjointEigenSolver::getNbrIterations

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 299 · function

```
size_t Eigen::ArpackGeneralizedSelfAdjointEigenSolver::getNbrIterations() const
```

AST · строки 299–300

```
300 Возвращает m_nbrIterations
```

<a id="sym-1804988"></a>

## Eigen::ArpackGeneralizedSelfAdjointEigenSolver::compute

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 320 · function

```
ArpackGeneralizedSelfAdjointEigenSolver<MatrixType,MatrixSolver,BisSPD> & Eigen::ArpackGeneralizedSelfAdjointEigenSolver::compute(const MatrixType & A,Index nbrEigenvalues,std::string eigs_sigma,int options,RealScalar tol)
```

AST · строки 320–327

```
323 Объявляет — MatrixType B(0,0);
324 Вызывает compute(A, B, nbrEigenvalues, eigs_sigma, options, tol)
326 Возвращает *this
```

<a id="sym-1804989"></a>

## Eigen::ArpackGeneralizedSelfAdjointEigenSolver::compute

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 333 · function

```
ArpackGeneralizedSelfAdjointEigenSolver<MatrixType,MatrixSolver,BisSPD> & Eigen::ArpackGeneralizedSelfAdjointEigenSolver::compute(const MatrixType & A,const MatrixType & B,Index nbrEigenvalues,std::string eigs_sigma,int options,RealScalar tol)
```

AST · строки 333–629

```
336 Вызывает eigen_assert(A.cols() == A.rows())
337 Вызывает eigen_assert(B.cols() == B.rows())
338 Вызывает eigen_assert(B.rows() == 0 || A.cols() == B.rows())
339 Вызывает eigen_assert((options &~ (EigVecMask | GenEigMask)) == 0 && (options & EigVecMask) != EigVecMask && "invalid option parameter")
343 Объявляет — bool isBempty = (B.rows() == 0) || (B.cols() == 0);
349 Объявляет — int ido = 0;
351 Объявляет — int n = (int)A.cols();
355 Объявляет — char whch[3] = "LM";
359 Объявляет — RealScalar sigma = 0.0;
361 Если (eigs_sigma.length() >= 2 && isalpha(eigs_sigma[0]) && isalpha(eigs_sigma[1]))
363   Записывает в eigs_sigma[0] значение toupper(eigs_sigma[0])
364   Записывает в eigs_sigma[1] значение toupper(eigs_sigma[1])
370   Если (eigs_sigma.substr(0,2) != "SM")
372     Записывает в whch[0] значение eigs_sigma[0]
373     Записывает в whch[1] значение eigs_sigma[1]
376 Иначе
378   Вызывает eigen_assert(false && "Specifying clustered eigenvalues is not yet supported!")
383   Записывает в sigma значение atof(eigs_sigma.c_str())
391 Объявляет — char bmat[2] = "I";
392 Если (eigs_sigma.substr(0,2) == "SM" || !(isalpha(eigs_sigma[0]) && isalpha(eigs_sigma[1])) || (!isBempty && !BisSPD))
393   Записывает в bmat[0] значение 'G'
397 Объявляет — int mode = (bmat[0] == 'G') + 1;
398 Если (eigs_sigma.substr(0,2) == "SM" || !(isalpha(eigs_sigma[0]) && isalpha(eigs_sigma[1])))
403   Записывает в mode значение 3
408 Объявляет — int nev = (int)nbrEigenvalues;
412 Объявляет — Scalar *resid = new Scalar[n];
418 Объявляет — int ncv = std::min(std::max(2*nev, 20), n);
422 Объявляет — Scalar *v = new Scalar[n*ncv];
423 Объявляет — int ldv = n;
427 Объявляет — Scalar *workd = new Scalar[3*n];
428 Объявляет — int lworkl = ncv*ncv+8*ncv;
429 Объявляет — Scalar *workl = new Scalar[lworkl];
431 Объявляет — int *iparam= new int[11];
432 Записывает в iparam[0] значение 1
433 Записывает в iparam[2] значение std::max(300, (int)std::ceil(2*n/std::max(ncv,1)))
434 Записывает в iparam[6] значение mode
438 Объявляет — int *ipntr = new int[11];
444 Объявляет — int info = 0;
446 Объявляет — Scalar scale = 1.0;
457 Объявляет — MatrixSolver OP;
458 Если (mode == 1 || mode == 2)
460   Если (!isBempty)
461     Вызывает OP.compute(B)
463 Иначе
463   Если (mode == 3)
465     Если (sigma == 0.0)
467       Вызывает OP.compute(A)
469     Иначе
473       Если (isBempty)
475         Объявляет — MatrixType AminusSigmaB(A);
476         Цикл — for (Index i=0; i<A.rows(); ++i)
477           Обновляет AminusSigmaB.coeffRef(i,i) операцией -= с sigma
479         Вызывает OP.compute(AminusSigmaB)
481       Иначе
483         Объявляет — MatrixType AminusSigmaB = A - sigma * B;
484         Вызывает OP.compute(AminusSigmaB)
489 Если (!(mode == 1 && isBempty) && !(mode == 2 && isBempty) && OP.info() != Success)
490   Операция — std::cout << "Error factoring matrix" << std::endl
492 Тело цикла — do
494   Вызывает internal::arpack_wrapper<Scalar, RealScalar>::saupd(&ido, bmat, &n, whch, &nev, &tol, resid, &ncv, v, &ldv, iparam, ipntr, workd, workl, &lworkl, &info)
498   Если (ido == -1 || ido == 1)
500     Объявляет — Scalar *in = workd + ipntr[0] - 1;
501     Объявляет — Scalar *out = workd + ipntr[1] - 1;
503     Если (ido == 1 && mode != 2)
505       Объявляет — Scalar *out2 = workd + ipntr[2] - 1;
506       Если (isBempty || mode == 1)
507         Записывает в Matrix<Scalar, Dynamic, 1>::Map(out2, n) значение Matrix<Scalar, Dynamic, 1>::Map(in, n)
508       Иначе
509         Записывает в Matrix<Scalar, Dynamic, 1>::Map(out2, n) значение B * Matrix<Scalar, Dynamic, 1>::Map(in, n)
511       Записывает в in значение workd + ipntr[2] - 1
514     Если (mode == 1)
516       Если (isBempty)
520         Записывает в Matrix<Scalar, Dynamic, 1>::Map(out, n) значение A * Matrix<Scalar, Dynamic, 1>::Map(in, n)
522       Иначе
526         Вызывает internal::OP<MatrixSolver, MatrixType, Scalar, BisSPD>::applyOP(OP, A, n, in, out)
529     Иначе
529       Если (mode == 2)
531         Если (ido == 1)
532           Записывает в Matrix<Scalar, Dynamic, 1>::Map(in, n) значение A * Matrix<Scalar, Dynamic, 1>::Map(in, n)
536         Записывает в Matrix<Scalar, Dynamic, 1>::Map(out, n) значение OP.solve(Matrix<Scalar, Dynamic, 1>::Map(in, n))
538       Иначе
538         Если (mode == 3)
543           Если (ido == 1 || isBempty)
544             Записывает в Matrix<Scalar, Dynamic, 1>::Map(out, n) значение OP.solve(Matrix<Scalar, Dynamic, 1>::Map(in, n))
545           Иначе
546             Записывает в Matrix<Scalar, Dynamic, 1>::Map(out, n) значение OP.solve(B * Matrix<Scalar, Dynamic, 1>::Map(in, n))
549   Иначе
549     Если (ido == 2)
551       Объявляет — Scalar *in = workd + ipntr[0] - 1;
552       Объявляет — Scalar *out = workd + ipntr[1] - 1;
554       Если (isBempty || mode == 1)
555         Записывает в Matrix<Scalar, Dynamic, 1>::Map(out, n) значение Matrix<Scalar, Dynamic, 1>::Map(in, n)
556       Иначе
557         Записывает в Matrix<Scalar, Dynamic, 1>::Map(out, n) значение B * Matrix<Scalar, Dynamic, 1>::Map(in, n)
492 Условие продолжения — (ido != 99)
561 Если (info == 1)
562   Записывает в m_info значение NoConvergence
563 Иначе
563   Если (info == 3)
564     Записывает в m_info значение NumericalIssue
565   Иначе
565     Если (info < 0)
566       Записывает в m_info значение InvalidInput
567     Иначе
567       Если (info != 0)
568         Вызывает eigen_assert(false && "Unknown ARPACK return value!")
569       Иначе
573         Объявляет — int rvec = (options & ComputeEigenvectors) == ComputeEigenvectors;
577         Объявляет — char howmny[2] = "A";
581         Объявляет — int *select = new int[ncv];
585         Вызывает m_eivalues.resize(nev, 1)
587         Вызывает internal::arpack_wrapper<Scalar, RealScalar>::seupd(&rvec, howmny, select, m_eivalues.data(), v, &ldv, &sigma, bmat, &n, whch, &nev, &tol, resid, &ncv, v, &ldv, iparam, ipntr, workd, workl, &lworkl, &info)
591         Если (info == -14)
592           Записывает в m_info значение NoConvergence
593         Иначе
593           Если (info != 0)
594             Записывает в m_info значение InvalidInput
595           Иначе
597             Если (rvec)
599               Вызывает m_eivec.resize(A.rows(), nev)
600               Цикл — for (int i=0; i<nev; i++)
601                 Цикл — for (int j=0; j<n; j++)
602                   Записывает в m_eivec(j,i) значение v[i*n+j] / scale
604               Если (mode == 1 && !isBempty && BisSPD)
605                 Вызывает internal::OP<MatrixSolver, MatrixType, Scalar, BisSPD>::project(OP, n, nev, m_eivec.data())
607               Записывает в m_eigenvectorsOk значение true
610             Записывает в m_nbrIterations значение iparam[2]
611             Записывает в m_nbrConverged значение iparam[4]
613             Записывает в m_info значение Success
616         Операция — delete[] select
619 Операция — delete[] v
620 Операция — delete[] iparam
621 Операция — delete[] ipntr
622 Операция — delete[] workd
623 Операция — delete[] workl
624 Операция — delete[] resid
626 Записывает в m_isInitialized значение true
628 Возвращает *this
```

<a id="sym-1804990"></a>

## Eigen::ssaupd_

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 634 · prototype

```
void Eigen::ssaupd_(int * ido,char * bmat,int * n,char * which,int * nev,float * tol,float * resid,int * ncv,float * v,int * ldv,int * iparam,int * ipntr,float * workd,float * workl,int * lworkl,int * info)
```

Комментарий исходника

```
Single precision
```

<a id="sym-1804991"></a>

## Eigen::sseupd_

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 640 · prototype

```
void Eigen::sseupd_(int * rvec,char * All,int * select,float * d,float * z,int * ldz,float * sigma,char * bmat,int * n,char * which,int * nev,float * tol,float * resid,int * ncv,float * v,int * ldv,int * iparam,int * ipntr,float * workd,float * workl,int * lworkl,int * ierr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804992"></a>

## Eigen::dsaupd_

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 649 · prototype

```
void Eigen::dsaupd_(int * ido,char * bmat,int * n,char * which,int * nev,double * tol,double * resid,int * ncv,double * v,int * ldv,int * iparam,int * ipntr,double * workd,double * workl,int * lworkl,int * info)
```

Комментарий исходника

```
Double precision
```

<a id="sym-1804993"></a>

## Eigen::dseupd_

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 655 · prototype

```
void Eigen::dseupd_(int * rvec,char * All,int * select,double * d,double * z,int * ldz,double * sigma,char * bmat,int * n,char * which,int * nev,double * tol,double * resid,int * ncv,double * v,int * ldv,int * iparam,int * ipntr,double * workd,double * workl,int * lworkl,int * ierr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1804994"></a>

## Eigen::internal::arpack_wrapper::saupd

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 667 · function

```
void Eigen::internal::arpack_wrapper::saupd(int * ido,char * bmat,int * n,char * which,int * nev,RealScalar * tol,Scalar * resid,int * ncv,Scalar * v,int * ldv,int * iparam,int * ipntr,Scalar * workd,Scalar * workl,int * lworkl,int * info)
```

Текст тела в диапазоне Ctags · строки 667–673

```
672 Строка реализации — EIGEN_STATIC_ASSERT(!NumTraits<Scalar>::IsComplex, NUMERIC_TYPE_MUST_BE_REAL)
```

<a id="sym-1804995"></a>

## Eigen::internal::arpack_wrapper::seupd

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 675 · function

```
void Eigen::internal::arpack_wrapper::seupd(int * rvec,char * All,int * select,Scalar * d,Scalar * z,int * ldz,RealScalar * sigma,char * bmat,int * n,char * which,int * nev,RealScalar * tol,Scalar * resid,int * ncv,Scalar * v,int * ldv,int * iparam,int * ipntr,Scalar * workd,Scalar * workl,int * lworkl,int * ierr)
```

Текст тела в диапазоне Ctags · строки 675–683

```
682 Строка реализации — EIGEN_STATIC_ASSERT(!NumTraits<Scalar>::IsComplex, NUMERIC_TYPE_MUST_BE_REAL)
```

<a id="sym-1804996"></a>

## Eigen::internal::arpack_wrapper::saupd

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 688 · function

```
void Eigen::internal::arpack_wrapper::saupd(int * ido,char * bmat,int * n,char * which,int * nev,float * tol,float * resid,int * ncv,float * v,int * ldv,int * iparam,int * ipntr,float * workd,float * workl,int * lworkl,int * info)
```

Передаёт управление ssaupd_ с аргументами ido, bmat, n, which, nev, tol, resid, ncv, v, ldv, iparam, ipntr, workd, workl, lworkl, info. Сам вызов записан как отдельная инструкция.

AST · строки 688–694

```
693 Вызывает ssaupd_(ido, bmat, n, which, nev, tol, resid, ncv, v, ldv, iparam, ipntr, workd, workl, lworkl, info)
```

<a id="sym-1804997"></a>

## Eigen::internal::arpack_wrapper::seupd

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 696 · function

```
void Eigen::internal::arpack_wrapper::seupd(int * rvec,char * All,int * select,float * d,float * z,int * ldz,float * sigma,char * bmat,int * n,char * which,int * nev,float * tol,float * resid,int * ncv,float * v,int * ldv,int * iparam,int * ipntr,float * workd,float * workl,int * lworkl,int * ierr)
```

Передаёт управление sseupd_ с аргументами rvec, All, select, d, z, ldz, sigma, bmat, n, which, nev, tol, resid, ncv, v, ldv, iparam, ipntr, workd, workl, lworkl, ierr. Сам вызов записан как отдельная инструкция.

AST · строки 696–705

```
703 Вызывает sseupd_(rvec, All, select, d, z, ldz, sigma, bmat, n, which, nev, tol, resid, ncv, v, ldv, iparam, ipntr, workd, workl, lworkl, ierr)
```

<a id="sym-1804998"></a>

## Eigen::internal::arpack_wrapper::saupd

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 710 · function

```
void Eigen::internal::arpack_wrapper::saupd(int * ido,char * bmat,int * n,char * which,int * nev,double * tol,double * resid,int * ncv,double * v,int * ldv,int * iparam,int * ipntr,double * workd,double * workl,int * lworkl,int * info)
```

Передаёт управление dsaupd_ с аргументами ido, bmat, n, which, nev, tol, resid, ncv, v, ldv, iparam, ipntr, workd, workl, lworkl, info. Сам вызов записан как отдельная инструкция.

AST · строки 710–716

```
715 Вызывает dsaupd_(ido, bmat, n, which, nev, tol, resid, ncv, v, ldv, iparam, ipntr, workd, workl, lworkl, info)
```

<a id="sym-1804999"></a>

## Eigen::internal::arpack_wrapper::seupd

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 718 · function

```
void Eigen::internal::arpack_wrapper::seupd(int * rvec,char * All,int * select,double * d,double * z,int * ldz,double * sigma,char * bmat,int * n,char * which,int * nev,double * tol,double * resid,int * ncv,double * v,int * ldv,int * iparam,int * ipntr,double * workd,double * workl,int * lworkl,int * ierr)
```

Передаёт управление dseupd_ с аргументами rvec, All, select, d, v, ldv, sigma, bmat, n, which, nev, tol, resid, ncv, v, ldv, iparam, ipntr, workd, workl, lworkl, ierr. Сам вызов записан как отдельная инструкция.

AST · строки 718–727

```
725 Вызывает dseupd_(rvec, All, select, d, v, ldv, sigma, bmat, n, which, nev, tol, resid, ncv, v, ldv, iparam, ipntr, workd, workl, lworkl, ierr)
```

<a id="sym-1805000"></a>

## Eigen::internal::OP::applyOP

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 734 · prototype

```
void Eigen::internal::OP::applyOP(MatrixSolver & OP,const MatrixType & A,int n,Scalar * in,Scalar * out)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1806.md#sym-1805002) · [вариант 2](symbols-1806.md#sym-1805004)

