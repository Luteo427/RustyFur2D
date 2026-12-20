# Записи 487001–488000

[По модулям](README.md) · [Предыдущий том](symbols-0487.md) · [Следующий том](symbols-0489.md)

<a id="sym-487001"></a>

## ConfigurationParameter::ConfigurationParameter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 102 · function

```
ConfigurationParameter::ConfigurationParameter(float value,float rangeStart=0.0f,float rangeEnd=1.0f)
```

AST · строки 102–104

```
102 Инициализирует — : m_value(value), m_rangeStart(rangeStart), m_rangeEnd(rangeEnd)
104 Пустое тело функции.
```

<a id="sym-487002"></a>

## ConfigurationParameter::ConfigurationParameter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 106 · function

```
ConfigurationParameter::ConfigurationParameter(double value,double rangeStart=0.0,double rangeEnd=1.0)
```

AST · строки 106–108

```
106 Инициализирует — : m_value(value), m_rangeStart(rangeStart), m_rangeEnd( rangeEnd)
108 Пустое тело функции.
```

<a id="sym-487003"></a>

## ConfigurationParameter::ConfigurationParameter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 110 · function

```
ConfigurationParameter::ConfigurationParameter(const std::string & value)
```

AST · строки 110–111

```
110 Инициализирует — : m_value(value), m_rangeStart(int(0)), m_rangeEnd(int(0))
111 Пустое тело функции.
```

<a id="sym-487004"></a>

## ConfigurationParameter::ConfigurationParameter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 113 · function

```
ConfigurationParameter::ConfigurationParameter(const char * value)
```

AST · строки 113–114

```
113 Инициализирует — : ConfigurationParameter(std::string(value))
114 Пустое тело функции.
```

<a id="sym-487005"></a>

## ConfigurationParameter::ConfigurationParameter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 116 · function

```
ConfigurationParameter::ConfigurationParameter(Configuration value)
```

AST · строки 116–117

```
116 Инициализирует — : m_value(value), m_rangeStart(int(0)), m_rangeEnd(int(0))
117 Пустое тело функции.
```

<a id="sym-487006"></a>

## ConfigurationParameter::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 119 · function

```
void ConfigurationParameter::Set(const std::string & value)
```

AST · строки 119–159

```
121 Если (std::holds_alternative<bool>(m_value))
123   Если ((value == "True") || (value == "true") || (value == "Yes") || (value == "yes"))
125     Записывает в m_value значение true
127   Иначе
127     Если ((value == "False") || (value == "false") || (value == "No") || (value == "no"))
129       Записывает в m_value значение false
131     Иначе
133       Вызывает CARBON_CRITICAL("Value cannot be converted to bool")
136 Иначе
136   Если (std::holds_alternative<int>(m_value))
139     Записывает в m_value значение std::stoi(value)
141   Иначе
141     Если (std::holds_alternative<float>(m_value))
144       Записывает в m_value значение std::stof(value)
146     Иначе
146       Если (std::holds_alternative<double>(m_value))
149         Записывает в m_value значение std::stod(value)
151       Иначе
151         Если (std::holds_alternative<std::string>(m_value))
153           Записывает в m_value значение value
155         Иначе
157           Вызывает LOG_WARNING("cannot set a config parameter of type \"Configuration\"")
```

<a id="sym-487007"></a>

## ConfigurationParameter::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 161 · function

```
void ConfigurationParameter::Set(float value)
```

AST · строки 161–166

```
163 Если (std::holds_alternative<float>(m_value))
163   Записывает в m_value значение float(value)
164 Иначе
164   Если (std::holds_alternative<double>(m_value))
164     Записывает в m_value значение (double)value
165   Иначе
165     Вызывает CARBON_CRITICAL("Not a config parameter of type float")
```

<a id="sym-487008"></a>

## ConfigurationParameter::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 168 · function

```
void ConfigurationParameter::Set(double value)
```

AST · строки 168–173

```
170 Если (std::holds_alternative<double>(m_value))
170   Записывает в m_value значение value
171 Иначе
171   Если (std::holds_alternative<float>(m_value))
171     Записывает в m_value значение (float)value
172   Иначе
172     Вызывает CARBON_CRITICAL("Not a config parameter of type double")
```

<a id="sym-487009"></a>

## ConfigurationParameter::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 175 · function

```
void ConfigurationParameter::Set(int value)
```

AST · строки 175–179

```
177 Если (std::holds_alternative<int>(m_value))
177   Записывает в m_value значение value
178 Иначе
178   Вызывает CARBON_CRITICAL("Not a config parameter of type integer")
```

<a id="sym-487010"></a>

## ConfigurationParameter::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 181 · function

```
void ConfigurationParameter::Set(bool value)
```

AST · строки 181–185

```
183 Если (std::holds_alternative<bool>(m_value))
183   Записывает в m_value значение value
184 Иначе
184   Вызывает CARBON_CRITICAL("Not a config parameter of type bool")
```

<a id="sym-487011"></a>

## ConfigurationParameter::Value

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 188 · function

```
const T & ConfigurationParameter::Value() const
```

Границы Ctags · строки 188–192

```
190 Операция — using base_type = typename std::remove_cv<typename std::remove_reference<T>::type>::type;
191 Возвращает detail::Value<base_type>(m_value)
```

<a id="sym-487012"></a>

## ConfigurationParameter::Value

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 194 · function

```
T & ConfigurationParameter::Value()
```

Границы Ctags · строки 194–206

```
196 Операция — using base_type = typename std::remove_cv<typename std::remove_reference<T>::type>::type;
197 Если (!std::holds_alternative<T>(m_value))
199   Ветка препроцессора — #if defined(WITH_EDITOR)
200     Вызывает CARBON_CRITICAL("parameter \"{}\" does not hold value of correct type", m_name)
201     Ветка препроцессора — #else
202       Вызывает CARBON_CRITICAL("parameter \"{}\" does not hold value {} (instead it has {})", m_name, typeid(T).name(), AsString())
205 Возвращает detail::Value<base_type>(m_value)
```

<a id="sym-487013"></a>

## ConfigurationParameter::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 210 · function

```
ConfigurationParameter & ConfigurationParameter::operator =(const T & v)
```

Границы Ctags · строки 210–210

```
210 Вызывает Set(v)
210 Возвращает *this
```

<a id="sym-487014"></a>

## ConfigurationParameter::AsString

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 213 · function

```
std::string ConfigurationParameter::AsString() const
```

Возвращает результат detail::AsString с аргументами m_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает detail::AsString(m_value)
```

<a id="sym-487015"></a>

## ConfigurationParameter::Range

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 216 · function

```
std::pair<T,T> ConfigurationParameter::Range() const
```

AST · строки 216–216

```
216 Возвращает std::pair<T, T>(std::get<T>(m_rangeStart), std::get<T>(m_rangeEnd))
```

<a id="sym-487016"></a>

## ConfigurationParameter::IsType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 219 · function

```
bool ConfigurationParameter::IsType() const
```

AST · строки 219–219

```
219 Возвращает detail::IsType<T>(m_value)
```

<a id="sym-487017"></a>

## ConfigurationParameter::operator []

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 221 · function

```
ConfigurationParameter & ConfigurationParameter::operator [](const std::string & name)
```

Границы Ctags · строки 221–225

```
223 Если (std::holds_alternative<Configuration>(m_value))
223   Возвращает std::get<Configuration>(m_value)[name]
224 Иначе
224   Вызывает CARBON_CRITICAL("Not a config parameter of type Configuration - cannot access an element with name \"{}\".", name)
```

<a id="sym-487018"></a>

## ConfigurationParameter::operator []

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 227 · function

```
const ConfigurationParameter & ConfigurationParameter::operator [](const std::string & name) const
```

Границы Ctags · строки 227–231

```
229 Если (std::holds_alternative<Configuration>(m_value))
229   Возвращает std::get<Configuration>(m_value)[name]
230 Иначе
230   Вызывает CARBON_CRITICAL("Not a config parameter of type Configuration - cannot access an element with name \"{}\".", name)
```

<a id="sym-487019"></a>

## ConfigurationParameter::operator []

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 233 · function

```
ConfigurationParameter & ConfigurationParameter::operator [](const char * name)
```

Границы Ctags · строки 233–237

```
235 Если (std::holds_alternative<Configuration>(m_value))
235   Возвращает std::get<Configuration>(m_value)[name]
236 Иначе
236   Вызывает CARBON_CRITICAL("Not a config parameter of type Configuration - cannot access an element with name \"{}\".", name)
```

<a id="sym-487020"></a>

## ConfigurationParameter::operator []

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 239 · function

```
const ConfigurationParameter & ConfigurationParameter::operator [](const char * name) const
```

Границы Ctags · строки 239–243

```
241 Если (std::holds_alternative<Configuration>(m_value))
241   Возвращает std::get<Configuration>(m_value)[name]
242 Иначе
242   Вызывает CARBON_CRITICAL("Not a config parameter of type Configuration - cannot access an element with name \"{}\".", name)
```

<a id="sym-487021"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 7–12

```
12 Пустое тело функции.
```

<a id="sym-487022"></a>

## BlockJacobian::BlockJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 15 · function

```
BlockJacobian::BlockJacobian(const std::shared_ptr<const DenseMatrixType> & denseMatrix,int startCol)
```

AST · строки 15–17

```
16 Инициализирует — : m_blocks({ { std::shared_ptr<const SparseMatrixType>(), denseMatrix, startCol, int(denseMatrix->cols()) + startCol, T(1) } })
17 Пустое тело функции.
```

<a id="sym-487023"></a>

## BlockJacobian::Rows

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 20 · function

```
int BlockJacobian::Rows() const
```

AST · строки 20–23

```
22 Возвращает int(m_blocks.front().sparseMatrix ? m_blocks.front().sparseMatrix->rows() : m_blocks.front().denseMatrix->rows())
```

<a id="sym-487024"></a>

## BlockJacobian::Cols

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 26 · function

```
int BlockJacobian::Cols() const
```

AST · строки 26–29

```
28 Возвращает m_blocks.back().endCol
```

<a id="sym-487025"></a>

## BlockJacobian::StartCol

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 32 · function

```
int BlockJacobian::StartCol() const
```

AST · строки 32–35

```
34 Возвращает m_blocks.front().startCol
```

<a id="sym-487026"></a>

## BlockJacobian::NonZeros

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 38 · function

```
int BlockJacobian::NonZeros() const
```

AST · строки 38–53

```
40 Объявляет — Eigen::Index nonzeros = 0;
41 Перебор — for (const Block& block : m_blocks)
43   Если (block.sparseMatrix)
45     Обновляет nonzeros операцией += с block.sparseMatrix->nonZeros()
47   Иначе
49     Обновляет nonzeros операцией += с block.denseMatrix->rows() * block.denseMatrix->cols()
52 Возвращает int(nonzeros)
```

<a id="sym-487027"></a>

## BlockJacobian::NonZeros

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 56 · function

```
int BlockJacobian::NonZeros(int r) const
```

AST · строки 56–71

```
58 Объявляет — Eigen::Index nonzeros = 0;
59 Перебор — for (const Block& block : m_blocks)
61   Если (block.sparseMatrix)
63     Обновляет nonzeros операцией += с block.sparseMatrix->outerIndexPtr()[r + 1] - block.sparseMatrix->outerIndexPtr()[r]
65   Иначе
67     Обновляет nonzeros операцией += с block.denseMatrix->cols()
70 Возвращает int(nonzeros)
```

<a id="sym-487028"></a>

## BlockJacobian::AsSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 74 · function

```
std::shared_ptr<const typename BlockJacobian<T>::SparseMatrixType> BlockJacobian::AsSparseMatrix() const
```

AST · строки 74–106

```
76 Если ((m_blocks.size() == 1) && m_blocks.front().sparseMatrix && (m_blocks.front().scale == T(1)))
78   Возвращает m_blocks.front().sparseMatrix
81 Объявляет — auto smat = std::make_shared<SparseMatrixType>(Rows(), Cols());
82 Вызывает smat->reserve(NonZeros())
83 Цикл — for (int r = 0; r < Rows(); ++r)
85   Вызывает smat->startVec(r)
86   Перебор — for (const Block& block : m_blocks)
88     Если (block.sparseMatrix)
90       Цикл — for (typename SparseMatrixType::InnerIterator it(*block.sparseMatrix, r); it; ++it)
92         Записывает в smat->insertBackByOuterInner(r, it.col()) значение block.scale * it.value()
95     Иначе
97       Цикл — for (int c = 0; c < int(block.denseMatrix->cols()); ++c)
99         Записывает в smat->insertBackByOuterInner(r, c + block.startCol) значение block.scale * (*block.denseMatrix)(r, c)
104 Вызывает smat->finalize()
105 Возвращает smat
```

<a id="sym-487029"></a>

## BlockJacobian::CopyToDenseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 109 · function

```
void BlockJacobian::CopyToDenseMatrix(Eigen::Ref<Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> dense) const
```

AST · строки 109–142

```
111 Если (Cols() - StartCol() != int(dense.cols()))
113   Вызывает CARBON_CRITICAL("number of columns do not match: {} vs {}", Cols() - StartCol(), dense.cols())
115 Если (int(dense.rows()) != Rows())
117   Вызывает CARBON_CRITICAL("number of rows do not match")
119 Объявляет — const int startCol = StartCol();
120 Объявляет — const int rows = Rows();
121 Цикл — for (size_t i = 0; i < m_blocks.size(); ++i)
123   Если (i > 0)
125     Объявляет — const int zeroCols = m_blocks[i].startCol - m_blocks[i - 1].endCol;
126     Вызывает dense.block(0, m_blocks[i].startCol - startCol, Rows(), zeroCols).setZero()
128   Объявляет — const int dataCols = m_blocks[i].endCol - m_blocks[i].startCol;
129   Если (m_blocks[i].sparseMatrix)
131     Записывает в dense.block(0, m_blocks[i].startCol - startCol, rows, dataCols) значение m_blocks[i].scale * m_blocks[i].sparseMatrix->block(0, m_blocks[i].startCol, Rows(), m_blocks[i].endCol - m_blocks[i].startCol)
137   Иначе
139     Записывает в dense.block(0, m_blocks[i].startCol - startCol, rows, dataCols) значение m_blocks[i].scale * (*m_blocks[i].denseMatrix)
```

<a id="sym-487030"></a>

## BlockJacobian::Premultiply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 145 · function

```
std::shared_ptr<const BlockJacobian<T>> BlockJacobian::Premultiply(const SparseMatrixType & sparseMat) const
```

AST · строки 145–165

```
147 Объявляет — std::shared_ptr<BlockJacobian<T>> newBlockJacobian = std::make_shared<BlockJacobian<T>>();
148 Объявляет — auto& newBlocks = newBlockJacobian->m_blocks;
149 Вызывает newBlocks.reserve(m_blocks.size())
150 Перебор — for (const Block& block : m_blocks)
152   Если (block.sparseMatrix)
154     Объявляет — std::shared_ptr<SparseMatrixType> sparseMatrix = std::make_shared<SparseMatrixType>();
155     Вызывает SparseMatrixMultiply(sparseMat, false, *block.sparseMatrix, false, *sparseMatrix)
156     Вызывает newBlocks.emplace_back(Block{ sparseMatrix, std::shared_ptr<const DenseMatrixType>(), block.startCol, block.endCol, block.scale })
158   Иначе
160     Вызывает newBlocks.emplace_back(Block{ std::shared_ptr<const SparseMatrixType>(), std::make_shared<const DenseMatrixType>( sparseMat * *block.denseMatrix), block.startCol, block.endCol, block.scale })
164 Возвращает newBlockJacobian
```

<a id="sym-487031"></a>

## BlockJacobian::Add

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 168 · function

```
std::shared_ptr<const BlockJacobian<T>> BlockJacobian::Add(const BlockJacobian<T> & other) const
```

AST · строки 168–251

```
170 Если (other.Rows() != Rows())
172   Вызывает CARBON_CRITICAL("number of rows are not matching: {} vs {}", Rows(), other.Rows())
174 Объявляет — std::shared_ptr<BlockJacobian<T>> newBlockJacobian = std::make_shared<BlockJacobian<T>>();
175 Объявляет — auto& newBlocks = newBlockJacobian->m_blocks;
176 Вызывает newBlocks.reserve(m_blocks.size() + other.m_blocks.size())
177 Объявляет — size_t i0 = 0;
178 Объявляет — size_t i1 = 0;
179 Цикл с условием — while (i0 < m_blocks.size() && i1 < other.m_blocks.size())
181   Объявляет — const auto& thisBlock = m_blocks[i0];
182   Объявляет — const auto& otherBlock = other.m_blocks[i1];
183   Если (thisBlock.endCol <= otherBlock.startCol)
185     Вызывает newBlocks.push_back(thisBlock)
186     Операция — ++i0
188   Иначе
188     Если (otherBlock.endCol <= thisBlock.startCol)
190       Вызывает newBlocks.push_back(otherBlock)
191       Операция — ++i1
193     Иначе
193       Если ((thisBlock.startCol == otherBlock.startCol) && (thisBlock.endCol == otherBlock.endCol))
195         Если (thisBlock.sparseMatrix && otherBlock.sparseMatrix)
198           Объявляет — SparseMatrixType sum = thisBlock.scale * (*thisBlock.sparseMatrix) + otherBlock.scale * (*otherBlock.sparseMatrix);
199           Вызывает newBlocks.push_back(Block{ std::make_shared<SparseMatrixType>(std::move(sum)), std::shared_ptr<const DenseMatrixType>(), thisBlock.startCol, thisBlock.endCol, T(1) })
202         Иначе
202           Если (thisBlock.denseMatrix && otherBlock.denseMatrix)
205             Объявляет — DenseMatrixType sum = thisBlock.scale * (*thisBlock.denseMatrix) + otherBlock.scale * (*otherBlock.denseMatrix);
206             Вызывает newBlocks.push_back(Block{ std::shared_ptr<const SparseMatrixType>(), std::make_shared<DenseMatrixType>(std::move( sum)), thisBlock.startCol, thisBlock.endCol, T( 1) })
210           Иначе
210             Если (thisBlock.sparseMatrix && otherBlock.denseMatrix)
213               Объявляет — DenseMatrixType sum = thisBlock.scale * (thisBlock.sparseMatrix->block(0, thisBlock.startCol, Rows(), thisBlock.endCol - thisBlock.startCol)) + otherBlock.scale * (*otherBlock.denseMatrix);
218               Вызывает newBlocks.push_back(Block{ std::shared_ptr<const SparseMatrixType>(), std::make_shared<DenseMatrixType>(std::move( sum)), thisBlock.startCol, thisBlock.endCol, T( 1) })
222             Иначе
222               Если (thisBlock.denseMatrix && otherBlock.sparseMatrix)
225                 Объявляет — DenseMatrixType sum = thisBlock.scale * (*thisBlock.denseMatrix) + otherBlock.scale * (otherBlock.sparseMatrix->block(0, otherBlock.startCol, Rows(), otherBlock.endCol - otherBlock.startCol));
230                 Вызывает newBlocks.push_back(Block{ std::shared_ptr<const SparseMatrixType>(), std::make_shared<DenseMatrixType>(std::move( sum)), thisBlock.startCol, thisBlock.endCol, T( 1) })
234         Операция — ++i0
235         Операция — ++i1
237       Иначе
239         Вызывает CARBON_CRITICAL("block jacobians do not support partially overlapping jacobian blocks")
242 Цикл с условием — while (i0 < m_blocks.size())
244   Вызывает newBlocks.push_back(m_blocks[i0++])
246 Цикл с условием — while (i1 < other.m_blocks.size())
248   Вызывает newBlocks.push_back(other.m_blocks[i1++])
250 Возвращает newBlockJacobian
```

<a id="sym-487032"></a>

## BlockJacobian::Subtract

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 254 · function

```
std::shared_ptr<const BlockJacobian<T>> BlockJacobian::Subtract(const BlockJacobian<T> & other) const
```

AST · строки 254–257

```
256 Возвращает Add(*other.Scale(T(-1)))
```

<a id="sym-487033"></a>

## BlockJacobian::Scale

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 260 · function

```
std::shared_ptr<const BlockJacobian<T>> BlockJacobian::Scale(T scale) const
```

AST · строки 260–268

```
262 Объявляет — std::shared_ptr<BlockJacobian<T>> newBlockJacobian = std::make_shared<BlockJacobian<T>>(*this);
263 Перебор — for (Block& block : newBlockJacobian->m_blocks)
265   Обновляет block.scale операцией *= с scale
267 Возвращает newBlockJacobian
```

<a id="sym-487034"></a>

## BlockJacobian::RowGather

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 271 · function

```
std::shared_ptr<const BlockJacobian<T>> BlockJacobian::RowGather(const Eigen::VectorX<int> & blockIndices,int blockSize) const
```

AST · строки 271–298

```
273 Объявляет — std::shared_ptr<BlockJacobian<T>> newBlockJacobian = std::make_shared<BlockJacobian<T>>();
274 Объявляет — auto& newBlocks = newBlockJacobian->m_blocks;
275 Вызывает newBlocks.reserve(m_blocks.size())
276 Перебор — for (const Block& block : m_blocks)
278   Если (block.sparseMatrix)
280     Объявляет — std::shared_ptr<SparseMatrixType> jacobian = std::make_shared<SparseMatrixType>();
281     Записывает в *jacobian значение TITAN_NAMESPACE::RowGather(*block.sparseMatrix, blockIndices, blockSize)
282     Вызывает newBlocks.emplace_back(Block{ std::move(jacobian), std::shared_ptr<const DenseMatrixType>(), block.startCol, block.endCol, block.scale })
284   Иначе
286     Объявляет — std::shared_ptr<DenseMatrixType> jacobian = std::make_shared<DenseMatrixType>((int)blockIndices.size() * blockSize, block.endCol - block.startCol);
287     Цикл — for (int i = 0; i < (int)blockIndices.size(); ++i)
289       Цикл — for (int j = 0; j < blockSize; ++j)
291         Записывает в jacobian->row(i * blockSize + j) значение block.denseMatrix->row(blockIndices[i] * blockSize + j)
294     Вызывает newBlocks.emplace_back(Block{ std::shared_ptr<const SparseMatrixType>(), std::move(jacobian), block.startCol, block.endCol, block.scale })
297 Возвращает newBlockJacobian
```

<a id="sym-487035"></a>

## BlockJacobian::RowScatter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 301 · function

```
std::shared_ptr<const BlockJacobian<T>> BlockJacobian::RowScatter(int outputSize,const Eigen::VectorX<int> & blockIndices,int blockSize) const
```

AST · строки 301–329

```
303 Объявляет — std::shared_ptr<BlockJacobian<T>> newBlockJacobian = std::make_shared<BlockJacobian<T>>();
304 Объявляет — auto& newBlocks = newBlockJacobian->m_blocks;
305 Вызывает newBlocks.reserve(m_blocks.size())
306 Перебор — for (const Block& block : m_blocks)
308   Если (block.sparseMatrix)
310     Объявляет — std::shared_ptr<SparseMatrixType> jacobian = std::make_shared<SparseMatrixType>();
311     Записывает в *jacobian значение TITAN_NAMESPACE::RowScatter(*block.sparseMatrix, outputSize, blockIndices, blockSize)
312     Вызывает newBlocks.emplace_back(Block{ std::move(jacobian), std::shared_ptr<const DenseMatrixType>(), block.startCol, block.endCol, block.scale })
314   Иначе
316     Объявляет — std::shared_ptr<DenseMatrixType> jacobian = std::make_shared<DenseMatrixType>(outputSize, block.endCol - block.startCol);
317     Вызывает jacobian->setZero()
318     Цикл — for (int i = 0; i < (int)blockIndices.size(); ++i)
320       Цикл — for (int j = 0; j < blockSize; ++j)
322         Записывает в jacobian->row(blockIndices[i] * blockSize + j) значение block.denseMatrix->row(i * blockSize + j)
325     Вызывает newBlocks.emplace_back(Block{ std::shared_ptr<const SparseMatrixType>(), std::move(jacobian), block.startCol, block.endCol, block.scale })
328 Возвращает newBlockJacobian
```

<a id="sym-487036"></a>

## BlockJacobian::Repeat

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 332 · function

```
std::shared_ptr<const BlockJacobian<T>> BlockJacobian::Repeat(int N) const
```

AST · строки 332–352

```
334 Объявляет — std::shared_ptr<BlockJacobian<T>> newBlockJacobian = std::make_shared<BlockJacobian<T>>();
335 Объявляет — auto& newBlocks = newBlockJacobian->m_blocks;
336 Вызывает newBlocks.reserve(m_blocks.size())
337 Перебор — for (const Block& block : m_blocks)
339   Если (block.sparseMatrix)
341     Объявляет — std::shared_ptr<SparseMatrixType> repeatedJacobian = std::make_shared<SparseMatrixType>();
342     Вызывает RepeatRowsOfSparseMatrix<T>(*block.sparseMatrix, *repeatedJacobian, N)
343     Вызывает newBlocks.emplace_back(Block{ std::move(repeatedJacobian), std::shared_ptr<const DenseMatrixType>(), block.startCol, block.endCol, block.scale })
345   Иначе
347     Объявляет — auto repeated = std::make_shared<DenseMatrixType>(block.denseMatrix->replicate(N, 1));
348     Вызывает newBlocks.emplace_back(Block{ std::shared_ptr<const SparseMatrixType>(), std::move(repeated), block.startCol, block.endCol, block.scale })
351 Возвращает newBlockJacobian
```

<a id="sym-487037"></a>

## BlockJacobian::Row

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 355 · function

```
Eigen::SparseVector<T> BlockJacobian::Row(int row) const
```

AST · строки 355–379

```
357 Объявляет — Eigen::SparseVector<T> svec(this->Cols());
358 Вызывает svec.reserve(NonZeros(row))
359 Вызывает svec.startVec(0)
360 Перебор — for (const Block& block : m_blocks)
362   Если (block.sparseMatrix)
364     Цикл — for (int idx = block.sparseMatrix->outerIndexPtr()[row]; idx < block.sparseMatrix->outerIndexPtr()[row + 1]; ++idx)
366       Записывает в svec.insertBack(block.sparseMatrix->innerIndexPtr()[idx]) значение block.scale * block.sparseMatrix->valuePtr()[idx]
369   Иначе
371     Цикл — for (Eigen::Index i = 0; i < block.denseMatrix->cols(); ++i)
373       Записывает в svec.insertBack(block.startCol + i) значение block.scale * (*block.denseMatrix)(row, i)
377 Вызывает svec.finalize()
378 Возвращает svec
```

<a id="sym-487038"></a>

## BlockJacobian::AddJx

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 382 · function

```
void BlockJacobian::AddJx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

AST · строки 382–398

```
384 Вызывает CARBON_PRECONDITION(int(result.size()) == this->Rows(), "the output vector must match the number of rows")
385 Вызывает CARBON_PRECONDITION(int(x.size()) == this->Cols(), "the input vector must match the number of columns")
387 Перебор — for (const Block& block : m_blocks)
389   Если (block.sparseMatrix)
391     Обновляет result операцией += с (block.scale * scale) * ((*block.sparseMatrix) * x)
393   Иначе
395     Обновляет result операцией += с (block.scale * scale) * ((*block.denseMatrix) * x.segment(block.startCol, block.endCol - block.startCol))
```

<a id="sym-487039"></a>

## BlockJacobian::AddJtx

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 401 · function

```
void BlockJacobian::AddJtx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

AST · строки 401–417

```
403 Вызывает CARBON_PRECONDITION(int(result.size()) == this->Cols(), "the output vector must match the number of columns")
404 Вызывает CARBON_PRECONDITION(int(x.size()) == this->Rows(), "the input vector must match the number of rows")
406 Перебор — for (const Block& block : m_blocks)
408   Если (block.sparseMatrix)
410     Обновляет result.head(block.endCol) операцией += с (block.scale * scale) * (block.sparseMatrix->transpose() * x)
412   Иначе
414     Обновляет result.segment(block.startCol, block.endCol - block.startCol) операцией += с (block.scale * scale) * (block.denseMatrix->transpose() * x)
```

<a id="sym-487040"></a>

## BlockJacobian::AddSparseJtJLower

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 420 · function

```
void BlockJacobian::AddSparseJtJLower(std::vector<Eigen::Triplet<T>> & JtJ,const T scale) const
```

AST · строки 420–528

```
422 Цикл — for (size_t i = 0; i < m_blocks.size(); ++i)
424   Цикл — for (size_t j = 0; j <= i; ++j)
426     Если (i == j)
428       Объявляет — const auto& block = m_blocks[i];
429       Объявляет — const T totScale = block.scale * block.scale * scale;
430       Если (block.sparseMatrix)
432         Цикл — for (int r = 0; r < (int)block.sparseMatrix->rows(); ++r)
434           Цикл — for (typename SparseMatrix<T>::InnerIterator it(*block.sparseMatrix, r); it; ++it)
436             Цикл — for (typename SparseMatrix<T>::InnerIterator it2(*block.sparseMatrix, r); it2; ++it2)
438               Если (it2.col() <= it.col())
440                 Вызывает JtJ.push_back(Eigen::Triplet<T>((int)it.col(), (int)it2.col(), totScale * it.value() * it2.value()))
442               Иначе
444                 Выходит из ближайшего цикла или switch — break;
450       Иначе
452         Объявляет — const Eigen::Matrix<T, -1, -1, Eigen::RowMajor> res = (block.denseMatrix->transpose() * (*block.denseMatrix)).template triangularView<Eigen::Lower>();
454         Цикл — for (int r = 0; r < (int)res.rows(); ++r)
456           Цикл — for (int c = 0; c <= r; ++c)
458             Вызывает JtJ.push_back(Eigen::Triplet<T>(block.startCol + r, block.startCol + c, totScale * res(r, c)))
463     Иначе
465       Объявляет — const auto& b1 = m_blocks[i];
466       Объявляет — const auto& b2 = m_blocks[j];
467       Объявляет — const T totScale = b1.scale * b2.scale * scale;
468       Если (b1.sparseMatrix)
470         Если (b2.sparseMatrix)
472           Цикл — for (int r = 0; r < (int)b1.sparseMatrix->rows(); ++r)
474             Цикл — for (typename SparseMatrix<T>::InnerIterator it(*b1.sparseMatrix, r); it; ++it)
476               Цикл — for (typename SparseMatrix<T>::InnerIterator it2(*b2.sparseMatrix, r); it2; ++it2)
478                 Вызывает JtJ.push_back(Eigen::Triplet<T>((int)it.col(), (int)it2.col(), totScale * it.value() * it2.value()))
483         Иначе
485           Объявляет — const Eigen::Matrix<T, -1, -1, Eigen::RowMajor> res = b1.sparseMatrix->block(0, b1.startCol, Rows(), b1.endCol - b1.startCol).transpose() * (*b2.denseMatrix);
488           Цикл — for (int r = 0; r < (int)res.rows(); ++r)
490             Цикл — for (int c = 0; c < (int)res.cols(); ++c)
492               Вызывает JtJ.push_back(Eigen::Triplet<T>(b1.startCol + r, b2.startCol + c, totScale * res(r, c)))
497       Иначе
499         Если (b2.sparseMatrix)
501           Объявляет — const Eigen::Matrix<T, -1, -1, Eigen::RowMajor> res = b1.denseMatrix->transpose() * b2.sparseMatrix->block(0, b2.startCol, Rows(), b2.endCol - b2.startCol);
505           Цикл — for (int r = 0; r < (int)res.rows(); ++r)
507             Цикл — for (int c = 0; c < (int)res.cols(); ++c)
509               Вызывает JtJ.push_back(Eigen::Triplet<T>(b1.startCol + r, b2.startCol + c, totScale * res(r, c)))
513         Иначе
515           Объявляет — const Eigen::Matrix<T, -1, -1, Eigen::RowMajor> res = b1.denseMatrix->transpose() * (*b2.denseMatrix);
516           Цикл — for (int r = 0; r < (int)res.rows(); ++r)
518             Цикл — for (int c = 0; c < (int)res.cols(); ++c)
520               Вызывает JtJ.push_back(Eigen::Triplet<T>(b1.startCol + r, b2.startCol + c, totScale * res(r, c)))
```

<a id="sym-487041"></a>

## BlockJacobian::AddDenseJtJLower

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/BlockJacobian.cpp, строка 531 · function

```
void BlockJacobian::AddDenseJtJLower(Eigen::Ref<Eigen::Matrix<T,-1,-1>> JtJ,const T scale,TaskThreadPool * threadPool) const
```

AST · строки 531–591

```
533 Если ((int(JtJ.cols()) != this->Cols()) || (int(JtJ.rows()) != this->Cols()))
535   Вызывает CARBON_CRITICAL("JtJ must match the number of columns")
538 Цикл — for (size_t i = 0; i < m_blocks.size(); ++i)
540   Цикл — for (size_t j = 0; j <= i; ++j)
542     Если (i == j)
544       Объявляет — const auto& block = m_blocks[i];
545       Если (block.sparseMatrix)
547         Обновляет JtJ.block(0, 0, block.endCol, block.endCol) операцией += с (block.scale * block.scale * scale) * (block.sparseMatrix->transpose() * (*block.sparseMatrix)).template triangularView<Eigen::Lower>()
551       Иначе
553         Объявляет — const int cols = block.endCol - block.startCol;
554         Вызывает ParallelAtALowerAdd<T>(JtJ.block(block.startCol, block.startCol, cols, cols), *block.denseMatrix, (block.scale * block.scale * scale), threadPool)
557     Иначе
559       Объявляет — const auto& b1 = m_blocks[i];
560       Объявляет — const auto& b2 = m_blocks[j];
561       Объявляет — const T totScale = b1.scale * b2.scale * scale;
562       Если (b1.sparseMatrix)
564         Если (b2.sparseMatrix)
566           Объявляет — auto JtJblock = JtJ.block(0, 0, b1.endCol, b2.endCol);
567           Обновляет JtJblock операцией += с totScale * (b1.sparseMatrix->transpose() * (*b2.sparseMatrix))
569         Иначе
571           Объявляет — auto JtJblock = JtJ.block(0, b2.startCol, b1.endCol, b2.endCol - b2.startCol);
572           Обновляет JtJblock операцией += с totScale * (b1.sparseMatrix->transpose() * (*b2.denseMatrix))
575       Иначе
577         Если (b2.sparseMatrix)
579           Объявляет — auto JtJblock = JtJ.block(b1.startCol, 0, b1.endCol - b1.startCol, b2.endCol);
580           Обновляет JtJblock операцией += с totScale * (b1.denseMatrix->transpose() * (*b2.sparseMatrix))
582         Иначе
584           Объявляет — auto JtJblock = JtJ.block(b1.startCol, b2.startCol, b1.endCol - b1.startCol, b2.endCol - b2.startCol);
585           Обновляет JtJblock операцией += с totScale * (b1.denseMatrix->transpose() * (*b2.denseMatrix))
```

<a id="sym-487042"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Cost.cpp, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–39

```
13 Если (m_costTerms.size() == 0)
15   Возвращает Vector<T>()
17 Иначе
17   Если (m_costTerms.size() == 1)
19     Если (m_costTerms[0].weight == T(1))
21       Возвращает m_costTerms[0].diffdata.Value()
23     Объявляет — const CostTerm& costTerm = m_costTerms[0];
24     Объявляет — const T sqrtWeight = std::sqrt(costTerm.weight);
25     Возвращает sqrtWeight * costTerm.diffdata.Value()
27   Иначе
29     Объявляет — int offset = 0;
30     Объявляет — Vector<T> values(Size());
31     Цикл — for (int i = 0; i < NumTerms(); ++i)
33       Объявляет — const int rows = int(m_costTerms[i].diffdata.Value().size());
34       Записывает в values.segment(offset, rows) значение std::sqrt(m_costTerms[i].weight) * m_costTerms[i].diffdata.Value()
35       Обновляет offset операцией += с rows
37     Возвращает values
```

<a id="sym-487043"></a>

## Cost::CostToDiffData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Cost.cpp, строка 42 · function

```
DiffData<T> Cost::CostToDiffData() const
```

AST · строки 42–156

```
44 Если (m_costTerms.size() == 0)
46   Возвращает DiffData<T>(Vector<T>())
49 Если (m_costTerms.size() == 1)
51   Если (m_costTerms[0].weight == T(1))
53     Возвращает m_costTerms[0].diffdata.Clone()
55   Объявляет — const CostTerm& costTerm = m_costTerms[0];
56   Объявляет — const T sqrtWeight = std::sqrt(costTerm.weight);
57   Если (costTerm.diffdata.HasJacobian())
59     Возвращает DiffData<T>(sqrtWeight * costTerm.diffdata.Value(), costTerm.diffdata.Jacobian().Scale(sqrtWeight))
61   Иначе
63     Возвращает DiffData<T>(sqrtWeight * costTerm.diffdata.Value())
70 Объявляет — int totalRows = 0;
71 Объявляет — int startCol = std::numeric_limits<int>::max();
72 Объявляет — int maxCols = 0;
73 Объявляет — std::vector<int> rowOffsets;
74 Объявляет — bool anyJacobian = false;
75 Перебор — for (const CostTerm& costTerm : m_costTerms)
77   Вызывает rowOffsets.push_back(totalRows)
78   Обновляет totalRows операцией += с costTerm.diffdata.Size()
79   Если (costTerm.diffdata.HasJacobian())
81     Записывает в maxCols значение std::max<int>(costTerm.diffdata.Jacobian().Cols(), maxCols)
82     Записывает в startCol значение std::min<int>(costTerm.diffdata.Jacobian().StartCol(), startCol)
83     Записывает в anyJacobian значение true
88 Объявляет — Vector<T> values(totalRows);
89 Цикл — for (int i = 0; i < NumTerms(); ++i)
91   Записывает в values.segment(rowOffsets[i], m_costTerms[i].diffdata.Value().size()) значение std::sqrt(m_costTerms[i].weight) * m_costTerms[i].diffdata.Value()
94 Объявляет — JacobianConstPtr<T> Jacobian;
96 Если (anyJacobian)
99   Объявляет — std::vector<SparseMatrixConstPtr<T>> jacobians;
100   Цикл — for (int i = 0; i < NumTerms(); ++i)
102     Объявляет — const CostTerm& costTerm = m_costTerms[i];
103     Объявляет — const int rows = costTerm.diffdata.Size();
104     Если (costTerm.diffdata.HasJacobian())
106       Объявляет — SparseMatrixConstPtr<T> resizedJacobian;
107       Если (costTerm.weight == T(1))
109         Если (costTerm.diffdata.Jacobian().Cols() != maxCols)
112           Объявляет — SparseMatrixPtr<T> jacobian = std::make_shared<SparseMatrix<T>>(*costTerm.diffdata.Jacobian().AsSparseMatrix());
114           Вызывает jacobian->conservativeResize(rows, maxCols)
115           Записывает в resizedJacobian значение jacobian
117         Иначе
119           Записывает в resizedJacobian значение costTerm.diffdata.Jacobian().AsSparseMatrix()
122       Иначе
125         Объявляет — SparseMatrixPtr<T> scaledJacobian = std::make_shared<SparseMatrix<T>>(*costTerm.diffdata.Jacobian().Scale(std::sqrt( costTerm.weight))->AsSparseMatrix());
127         Вызывает CARBON_ASSERT(scaledJacobian->cols() <= maxCols, "number of columns of resize jacobian need to be smaller or equal the total number of columns")
130         Вызывает scaledJacobian->conservativeResize(rows, maxCols)
131         Записывает в resizedJacobian значение scaledJacobian
133       Вызывает CARBON_ASSERT(resizedJacobian->rows() == rows, "rows of resized jacobian need to match value size")
134       Вызывает CARBON_ASSERT(resizedJacobian->cols() == maxCols, "number of columns of resized jacobian need to be equal the total number of columns")
135       Вызывает jacobians.push_back(resizedJacobian)
137     Иначе
139       Вызывает jacobians.push_back(std::make_shared<SparseMatrix<T>>(rows, maxCols))
144   Объявляет — std::vector<std::reference_wrapper<const SparseMatrix<T>>> jacobianRefs;
145   Цикл — for (int i = 0; i < int(jacobians.size()); i++)
147     Вызывает jacobianRefs.push_back(*jacobians[i])
149   Объявляет — SparseMatrixPtr<T> concatenatedJacobian = std::make_shared<SparseMatrix<T>>();
151   Вызывает ConcatenateSparseMatricesAlongRowDimension<T>(jacobianRefs, *concatenatedJacobian)
152   Записывает в Jacobian значение std::make_shared<SparseJacobian<T>>(concatenatedJacobian, startCol)
155 Возвращает DiffData<T>(values, Jacobian)
```

<a id="sym-487044"></a>

## Cost::HasJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Cost.cpp, строка 159 · function

```
bool Cost::HasJacobian() const
```

AST · строки 159–169

```
161 Перебор — for (const auto& costTerm : m_costTerms)
163   Если (!costTerm.diffdata.HasJacobian())
165     Возвращает false
168 Возвращает true
```

<a id="sym-487045"></a>

## Cost::Cols

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Cost.cpp, строка 172 · function

```
int Cost::Cols() const
```

AST · строки 172–184

```
174 Если (!HasJacobian())
176   Вызывает CARBON_CRITICAL("cost terms do not contain a Jacobian")
178 Объявляет — int cols = 0;
179 Перебор — for (const auto& costTerm : m_costTerms)
181   Записывает в cols значение std::max<int>(cols, costTerm.diffdata.Jacobian().Cols())
183 Возвращает cols
```

<a id="sym-487046"></a>

## Cost::AddJx

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Cost.cpp, строка 187 · function

```
void Cost::AddJx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

AST · строки 187–210

```
189 Если (!HasJacobian())
191   Вызывает CARBON_CRITICAL("cost terms do not contain a Jacobian")
193 Если (int(result.size()) != Rows())
195   Вызывает CARBON_CRITICAL("the result vector must match the size of the Cost terms")
197 Если (int(x.size()) != Cols())
199   Вызывает CARBON_CRITICAL("the input vector must match the number of variables of the cost terms")
202 Объявляет — int offset = 0;
203 Перебор — for (const auto& costTerm : m_costTerms)
205   Объявляет — const int rows = costTerm.diffdata.Jacobian().Rows();
206   Объявляет — const int cols = costTerm.diffdata.Jacobian().Cols();
207   Вызывает costTerm.diffdata.Jacobian().AddJx(result.segment(offset, rows), x.segment(0, cols), (scale * std::sqrt(costTerm.weight)))
208   Обновляет offset операцией += с rows
```

<a id="sym-487047"></a>

## Cost::AddJtx

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Cost.cpp, строка 213 · function

```
void Cost::AddJtx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

AST · строки 213–236

```
215 Если (!HasJacobian())
217   Вызывает CARBON_CRITICAL("cost terms do not contain a Jacobian")
219 Если (int(x.size()) != Rows())
221   Вызывает CARBON_CRITICAL("the result vector must match the number of variables of the cost terms")
223 Если (int(result.size()) != Cols())
225   Вызывает CARBON_CRITICAL("the input vector must match the size of the Cost terms: {} vs {}", int(result.size()), Cols())
228 Объявляет — int offset = 0;
229 Перебор — for (const auto& costTerm : m_costTerms)
231   Объявляет — const int rows = costTerm.diffdata.Jacobian().Rows();
232   Объявляет — const int cols = costTerm.diffdata.Jacobian().Cols();
233   Вызывает costTerm.diffdata.Jacobian().AddJtx(result.segment(0, cols), x.segment(offset, rows), scale * std::sqrt(costTerm.weight))
234   Обновляет offset операцией += с rows
```

<a id="sym-487048"></a>

## Cost::AddDenseJtJLower

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Cost.cpp, строка 239 · function

```
void Cost::AddDenseJtJLower(Eigen::Ref<Eigen::Matrix<T,-1,-1>> JtJ,const T scale,TaskThreadPool * threadPool) const
```

AST · строки 239–251

```
241 Если (!HasJacobian())
243   Вызывает CARBON_CRITICAL("cost terms do not contain a Jacobian")
246 Перебор — for (const auto& costTerm : m_costTerms)
248   Объявляет — const int cols = costTerm.diffdata.Jacobian().Cols();
249   Вызывает costTerm.diffdata.Jacobian().AddDenseJtJLower(JtJ.block(0, 0, cols, cols), scale * costTerm.weight, threadPool)
```

<a id="sym-487049"></a>

## Cost::AddSparseJtJLower

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Cost.cpp, строка 254 · function

```
void Cost::AddSparseJtJLower(std::vector<Eigen::Triplet<T>> & JtJ,const T scale) const
```

AST · строки 254–265

```
256 Если (!HasJacobian())
258   Вызывает CARBON_CRITICAL("cost terms do not contain a Jacobian")
261 Перебор — for (const auto& costTerm : m_costTerms)
263   Вызывает costTerm.diffdata.Jacobian().AddSparseJtJLower(JtJ, scale * costTerm.weight)
```

<a id="sym-487050"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 7–17

```
14 Объявляет — SparseMatrixPtr<T> sparseMatrix = std::make_shared<SparseMatrix<T>>();
15 Вызывает SparseMatrixMultiply(sparseMat, false, *m_sparseMatrix, false, *sparseMatrix)
16 Возвращает std::make_shared<SparseJacobian<T>>(std::move(sparseMatrix), this->StartCol())
```

<a id="sym-487051"></a>

## SparseJacobian::CopyToDenseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 20 · function

```
void SparseJacobian::CopyToDenseMatrix(Eigen::Ref<Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> dense) const
```

AST · строки 20–31

```
22 Если (this->Cols() - this->StartCol() != int(dense.cols()))
24   Вызывает CARBON_CRITICAL("number of columns do not match")
26 Если (int(dense.rows()) != this->Rows())
28   Вызывает CARBON_CRITICAL("number of rows do not match")
30 Записывает в dense значение m_sparseMatrix->block(0, this->StartCol(), dense.rows(), dense.cols())
```

<a id="sym-487052"></a>

## SparseJacobian::Add

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 34 · function

```
JacobianConstPtr<T> SparseJacobian::Add(JacobianConstPtr<T> other) const
```

AST · строки 34–39

```
36 Объявляет — SparseMatrixPtr<T> J = std::make_shared<SparseMatrix<T>>();
37 Записывает в *J значение AddSparseMatricesAndPadColumns<T>(*m_sparseMatrix, *(other->AsSparseMatrix()), /*squeeze=*/false)
38 Возвращает std::make_shared<SparseJacobian<T>>(std::move(J), std::min<int>(this->StartCol(), other->StartCol()))
```

<a id="sym-487053"></a>

## SparseJacobian::Subtract

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 42 · function

```
JacobianConstPtr<T> SparseJacobian::Subtract(JacobianConstPtr<T> other) const
```

AST · строки 42–47

```
44 Объявляет — SparseMatrixPtr<T> J = std::make_shared<SparseMatrix<T>>();
45 Записывает в *J значение AddSparseMatricesAndPadColumns<T>(*m_sparseMatrix, -*(other->AsSparseMatrix()), /*squeeze=*/false)
46 Возвращает std::make_shared<SparseJacobian<T>>(std::move(J), std::min<int>(this->StartCol(), other->StartCol()))
```

<a id="sym-487054"></a>

## SparseJacobian::Scale

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 50 · function

```
JacobianConstPtr<T> SparseJacobian::Scale(T scale) const
```

AST · строки 50–53

```
52 Возвращает std::make_shared<SparseJacobian<T>>(std::make_shared<SparseMatrix<T>>(scale * *m_sparseMatrix), this->StartCol())
```

<a id="sym-487055"></a>

## SparseJacobian::RowGather

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 56 · function

```
JacobianConstPtr<T> SparseJacobian::RowGather(const Eigen::VectorX<int> & blockIndices,int blockSize) const
```

AST · строки 56–61

```
58 Объявляет — SparseMatrixPtr<T> jacobian = std::make_shared<SparseMatrix<T>>();
59 Записывает в *jacobian значение TITAN_NAMESPACE::RowGather(*m_sparseMatrix, blockIndices, blockSize)
60 Возвращает std::make_shared<SparseJacobian<T>>(std::move(jacobian), this->StartCol())
```

<a id="sym-487056"></a>

## SparseJacobian::RowScatter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 64 · function

```
JacobianConstPtr<T> SparseJacobian::RowScatter(int outputSize,const Eigen::VectorX<int> & blockIndices,int blockSize) const
```

AST · строки 64–69

```
66 Объявляет — SparseMatrixPtr<T> jacobian = std::make_shared<SparseMatrix<T>>();
67 Записывает в *jacobian значение TITAN_NAMESPACE::RowScatter(*m_sparseMatrix, outputSize, blockIndices, blockSize)
68 Возвращает std::make_shared<SparseJacobian<T>>(std::move(jacobian), this->StartCol())
```

<a id="sym-487057"></a>

## SparseJacobian::Repeat

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 72 · function

```
JacobianConstPtr<T> SparseJacobian::Repeat(int N) const
```

AST · строки 72–77

```
74 Объявляет — SparseMatrixPtr<T> repeatedJacobian = std::make_shared<SparseMatrix<T>>();
75 Вызывает RepeatRowsOfSparseMatrix<T>(*m_sparseMatrix, *repeatedJacobian, N)
76 Возвращает std::make_shared<SparseJacobian<T>>(std::move(repeatedJacobian), this->StartCol())
```

<a id="sym-487058"></a>

## SparseJacobian::Row

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 80 · function

```
Eigen::SparseVector<T> SparseJacobian::Row(int row) const
```

Возвращает результат m_sparseMatrix->row с аргументами row. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает m_sparseMatrix->row(row)
```

<a id="sym-487059"></a>

## SparseJacobian::AddJx

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 86 · function

```
void SparseJacobian::AddJx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

AST · строки 86–93

```
88 Если (int(x.size()) != this->Cols())
90   Вызывает CARBON_CRITICAL("the input vector must match the number of columns")
92 Обновляет result операцией += с scale * ((*m_sparseMatrix) * x)
```

<a id="sym-487060"></a>

## SparseJacobian::AddJtx

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 96 · function

```
void SparseJacobian::AddJtx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

AST · строки 96–103

```
98 Если (int(x.size()) != this->Rows())
100   Вызывает CARBON_CRITICAL("the input vector must match the number of rows")
102 Обновляет result операцией += с scale * (m_sparseMatrix->transpose() * x)
```

<a id="sym-487061"></a>

## SparseJacobian::AddSparseJtJLower

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 106 · function

```
void SparseJacobian::AddSparseJtJLower(SparseMatrix<T> & JtJ,const T scale) const
```

AST · строки 106–124

```
108 Ветка препроцессора — #ifdef EIGEN_USE_MKL_ALL
109   Объявляет — Eigen::SparseMatrix<T, Eigen::RowMajor> tmpJtJ;
110   Вызывает mkl::ComputeAtA(*m_sparseMatrix, tmpJtJ)
111   Если (tmpJtJ.cols() < JtJ.cols())
113     Вызывает tmpJtJ.conservativeResize(JtJ.rows(), JtJ.cols())
115   Обновляет JtJ операцией += с scale * tmpJtJ.template triangularView<Eigen::Lower>()
116   Ветка препроцессора — #else
117     Объявляет — Eigen::SparseMatrix<T, Eigen::RowMajor> result = scale * (m_sparseMatrix->transpose() * (*m_sparseMatrix));
118     Если (result.cols() < JtJ.cols())
120       Вызывает result.conservativeResize(JtJ.rows(), JtJ.cols())
122     Обновляет JtJ операцией += с result.template triangularView<Eigen::Lower>()
```

<a id="sym-487062"></a>

## SparseJacobian::AddSparseJtJLower

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 127 · function

```
void SparseJacobian::AddSparseJtJLower(std::vector<Eigen::Triplet<T>> & JtJ,const T scale) const
```

AST · строки 127–146

```
129 Цикл — for (int r = 0; r < (int)m_sparseMatrix->rows(); ++r)
131   Цикл — for (typename SparseMatrix<T>::InnerIterator it(*m_sparseMatrix, r); it; ++it)
133     Цикл — for (typename SparseMatrix<T>::InnerIterator it2(*m_sparseMatrix, r); it2; ++it2)
135       Если (it2.col() <= it.col())
137         Вызывает JtJ.push_back(Eigen::Triplet<T>((int)it.col(), (int)it2.col(), scale * it.value() * it2.value()))
139       Иначе
141         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-487063"></a>

## SparseJacobian::AddDenseJtJLower

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 149 · function

```
void SparseJacobian::AddDenseJtJLower(Eigen::Ref<Eigen::Matrix<T,-1,-1>> JtJ,const T scale,TaskThreadPool * threadPool) const
```

AST · строки 149–167

```
151 Операция — (void)threadPool
152 Если ((int(JtJ.cols()) != this->Cols()) || (int(JtJ.rows()) != this->Cols()))
154   Вызывает CARBON_CRITICAL("JtJ must match the number of columns")
157 Если (m_sparseMatrix->nonZeros() == 0)
158   Завершает вызов без значения
160 Ветка препроцессора — #ifdef EIGEN_USE_MKL_ALL
161   Объявляет — Eigen::SparseMatrix<T, Eigen::RowMajor> tmpJtJ;
162   Вызывает mkl::ComputeAtA(*m_sparseMatrix, tmpJtJ)
163   Обновляет JtJ операцией += с scale * tmpJtJ.template triangularView<Eigen::Lower>()
164   Ветка препроцессора — #else
165     Обновляет JtJ операцией += с scale * (m_sparseMatrix->transpose() * (*m_sparseMatrix)).template triangularView<Eigen::Lower>()
```

<a id="sym-487064"></a>

## DenseJacobian::AsSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 174 · function

```
SparseMatrixConstPtr<T> DenseJacobian::AsSparseMatrix() const
```

AST · строки 174–181

```
176 Вызывает LOG_WARNING("this method is inefficient and should not be called")
177 Объявляет — auto smat = std::make_shared<SparseMatrix<T>>();
178 Вызывает Dense2Sparse(*m_denseMatrix, *smat, 0, this->StartCol())
180 Возвращает std::make_shared<SparseMatrix<T>>(std::move(smat->pruned()))
```

<a id="sym-487065"></a>

## DenseJacobian::CopyToDenseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 184 · function

```
void DenseJacobian::CopyToDenseMatrix(Eigen::Ref<Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> dense) const
```

AST · строки 184–195

```
186 Если (this->Cols() - this->StartCol() != int(dense.cols()))
188   Вызывает CARBON_CRITICAL("number of columns do not match")
190 Если (int(dense.rows()) != this->Rows())
192   Вызывает CARBON_CRITICAL("number of rows do not match")
194 Записывает в dense значение *m_denseMatrix
```

<a id="sym-487066"></a>

## DenseJacobian::Premultiply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 198 · function

```
JacobianConstPtr<T> DenseJacobian::Premultiply(const SparseMatrix<T> & sparseMat) const
```

AST · строки 198–202

```
200 Объявляет — auto result = std::make_shared<DenseMatrixType>(sparseMat * (*m_denseMatrix));
201 Возвращает std::make_shared<DenseJacobian<T>>(std::move(result), this->StartCol())
```

<a id="sym-487067"></a>

## DenseJacobian::Add

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 205 · function

```
JacobianConstPtr<T> DenseJacobian::Add(JacobianConstPtr<T>) const
```

Передаёт управление CARBON_CRITICAL с аргументами "not implemented". Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает CARBON_CRITICAL("not implemented")
```

<a id="sym-487068"></a>

## DenseJacobian::Subtract

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 211 · function

```
JacobianConstPtr<T> DenseJacobian::Subtract(JacobianConstPtr<T>) const
```

Передаёт управление CARBON_CRITICAL с аргументами "not implemented". Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает CARBON_CRITICAL("not implemented")
```

<a id="sym-487069"></a>

## DenseJacobian::Scale

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 217 · function

```
JacobianConstPtr<T> DenseJacobian::Scale(T scale) const
```

AST · строки 217–220

```
219 Возвращает std::make_shared<DenseJacobian<T>>(std::make_unique<DenseMatrixType>(scale * (*m_denseMatrix)), this->StartCol())
```

<a id="sym-487070"></a>

## DenseJacobian::RowGather

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 223 · function

```
JacobianConstPtr<T> DenseJacobian::RowGather(const Eigen::VectorX<int> &,int) const
```

Передаёт управление CARBON_CRITICAL с аргументами "not implemented". Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает CARBON_CRITICAL("not implemented")
```

<a id="sym-487071"></a>

## DenseJacobian::RowScatter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 229 · function

```
JacobianConstPtr<T> DenseJacobian::RowScatter(int,const Eigen::VectorX<int> &,int) const
```

Передаёт управление CARBON_CRITICAL с аргументами "not implemented". Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает CARBON_CRITICAL("not implemented")
```

<a id="sym-487072"></a>

## DenseJacobian::Repeat

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 235 · function

```
JacobianConstPtr<T> DenseJacobian::Repeat(int N) const
```

AST · строки 235–239

```
237 Объявляет — auto repeated = std::make_unique<DenseMatrixType>(m_denseMatrix->replicate(N, 1));
238 Возвращает std::make_shared<DenseJacobian<T>>(std::move(repeated), this->StartCol())
```

<a id="sym-487073"></a>

## DenseJacobian::Row

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 242 · function

```
Eigen::SparseVector<T> DenseJacobian::Row(int row) const
```

AST · строки 242–253

```
244 Объявляет — Eigen::SparseVector<T> svec(this->Cols());
245 Вызывает svec.reserve(m_denseMatrix->cols())
246 Вызывает svec.startVec(0)
247 Цикл — for (Eigen::Index i = 0; i < m_denseMatrix->cols(); ++i)
249   Записывает в svec.insertBack(this->StartCol() + i) значение (*m_denseMatrix)(row, i)
251 Вызывает svec.finalize()
252 Возвращает svec
```

<a id="sym-487074"></a>

## DenseJacobian::AddJx

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 256 · function

```
void DenseJacobian::AddJx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

AST · строки 256–264

```
258 Вызывает CARBON_PRECONDITION(int(x.size()) == this->Cols(), "the input vector must match the number of columns")
259 Если (int(x.size()) != this->Cols())
261   Вызывает CARBON_CRITICAL("the input vector must match the number of columns")
263 Обновляет result операцией += с scale * ((*m_denseMatrix) * x.segment(this->StartCol(), m_denseMatrix->cols()))
```

<a id="sym-487075"></a>

## DenseJacobian::AddJtx

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 267 · function

```
void DenseJacobian::AddJtx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

AST · строки 267–275

```
269 Вызывает CARBON_PRECONDITION(int(x.size()) == this->Rows(), "the input vector must match the number of rows")
270 Если (int(x.size()) != this->Rows())
272   Вызывает CARBON_CRITICAL("the input vector must match the number of rows")
274 Обновляет result.segment(this->StartCol(), m_denseMatrix->cols()) операцией += с scale * (m_denseMatrix->transpose() * x)
```

<a id="sym-487076"></a>

## DenseJacobian::AddSparseJtJLower

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 278 · function

```
void DenseJacobian::AddSparseJtJLower(SparseMatrix<T> & JtJ,const T scale) const
```

AST · строки 278–285

```
280 Вызывает LOG_WARNING("this method is inefficient and should not be called")
281 Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor> dense = (scale * (m_denseMatrix->transpose() * (*m_denseMatrix))).template triangularView<Eigen::Lower>();
282 Объявляет — SparseMatrix<T> smat;
283 Вызывает Dense2Sparse(dense, smat, this->StartCol(), this->StartCol())
284 Обновляет JtJ операцией += с smat
```

<a id="sym-487077"></a>

## DenseJacobian::AddSparseJtJLower

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 288 · function

```
void DenseJacobian::AddSparseJtJLower(std::vector<Eigen::Triplet<T>> & JtJ,const T scale) const
```

AST · строки 288–298

```
290 Объявляет — const Eigen::Matrix<T, -1, -1> block = scale * (m_denseMatrix->transpose() * (*m_denseMatrix));
291 Цикл — for (int r = 0; r < (int)block.rows(); ++r)
293   Цикл — for (int c = 0; c <= r; ++c)
295     Вызывает JtJ.push_back(Eigen::Triplet<T>(this->StartCol() + r, this->StartCol() + c, block(r, c)))
```

<a id="sym-487078"></a>

## DenseJacobian::AddDenseJtJLower

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/Jacobian.cpp, строка 301 · function

```
void DenseJacobian::AddDenseJtJLower(Eigen::Ref<Eigen::Matrix<T,-1,-1>> JtJ,const T scale,TaskThreadPool * threadPool) const
```

AST · строки 301–309

```
303 Вызывает CARBON_PRECONDITION(int(JtJ.cols()) == this->Cols() && int(JtJ.rows()) == this->Cols(), "JtJ must match the number of columns")
304 Если ((int(JtJ.cols()) != this->Cols()) || (int(JtJ.rows()) != this->Cols()))
306   Вызывает CARBON_CRITICAL("JtJ must match the number of columns")
308 Вызывает ParallelAtALowerAdd<T>(JtJ.block(this->StartCol(), this->StartCol(), m_denseMatrix->cols(), m_denseMatrix->cols()), *m_denseMatrix, scale, threadPool)
```

<a id="sym-487079"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/BarycentricCoordinates.cpp, строка 5 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 5–47

```
12 Операция — static_assert(C == 3 || C == 4);
13 Если (C == 3)
15   Объявляет — Eigen::Matrix<T, 3, 2> A;
16   Записывает в A.col(0) значение vertices.col(indices[1]) - vertices.col(indices[0])
17   Записывает в A.col(1) значение vertices.col(indices[2]) - vertices.col(indices[0])
18   Если (A.col(0).cross(A.col(1)).norm() < T(1e-10))
20     Вызывает CARBON_CRITICAL("Attempting to compute barycentric coordinates w.r.t. a degenerate triangle")
22   Объявляет — Eigen::Vector<T, 2> ab = (A.transpose() * A).inverse() * A.transpose() * (p - vertices.col(indices[0]));
23   Объявляет — Eigen::Vector<T, 3> weights;
24   Записывает в weights[0] значение T(1.0) - ab[0] - ab[1]
25   Записывает в weights[1] значение ab[0]
26   Записывает в weights[2] значение ab[1]
27   Возвращает weights
29 Иначе
31   Объявляет — Eigen::Matrix<T, 3, 3> A;
32   Записывает в A.col(0) значение vertices.col(indices[1]) - vertices.col(indices[0])
33   Записывает в A.col(1) значение vertices.col(indices[2]) - vertices.col(indices[0])
34   Записывает в A.col(2) значение vertices.col(indices[3]) - vertices.col(indices[0])
35   Если (A.determinant() < T(1e-10))
37     Вызывает CARBON_CRITICAL("Attempting to compute barycentric coordinates w.r.t. a degenerate tet")
39   Объявляет — Eigen::Vector<T, 3> abc = A.inverse() * (p - vertices.col(indices[0]));
40   Объявляет — Eigen::Vector<T, 4> weights;
41   Записывает в weights[0] значение T(1.0) - abc[0] - abc[1] - abc[2]
42   Записывает в weights[1] значение abc[0]
43   Записывает в weights[2] значение abc[1]
44   Записывает в weights[3] значение abc[2]
45   Возвращает weights
```

<a id="sym-487080"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/BarycentricEmbedding.cpp, строка 9 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 9–94

```
14 Объявляет — auto threadPool = TITAN_NAMESPACE::TaskThreadPool::GlobalInstance(/*createIfNotAvailable=*/true);
16 Объявляет — const int numPoints = int(points.cols());
17 Вызывает m_barycentricCoordinates.resize(size_t(numPoints))
19 Объявляет — const int numTets = tetMesh.NumTets();
20 Объявляет — Eigen::Matrix<T, 3, -1> bboxMin(3, numTets);
21 Объявляет — Eigen::Matrix<T, 3, -1> bboxMax(3, numTets);
22 Цикл — for (int i = 0; i < numTets; ++i)
24   Объявляет — const Eigen::Vector4i indices = tetMesh.Tets().col(i);
25   Объявляет — Eigen::Matrix<T, 3, 4> vertices;
26   Цикл — for (int k = 0; k < 4; ++k)
28     Записывает в vertices.col(k) значение tetMesh.Vertices().col(indices[k])
30   Записывает в bboxMin.col(i) значение vertices.rowwise().minCoeff()
31   Записывает в bboxMax.col(i) значение vertices.rowwise().maxCoeff()
34 Объявляет — const Eigen::Matrix<T, 3, -1> delta = bboxMax - bboxMin;
35 Обновляет bboxMax операцией += с delta / 2
36 Обновляет bboxMin операцией -= с delta / 2
38 Объявляет — std::vector<Eigen::Matrix<T, 3, 3>> toTetCoordinates;
39 Цикл — for (int i = 0; i < numTets; ++i)
41   Объявляет — Eigen::Matrix<T, 3, 3> A;
42   Объявляет — const Eigen::Vector4i indices = tetMesh.Tets().col(i);
43   Записывает в A.col(0) значение tetMesh.Vertices().col(indices[1]) - tetMesh.Vertices().col(indices[0])
44   Записывает в A.col(1) значение tetMesh.Vertices().col(indices[2]) - tetMesh.Vertices().col(indices[0])
45   Записывает в A.col(2) значение tetMesh.Vertices().col(indices[3]) - tetMesh.Vertices().col(indices[0])
46   Если (A.determinant() < T(1e-6))
48     Вызывает CARBON_CRITICAL("Attempting to compute barycentric coordinates w.r.t. a degenerate tet")
50   Вызывает toTetCoordinates.push_back(A.inverse())
53 Объявляет — auto calculateEmbedding = [&](int start, int end) { for (int i = start; i < end; i++) { int bestTet = -1; Eigen::Vector<T, 4> bestWeights; T maxMinWeight = std::numeric_limits<T>::lowest(); for (int j = 0; j < tetMesh.NumTets(); j++) { bool outOfBounds = false; for (int k = 0; k < 3; ++k) { if ((points(k, i) < bboxMin(k, j)) || (points(k, i) > bboxMax(k, j))) { outOfBounds = true; } } if (outOfBounds) { continue; } // Eigen::Vector<T, 4> weights = BarycentricCoordinates<T, 4>::ComputeBarycentricCoordinates(points.col(i), tetMesh.Tets().col(j), // tetMesh.Vertices()); const Eigen::Vector<T, 3> abc = toTetCoordinates[j] * (points.col(i) - tetMesh.Vertices().col(tetMesh.Tets()(0, j))); Eigen::Vector<T, 4> weights; weights[0] = T(1.0) - abc[0] - abc[1] - abc[2]; weights[1] = abc[0]; weights[2] = abc[1]; weights[3] = abc[2]; const T minWeight = weights.minCoeff(); if (minWeight > maxMinWeight) { maxMinWeight = minWeight; bestTet = j; bestWeights = weights; } } m_barycentricCoordinates[i] = BarycentricCoordinates<T, 4>(tetMesh.Tets().col(bestTet), bestWeights); } };
93 Вызывает threadPool->AddTaskRangeAndWait(numPoints, calculateEmbedding)
```

<a id="sym-487081"></a>

## CARBON_NAMESPACE_BEGIN::__anonecfaf8c50102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/BarycentricEmbedding.cpp, строка 53 · function

```
CARBON_NAMESPACE_BEGIN::__anonecfaf8c50102(int start, int end)
```

Лямбда AST · строки 53–91

```
53 Захват лямбды — [&]
54 Цикл — for (int i = start; i < end; i++)
56   Объявляет — int bestTet = -1;
57   Объявляет — Eigen::Vector<T, 4> bestWeights;
58   Объявляет — T maxMinWeight = std::numeric_limits<T>::lowest();
60   Цикл — for (int j = 0; j < tetMesh.NumTets(); j++)
62     Объявляет — bool outOfBounds = false;
63     Цикл — for (int k = 0; k < 3; ++k)
65       Если ((points(k, i) < bboxMin(k, j)) || (points(k, i) > bboxMax(k, j)))
67         Записывает в outOfBounds значение true
70     Если (outOfBounds)
70       Переходит к следующей итерации — continue;
74     Объявляет — const Eigen::Vector<T, 3> abc = toTetCoordinates[j] * (points.col(i) - tetMesh.Vertices().col(tetMesh.Tets()(0, j)));
75     Объявляет — Eigen::Vector<T, 4> weights;
76     Записывает в weights[0] значение T(1.0) - abc[0] - abc[1] - abc[2]
77     Записывает в weights[1] значение abc[0]
78     Записывает в weights[2] значение abc[1]
79     Записывает в weights[3] значение abc[2]
81     Объявляет — const T minWeight = weights.minCoeff();
82     Если (minWeight > maxMinWeight)
84       Записывает в maxMinWeight значение minWeight
85       Записывает в bestTet значение j
86       Записывает в bestWeights значение weights
89   Записывает в m_barycentricCoordinates[i] значение BarycentricCoordinates<T, 4>(tetMesh.Tets().col(bestTet), bestWeights)
```

<a id="sym-487082"></a>

## BarycentricEmbedding::Serialize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/BarycentricEmbedding.cpp, строка 97 · function

```
void BarycentricEmbedding::Serialize(std::string fname) const
```

AST · строки 97–102

```
99 Объявляет — JsonElement json(JsonElement::JsonType::Object);
100 Вызывает Serialize(json)
101 Вызывает TITAN_NAMESPACE::WriteFile(fname, WriteJson(json))
```

<a id="sym-487083"></a>

## BarycentricEmbedding::Serialize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/BarycentricEmbedding.cpp, строка 105 · function

```
void BarycentricEmbedding::Serialize(JsonElement & json) const
```

AST · строки 105–124

```
107 Объявляет — JsonElement indices(JsonElement::JsonType::Array);
108 Объявляет — JsonElement weights(JsonElement::JsonType::Array);
110 Объявляет — const size_t numPoints = m_barycentricCoordinates.size();
111 Цикл — for (size_t i = 0; i < numPoints; i++)
113   Цикл — for (int c = 0; c < 4; c++)
115     Вызывает indices.Append(JsonElement(m_barycentricCoordinates[i].Index(c)))
116     Вызывает weights.Append(JsonElement(m_barycentricCoordinates[i].Weight(c)))
119 Объявляет — JsonElement jData(JsonElement::JsonType::Object);
120 Вызывает jData.Insert("numPoints", JsonElement(int(numPoints)))
121 Вызывает jData.Insert("indices", std::move(indices))
122 Вызывает jData.Insert("weights", std::move(weights))
123 Вызывает json.Insert("embedding", std::move(jData))
```

<a id="sym-487084"></a>

## BarycentricEmbedding::Deserialize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/BarycentricEmbedding.cpp, строка 127 · function

```
void BarycentricEmbedding::Deserialize(std::string fname)
```

AST · строки 127–127

```
127 Вызывает Deserialize(ReadJson(TITAN_NAMESPACE::ReadFile(fname)))
```

<a id="sym-487085"></a>

## BarycentricEmbedding::Deserialize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/BarycentricEmbedding.cpp, строка 130 · function

```
void BarycentricEmbedding::Deserialize(const JsonElement & json)
```

AST · строки 130–155

```
132 Если (!json.IsObject())
134   Вызывает CARBON_CRITICAL("BarycentricEmbedding expects a json dictionary")
136 Объявляет — const JsonElement& jData = json.Contains("embedding") ? json["embedding"] : json;
137 Объявляет — const size_t numPoints = jData["numPoints"].Get<size_t>();
138 Объявляет — const JsonElement& jIndices = jData["indices"];
139 Объявляет — const JsonElement& jWeights = jData["weights"];
141 Вызывает m_barycentricCoordinates.resize(numPoints)
142 Объявляет — Eigen::Vector<int, 4> indices;
143 Объявляет — Eigen::Vector<T, 4> weights;
144 Цикл — for (size_t i = 0; i < numPoints; i++)
146   Цикл — for (int c = 0; c < 4; c++)
148     Записывает в indices[c] значение jIndices[4 * i + c].Get<int>()
149     Записывает в weights[c] значение jWeights[4 * i + c].Get<T>()
151   Записывает в m_barycentricCoordinates[i] значение BarycentricCoordinates<T, 4>(indices, weights)
154 Если (!allAffine())
154   Вызывает CARBON_CRITICAL("Deserialized barycentrics are not affine")
```

<a id="sym-487086"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/CatmullRom.cpp, строка 5 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 5–20

```
14 Операция — static_assert(std::is_same<T, float>::value || std::is_same<T, double>::value, "T must be a float or double type");
16 Возвращает a * ((-t + T(2)) * t - T(1)) * t * T(0.5) + b * (((T(3) * t - T(5)) * t) * t + T(2)) * T(0.5) + c * ((-T(3) * t + T(4)) * t + T(1)) * t * T(0.5) + d * ((t - T(1)) * t * t) * T(0.5)
```

<a id="sym-487087"></a>

## GenerateCatmullRomSpline

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/CatmullRom.cpp, строка 23 · function

```
Eigen::Matrix<T,D,-1> GenerateCatmullRomSpline(const Eigen::Matrix<T,D,-1> & points,const std::vector<int> & n_points_per_section,bool closed)
```

AST · строки 23–147

```
25 Операция — static_assert(std::is_same<T, float>::value || std::is_same<T, double>::value, "T must be a float or double type");
27 Объявляет — int N_points = static_cast<int>(points.cols());
28 Вызывает CARBON_ASSERT(N_points >= 2, "catmull rom curve needs at least two points")
29 Вызывает CARBON_ASSERT(((static_cast<int>(n_points_per_section.size()) == (N_points - 1)) && (closed == false)) || ((static_cast<int>(n_points_per_section.size()) == N_points) && (closed == true)), "vector of number of points of sections does not match the requested number of control points")
33 Объявляет — std::vector<Eigen::Vector<T, D>> spline_points;
34 Объявляет — Eigen::Vector<T, D> a, b, c, d;
36 Если (points.cols() == 2)
38   Объявляет — Eigen::Vector<T, D> delta = points.col(1) - points.col(0);
39   Объявляет — Eigen::Vector<T, D> step = delta / T(n_points_per_section[0]);
40   Цикл — for (int i = 0; i <= n_points_per_section[0]; ++i)
42     Вызывает spline_points.emplace_back(points.col(0) + T(i) * step)
45 Иначе
47   Если (!closed)
49     Цикл — for (int i_point = 0; i_point < N_points - 1; i_point++)
51       Если (0 == i_point)
53         Записывает в a значение points.col(i_point)
54         Записывает в b значение points.col(i_point)
55         Записывает в c значение points.col(i_point + 1)
56         Записывает в d значение points.col(i_point + 2)
57         Вызывает spline_points.emplace_back(points.col(i_point))
58         Цикл — for (int j = 1; j <= n_points_per_section[i_point]; j++)
60           Объявляет — T t = (T(1) / T(n_points_per_section[i_point])) * j;
61           Вызывает spline_points.emplace_back(CatmullRomPointOnCurve<T>(a, b, c, d, t))
64       Иначе
64         Если (i_point == (N_points - 2))
66           Записывает в a значение points.col(i_point - 1)
67           Записывает в b значение points.col(i_point)
68           Записывает в c значение points.col(i_point + 1)
69           Записывает в d значение points.col(i_point + 1)
70           Цикл — for (int j = 1; j <= n_points_per_section[i_point]; j++)
72             Объявляет — T t = (T(1) / T(n_points_per_section[i_point])) * j;
73             Вызывает spline_points.emplace_back(CatmullRomPointOnCurve<T, D>(a, b, c, d, t))
76         Иначе
78           Записывает в a значение points.col(i_point - 1)
79           Записывает в b значение points.col(i_point)
80           Записывает в c значение points.col(i_point + 1)
81           Записывает в d значение points.col(i_point + 2)
82           Цикл — for (int j = 1; j <= n_points_per_section[i_point]; j++)
84             Объявляет — T t = (T(1) / n_points_per_section[i_point]) * j;
85             Вызывает spline_points.emplace_back(CatmullRomPointOnCurve<T, D>(a, b, c, d, t))
90   Иначе
92     Цикл — for (int i_point = 0; i_point < N_points; i_point++)
94       Если (0 == i_point)
96         Записывает в a значение points.col(N_points - 1)
97         Записывает в b значение points.col(i_point)
98         Записывает в c значение points.col(i_point + 1)
99         Записывает в d значение points.col(i_point + 2)
100         Вызывает spline_points.emplace_back(points.col(i_point))
101         Цикл — for (int j = 1; j <= n_points_per_section[i_point]; j++)
103           Объявляет — T t = (T(1) / n_points_per_section[i_point]) * j;
104           Вызывает spline_points.emplace_back(CatmullRomPointOnCurve<T, D>(a, b, c, d, t))
107       Иначе
107         Если (i_point == (N_points - 2))
109           Записывает в a значение points.col(i_point - 1)
110           Записывает в b значение points.col(i_point)
111           Записывает в c значение points.col(i_point + 1)
112           Записывает в d значение points.col(0)
113           Цикл — for (int j = 1; j <= n_points_per_section[i_point]; j++)
115             Объявляет — T t = (T(1) / n_points_per_section[i_point]) * j;
116             Вызывает spline_points.emplace_back(CatmullRomPointOnCurve<T, D>(a, b, c, d, t))
119         Иначе
119           Если (i_point == (N_points - 1))
121             Записывает в a значение points.col(i_point - 1)
122             Записывает в b значение points.col(i_point)
123             Записывает в c значение points.col(0)
124             Записывает в d значение points.col(1)
125             Цикл — for (int j = 1; j <= n_points_per_section[i_point]; j++)
127               Объявляет — T t = (T(1) / n_points_per_section[i_point]) * j;
128               Вызывает spline_points.emplace_back(CatmullRomPointOnCurve<T, D>(a, b, c, d, t))
131           Иначе
133             Записывает в a значение points.col(i_point - 1)
134             Записывает в b значение points.col(i_point)
135             Записывает в c значение points.col(i_point + 1)
136             Записывает в d значение points.col(i_point + 2)
137             Цикл — for (int j = 1; j <= n_points_per_section[i_point]; j++)
139               Объявляет — T t = (T(1) / n_points_per_section[i_point]) * j;
140               Вызывает spline_points.emplace_back(CatmullRomPointOnCurve<T, D>(a, b, c, d, t))
146 Возвращает Eigen::Map<const Eigen::Matrix<T, D, -1>>((const T*)spline_points.data(), D, spline_points.size())
```

<a id="sym-487088"></a>

## GenerateCatmullRomSpline

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/CatmullRom.cpp, строка 150 · function

```
Eigen::Matrix<T,D,-1> GenerateCatmullRomSpline(const Eigen::Matrix<T,D,-1> & points,int n_points_per_section,bool closed)
```

AST · строки 150–157

```
152 Операция — static_assert(std::is_same<T, float>::value || std::is_same<T, double>::value, "T must be a float or double type");
153 Вызывает CARBON_ASSERT(points.cols() >= 2, "catmull rom curve needs at least two points")
154 Возвращает closed ? GenerateCatmullRomSpline(points, std::vector<int>(points.cols(), n_points_per_section), true) : GenerateCatmullRomSpline(points, std::vector<int>(points.cols() - 1, n_points_per_section), false)
```

<a id="sym-487089"></a>

## CatmullRom::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/CatmullRom.cpp, строка 160 · function

```
void CatmullRom::Set(const Eigen::Matrix<T,D,-1> & controlPoints,int pointsPerSegment,bool closed)
```

AST · строки 160–166

```
162 Вызывает m_controlPoints.Set(controlPoints)
163 Вызывает m_sampledPoints.Set(GenerateCatmullRomSpline(controlPoints, pointsPerSegment, closed))
164 Записывает в m_pointsPerSegment значение pointsPerSegment
165 Записывает в m_closed значение closed
```

<a id="sym-487090"></a>

## CatmullRom::LinearResampling

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/CatmullRom.cpp, строка 169 · function

```
Eigen::Vector<T,-1> CatmullRom::LinearResampling(const Eigen::Vector<T,-1> & values) const
```

AST · строки 169–195

```
171 Объявляет — const int newSize = (IsClosed() && m_controlPoints.NumControlPoints() > 2) ? int(values.size() * PointsPerSegment() + 1) : int((values.size() - 1) * PointsPerSegment() + 1);
174 Объявляет — Eigen::Vector<T, -1> newValues(newSize);
175 Объявляет — const T step = T(1) / T(PointsPerSegment());
176 Записывает в newValues[0] значение values[0]
177 Цикл — for (int i = 0; i < int(values.size()) - 1; ++i)
179   Объявляет — const T delta = values[i + 1] - values[i];
180   Цикл — for (int k = 0; k < PointsPerSegment(); ++k)
182     Записывает в newValues[1 + PointsPerSegment() * i + k] значение values[i] + step * T(1 + k) * delta
185 Если (IsClosed() && (m_controlPoints.NumControlPoints() > 2))
187   Объявляет — const int lastIndex = int(values.size()) - 1;
188   Объявляет — const T delta = values[0] - values[lastIndex];
189   Цикл — for (int k = 0; k < PointsPerSegment(); ++k)
191     Записывает в newValues[1 + PointsPerSegment() * lastIndex + k] значение values[lastIndex] + step * T(1 + k) * delta
194 Возвращает newValues
```

<a id="sym-487091"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/ClosestPointData.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 7–17

```
12 Объявляет — Eigen::Vector<T, 3> tangent, bitangent, normal;
13 Вызывает CalculateLocalCoordSystem(inTransformedMeshVertices, tangent, bitangent, normal)
14 Объявляет — Eigen::Vector<T, 3> transformedPoint = bcs.template Evaluate<3>(inTransformedMeshVertices) + deltaInLocalCoordSystem.x() * tangent + deltaInLocalCoordSystem.y() * bitangent + (deltaInLocalCoordSystem.z() + normalOffset) * normal;
16 Возвращает transformedPoint
```

<a id="sym-487092"></a>

## ClosestPointData::ClosestPointData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/ClosestPointData.cpp, строка 20 · function

```
ClosestPointData::ClosestPointData(const Eigen::Matrix<T,3,-1> & inMeshVertices,const Eigen::Vector<T,3> & inPoint,const BarycentricCoordinates<T> & inBcs,const T & inWeight)
```

AST · строки 20–36

```
22 Инициализирует — : bcs(inBcs) , weight(inWeight)
25 Цикл — for (int i = 0; i < 3; ++i)
27   Если (inBcs.Index(i) < 0 || inBcs.Index(i) >= inMeshVertices.cols())
29     Вызывает CARBON_CRITICAL("Barycentric coordinate {} is out of range for the supplied {} mesh vertices", inBcs.Index(i), inMeshVertices.cols())
32 Объявляет — Eigen::Vector<T, 3> tangent, bitangent, normal;
33 Вызывает CalculateLocalCoordSystem(inMeshVertices, tangent, bitangent, normal)
34 Объявляет — Eigen::Vector<T, 3> delta = inPoint - bcs.template Evaluate<3>(inMeshVertices);
35 Записывает в deltaInLocalCoordSystem значение { delta.dot(tangent), delta.dot(bitangent), delta.dot(normal) }
```

<a id="sym-487093"></a>

## ClosestPointData::CalculateLocalCoordSystem

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/ClosestPointData.cpp, строка 39 · function

```
void ClosestPointData::CalculateLocalCoordSystem(const Eigen::Matrix<T,3,-1> & inMeshVertices,Eigen::Vector<T,3> & outTangent,Eigen::Vector<T,3> & outBitangent,Eigen::Vector<T,3> & outNormal) const
```

AST · строки 39–48

```
43 Объявляет — Eigen::Vector<T, 3> edge1 = inMeshVertices.col(bcs.Index(1)) - inMeshVertices.col(bcs.Index(0));
44 Объявляет — Eigen::Vector<T, 3> edge2 = inMeshVertices.col(bcs.Index(2)) - inMeshVertices.col(bcs.Index(0));
45 Записывает в outTangent значение edge1.normalized()
46 Записывает в outBitangent значение (edge2 - edge2.dot(outTangent) * outTangent).normalized()
47 Записывает в outNormal значение (edge1.cross(edge2)).normalized()
```

<a id="sym-487094"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/ClosestPointData.cpp, строка 52 · function

```
bool ToBinaryFile(FILE * pFile,const ClosestPointData<T> & closestPointData)
```

AST · строки 52–60

```
54 Объявляет — bool success = true;
55 Обновляет success операцией &= с io::ToBinaryFile(pFile, closestPointData.version)
56 Обновляет success операцией &= с ToBinaryFile(pFile, closestPointData.bcs)
57 Обновляет success операцией &= с io::ToBinaryFile(pFile, closestPointData.weight)
58 Обновляет success операцией &= с io::ToBinaryFile(pFile, closestPointData.deltaInLocalCoordSystem)
59 Возвращает success
```

<a id="sym-487095"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/ClosestPointData.cpp, строка 63 · function

```
bool FromBinaryFile(FILE * pFile,ClosestPointData<T> & closestPointData)
```

AST · строки 63–79

```
65 Объявляет — bool success = true;
66 Объявляет — int32_t version;
67 Обновляет success операцией &= с io::FromBinaryFile(pFile, version)
68 Если (success && version == 1)
70   Обновляет success операцией &= с FromBinaryFile(pFile, closestPointData.bcs)
71   Обновляет success операцией &= с io::FromBinaryFile(pFile, closestPointData.weight)
72   Обновляет success операцией &= с io::FromBinaryFile(pFile, closestPointData.deltaInLocalCoordSystem)
74 Иначе
76   Записывает в success значение false
78 Возвращает success
```

<a id="sym-487096"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/ClosestPointData.cpp, строка 91 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,ClosestPointData<T> & closestPointData)
```

AST · строки 91–115

```
93 Если (!stream)
95   Возвращает false
98 Объявляет — bool success = true;
99 Объявляет — int32_t version;
101 Обновляет success операцией &= с io::FromBinaryFile(stream, version)
103 Если (success && version == 1)
105   Обновляет success операцией &= с FromBinaryFile(stream, closestPointData.bcs)
106   Обновляет success операцией &= с io::FromBinaryFile(stream, closestPointData.weight)
107   Обновляет success операцией &= с io::FromBinaryFile(stream, closestPointData.deltaInLocalCoordSystem)
109 Иначе
111   Записывает в success значение false
114 Возвращает success
```

<a id="sym-487097"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/DepthmapData.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 7–17

```
12 Записывает в camera значение cam
13 Если (depthAndNormals.cols() != camera.Width() * camera.Height())
15   Вызывает depthAndNormals.resize(4, camera.Width() * camera.Height())
```

<a id="sym-487098"></a>

## DepthmapData::Create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/DepthmapData.cpp, строка 20 · function

```
void DepthmapData::Create(const Camera<T> & cam,const T * depthPtr,TaskThreadPool * taskThreadPool)
```

AST · строки 20–145

```
22 Вызывает Create(cam)
23 Цикл — for (int y = 0; y < camera.Height(); ++y)
25   Вызывает depthAndNormals.col(y * camera.Width() + 0).setZero()
26   Вызывает depthAndNormals.col(y * camera.Width() + camera.Width() - 1).setZero()
28 Цикл — for (int x = 0; x < camera.Width(); ++x)
30   Вызывает depthAndNormals.col(0 * camera.Width() + x).setZero()
31   Вызывает depthAndNormals.col((camera.Height() - 1) * camera.Width() + x).setZero()
34 Объявляет — Eigen::Matrix<T, 3, 3> invK = camera.Intrinsics();
35 Обновляет invK(0, 2) операцией -= с T(0.5)
36 Обновляет invK(1, 2) операцией -= с T(0.5)
37 Записывает в invK значение invK.inverse().eval()
38 Если (fabs(invK(0, 1)) > T(1e-6))
40   Вызывает CARBON_CRITICAL("skew not supported")
42 Объявляет — const T invFx = invK(0, 0);
43 Объявляет — const T invFy = invK(1, 1);
44 Объявляет — const T invCx = invK(0, 2);
45 Объявляет — const T invCy = invK(1, 2);
47 Объявляет — const auto pixToVertex = [](T x, T y, T invFx, T invFy, T invCx, T invCy) { return Eigen::Vector3<T>((invFx * x + invCx), (invFy * y + invCy), T(1)); };
51 Объявляет — const auto process = [&](const int start, const int end) { for (int y = start + 1; y < end + 1; ++y) { Eigen::Vector3<T> base = pixToVertex(T(1), T(y), invFx, invFy, invCx, invCy); const Eigen::Vector3<T> stepX(invFx, 0, 0); const Eigen::Vector3<T> stepY(0, invFy, 0); for (int x = 1; x < camera.Width() - 1; ++x) { const T depth = depthPtr[y * camera.Width() + x]; const T valid = depth > 0 ? T(1) : 0; const T depthXM = depthPtr[y * camera.Width() + x - 1]; const T validXM = depthXM > 0 ? valid : 0; const T depthXP = depthPtr[y * camera.Width() + x + 1]; const T validXP = depthXP > 0 ? valid : 0; const T depthYM = depthPtr[(y - 1) * camera.Width() + x]; const T validYM = depthYM > 0 ? valid : 0; const T depthYP = depthPtr[(y + 1) * camera.Width() + x]; const T validYP = depthYP > 0 ? valid : 0; // const Eigen::Vector3<T> pos = base * depth; // const Eigen::Vector3f dXM = ((base - stepX) * depthXM - pos) * validXM; // const Eigen::Vector3f dXP = ((base + stepX) * depthXP - pos) * validXP; // const Eigen::Vector3f dYM = ((base - stepY) * depthYM - pos) * validYM; // const Eigen::Vector3f dYP = ((base + stepY) * depthYP - pos) * validYP; const Eigen::Vector3<T> dXM = (base * (depthXM - depth) - stepX * depthXM) * validXM; const Eigen::Vector3<T> dXP = (base * (depthXP - depth) + stepX * depthXP) * validXP; const Eigen::Vector3<T> dYM = (base * (depthYM - depth) - stepY * depthYM) * validYM; const Eigen::Vector3<T> dYP = (base * (depthYP - depth) + stepY * depthYP) * validYP; const Eigen::Vector3<T> dXMP = dXM - dXP; const Eigen::Vector3<T> dYMP = dYM - dYP; Eigen::Vector3<T> normal = dYMP.cross(dXMP); normal.normalize(); depthAndNormals(0, y * camera.Width() + x) = depth; depthAndNormals(1, y * camera.Width() + x) = normal[0]; depthAndNormals(2, y * camera.Width() + x) = normal[1]; depthAndNormals(3, y * camera.Width() + x) = normal[2]; base += stepX; // if (depth > 0) { // const auto pixToPosition = [](float px, float py, float depth, float fx, float fy, float skew, float cx, float cy) // { // const float y = (py + 0.5f - cy) / fy; // const float x = (px + 0.5f - cx - y * skew) / fx; // return Eigen::Vector3f(x * depth, y * depth, depth); // }; // const float fx = camera.Intrinsics()(0,0); // const float fy = camera.Intrinsics()(1,1); // const float skew = camera.Intrinsics()(0,1); // const float cx = camera.Intrinsics()(0,2); // const float cy = camera.Intrinsics()(1,2); // const Eigen::Vector3f pos = pixToPosition(x, y, depthmap(y, x), fx, fy, skew, cx, cy); // const float depthXM = depthmap(y, x - 1); // const Eigen::Vector3f posXM = pixToPosition(x - 1, y, depthXM, fx, fy, skew, cx, cy); // const float depthXP = depthmap(y, x + 1); // const Eigen::Vector3f posXP = pixToPosition(x + 1, y, depthXP, fx, fy, skew, cx, cy); // const float depthYM = depthmap(y - 1, x); // const Eigen::Vector3f posYM = pixToPosition(x, y - 1, depthYM, fx, fy, skew, cx, cy); // const float depthYP = depthmap(y + 1, x); // const Eigen::Vector3f posYP = pixToPosition(x, y + 1, depthYP, fx, fy, skew, cx, cy); // Eigen::Vector3f normal2 = Eigen::Vector3f::Zero(); // if (depthXP > 0 && depthYM > 0) { // normal2 += (posXP - pos).cross(posYM - pos); // } // if (depthYM > 0 && depthXM > 0) { // normal2 += (posYM - pos).cross(posXM - pos); // } // if (depthXM > 0 && depthYP > 0) { // normal2 += (posXM - pos).cross(posYP - pos); // } // if (depthYP > 0 && depthXP > 0) { // normal2 += (posYP - pos).cross(posXP - pos); // } // normal2.normalize(); // if ((normal - normal2).norm() > 1e-4) { // LOG_ERROR("error on normal {} {}: {} - {} {} {} {} {} {}", x, y, (normal - normal2).norm(), normal[0], normal[1], normal[2], normal2[0], // normal2[1], normal2[2]); // } //// depthmapData->depthAndNormals(0, y * camera.Width() + x) = depth; //// depthmapData->depthAndNormals(1, y * camera.Width() + x) = normal2[0]; //// depthmapData->depthAndNormals(2, y * camera.Width() + x) = normal2[1]; //// depthmapData->depthAndNormals(3, y * camera.Width() + x) = normal2[2]; // } else { //// depthmapData->depthAndNormals.col(y * camera.Width() + x).setZero(); // } } } };
143 Если (taskThreadPool)
143   Вызывает taskThreadPool->AddTaskRangeAndWait(camera.Height() - 2, process)
144 Иначе
144   Вызывает process(0, camera.Height() - 2)
```

<a id="sym-487099"></a>

## DepthmapData::Create::__anon00c5039d0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/DepthmapData.cpp, строка 47 · function

```
DepthmapData::Create::__anon00c5039d0102(T x, T y, T invFx, T invFy, T invCx, T invCy)
```

Лямбда AST · строки 47–49

```
47 Захват лямбды — []
48 Возвращает Eigen::Vector3<T>((invFx * x + invCx), (invFy * y + invCy), T(1))
```

<a id="sym-487100"></a>

## DepthmapData::Create::__anon00c5039d0202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/DepthmapData.cpp, строка 51 · function

```
DepthmapData::Create::__anon00c5039d0202(const int start, const int end)
```

Лямбда AST · строки 51–141

```
51 Захват лямбды — [&]
52 Цикл — for (int y = start + 1; y < end + 1; ++y)
54   Объявляет — Eigen::Vector3<T> base = pixToVertex(T(1), T(y), invFx, invFy, invCx, invCy);
55   Объявляет — const Eigen::Vector3<T> stepX(invFx, 0, 0);
56   Объявляет — const Eigen::Vector3<T> stepY(0, invFy, 0);
58   Цикл — for (int x = 1; x < camera.Width() - 1; ++x)
60     Объявляет — const T depth = depthPtr[y * camera.Width() + x];
61     Объявляет — const T valid = depth > 0 ? T(1) : 0;
62     Объявляет — const T depthXM = depthPtr[y * camera.Width() + x - 1];
63     Объявляет — const T validXM = depthXM > 0 ? valid : 0;
64     Объявляет — const T depthXP = depthPtr[y * camera.Width() + x + 1];
65     Объявляет — const T validXP = depthXP > 0 ? valid : 0;
66     Объявляет — const T depthYM = depthPtr[(y - 1) * camera.Width() + x];
67     Объявляет — const T validYM = depthYM > 0 ? valid : 0;
68     Объявляет — const T depthYP = depthPtr[(y + 1) * camera.Width() + x];
69     Объявляет — const T validYP = depthYP > 0 ? valid : 0;
76     Объявляет — const Eigen::Vector3<T> dXM = (base * (depthXM - depth) - stepX * depthXM) * validXM;
77     Объявляет — const Eigen::Vector3<T> dXP = (base * (depthXP - depth) + stepX * depthXP) * validXP;
78     Объявляет — const Eigen::Vector3<T> dYM = (base * (depthYM - depth) - stepY * depthYM) * validYM;
79     Объявляет — const Eigen::Vector3<T> dYP = (base * (depthYP - depth) + stepY * depthYP) * validYP;
80     Объявляет — const Eigen::Vector3<T> dXMP = dXM - dXP;
81     Объявляет — const Eigen::Vector3<T> dYMP = dYM - dYP;
82     Объявляет — Eigen::Vector3<T> normal = dYMP.cross(dXMP);
83     Вызывает normal.normalize()
85     Записывает в depthAndNormals(0, y * camera.Width() + x) значение depth
86     Записывает в depthAndNormals(1, y * camera.Width() + x) значение normal[0]
87     Записывает в depthAndNormals(2, y * camera.Width() + x) значение normal[1]
88     Записывает в depthAndNormals(3, y * camera.Width() + x) значение normal[2]
90     Обновляет base операцией += с stepX
```

<a id="sym-487101"></a>

## DepthmapData::ApplyScale

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/DepthmapData.cpp, строка 148 · function

```
void DepthmapData::ApplyScale(T scale,TaskThreadPool * taskThreadPool)
```

AST · строки 148–170

```
153 Объявляет — Affine<float, 3, 3> extrinsics = camera.Extrinsics();
154 Вызывает extrinsics.SetTranslation(scale * extrinsics.Translation())
155 Вызывает camera.SetExtrinsics(extrinsics)
158 Объявляет — const auto process = [&](const int start, const int end) { for (int y = start + 1; y < end + 1; ++y) { for (int x = 1; x < camera.Width() - 1; ++x) { depthAndNormals(0, y * camera.Width() + x) = depthAndNormals(0, y * camera.Width() + x) * scale; } } };
168 Если (taskThreadPool)
168   Вызывает taskThreadPool->AddTaskRangeAndWait(camera.Height() - 2, process)
169 Иначе
169   Вызывает process(0, camera.Height() - 2)
```

<a id="sym-487102"></a>

## DepthmapData::ApplyScale::__anon00c5039d0302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/DepthmapData.cpp, строка 158 · function

```
DepthmapData::ApplyScale::__anon00c5039d0302(const int start, const int end)
```

Лямбда AST · строки 158–166

```
158 Захват лямбды — [&]
159 Цикл — for (int y = start + 1; y < end + 1; ++y)
161   Цикл — for (int x = 1; x < camera.Width() - 1; ++x)
163     Записывает в depthAndNormals(0, y * camera.Width() + x) значение depthAndNormals(0, y * camera.Width() + x) * scale
```

<a id="sym-487103"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/GeometryHelpers.cpp, строка 5 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::geoutils)
```

Границы Ctags · строки 5–33

```
9 Объявляет — const int NumVertices = Triangles.maxCoeff() + 1;
10 Объявляет — const int NumTriangles = static_cast<int>(Triangles.cols());
11 Объявляет — std::vector<std::vector<int>> adjacency(NumVertices);
13 Цикл — for (int i = 0; i < NumTriangles; i++)
15   Объявляет — const int vID0 = Triangles(0, i);
16   Объявляет — const int vID1 = Triangles(1, i);
17   Объявляет — const int vID2 = Triangles(2, i);
19   Вызывает adjacency[vID0].push_back(vID1)
20   Вызывает adjacency[vID1].push_back(vID2)
21   Вызывает adjacency[vID2].push_back(vID0)
23   Вызывает adjacency[vID1].push_back(vID0)
24   Вызывает adjacency[vID2].push_back(vID1)
25   Вызывает adjacency[vID0].push_back(vID2)
28 Цикл — for(int i = 0; i < NumVertices; i++)
29   Вызывает std::sort(adjacency[i].begin(), adjacency[i].end())
30   Вызывает adjacency[i].erase(std::unique(adjacency[i].begin(), adjacency[i].end()), adjacency[i].end())
32 Возвращает adjacency
```

<a id="sym-487104"></a>

## TriangleAdjacency

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/GeometryHelpers.cpp, строка 36 · function

```
void TriangleAdjacency(const Eigen::Matrix<int,3,-1> & triangles,Eigen::Matrix<int,3,-1> & adjacency,Eigen::Matrix<int,3,-1> & outerTriangleEdges)
```

AST · строки 36–77

```
38 Вызывает adjacency.resize(3, triangles.cols())
39 Вызывает adjacency.setConstant(-1)
40 Вызывает outerTriangleEdges.resize(3, triangles.cols())
41 Вызывает outerTriangleEdges.setConstant(-1)
43 Операция — typedef std::pair<int, int> HalfEdge;
44 Операция — typedef std::pair<int, int> EdgeTriangle;
45 Объявляет — std::map<HalfEdge, EdgeTriangle> halfEdgeToTriangle;
46 Цикл — for (int i = 0; i < int(triangles.cols()); i++)
48   Объявляет — const int vID0 = triangles(0, i);
49   Объявляет — const int vID1 = triangles(1, i);
50   Объявляет — const int vID2 = triangles(2, i);
51   Записывает в halfEdgeToTriangle[HalfEdge(vID0, vID1)] значение EdgeTriangle(0, i)
52   Записывает в halfEdgeToTriangle[HalfEdge(vID1, vID2)] значение EdgeTriangle(1, i)
53   Записывает в halfEdgeToTriangle[HalfEdge(vID2, vID0)] значение EdgeTriangle(2, i)
56 Перебор — for (auto&& query : halfEdgeToTriangle)
57   Объявляет — const int vID0 = query.first.first;
58   Объявляет — const int vID1 = query.first.second;
60   Если (vID0 < vID1)
62     Объявляет — auto answer = halfEdgeToTriangle.find(HalfEdge(vID1, vID0));
63     Если (answer != halfEdgeToTriangle.end())
65       Записывает в adjacency(query.second.first, query.second.second) значение answer->second.second
66       Записывает в adjacency(answer->second.first, answer->second.second) значение query.second.second
67       Записывает в outerTriangleEdges(query.second.first, query.second.second) значение answer->second.first
68       Записывает в outerTriangleEdges(answer->second.first, answer->second.second) значение query.second.first
70     Иначе
72       Записывает в adjacency(query.second.first, query.second.second) значение -1
73       Записывает в outerTriangleEdges(query.second.first, query.second.second) значение -1
```

<a id="sym-487105"></a>

## QuadAdjacency

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/GeometryHelpers.cpp, строка 80 · function

```
void QuadAdjacency(const Eigen::Matrix<int,4,-1> & quads,Eigen::Matrix<int,4,-1> & adjacency,Eigen::Matrix<int,4,-1> & outerQuadEdges)
```

AST · строки 80–126

```
85 Вызывает adjacency.resize(4, quads.cols())
86 Вызывает adjacency.setConstant(-1)
87 Вызывает outerQuadEdges.resize(4, quads.cols())
88 Вызывает outerQuadEdges.setConstant(-1)
90 Операция — typedef std::pair<int, int> HalfEdge;
91 Операция — typedef std::pair<int, int> EdgeQuad;
92 Объявляет — std::map<HalfEdge, EdgeQuad> halfEdgeToQuad;
93 Цикл — for (int i = 0; i < int(quads.cols()); i++)
95   Объявляет — const int vID0 = quads(0, i);
96   Объявляет — const int vID1 = quads(1, i);
97   Объявляет — const int vID2 = quads(2, i);
98   Объявляет — const int vID3 = quads(3, i);
99   Записывает в halfEdgeToQuad[HalfEdge(vID0, vID1)] значение EdgeQuad(0, i)
100   Записывает в halfEdgeToQuad[HalfEdge(vID1, vID2)] значение EdgeQuad(1, i)
101   Записывает в halfEdgeToQuad[HalfEdge(vID2, vID3)] значение EdgeQuad(2, i)
102   Записывает в halfEdgeToQuad[HalfEdge(vID3, vID0)] значение EdgeQuad(3, i)
105 Перебор — for (auto&& query : halfEdgeToQuad)
106   Объявляет — const int vID0 = query.first.first;
107   Объявляет — const int vID1 = query.first.second;
109   Если (vID0 < vID1)
111     Объявляет — auto answer = halfEdgeToQuad.find(HalfEdge(vID1, vID0));
112     Если (answer != halfEdgeToQuad.end())
114       Записывает в adjacency(query.second.first, query.second.second) значение answer->second.second
115       Записывает в adjacency(answer->second.first, answer->second.second) значение query.second.second
116       Записывает в outerQuadEdges(query.second.first, query.second.second) значение answer->second.first
117       Записывает в outerQuadEdges(answer->second.first, answer->second.second) значение query.second.first
119     Иначе
121       Записывает в adjacency(query.second.first, query.second.second) значение -1
122       Записывает в outerQuadEdges(query.second.first, query.second.second) значение -1
```

<a id="sym-487106"></a>

## VertexAdjacency

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/GeometryHelpers.cpp, строка 128 · function

```
std::vector<std::vector<int>> VertexAdjacency(const Eigen::Matrix<int,4,-1> & Tets)
```

AST · строки 128–161

```
130 Объявляет — const int NumVertices = Tets.maxCoeff() + 1;
131 Объявляет — const int NumTets = static_cast<int>(Tets.cols());
132 Объявляет — std::vector<std::vector<int>> adjacency(NumVertices);
134 Цикл — for (int i = 0; i < NumTets; i++)
136   Объявляет — const int vID0 = Tets(0, i);
137   Объявляет — const int vID1 = Tets(1, i);
138   Объявляет — const int vID2 = Tets(2, i);
139   Объявляет — const int vID3 = Tets(3, i);
141   Вызывает adjacency[vID0].push_back(vID1)
142   Вызывает adjacency[vID1].push_back(vID2)
143   Вызывает adjacency[vID2].push_back(vID0)
144   Вызывает adjacency[vID0].push_back(vID3)
145   Вызывает adjacency[vID1].push_back(vID3)
146   Вызывает adjacency[vID2].push_back(vID3)
148   Вызывает adjacency[vID1].push_back(vID0)
149   Вызывает adjacency[vID2].push_back(vID1)
150   Вызывает adjacency[vID0].push_back(vID2)
151   Вызывает adjacency[vID3].push_back(vID0)
152   Вызывает adjacency[vID3].push_back(vID1)
153   Вызывает adjacency[vID3].push_back(vID2)
156 Цикл — for(int i = 0; i < NumVertices; i++)
157   Вызывает std::sort(adjacency[i].begin(), adjacency[i].end())
158   Вызывает adjacency[i].erase(std::unique(adjacency[i].begin(), adjacency[i].end()), adjacency[i].end())
160 Возвращает adjacency
```

<a id="sym-487107"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/HalfEdgeMesh.cpp, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–108

```
13 Записывает в vertices значение m.Vertices()
16 Объявляет — const Eigen::Matrix3Xi& ft = m.Triangles();
17 Объявляет — const Eigen::Matrix4Xi& fq = m.Quads();
20 Объявляет — std::map<std::pair<int, int>, int> edgeMap;
23 Объявляет — const int numFaces = (int)ft.cols() + (int)fq.cols();
24 Объявляет — const int numHalfEdges = (int)ft.cols() * 3 + (int)fq.cols() * 4;
25 Вызывает halfEdges.resize(numHalfEdges, { -1, -1, -1, -1, -1, -1 })
26 Вызывает vertexEdge.resize(vertices.cols(), -1)
27 Вызывает faces.resize(numFaces, -1)
31 Объявляет — int count = 0;
32 Объявляет — int fcount = 0;
34 Цикл — for (int i = 0; i < ft.cols(); i++)
35   Объявляет — const Eigen::Vector3i& f = ft.col(i);
37   Объявляет — const int start = count;
38   Цикл — for (int d = 0; d < 3; d++)
40     Объявляет — auto& halfEdge = halfEdges[count];
41     Записывает в halfEdge.v0 значение f[d]
42     Записывает в halfEdge.v1 значение f[(d + 1) % 3]
43     Записывает в halfEdge.next значение start + (d + 1) % 3
44     Записывает в halfEdge.prev значение start + (d + 2) % 3
45     Записывает в halfEdge.face значение fcount
48     Если (auto it = edgeMap.find({ halfEdge.v1 , halfEdge.v0 }); it != edgeMap.end())
49       Записывает в halfEdges[it->second].dual значение count
50       Записывает в halfEdge.dual значение it->second
53     Записывает в edgeMap[{ halfEdge.v0, halfEdge.v1 }] значение count
56     Если (d == 0)
57       Записывает в faces[fcount] значение count
61     Если (vertexEdge[halfEdge.v0] == -1)
62       Записывает в vertexEdge[halfEdge.v0] значение count
65     Операция — count++
67   Операция — fcount++
71 Цикл — for (int i = 0; i < fq.cols(); i++)
72   Объявляет — const Eigen::Vector4i& f = fq.col(i);
74   Объявляет — const int start = count;
75   Цикл — for (int d = 0; d < 4; d++)
77     Объявляет — auto& halfEdge = halfEdges[count];
78     Записывает в halfEdge.v0 значение f[d]
79     Записывает в halfEdge.v1 значение f[(d + 1) % 4]
80     Записывает в halfEdge.next значение start + (d + 1) % 4
81     Записывает в halfEdge.prev значение start + (d + 3) % 4
82     Записывает в halfEdge.face значение fcount
85     Если (auto it = edgeMap.find({ halfEdge.v1 , halfEdge.v0 }); it != edgeMap.end())
86       Записывает в halfEdges[it->second].dual значение count
87       Записывает в halfEdge.dual значение it->second
90     Записывает в edgeMap[{ halfEdge.v0, halfEdge.v1 }] значение count
93     Если (d == 0)
94       Записывает в faces[fcount] значение count
98     Если (vertexEdge[halfEdge.v0] == -1)
99       Записывает в vertexEdge[halfEdge.v0] значение count
102     Операция — count++
104   Операция — fcount++
```

<a id="sym-487108"></a>

## HalfEdgeMesh::GetTopologicalSymmetry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/HalfEdgeMesh.cpp, строка 111 · function

```
std::vector<int> HalfEdgeMesh::GetTopologicalSymmetry(const int referenceEdge) const
```

AST · строки 111–179

```
113 Объявляет — std::vector<int> symmetry(vertices.cols(), -1);
114 Объявляет — std::vector<int> processed(halfEdges.size(), -1);
115 Объявляет — std::vector<int> edgeSymmetry(halfEdges.size(), -1);
117 Объявляет — std::queue<int> queue;
118 Вызывает queue.push(referenceEdge)
119 Записывает в edgeSymmetry[referenceEdge] значение halfEdges[referenceEdge].dual
121 Цикл с условием — while (!queue.empty())
122   Объявляет — const int currentEdge = queue.front();
123   Вызывает queue.pop()
124   Если (processed[currentEdge] >= 0)
125     Переходит к следующей итерации — continue;
127   Объявляет — const int symEdge = edgeSymmetry[currentEdge];
131   Если (symEdge == -1 || processed[symEdge] >= 0)
132     Возвращает {}
135   Объявляет — const HalfEdge& edge = halfEdges[currentEdge];
136   Объявляет — const HalfEdge& edgeSym = halfEdges[symEdge];
139   Записывает в symmetry[edge.v0] значение edgeSym.v1
140   Записывает в symmetry[edge.v1] значение edgeSym.v0
141   Записывает в symmetry[edgeSym.v0] значение edge.v1
142   Записывает в symmetry[edgeSym.v1] значение edge.v0
144   Записывает в processed[currentEdge] значение 1
145   Записывает в processed[symEdge] значение 1
148   Записывает в edgeSymmetry[edge.next] значение edgeSym.prev
149   Записывает в edgeSymmetry[edgeSym.next] значение edge.prev
150   Записывает в edgeSymmetry[edge.prev] значение edgeSym.next
151   Записывает в edgeSymmetry[edgeSym.prev] значение edge.next
153   Вызывает queue.push(edge.next)
154   Вызывает queue.push(edgeSym.next)
155   Вызывает queue.push(edge.prev)
156   Вызывает queue.push(edgeSym.prev)
160   Если (edge.dual == -1 || edgeSym.dual == -1)
161     Если (edge.dual != edgeSym.dual)
163       Возвращает {}
165     Иначе
169   Иначе
171     Записывает в edgeSymmetry[edge.dual] значение edgeSym.dual
172     Записывает в edgeSymmetry[edgeSym.dual] значение edge.dual
173     Вызывает queue.push(edge.dual)
174     Вызывает queue.push(edgeSym.dual)
178 Возвращает symmetry
```

<a id="sym-487109"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/LodGeneration.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 7–97

```
12 Объявляет — auto makeAbsolute = [&](const std::string& filename) { if (std::filesystem::path(filename).is_relative()) { return baseDir + "/" + filename; } else { return filename; } };
24 Объявляет — auto loadObj = [&](const std::string& str, Mesh<T>& mesh_) { if (isFileBased) { const std::string objFilename = makeAbsolute(str); if (std::filesystem::exists(objFilename)) { if (!ObjFileReader<T>::readObj(objFilename, mesh_)) { CARBON_CRITICAL("failed to load mesh from {}", objFilename); } return; } } std::vector<unsigned char> decodedData; if (!Base64Decode(str, decodedData)) { CARBON_CRITICAL("failed to decode mesh data"); } const std::string decodedStr(decodedData.begin(), decodedData.end()); if (!ObjFileReader<T>::readObjFromString(decodedStr, mesh_)) { CARBON_CRITICAL("failed to load mesh from string"); } };
50 Если (element.Contains("name") && element["name"].IsString())
52   Записывает в meshName значение element["name"].String()
54 Иначе
56   Вызывает LOG_ERROR("Failed to find load name for lod")
57   Возвращает false
60 Если (element.Contains("driver_mesh") && element["driver_mesh"].IsString())
62   Записывает в driverMesh значение element["driver_mesh"].String()
65 Если (element.Contains("mesh") && element["mesh"].IsString())
67   Объявляет — std::shared_ptr<Mesh<T>> curMesh = std::make_shared<Mesh<T>>();
68   Вызывает loadObj(element["mesh"].String(), *curMesh)
70   Если (curMesh->NumQuads() > 0)
72     Вызывает curMesh->Triangulate()
74   Записывает в mesh значение curMesh
76 Иначе
78   Вызывает LOG_ERROR("Failed to find load mesh for lod")
79   Возвращает false
82 Записывает в snapConfig значение {}
84 Если (element.Contains("snap_config") && element["snap_config"].IsObject())
86   Объявляет — const auto& snapConfigJson = element["snap_config"];
87   Объявляет — const bool bLoadedSnapConfig = snapConfig.ReadJson(snapConfigJson);
89   Если (!bLoadedSnapConfig)
91     Вызывает LOG_ERROR("failed to load snap config for lod")
92     Возвращает false
96 Возвращает true
```

<a id="sym-487110"></a>

## CARBON_NAMESPACE_BEGIN::__anon0a4f037b0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/LodGeneration.cpp, строка 13 · function

```
CARBON_NAMESPACE_BEGIN::__anon0a4f037b0102(const std::string& filename)
```

Лямбда AST · строки 13–22

```
12 Захват лямбды — [&]
14 Если (std::filesystem::path(filename).is_relative())
16   Возвращает baseDir + "/" + filename
18 Иначе
20   Возвращает filename
```

<a id="sym-487111"></a>

## CARBON_NAMESPACE_BEGIN::__anon0a4f037b0202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/LodGeneration.cpp, строка 25 · function

```
CARBON_NAMESPACE_BEGIN::__anon0a4f037b0202(const std::string& str, Mesh<T>& mesh_)
```

Лямбда AST · строки 25–48

```
24 Захват лямбды — [&]
26 Если (isFileBased)
28   Объявляет — const std::string objFilename = makeAbsolute(str);
29   Если (std::filesystem::exists(objFilename))
31     Если (!ObjFileReader<T>::readObj(objFilename, mesh_))
33       Вызывает CARBON_CRITICAL("failed to load mesh from {}", objFilename)
35     Завершает вызов без значения
38 Объявляет — std::vector<unsigned char> decodedData;
39 Если (!Base64Decode(str, decodedData))
41   Вызывает CARBON_CRITICAL("failed to decode mesh data")
43 Объявляет — const std::string decodedStr(decodedData.begin(), decodedData.end());
44 Если (!ObjFileReader<T>::readObjFromString(decodedStr, mesh_))
46   Вызывает CARBON_CRITICAL("failed to load mesh from string")
```

<a id="sym-487112"></a>

## LodGenerationConfiguration::LodGenerationData::ReadJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/LodGeneration.cpp, строка 100 · function

```
bool LodGenerationConfiguration::LodGenerationData::ReadJson(const JsonElement & element,const std::string & baseDir,bool isFileBased)
```

Границы Ctags · строки 100–158

```
102 Если (element.Contains("lods") && element["lods"].IsArray())
104   Вызывает lodData.resize(element["lods"].Array().size())
105   Объявляет — size_t i = 0;
106   Перебор — for (const auto& lod : element["lods"].Array())
108     Объявляет — const bool bLoadedLod = lodData[i].ReadJson(lod, baseDir, isFileBased);
109     Если (!bLoadedLod)
111       Вызывает LOG_ERROR("failed to load lod {}", i)
112       Возвращает false
114     Операция — ++i
118   Цикл — for (i = 0; i < lodData.size(); ++i)
120     Если (!lodData[i].snapConfig.sourceMesh.empty())
123       Цикл — for (size_t v = 0; v < lodData[i].snapConfig.targetVertexIndices.size(); ++v)
125         Если (lodData[i].snapConfig.targetVertexIndices[v] >= lodData[i].mesh->NumVertices())
127           Вызывает LOG_ERROR("vertex {} specified in snap_config target_vertex_indices for mesh {} is out of range", lodData[i].snapConfig.targetVertexIndices[v], lodData[i].meshName)
128           Возвращает false
134 Иначе
136   Вызывает LOG_ERROR("array of lods missing from lod generation configuration or not an array")
137   Возвращает false
140 Если (element.Contains("params") && element["params"].IsObject())
142   Объявляет — const auto& paramsJson = element["params"];
143   Объявляет — const bool bLoadedParams = params.ReadJson(paramsJson);
145   Если (!bLoadedParams)
147     Вызывает LOG_ERROR("failed to load params from lod generation configuration")
148     Возвращает false
151 Иначе
153   Вызывает LOG_ERROR("params missing from lod generation configuration")
154   Возвращает false
157 Возвращает true
```

<a id="sym-487113"></a>

## LodGenerationConfiguration::Load

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/LodGeneration.cpp, строка 161 · function

```
bool LodGenerationConfiguration::Load(const std::string & filenameOrData)
```

AST · строки 161–176

```
163 Объявляет — const bool isValidFile = FileExists(filenameOrData);
164 Если (isValidFile)
167   Объявляет — const std::string filedata = ReadFile(filenameOrData);
168   Объявляет — const std::string baseDir = std::filesystem::absolute(std::filesystem::path(filenameOrData)).parent_path().string();
169   Возвращает LoadJson(filedata, baseDir, /*isFileBased=*/true)
171 Иначе
174   Возвращает LoadJson(filenameOrData, "", /*isFileBased=*/false)
```

<a id="sym-487114"></a>

## LodGenerationConfiguration::LoadJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/LodGeneration.cpp, строка 179 · function

```
bool LodGenerationConfiguration::LoadJson(const std::string & jsonString,const std::string & baseDir,bool isFileBased)
```

AST · строки 179–261

```
181 Защищённый блок — try
183   Вызывает m_rigPartLodGenerationData.clear()
184   Объявляет — const JsonElement j = ReadJson(jsonString);
186   Если (j.IsObject())
188     Перебор — for (const auto& [partName, partConfig] : j.Object())
190       Объявляет — LodGenerationData partLodGenerationData;
192       Объявляет — bool bLoadedLodGenerationData = partLodGenerationData.ReadJson(partConfig, baseDir, isFileBased);
193       Если (bLoadedLodGenerationData)
195         Записывает в m_rigPartLodGenerationData[partName] значение partLodGenerationData
197       Иначе
199         Вызывает LOG_ERROR("failed to load lod generation data for part {}", partName)
200         Возвращает false
205     Перебор — for (const auto& [partName, part] : m_rigPartLodGenerationData)
207       Цикл — for (size_t i = 0; i < part.lodData.size(); ++i)
209         Если (!part.lodData[i].snapConfig.sourceMesh.empty())
212           Объявляет — bool bFound = false;
213           Объявляет — size_t sourceMeshIndex = 0;
214           Объявляет — std::string sourcePartName;
215           Перебор — for (const auto& [partName2, part2] : m_rigPartLodGenerationData)
217             Цикл — for (size_t k = 0; k < part2.lodData.size(); ++k)
219               Если (part2.lodData[k].meshName == part.lodData[i].snapConfig.sourceMesh)
221                 Записывает в bFound значение true
222                 Записывает в sourceMeshIndex значение k
223                 Записывает в sourcePartName значение partName2
224                 Выходит из ближайшего цикла или switch — break;
229           Если (!bFound)
231             Вызывает LOG_ERROR("failed to find source_mesh {} for mesh {} snap_config", part.lodData[i].snapConfig.sourceMesh, part.lodData[i].meshName)
232             Возвращает false
235           Цикл — for (size_t v = 0; v < part.lodData[i].snapConfig.sourceVertexIndices.size(); ++v)
237             Если (part.lodData[i].snapConfig.sourceVertexIndices[v] >= m_rigPartLodGenerationData.at(sourcePartName).lodData[sourceMeshIndex].mesh->NumVertices())
239               Вызывает LOG_ERROR("vertex {} specified in snap_config source_vertex_indices for mesh {} is out of range", part.lodData[i].snapConfig.sourceVertexIndices[v], part.lodData[i].meshName)
241               Возвращает false
248   Иначе
250     Вызывает LOG_ERROR("failed to find any parts in the lod generation configuration")
251     Возвращает false
254   Обработчик исключения — catch (const std::exception& e)
256     Вызывает LOG_ERROR("failure to load lod generation configuration: {}", e.what())
257     Возвращает false
260 Возвращает true
```

<a id="sym-487115"></a>

## LodGeneration::LodGeneration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/LodGeneration.cpp, строка 264 · function

```
LodGeneration::LodGeneration()
```

AST · строки 264–267

```
266 Записывает в m_taskThreadPool значение TITAN_NAMESPACE::TaskThreadPool::GlobalInstance(/*createIfNotAvailable=*/true)
```

<a id="sym-487116"></a>

## LodGeneration::SetThreadPool

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/LodGeneration.cpp, строка 270 · function

```
void LodGeneration::SetThreadPool(const std::shared_ptr<TITAN_NAMESPACE::TaskThreadPool> & taskThreadPool)
```

Выполняет присваивание m_taskThreadPool из taskThreadPool. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 270–273

```
272 Записывает в m_taskThreadPool значение taskThreadPool
```

<a id="sym-487117"></a>

## LodGeneration::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/LodGeneration.cpp, строка 277 · function

```
bool LodGeneration::Init(const LodGenerationConfiguration<T> & config)
```

AST · строки 277–386

```
279 Вызывает m_wrapDeformers.clear()
280 Вызывает m_baseMeshes.clear()
281 Вызывает m_driverMeshNames.clear()
284 Перебор — for (const auto& partLodGenerationData : config.m_rigPartLodGenerationData)
287   Перебор — for (const auto& lodData : partLodGenerationData.second.lodData)
289     Записывает в m_allMeshes[lodData.meshName] значение lodData.mesh
293 Перебор — for (const auto& partLodGenerationData : config.m_rigPartLodGenerationData)
295   Цикл — for (size_t lod = 0; lod < partLodGenerationData.second.lodData.size(); ++lod)
297     Объявляет — const std::string curMeshName = partLodGenerationData.second.lodData[lod].meshName;
298     Записывает в m_meshLods[curMeshName] значение static_cast<int>(lod)
299     Если (partLodGenerationData.second.lodData[lod].driverMesh.empty())
301       Вызывает m_baseMeshes.emplace_back(curMeshName)
303     Иначе
305       Объявляет — WrapDeformer<T> curWrapDeformer;
306       Объявляет — std::shared_ptr<const Mesh<T>> driverMesh;
307       Объявляет — const std::string driverMeshName = partLodGenerationData.second.lodData[lod].driverMesh;
309       Объявляет — auto it = std::find_if(partLodGenerationData.second.lodData.begin(), partLodGenerationData.second.lodData.end(), [&driverMeshName](const typename LodGenerationConfiguration<T>::LodData& lodData) { return lodData.meshName == driverMeshName; });
315       Если (it != partLodGenerationData.second.lodData.end())
317         Записывает в driverMesh значение it->mesh
318         Записывает в m_driverMeshNames[curMeshName] значение driverMeshName
320       Иначе
322         Вызывает LOG_ERROR("failed to find matching driver mesh {}", driverMeshName)
323         Возвращает false
326       Вызывает curWrapDeformer.Init(driverMesh, partLodGenerationData.second.lodData[lod].mesh, partLodGenerationData.second.params)
327       Записывает в m_wrapDeformers[curMeshName] значение curWrapDeformer
329     Если (!partLodGenerationData.second.lodData[lod].snapConfig.sourceMesh.empty())
331       Объявляет — std::string snapConfigSourceMeshName = partLodGenerationData.second.lodData[lod].snapConfig.sourceMesh;
332       Объявляет — bool bFound = false;
333       Перебор — for (const auto& partLodGenerationDataInner : config.RigPartLodGenerationData())
335         Цикл — for (size_t lodInner = 0; lodInner < partLodGenerationDataInner.second.lodData.size(); ++lodInner)
337           Если (partLodGenerationDataInner.second.lodData[lodInner].meshName == snapConfigSourceMeshName)
339             Записывает в bFound значение true
340             Выходит из ближайшего цикла или switch — break;
342           Если (bFound)
344             Выходит из ближайшего цикла или switch — break;
349       Если (bFound)
351         Если (partLodGenerationData.second.lodData[lod].snapConfig.sourceVertexIndices.size() != partLodGenerationData.second.lodData[lod].snapConfig.targetVertexIndices.size())
353           Вызывает LOG_ERROR("source and target vertices for snap config for mesh {} contain different numbers of indices", m_allMeshes.at(partLodGenerationData.second.lodData[lod].meshName))
354           Возвращает false
358         Объявляет — const auto& srcMesh = m_allMeshes.at(snapConfigSourceMeshName);
359         Объявляет — const auto& targetMesh = m_allMeshes.at(partLodGenerationData.second.lodData[lod].meshName);
360         Цикл — for (size_t i = 0; i < partLodGenerationData.second.lodData[lod].snapConfig.sourceVertexIndices.size(); ++i)
362           Если (partLodGenerationData.second.lodData[lod].snapConfig.sourceVertexIndices[i] >= srcMesh->NumVertices())
364             Вызывает LOG_ERROR("snap config for mesh {} contains an index {} which is out of range for the {} src mesh", partLodGenerationData.second.lodData[lod].meshName, i, snapConfigSourceMeshName)
365             Возвращает false
367           Если (partLodGenerationData.second.lodData[lod].snapConfig.targetVertexIndices[i] >= targetMesh->NumVertices())
369             Вызывает LOG_ERROR("snap config for mesh {} contains an index {} which is out of range for the target mesh", snapConfigSourceMeshName, i)
370             Возвращает false
374         Записывает в m_snapConfigs[curMeshName] значение partLodGenerationData.second.lodData[lod].snapConfig
376       Иначе
378         Вызывает LOG_ERROR("failed to find matching snap config mesh {}", snapConfigSourceMeshName)
379         Возвращает false
382   Операция — ;
385 Возвращает true
```

<a id="sym-487118"></a>

## LodGeneration::Init::__anon0a4f037b0302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/LodGeneration.cpp, строка 311 · function

```
LodGeneration::Init::__anon0a4f037b0302(const typename LodGenerationConfiguration<T>::LodData& lodData)
```

Лямбда AST · строки 311–313

```
310 Захват лямбды — [&driverMeshName]
312 Возвращает lodData.meshName == driverMeshName
```

<a id="sym-487119"></a>

## LodGeneration::GetDriverMeshClosestPointBarycentricCoordinates

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/LodGeneration.cpp, строка 389 · function

```
void LodGeneration::GetDriverMeshClosestPointBarycentricCoordinates(std::map<std::string,std::vector<BarycentricCoordinates<T>>> & driverMeshClosestPointBarycentricCoordinates) const
```

AST · строки 389–396

```
391 Вызывает driverMeshClosestPointBarycentricCoordinates.clear()
392 Перебор — for (const auto& deformer : m_wrapDeformers)
394   Вызывает deformer.second.GetDriverMeshClosestPointBarycentricCoordinates(driverMeshClosestPointBarycentricCoordinates[deformer.first])
```

<a id="sym-487120"></a>

## LodGeneration::Apply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/LodGeneration.cpp, строка 401 · function

```
bool LodGeneration::Apply(std::map<std::string,Eigen::Matrix<T,3,-1>> & lod0MeshVertices,std::map<std::string,Eigen::Matrix<T,3,-1>> & higherLodMeshVertices,bool bAllowMissingMeshes) const
```

AST · строки 401–481

```
404 Если (!bAllowMissingMeshes)
406   Если (m_baseMeshes.size() != lod0MeshVertices.size())
408     Вызывает LOG_ERROR("lod0 meshes do not match lod generation config meshes")
409     Возвращает false
412   Цикл — for (size_t i = 0; i < m_baseMeshes.size(); ++i)
414     Если (lod0MeshVertices.find(m_baseMeshes[i]) == lod0MeshVertices.end())
416       Вызывает LOG_ERROR("input data to applying lods is missing mesh {}", m_baseMeshes[i])
417       Возвращает false
423 Объявляет — std::vector<const WrapDeformer<T>*> wrapDeformerPtrs;
424 Объявляет — std::vector<std::string> deformerNames;
425 Перебор — for (const auto& deformer : m_wrapDeformers)
427   Записывает в higherLodMeshVertices[deformer.first] значение {}
428   Вызывает wrapDeformerPtrs.push_back(&deformer.second)
429   Вызывает deformerNames.push_back(deformer.first)
432 Объявляет — auto runDeformers = [&](int start, int end) { for (int deformerIndex = start; deformerIndex < end; ++deformerIndex) { wrapDeformerPtrs[deformerIndex]->Deform(lod0MeshVertices.at(m_driverMeshNames.at(deformerNames[deformerIndex])), higherLodMeshVertices.at(deformerNames[deformerIndex])); } };
440 Вызывает m_taskThreadPool->AddTaskRangeAndWait((int)m_wrapDeformers.size(), runDeformers)
444 Объявляет — std::vector<const SnapConfig<T>*> snapConfigPtrs;
445 Объявляет — std::vector<std::string> snapConfigNames;
446 Перебор — for (const auto& snapConfig : m_snapConfigs)
448   Вызывает snapConfigPtrs.push_back(&snapConfig.second)
449   Вызывает snapConfigNames.push_back(snapConfig.first)
452 Объявляет — auto runSnapConfigs = [&](int start, int end) { for (int snapConfigIndex = start; snapConfigIndex < end; ++snapConfigIndex) { Eigen::Matrix<T, 3, -1> sourceVertices; if (std::find(m_baseMeshes.begin(), m_baseMeshes.end(), snapConfigPtrs[snapConfigIndex]->sourceMesh) != m_baseMeshes.end()) { sourceVertices = lod0MeshVertices.at(snapConfigPtrs[snapConfigIndex]->sourceMesh); } else { sourceVertices = higherLodMeshVertices.at(snapConfigPtrs[snapConfigIndex]->sourceMesh); } if (std::find(m_baseMeshes.begin(), m_baseMeshes.end(), snapConfigNames[snapConfigIndex]) != m_baseMeshes.end()) { snapConfigPtrs[snapConfigIndex]->Apply(sourceVertices, lod0MeshVertices.at(snapConfigNames[snapConfigIndex])); } else { snapConfigPtrs[snapConfigIndex]->Apply(sourceVertices, higherLodMeshVertices.at(snapConfigNames[snapConfigIndex])); } } };
477 Вызывает m_taskThreadPool->AddTaskRangeAndWait((int)m_snapConfigs.size(), runSnapConfigs)
480 Возвращает true
```

<a id="sym-487121"></a>

## LodGeneration::Apply::__anon0a4f037b0402

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/LodGeneration.cpp, строка 433 · function

```
LodGeneration::Apply::__anon0a4f037b0402(int start, int end)
```

Лямбда AST · строки 433–438

```
432 Захват лямбды — [&]
434 Цикл — for (int deformerIndex = start; deformerIndex < end; ++deformerIndex)
436   Вызывает wrapDeformerPtrs[deformerIndex]->Deform(lod0MeshVertices.at(m_driverMeshNames.at(deformerNames[deformerIndex])), higherLodMeshVertices.at(deformerNames[deformerIndex]))
```

<a id="sym-487122"></a>

## LodGeneration::Apply::__anon0a4f037b0502

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/LodGeneration.cpp, строка 453 · function

```
LodGeneration::Apply::__anon0a4f037b0502(int start, int end)
```

Лямбда AST · строки 453–475

```
452 Захват лямбды — [&]
454 Цикл — for (int snapConfigIndex = start; snapConfigIndex < end; ++snapConfigIndex)
456   Объявляет — Eigen::Matrix<T, 3, -1> sourceVertices;
457   Если (std::find(m_baseMeshes.begin(), m_baseMeshes.end(), snapConfigPtrs[snapConfigIndex]->sourceMesh) != m_baseMeshes.end())
459     Записывает в sourceVertices значение lod0MeshVertices.at(snapConfigPtrs[snapConfigIndex]->sourceMesh)
461   Иначе
463     Записывает в sourceVertices значение higherLodMeshVertices.at(snapConfigPtrs[snapConfigIndex]->sourceMesh)
466   Если (std::find(m_baseMeshes.begin(), m_baseMeshes.end(), snapConfigNames[snapConfigIndex]) != m_baseMeshes.end())
468     Вызывает snapConfigPtrs[snapConfigIndex]->Apply(sourceVertices, lod0MeshVertices.at(snapConfigNames[snapConfigIndex]))
470   Иначе
472     Вызывает snapConfigPtrs[snapConfigIndex]->Apply(sourceVertices, higherLodMeshVertices.at(snapConfigNames[snapConfigIndex]))
```

<a id="sym-487123"></a>

## LodGeneration::HigherLodMeshNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/LodGeneration.cpp, строка 484 · function

```
std::vector<std::string> LodGeneration::HigherLodMeshNames() const
```

AST · строки 484–493

```
486 Объявляет — std::vector<std::string> higherLodMeshNames;
487 Вызывает higherLodMeshNames.reserve(m_wrapDeformers.size())
488 Перебор — for (const auto& pair : m_wrapDeformers)
490   Вызывает higherLodMeshNames.push_back(pair.first)
492 Возвращает higherLodMeshNames
```

<a id="sym-487124"></a>

## LodGeneration::LodForMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/LodGeneration.cpp, строка 496 · function

```
int LodGeneration::LodForMesh(const std::string & meshName) const
```

Возвращает результат m_meshLods.at с аргументами meshName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–499

```
498 Возвращает m_meshLods.at(meshName)
```

<a id="sym-487125"></a>

## LodGeneration::SaveModelBinary

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/LodGeneration.cpp, строка 504 · function

```
bool LodGeneration::SaveModelBinary(const std::string & lodGenerationModelFile) const
```

AST · строки 504–531

```
506 Объявляет — FILE* pFile = OpenUtf8File(lodGenerationModelFile, "wb");
507 Объявляет — bool bSuccess = true;
508 Если (pFile)
510   Обновляет bSuccess операцией &= с io::ToBinaryFile(pFile, m_version)
511   Обновляет bSuccess операцией &= с io::ToBinaryFile(pFile, m_baseMeshes)
512   Обновляет bSuccess операцией &= с io::ToBinaryFile(pFile, m_driverMeshNames)
514   Объявляет — auto wrapDeformers = m_wrapDeformers;
515   Перебор — for (auto& deformer : wrapDeformers)
517     Вызывает deformer.second.SetMeshes(nullptr, nullptr)
519   Обновляет bSuccess операцией &= с io::ToBinaryFile(pFile, wrapDeformers)
520   Обновляет bSuccess операцией &= с io::ToBinaryFile(pFile, m_snapConfigs)
521   Обновляет bSuccess операцией &= с io::ToBinaryFile(pFile, m_meshLods)
522   Обновляет bSuccess операцией &= с io::ToBinaryFile(pFile, m_allMeshes)
523   Вызывает fclose(pFile)
525 Иначе
527   Записывает в bSuccess значение false
530 Возвращает bSuccess
```

<a id="sym-487126"></a>

## LodGeneration::LoadModelBinary

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/LodGeneration.cpp, строка 534 · function

```
bool LodGeneration::LoadModelBinary(const std::string & lodGenerationModelFile)
```

AST · строки 534–584

```
536 Объявляет — auto ModelData = FMetaHumanFileResourceLoader::GetBoundedIOStreamFromFile(lodGenerationModelFile);
538 Если (!ModelData)
540   Возвращает false
543 Вызывает ModelData->open()
544 Объявляет — bool bSuccess = true;
545 Объявляет — int32_t version = -1;
546 Обновляет bSuccess операцией &= с io::FromBinaryFile(ModelData.get(), version)
548 Если (bSuccess && version == 2)
550   Обновляет bSuccess операцией &= с io::FromBinaryFile(ModelData.get(), m_baseMeshes)
551   Обновляет bSuccess операцией &= с io::FromBinaryFile(ModelData.get(), m_driverMeshNames)
552   Обновляет bSuccess операцией &= с io::FromBinaryFile(ModelData.get(), m_wrapDeformers)
553   Обновляет bSuccess операцией &= с io::FromBinaryFile(ModelData.get(), m_snapConfigs)
554   Обновляет bSuccess операцией &= с io::FromBinaryFile(ModelData.get(), m_meshLods)
555   Объявляет — std::map<std::string, std::shared_ptr<Mesh<T>>> allMeshes;
556   Обновляет bSuccess операцией &= с io::FromBinaryFile(ModelData.get(), allMeshes)
557   Вызывает m_allMeshes.clear()
558   Перебор — for (const auto& [key, value] : allMeshes)
560     Записывает в m_allMeshes[key] значение std::static_pointer_cast<const Mesh<T>>(value)
564   Перебор — for (auto& deformer : m_wrapDeformers)
566     Объявляет — std::shared_ptr<const Mesh<T>> driverMesh = m_allMeshes[m_driverMeshNames.at(deformer.first)];
567     Объявляет — std::shared_ptr<const Mesh<T>> wrappedMesh = m_allMeshes[deformer.first];
568     Вызывает deformer.second.SetMeshes(driverMesh, wrappedMesh)
571 Иначе
571   Если (version == 1)
573     Записывает в bSuccess значение false
574     Вызывает LOG_ERROR("not supporting back-compatible IO for version 1 of LodGeneration object as not released to end users")
576   Иначе
578     Записывает в bSuccess значение false
581 Вызывает ModelData.release()
583 Возвращает bSuccess
```

<a id="sym-487127"></a>

## MeshCorrespondenceSearch::MeshCorrespondenceSearch

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 30 · function

```
MeshCorrespondenceSearch::MeshCorrespondenceSearch()
```

AST · строки 30–32

```
31 Инициализирует — : m(new Private)
32 Пустое тело функции.
```

<a id="sym-487128"></a>

## MeshCorrespondenceSearch::~MeshCorrespondenceSearch

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 34 · prototype

```
MeshCorrespondenceSearch::~MeshCorrespondenceSearch()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487129"></a>

## MeshCorrespondenceSearch::MeshCorrespondenceSearch

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 35 · prototype

```
MeshCorrespondenceSearch::MeshCorrespondenceSearch(MeshCorrespondenceSearch && o)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487130"></a>

## MeshCorrespondenceSearch::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 36 · prototype

```
MeshCorrespondenceSearch<T> & MeshCorrespondenceSearch::operator =(MeshCorrespondenceSearch && o)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-487131"></a>

## MeshCorrespondenceSearch::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 39 · function

```
void MeshCorrespondenceSearch::Init(const Mesh<T> & mesh)
```

AST · строки 39–71

```
41 Объявляет — std::unique_lock<std::mutex> lock(m->mutex);
43 Записывает в m->mesh значение mesh
44 Вызывает m->mesh.CalculateVertexNormals()
46 Вызывает m->targetWeights.resize(m->mesh.NumVertices())
47 Цикл — for (int i = 0; i < m->mesh.NumVertices(); i++)
49   Объявляет — const Eigen::Vector3<T>& normal = m->mesh.VertexNormals().col(i);
50   Записывает в m->targetWeights[i] значение (normal.squaredNorm() > T(0.05)) ? T(1) : T(0)
53 Объявляет — TaskFutures taskFutures;
54 Вызывает taskFutures.Add(m->taskThreadPool->AddTask([&](){ // set border vertices to zero const std::vector<int> borderVertices = m->mesh.CalculateBorderVertices(); for (int vID : borderVertices) { m->targetWeights[vID] = T(0); } }))
63 Вызывает taskFutures.Add(m->taskThreadPool->AddTask([&](){ // calculate kd tree m->kdTree = std::make_unique<KdTree<T>>(m->mesh.Vertices().transpose()); }))
68 Вызывает taskFutures.Wait()
70 Вызывает m->perVertexTriangles.clear()
```

<a id="sym-487132"></a>

## MeshCorrespondenceSearch::Init::__anon37a768cd0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 54 · function

```
MeshCorrespondenceSearch::Init::__anon37a768cd0102()
```

Лямбда AST · строки 54–61

```
54 Захват лямбды — [&]
56 Объявляет — const std::vector<int> borderVertices = m->mesh.CalculateBorderVertices();
57 Перебор — for (int vID : borderVertices)
59   Записывает в m->targetWeights[vID] значение T(0)
```

<a id="sym-487133"></a>

## MeshCorrespondenceSearch::Init::__anon37a768cd0202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 63 · function

```
MeshCorrespondenceSearch::Init::__anon37a768cd0202()
```

Лямбда AST · строки 63–66

```
63 Захват лямбды — [&]
65 Записывает в m->kdTree значение std::make_unique<KdTree<T>>(m->mesh.Vertices().transpose())
```

<a id="sym-487134"></a>

## MeshCorrespondenceSearch::TargetWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 74 · function

```
const Eigen::Vector<T,-1> & MeshCorrespondenceSearch::TargetWeights() const
```

Границы Ctags · строки 74–78

```
76 Объявляет — std::unique_lock<std::mutex> lock(m->mutex);
77 Возвращает m->targetWeights
```

<a id="sym-487135"></a>

## MeshCorrespondenceSearch::SetTargetWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 81 · function

```
void MeshCorrespondenceSearch::SetTargetWeights(const Eigen::Vector<T,-1> & targetWeights)
```

AST · строки 81–89

```
83 Объявляет — std::unique_lock<std::mutex> lock(m->mutex);
84 Если (targetWeights.size() != m->targetWeights.size())
86   Вызывает CARBON_CRITICAL("size of weights vector does not match the number of target vertices")
88 Записывает в m->targetWeights значение targetWeights
```

<a id="sym-487136"></a>

## MeshCorrespondenceSearch::Search

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 92 · function

```
void MeshCorrespondenceSearch::Search(const Mesh<T> & srcMesh,Result & result,const Eigen::VectorX<T> * weights,T normalIncompatibilityThreshold) const
```

AST · строки 92–100

```
94 Если (!srcMesh.HasVertexNormals())
96   Вызывает CARBON_CRITICAL("mesh correspondence search: src mesh is missing vertex normals")
99 Вызывает Search(srcMesh.Vertices(), srcMesh.VertexNormals(), result, weights, normalIncompatibilityThreshold)
```

<a id="sym-487137"></a>

## MeshCorrespondenceSearch::Search

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 103 · function

```
void MeshCorrespondenceSearch::Search(const Eigen::Matrix<T,3,-1> & srcVertices,const Eigen::Matrix<T,3,-1> & srcNormals,Result & result,const Eigen::VectorX<T> * weights,T normalIncompatibilityThreshold) const
```

AST · строки 103–152

```
109 Объявляет — std::unique_lock<std::mutex> lock(m->mutex);
111 Если (srcVertices.cols() != srcNormals.cols())
113   Вызывает CARBON_CRITICAL("mesh correspondence search: sizes of vertices and normals do not match")
115 Если (!m->kdTree)
117   Вызывает CARBON_CRITICAL("search structure is not set up")
124 Объявляет — const int numQueries = int(srcVertices.cols());
125 Объявляет — Eigen::VectorXi indices(numQueries);
126 Вызывает m->taskThreadPool->AddTaskRangeAndWait(numQueries, [&](int start, int end){ m->kdTree->Search(srcVertices.data() + 3 * start, end - start, indices.data() + start); })
130 Объявляет — const T normalIncompatibilityMultiplier = T(1.0) / std::max<T>(T(1e-6), (T(1) - normalIncompatibilityThreshold));
132 Вызывает result.srcIndices.resize(indices.size())
133 Вызывает result.targetVertices.resize(3, indices.size())
134 Вызывает result.targetNormals.resize(3, indices.size())
135 Вызывает result.weights.resize(indices.size())
136 Цикл — for (int i = 0; i < int(indices.size()); i++)
138   Объявляет — const Eigen::Vector3<T>& targetNormal = m->mesh.VertexNormals().col(indices[i]);
139   Объявляет — const T normalCompatibilityWeight = std::max<T>(0, (srcNormals.col(i).dot(targetNormal) - normalIncompatibilityThreshold) * normalIncompatibilityMultiplier);
143   Записывает в result.srcIndices[i] значение i
144   Записывает в result.targetVertices.col(i) значение m->mesh.Vertices().col(indices[i])
145   Записывает в result.targetNormals.col(i) значение m->mesh.VertexNormals().col(indices[i])
146   Записывает в result.weights[i] значение normalCompatibilityWeight * normalCompatibilityWeight * m->targetWeights[indices[i]]
147   Если (weights)
149     Обновляет result.weights[i] операцией *= с (*weights)[i]
```

<a id="sym-487138"></a>

## MeshCorrespondenceSearch::Search::__anon37a768cd0302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 126 · function

```
MeshCorrespondenceSearch::Search::__anon37a768cd0302(int start, int end)
```

Лямбда AST · строки 126–128

```
126 Захват лямбды — [&]
127 Вызывает m->kdTree->Search(srcVertices.data() + 3 * start, end - start, indices.data() + start)
```

<a id="sym-487139"></a>

## MeshCorrespondenceSearch::Search

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 155 · function

```
BarycentricCoordinates<T,3> MeshCorrespondenceSearch::Search(const Eigen::Vector3<T> & pt) const
```

AST · строки 155–197

```
157 Объявляет — std::unique_lock<std::mutex> lock(m->mutex);
159 Если (!m->kdTree)
161   Вызывает CARBON_CRITICAL("search structure is not set up")
164 Если (m->perVertexTriangles.empty())
166   Вызывает m->perVertexTriangles.resize(m->mesh.NumVertices())
167   Цикл — for (int i = 0; i < m->mesh.NumTriangles(); ++i)
169     Цикл — for (int k = 0; k < 3; ++k)
171       Объявляет — const int vID = m->mesh.Triangles()(k, i);
172       Вызывает m->perVertexTriangles[vID].push_back(i)
177 Объявляет — auto [vID, bestSquaredDistance] = m->kdTree->getClosestPoint(pt.transpose(), std::numeric_limits<T>::max());
180 Объявляет — BarycentricCoordinates<T, 3> bcOut = BarycentricCoordinates<T, 3>::SingleVertex(int(vID));
181 Перебор — for (int tID : m->perVertexTriangles[vID])
183   Объявляет — const Eigen::Vector3i triangle = m->mesh.Triangles().col(tID);
184   Объявляет — const Eigen::Vector3<T> v0 = m->mesh.Vertices().col(triangle[0]);
185   Объявляет — const Eigen::Vector3<T> v1 = m->mesh.Vertices().col(triangle[1]);
186   Объявляет — const Eigen::Vector3<T> v2 = m->mesh.Vertices().col(triangle[2]);
187   Объявляет — const Eigen::Vector3<T> bc = ClosestPtPointTriangle(pt, v0, v1, v2);
188   Объявляет — const Eigen::Vector3<T> pt_projected = bc[0] * v0 + bc[1] * v1 + bc[2] * v2;
189   Объявляет — const T squaredDistance = (pt - pt_projected).squaredNorm();
190   Если (squaredDistance < bestSquaredDistance)
192     Записывает в bcOut значение BarycentricCoordinates<T, 3>(triangle, bc)
193     Записывает в bestSquaredDistance значение squaredDistance
196 Возвращает bcOut
```

<a id="sym-487140"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 10 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 10–68

```
15 Объявляет — Eigen::Matrix<int, -1, 1> usage = Eigen::Matrix<int, -1, 1>::Zero(NumVertices());
17 Цикл — for (int i = 0; i < NumTriangles(); i++)
19   Цикл — for (int k = 0; k < 3; k++)
21     Если ((Triangles()(k, i) < 0) || (Triangles()(k, i) >= NumVertices()))
23       Возвращает false
25     Если (checkVertexUsage)
27       Операция — usage[Triangles()(k, i)]++
31 Цикл — for (int i = 0; i < NumQuads(); i++)
33   Цикл — for (int k = 0; k < 4; k++)
35     Если ((Quads()(k, i) < 0) || (Quads()(k, i) >= NumVertices()))
37       Возвращает false
39     Если (checkVertexUsage)
41       Операция — usage[Quads()(k, i)]++
46 Если (checkVertexUsage)
48   Цикл — for (int i = 0; i < int(usage.size()); i++)
50     Если (usage[i] == 0)
52       Возвращает false
58 Если ((m_texcoords.size() > 0) && (m_tex_tris.cols() != m_tris.cols()))
60   Возвращает false
62 Если ((m_texcoords.size() > 0) && (m_tex_quads.cols() != m_quads.cols()))
64   Возвращает false
67 Возвращает true
```

<a id="sym-487141"></a>

## Mesh::SetTopology

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 71 · function

```
void Mesh::SetTopology(const Eigen::VectorXi & polygons,const Eigen::VectorXi & vIDs)
```

AST · строки 71–120

```
73 Если ((m_tris.size() > 0) || m_quads.size() || (m_tex_tris.size() > 0) || (m_tex_quads.size() > 0))
75   Вызывает CARBON_CRITICAL("Setting mesh topology only supported for empty meshes")
77 Объявляет — int numTris = 0;
78 Объявляет — int numQuads = 0;
79 Цикл — for (int i = 0; i < int(polygons.size()); i++)
81   Если (polygons[i] == 3)
83     Операция — numTris++
85   Иначе
85     Если (polygons[i] == 4)
87       Операция — numQuads++
89     Иначе
91       Вызывает CARBON_CRITICAL("Mesh only supports triangles and quads.")
94 Объявляет — Eigen::Matrix<int, 3, -1> tris(3, numTris);
95 Объявляет — Eigen::Matrix<int, 4, -1> quads(4, numQuads);
96 Объявляет — int vtxIDcounter = 0;
97 Объявляет — int triIndex = 0;
98 Объявляет — int quadIndex = 0;
99 Цикл — for (int i = 0; i < int(polygons.size()); i++)
101   Если (polygons[i] == 3)
103     Цикл — for (int k = 0; k < 3; k++)
105       Записывает в tris(k, triIndex) значение vIDs[vtxIDcounter++]
107     Операция — triIndex++
109   Иначе
109     Если (polygons[i] == 4)
111       Цикл — for (int k = 0; k < 4; k++)
113         Записывает в quads(k, quadIndex) значение vIDs[vtxIDcounter++]
115       Операция — quadIndex++
118 Записывает в m_tris значение tris
119 Записывает в m_quads значение quads
```

<a id="sym-487142"></a>

## Mesh::Triangulate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 123 · function

```
std::vector<std::pair<int,bool>> Mesh::Triangulate(TriangulationMethod triangulationMethod,TaskThreadPool * taskThreadPool)
```

AST · строки 123–287

```
125 Объявляет — const int newNumTriangles = NumQuads() * 2 + NumTriangles();
127 Объявляет — std::vector<std::pair<int, bool>> quadMapping(newNumTriangles);
128 Цикл — for (int i = 0; i < NumTriangles(); ++i)
130   Записывает в quadMapping[i] значение {i, false}
133 Если (NumQuads() == 0)
133   Возвращает quadMapping
135 Объявляет — Eigen::Matrix<int, 3, -1> newTriangles(3, newNumTriangles);
136 Записывает в newTriangles.leftCols(NumTriangles()) значение m_tris
138 Объявляет — Eigen::Matrix<int, 3, -1> newTexTriangles;
139 Если (NumTexQuads() > 0)
141   Объявляет — const int newNumTexTriangles = NumQuads() * 2 + NumTexTriangles();
142   Вызывает newTexTriangles.resize(3, newNumTexTriangles)
143   Записывает в newTexTriangles.leftCols(NumTexTriangles()) значение m_tex_tris
146 Если (triangulationMethod == TriangulationMethod::Simple)
148   Объявляет — int offset = NumTriangles();
149   Цикл — for (int k = 0; k < NumQuads(); ++k)
151     Цикл — for (int j = 2; j < 4; ++j)
153       Записывает в newTriangles(0, offset) значение Quads()(0, k)
154       Записывает в newTriangles(1, offset) значение Quads()(j - 1, k)
155       Записывает в newTriangles(2, offset) значение Quads()(j, k)
156       Если (NumTexQuads() > 0)
158         Записывает в newTexTriangles(0, offset) значение TexQuads()(0, k)
159         Записывает в newTexTriangles(1, offset) значение TexQuads()(j - 1, k)
160         Записывает в newTexTriangles(2, offset) значение TexQuads()(j, k)
162       Записывает в quadMapping[offset] значение {k, true}
163       Операция — offset++
167 Иначе
169   Объявляет — auto process = [&](int start, int end) { for (int i = start; i < end; i++) { const int tIdx1 = NumTriangles() + 2 * i + 0; const int tIdx2 = NumTriangles() + 2 * i + 1; quadMapping[tIdx1] = {i, true}; quadMapping[tIdx2] = {i, true}; // options: // 1) 2) // v4 --- v3 v4 --- v3 // | / | | \ | // | / | or | \ | // v1 --- v2 v1 --- v2 // const Eigen::Vector3<T> v1 = m_vertices.col(m_quads(0, i)); const Eigen::Vector3<T> v2 = m_vertices.col(m_quads(1, i)); const Eigen::Vector3<T> v3 = m_vertices.col(m_quads(2, i)); const Eigen::Vector3<T> v4 = m_vertices.col(m_quads(3, i)); const Eigen::Vector3<T> n1_option1 = (v2 - v1).cross(v3 - v1); const Eigen::Vector3<T> n2_option1 = (v3 - v1).cross(v4 - v1); const bool option1_flip = n1_option1.dot(n2_option1) < 0; const Eigen::Vector3<T> n1_option2 = (v2 - v1).cross(v4 - v1); const Eigen::Vector3<T> n2_option2 = (v3 - v2).cross(v4 - v2); const bool option2_flip = n1_option2.dot(n2_option2) < 0; bool useOption1 = true; if (option1_flip == option2_flip) { // use better triangle quality if none flips or both const T triangleQuality1_option1 = TriangleQuality<T>(v1, v2, v3); const T triangleQuality2_option1 = TriangleQuality<T>(v1, v3, v4); const T triangleQuality1_option2 = TriangleQuality<T>(v1, v2, v4); const T triangleQuality2_option2 = TriangleQuality<T>(v2, v3, v4); if (std::max(triangleQuality1_option1, triangleQuality2_option1) > std::max(triangleQuality1_option2, triangleQuality2_option2)) { // option 2 has better quality as the maximum quality value (the higher the worse) useOption1 = false; } else { // use option 1 } } else if (option1_flip) { // use option 2 useOption1 = false; } else { // use option 1 as option2 is flipping } if (useOption1) { newTriangles(0, tIdx1) = m_quads(0, i); newTriangles(1, tIdx1) = m_quads(1, i); newTriangles(2, tIdx1) = m_quads(2, i); newTriangles(0, tIdx2) = m_quads(0, i); newTriangles(1, tIdx2) = m_quads(2, i); newTriangles(2, tIdx2) = m_quads(3, i); if (NumTexQuads() > 0) { newTexTriangles(0, tIdx1) = m_tex_quads(0, i); newTexTriangles(1, tIdx1) = m_tex_quads(1, i); newTexTriangles(2, tIdx1) = m_tex_quads(2, i); newTexTriangles(0, tIdx2) = m_tex_quads(0, i); newTexTriangles(1, tIdx2) = m_tex_quads(2, i); newTexTriangles(2, tIdx2) = m_tex_quads(3, i); } } else { newTriangles(0, tIdx1) = m_quads(0, i); newTriangles(1, tIdx1) = m_quads(1, i); newTriangles(2, tIdx1) = m_quads(3, i); newTriangles(0, tIdx2) = m_quads(1, i); newTriangles(1, tIdx2) = m_quads(2, i); newTriangles(2, tIdx2) = m_quads(3, i); if (NumTexQuads() > 0) { newTexTriangles(0, tIdx1) = m_tex_quads(0, i); newTexTriangles(1, tIdx1) = m_tex_quads(1, i); newTexTriangles(2, tIdx1) = m_tex_quads(3, i); newTexTriangles(0, tIdx2) = m_tex_quads(1, i); newTexTriangles(1, tIdx2) = m_tex_quads(2, i); newTexTriangles(2, tIdx2) = m_tex_quads(3, i); } } } };
266   Если (taskThreadPool)
268     Вызывает taskThreadPool->AddTaskRangeAndWait(NumQuads(), process)
270   Иначе
272     Вызывает process(0, NumQuads())
276 Записывает в m_tris значение newTriangles
277 Объявляет — Eigen::Matrix<int, 4, -1> newQuads(4, 0);
278 Вызывает m_quads.swap(newQuads)
280 Если (HasTexcoords())
282   Записывает в m_tex_tris значение newTexTriangles
283   Вызывает m_tex_quads.swap(newQuads)
286 Возвращает quadMapping
```

<a id="sym-487143"></a>

## Mesh::Triangulate::__anon7726bfcf0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 169 · function

```
Mesh::Triangulate::__anon7726bfcf0102(int start, int end)
```

Лямбда AST · строки 169–264

```
169 Захват лямбды — [&]
170 Цикл — for (int i = start; i < end; i++)
172   Объявляет — const int tIdx1 = NumTriangles() + 2 * i + 0;
173   Объявляет — const int tIdx2 = NumTriangles() + 2 * i + 1;
174   Записывает в quadMapping[tIdx1] значение {i, true}
175   Записывает в quadMapping[tIdx2] значение {i, true}
184   Объявляет — const Eigen::Vector3<T> v1 = m_vertices.col(m_quads(0, i));
185   Объявляет — const Eigen::Vector3<T> v2 = m_vertices.col(m_quads(1, i));
186   Объявляет — const Eigen::Vector3<T> v3 = m_vertices.col(m_quads(2, i));
187   Объявляет — const Eigen::Vector3<T> v4 = m_vertices.col(m_quads(3, i));
189   Объявляет — const Eigen::Vector3<T> n1_option1 = (v2 - v1).cross(v3 - v1);
190   Объявляет — const Eigen::Vector3<T> n2_option1 = (v3 - v1).cross(v4 - v1);
191   Объявляет — const bool option1_flip = n1_option1.dot(n2_option1) < 0;
193   Объявляет — const Eigen::Vector3<T> n1_option2 = (v2 - v1).cross(v4 - v1);
194   Объявляет — const Eigen::Vector3<T> n2_option2 = (v3 - v2).cross(v4 - v2);
195   Объявляет — const bool option2_flip = n1_option2.dot(n2_option2) < 0;
197   Объявляет — bool useOption1 = true;
198   Если (option1_flip == option2_flip)
201     Объявляет — const T triangleQuality1_option1 = TriangleQuality<T>(v1, v2, v3);
202     Объявляет — const T triangleQuality2_option1 = TriangleQuality<T>(v1, v3, v4);
203     Объявляет — const T triangleQuality1_option2 = TriangleQuality<T>(v1, v2, v4);
204     Объявляет — const T triangleQuality2_option2 = TriangleQuality<T>(v2, v3, v4);
206     Если (std::max(triangleQuality1_option1, triangleQuality2_option1) > std::max(triangleQuality1_option2, triangleQuality2_option2))
210       Записывает в useOption1 значение false
212     Иначе
217   Иначе
217     Если (option1_flip)
220       Записывает в useOption1 значение false
222     Иначе
227   Если (useOption1)
229     Записывает в newTriangles(0, tIdx1) значение m_quads(0, i)
230     Записывает в newTriangles(1, tIdx1) значение m_quads(1, i)
231     Записывает в newTriangles(2, tIdx1) значение m_quads(2, i)
232     Записывает в newTriangles(0, tIdx2) значение m_quads(0, i)
233     Записывает в newTriangles(1, tIdx2) значение m_quads(2, i)
234     Записывает в newTriangles(2, tIdx2) значение m_quads(3, i)
235     Если (NumTexQuads() > 0)
237       Записывает в newTexTriangles(0, tIdx1) значение m_tex_quads(0, i)
238       Записывает в newTexTriangles(1, tIdx1) значение m_tex_quads(1, i)
239       Записывает в newTexTriangles(2, tIdx1) значение m_tex_quads(2, i)
240       Записывает в newTexTriangles(0, tIdx2) значение m_tex_quads(0, i)
241       Записывает в newTexTriangles(1, tIdx2) значение m_tex_quads(2, i)
242       Записывает в newTexTriangles(2, tIdx2) значение m_tex_quads(3, i)
245   Иначе
247     Записывает в newTriangles(0, tIdx1) значение m_quads(0, i)
248     Записывает в newTriangles(1, tIdx1) значение m_quads(1, i)
249     Записывает в newTriangles(2, tIdx1) значение m_quads(3, i)
250     Записывает в newTriangles(0, tIdx2) значение m_quads(1, i)
251     Записывает в newTriangles(1, tIdx2) значение m_quads(2, i)
252     Записывает в newTriangles(2, tIdx2) значение m_quads(3, i)
253     Если (NumTexQuads() > 0)
255       Записывает в newTexTriangles(0, tIdx1) значение m_tex_quads(0, i)
256       Записывает в newTexTriangles(1, tIdx1) значение m_tex_quads(1, i)
257       Записывает в newTexTriangles(2, tIdx1) значение m_tex_quads(3, i)
258       Записывает в newTexTriangles(0, tIdx2) значение m_tex_quads(1, i)
259       Записывает в newTexTriangles(1, tIdx2) значение m_tex_quads(2, i)
260       Записывает в newTexTriangles(2, tIdx2) значение m_tex_quads(3, i)
```

<a id="sym-487144"></a>

## Mesh::TriangleAreas

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 290 · function

```
Eigen::Vector<T,-1> Mesh::TriangleAreas() const
```

AST · строки 290–312

```
292 Если (NumQuads() > 0)
294   Вызывает CARBON_CRITICAL("triangle area can only be calculated for pure triangle meshes")
297 Объявляет — Eigen::Vector<T, -1> triangleAreas = Eigen::Vector<T, -1>::Zero(NumTriangles());
298 Цикл — for (int i = 0; i < NumTriangles(); i++)
300   Объявляет — const int vID0 = m_tris(0, i);
301   Объявляет — const int vID1 = m_tris(1, i);
302   Объявляет — const int vID2 = m_tris(2, i);
303   Объявляет — const Eigen::Vector3<T> v0 = m_vertices.col(vID0);
304   Объявляет — const Eigen::Vector3<T> v1 = m_vertices.col(vID1);
305   Объявляет — const Eigen::Vector3<T> v2 = m_vertices.col(vID2);
306   Объявляет — const Eigen::Vector3<T> e01 = v1 - v0;
307   Объявляет — const Eigen::Vector3<T> e12 = v2 - v1;
308   Записывает в triangleAreas[i] значение e01.cross(e12).norm() * T(0.5)
311 Возвращает triangleAreas
```

<a id="sym-487145"></a>

## Mesh::VertexAreas

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 315 · function

```
Eigen::Vector<T,-1> Mesh::VertexAreas() const
```

AST · строки 315–373

```
317 Если (NumQuads() > 0)
319   Вызывает CARBON_CRITICAL("vertex area can only be calculated for pure triangle meshes")
322 Объявляет — Eigen::Vector<T, -1> vertexAreas = Eigen::Vector<T, -1>::Zero(NumVertices());
323 Цикл — for (int i = 0; i < NumTriangles(); i++)
325   Объявляет — const int vID0 = m_tris(0, i);
326   Объявляет — const int vID1 = m_tris(1, i);
327   Объявляет — const int vID2 = m_tris(2, i);
328   Объявляет — const Eigen::Vector3<T> v0 = m_vertices.col(vID0);
329   Объявляет — const Eigen::Vector3<T> v1 = m_vertices.col(vID1);
330   Объявляет — const Eigen::Vector3<T> v2 = m_vertices.col(vID2);
331   Объявляет — const Eigen::Vector3<T> e01 = v1 - v0;
332   Объявляет — const Eigen::Vector3<T> e12 = v2 - v1;
333   Объявляет — const Eigen::Vector3<T> e20 = v0 - v2;
334   Объявляет — const T cot0 = cotangent<T>(e01, -e20);
335   Объявляет — const T cot1 = cotangent<T>(e12, -e01);
336   Объявляет — const T cot2 = cotangent<T>(e20, -e12);
337   Если ((cot0 <= 0) || (cot1 <= 0) || (cot2 <= 0))
339     Объявляет — const T triangleArea = e01.cross(e12).norm() * T(0.5);
341     Если (cot0 <= 0)
343       Обновляет vertexAreas[vID0] операцией += с triangleArea / T(2)
344       Обновляет vertexAreas[vID1] операцией += с triangleArea / T(4)
345       Обновляет vertexAreas[vID2] операцией += с triangleArea / T(4)
347     Иначе
347       Если (cot1 <= 0)
349         Обновляет vertexAreas[vID0] операцией += с triangleArea / T(4)
350         Обновляет vertexAreas[vID1] операцией += с triangleArea / T(2)
351         Обновляет vertexAreas[vID2] операцией += с triangleArea / T(4)
353       Иначе
353         Если (cot2 <= 0)
355           Обновляет vertexAreas[vID0] операцией += с triangleArea / T(4)
356           Обновляет vertexAreas[vID1] операцией += с triangleArea / T(4)
357           Обновляет vertexAreas[vID2] операцией += с triangleArea / T(2)
360   Иначе
363     Обновляет vertexAreas[vID0] операцией += с T(0.125) * cot1 * e20.squaredNorm()
364     Обновляет vertexAreas[vID0] операцией += с T(0.125) * cot2 * e01.squaredNorm()
365     Обновляет vertexAreas[vID1] операцией += с T(0.125) * cot0 * e12.squaredNorm()
366     Обновляет vertexAreas[vID1] операцией += с T(0.125) * cot2 * e01.squaredNorm()
367     Обновляет vertexAreas[vID2] операцией += с T(0.125) * cot0 * e12.squaredNorm()
368     Обновляет vertexAreas[vID2] операцией += с T(0.125) * cot1 * e20.squaredNorm()
372 Возвращает vertexAreas
```

<a id="sym-487146"></a>

## Mesh::VertexMeanCurvatureNormals

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 376 · function

```
Eigen::Matrix<T,3,-1> Mesh::VertexMeanCurvatureNormals() const
```

AST · строки 376–423

```
378 Если (NumQuads() > 0)
380   Вызывает CARBON_CRITICAL("mean cuverature normals can only be calculated for pure triangle meshes")
383 Объявляет — Eigen::Matrix<T, 3, -1> meanCurvatureNormals = Eigen::Matrix<T, 3, -1>::Zero(3, NumVertices());
384 Цикл — for (int i = 0; i < NumTriangles(); i++)
386   Объявляет — const int vID0 = m_tris(0, i);
387   Объявляет — const int vID1 = m_tris(1, i);
388   Объявляет — const int vID2 = m_tris(2, i);
389   Объявляет — const Eigen::Vector3<T> v0 = m_vertices.col(vID0);
390   Объявляет — const Eigen::Vector3<T> v1 = m_vertices.col(vID1);
391   Объявляет — const Eigen::Vector3<T> v2 = m_vertices.col(vID2);
392   Объявляет — const Eigen::Vector3<T> e01 = v1 - v0;
393   Объявляет — const Eigen::Vector3<T> e12 = v2 - v1;
394   Объявляет — const Eigen::Vector3<T> e20 = v0 - v2;
395   Объявляет — const T cot0 = cotangent<T>(e01, -e20);
396   Объявляет — const T cot1 = cotangent<T>(e12, -e01);
397   Объявляет — const T cot2 = cotangent<T>(e20, -e12);
399   Обновляет meanCurvatureNormals.col(vID0) операцией += с cot1 * e20
400   Обновляет meanCurvatureNormals.col(vID0) операцией += с -cot2 * e01
402   Обновляет meanCurvatureNormals.col(vID1) операцией += с -cot0 * e12
403   Обновляет meanCurvatureNormals.col(vID1) операцией += с cot2 * e01
405   Обновляет meanCurvatureNormals.col(vID2) операцией += с cot0 * e12
406   Обновляет meanCurvatureNormals.col(vID2) операцией += с -cot1 * e20
409 Объявляет — Eigen::Vector<T, -1> vertexAreas = VertexAreas();
410 Цикл — for (int i = 0; i < int(meanCurvatureNormals.cols()); i++)
412   Если (vertexAreas[i] > 0)
414     Обновляет meanCurvatureNormals.col(i) операцией /= с (T(2) * vertexAreas[i])
416   Иначе
418     Вызывает meanCurvatureNormals.col(i).setZero()
422 Возвращает meanCurvatureNormals
```

<a id="sym-487147"></a>

## Mesh::CalculateTriangleNormals

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 426 · function

```
Eigen::Matrix<T,3,-1> Mesh::CalculateTriangleNormals() const
```

AST · строки 426–446

```
428 Если (NumQuads() > 0)
430   Вызывает CARBON_CRITICAL("triangle normals can only be calculated for pure triangle meshes")
433 Объявляет — Eigen::Matrix<T, 3, -1> triangleNormals(3, NumTriangles());
434 Цикл — for (int i = 0; i < NumTriangles(); ++i)
436   Объявляет — const auto vID0 = m_tris(0, i);
437   Объявляет — const auto vID1 = m_tris(1, i);
438   Объявляет — const auto vID2 = m_tris(2, i);
439   Объявляет — const auto v0 = m_vertices.col(vID0);
440   Объявляет — const auto v1 = m_vertices.col(vID1);
441   Объявляет — const auto v2 = m_vertices.col(vID2);
442   Записывает в triangleNormals.col(i) значение (v1 - v0).cross(v2 - v0).stableNormalized()
445 Возвращает triangleNormals
```

<a id="sym-487148"></a>

## Mesh::CalculateVertexNormals

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 449 · function

```
const Eigen::Matrix<T,3,-1> & Mesh::CalculateVertexNormals(bool recompute,VertexNormalComputationType vertexNormalComputationType,bool stableNormalize,TaskThreadPool * taskThreadPool)
```

Границы Ctags · строки 449–462

```
454 Если ((m_normals.cols() == m_vertices.cols()) && !recompute)
456   Возвращает m_normals
458 Вызывает m_normals.resize(3, NumVertices())
460 Вызывает CalculateVertexNormalsRef(m_vertices, m_normals, vertexNormalComputationType, stableNormalize, taskThreadPool)
461 Возвращает m_normals
```

<a id="sym-487149"></a>

## EpsilonForNormalization

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 464 · prototype

```
T EpsilonForNormalization()
```

Реализация для этой записи пока не установлена.

<a id="sym-487150"></a>

## EpsilonForNormalization

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 465 · function

```
float EpsilonForNormalization()
```

AST · строки 465–465

```
465 Возвращает 1e-9f
```

<a id="sym-487151"></a>

## EpsilonForNormalization

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 466 · function

```
double EpsilonForNormalization()
```

AST · строки 466–466

```
466 Возвращает 1e-12
```

<a id="sym-487152"></a>

## Mesh::CalculateVertexNormalsRef

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 469 · function

```
void Mesh::CalculateVertexNormalsRef(Eigen::Ref<const Eigen::Matrix<T,3,-1>> vertices,Eigen::Ref<Eigen::Matrix<T,3,-1>> normals,VertexNormalComputationType vertexNormalComputationType,bool stableNormalize,TaskThreadPool * taskThreadPool) const
```

AST · строки 469–675

```
475 Если (NumQuads() > 0)
477   Вызывает CARBON_CRITICAL("vertex normals can only be calculated for pure triangle meshes")
479 Если (vertices.cols() != m_vertices.cols())
481   Вызывает CARBON_CRITICAL("incorrect number of vertices")
483 Если (normals.cols() != m_vertices.cols())
485   Вызывает CARBON_CRITICAL("incorrect number of normals: {} vs {}", normals.cols(), m_vertices.cols())
488 Вызывает normals.setZero()
490 Выбор ветви — switch (vertexNormalComputationType)
492   Ветка VertexNormalComputationType::VoronoiAreaWeighted
494     Объявляет — const int numTriangles = NumTriangles();
495     Объявляет — std::vector<Eigen::Vector3<T>> n0(numTriangles);
496     Объявляет — std::vector<Eigen::Vector3<T>> n1(numTriangles);
497     Объявляет — std::vector<Eigen::Vector3<T>> n2(numTriangles);
500     Объявляет — auto process = [&](const int start, const int end) { for (int i = start; i < end; i++) { const int vID0 = m_tris(0, i); const int vID1 = m_tris(1, i); const int vID2 = m_tris(2, i); const Eigen::Vector3<T> v0 = vertices.col(vID0); const Eigen::Vector3<T> v1 = vertices.col(vID1); const Eigen::Vector3<T> v2 = vertices.col(vID2); const Eigen::Vector3<T> e01 = v1 - v0; const Eigen::Vector3<T> e12 = v2 - v1; const Eigen::Vector3<T> e20 = v0 - v2; const Eigen::Vector3<T> unnormalizedNormal = e01.cross(-e20); const T n_sqr = unnormalizedNormal.squaredNorm(); if (n_sqr > T(10) * std::numeric_limits<T>::min()) { // const T doubleTriangleArea = std::sqrt(n_sqr); // const Eigen::Vector3<T> normalizedNormal = normal / doubleTriangleArea; const T doubleTriangleAreaSquared = n_sqr; const T l0sq = e12.squaredNorm(); const T l1sq = e20.squaredNorm(); const T l2sq = e01.squaredNorm(); // numerically stable cotangent calculation using side length a, b, and c: // cot(alpha) = cos(alpha)/sin(alpha) // Area = 0.5 * b * c * sin(alpha) => sin(alpha) = 2 * Area / (b * c) // Law of cosines: cos(alpha) = (a^2 - b^2 - c^2) / (- 2 * b * c) // cot(alpha) = cos(alpha)/sin(alpha) = (a^2 - b^2 - c^2) * (b * c) / (2 * Area * (- 2 * b * c)) // = - (a^2 - b^2 - c^2) / (4 * Area) // = (b^2 + c^2 - a^2) / (4 * Area) // we do not divide by doubleTriangleArea as further below we delete again by doubleTriangleArea, and in // this case we can divide by the squared value and we do not need to calculate the sqrt const T cot0 = (l1sq + l2sq - l0sq) / (T(2)); // * doubleTriangleArea); const T cot1 = (l0sq + l2sq - l1sq) / (T(2)); // * doubleTriangleArea); const T cot2 = (l0sq + l1sq - l2sq) / (T(2)); // * doubleTriangleArea); T vertexArea0 = 0.0; T vertexArea1 = 0.0; T vertexArea2 = 0.0; if ((cot0 <= 0) || (cot1 <= 0) || (cot2 <= 0)) { // obtuse if (cot0 <= 0) { vertexArea0 = T(1) / T(4); vertexArea1 = T(1) / T(8); vertexArea2 = T(1) / T(8); } else if (cot1 <= 0) { vertexArea0 = T(1) / T(8); vertexArea1 = T(1) / T(4); vertexArea2 = T(1) / T(8); } else if (cot2 <= 0) { vertexArea0 = T(1) / T(8); vertexArea1 = T(1) / T(8); vertexArea2 = T(1) / T(4); } n0[i] = vertexArea0 * unnormalizedNormal; // note that the normal is already scaled by the area of the face n1[i] = vertexArea1 * unnormalizedNormal; n2[i] = vertexArea2 * unnormalizedNormal; } else { // non-obtuse vertexArea0 += T(0.125) * cot1 * e20.squaredNorm(); vertexArea0 += T(0.125) * cot2 * e01.squaredNorm(); vertexArea1 += T(0.125) * cot0 * e12.squaredNorm(); vertexArea1 += T(0.125) * cot2 * e01.squaredNorm(); vertexArea2 += T(0.125) * cot0 * e12.squaredNorm(); vertexArea2 += T(0.125) * cot1 * e20.squaredNorm(); n0[i] = vertexArea0 * unnormalizedNormal / doubleTriangleAreaSquared; n1[i] = vertexArea1 * unnormalizedNormal / doubleTriangleAreaSquared; n2[i] = vertexArea2 * unnormalizedNormal / doubleTriangleAreaSquared; } } } };
589     Если (taskThreadPool)
591       Вызывает taskThreadPool->AddTaskRangeAndWait(NumTriangles(), process, 8)
593     Иначе
595       Вызывает process(0, NumTriangles())
598     Цикл — for (int i = 0; i < numTriangles; ++i)
600       Объявляет — const int vID0 = m_tris(0, i);
601       Объявляет — const int vID1 = m_tris(1, i);
602       Объявляет — const int vID2 = m_tris(2, i);
604       Обновляет normals.col(vID0) операцией += с n0[i]
605       Обновляет normals.col(vID1) операцией += с n1[i]
606       Обновляет normals.col(vID2) операцией += с n2[i]
608     Выходит из ближайшего цикла или switch — break;
609   Ветка VertexNormalComputationType::AreaWeighted
611     Цикл — for (int i = 0; i < NumTriangles(); i++)
613       Объявляет — const auto vID0 = m_tris(0, i);
614       Объявляет — const auto vID1 = m_tris(1, i);
615       Объявляет — const auto vID2 = m_tris(2, i);
617       Объявляет — const auto v0 = vertices.col(vID0);
618       Объявляет — const auto v1 = vertices.col(vID1);
619       Объявляет — const auto v2 = vertices.col(vID2);
621       Объявляет — const Eigen::Vector3<T> fn = (v1 - v0).cross(v2 - v0);
623       Обновляет normals.col(vID0) операцией += с fn
624       Обновляет normals.col(vID1) операцией += с fn
625       Обновляет normals.col(vID2) операцией += с fn
627     Выходит из ближайшего цикла или switch — break;
628   Ветка VertexNormalComputationType::AngleWeighted
630     Цикл — for (int i = 0; i < NumTriangles(); i++)
632       Объявляет — const auto vID0 = m_tris(0, i);
633       Объявляет — const auto vID1 = m_tris(1, i);
634       Объявляет — const auto vID2 = m_tris(2, i);
636       Объявляет — const auto v0 = vertices.col(vID0);
637       Объявляет — const auto v1 = vertices.col(vID1);
638       Объявляет — const auto v2 = vertices.col(vID2);
640       Объявляет — const Eigen::Vector3<T> fn = (v1 - v0).cross(v2 - v0).normalized();
641       Цикл — for (int k = 0; k < 3; ++k)
643         Объявляет — const auto vID = m_tris(k, i);
644         Объявляет — const Eigen::Vector3<T> v = vertices.col(m_tris(k, i));
645         Объявляет — const Eigen::Vector3<T> vNext = vertices.col(m_tris(k < 2 ? k + 1 : 0, i));
646         Объявляет — const Eigen::Vector3<T> vPrev = vertices.col(m_tris(k > 0 ? k - 1 : 2, i));
647         Объявляет — const Eigen::Vector3<T> edge0 = (vNext - v).normalized();
648         Объявляет — const Eigen::Vector3<T> edge1 = (vPrev - v).normalized();
649         Объявляет — const T fCos = edge0.dot(edge1);
650         Объявляет — const T fAngle = std::acos(std::clamp<T>(fCos, T(-1), T(1)));
651         Обновляет normals.col(vID) операцией += с fAngle * fn
654     Выходит из ближайшего цикла или switch — break;
657 Если (stableNormalize)
659   Цикл — for (auto k = 0; k < normals.cols(); ++k)
661     Вызывает normals.col(k).stableNormalize()
664 Иначе
666   Цикл — for (auto k = 0; k < normals.cols(); ++k)
668     Объявляет — const T z = normals.col(k).norm();
669     Если (z > EpsilonForNormalization<T>())
671       Обновляет normals.col(k) операцией /= с z
```

<a id="sym-487153"></a>

## Mesh::CalculateVertexNormalsRef::__anon7726bfcf0202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 500 · function

```
Mesh::CalculateVertexNormalsRef::__anon7726bfcf0202(const int start, const int end)
```

Лямбда AST · строки 500–587

```
500 Захват лямбды — [&]
501 Цикл — for (int i = start; i < end; i++)
503   Объявляет — const int vID0 = m_tris(0, i);
504   Объявляет — const int vID1 = m_tris(1, i);
505   Объявляет — const int vID2 = m_tris(2, i);
507   Объявляет — const Eigen::Vector3<T> v0 = vertices.col(vID0);
508   Объявляет — const Eigen::Vector3<T> v1 = vertices.col(vID1);
509   Объявляет — const Eigen::Vector3<T> v2 = vertices.col(vID2);
511   Объявляет — const Eigen::Vector3<T> e01 = v1 - v0;
512   Объявляет — const Eigen::Vector3<T> e12 = v2 - v1;
513   Объявляет — const Eigen::Vector3<T> e20 = v0 - v2;
515   Объявляет — const Eigen::Vector3<T> unnormalizedNormal = e01.cross(-e20);
516   Объявляет — const T n_sqr = unnormalizedNormal.squaredNorm();
518   Если (n_sqr > T(10) * std::numeric_limits<T>::min())
522     Объявляет — const T doubleTriangleAreaSquared = n_sqr;
524     Объявляет — const T l0sq = e12.squaredNorm();
525     Объявляет — const T l1sq = e20.squaredNorm();
526     Объявляет — const T l2sq = e01.squaredNorm();
538     Объявляет — const T cot0 = (l1sq + l2sq - l0sq) / (T(2));
539     Объявляет — const T cot1 = (l0sq + l2sq - l1sq) / (T(2));
540     Объявляет — const T cot2 = (l0sq + l1sq - l2sq) / (T(2));
542     Объявляет — T vertexArea0 = 0.0;
543     Объявляет — T vertexArea1 = 0.0;
544     Объявляет — T vertexArea2 = 0.0;
546     Если ((cot0 <= 0) || (cot1 <= 0) || (cot2 <= 0))
549       Если (cot0 <= 0)
551         Записывает в vertexArea0 значение T(1) / T(4)
552         Записывает в vertexArea1 значение T(1) / T(8)
553         Записывает в vertexArea2 значение T(1) / T(8)
555       Иначе
555         Если (cot1 <= 0)
557           Записывает в vertexArea0 значение T(1) / T(8)
558           Записывает в vertexArea1 значение T(1) / T(4)
559           Записывает в vertexArea2 значение T(1) / T(8)
561         Иначе
561           Если (cot2 <= 0)
563             Записывает в vertexArea0 значение T(1) / T(8)
564             Записывает в vertexArea1 значение T(1) / T(8)
565             Записывает в vertexArea2 значение T(1) / T(4)
567       Записывает в n0[i] значение vertexArea0 * unnormalizedNormal
568       Записывает в n1[i] значение vertexArea1 * unnormalizedNormal
569       Записывает в n2[i] значение vertexArea2 * unnormalizedNormal
571     Иначе
574       Обновляет vertexArea0 операцией += с T(0.125) * cot1 * e20.squaredNorm()
575       Обновляет vertexArea0 операцией += с T(0.125) * cot2 * e01.squaredNorm()
576       Обновляет vertexArea1 операцией += с T(0.125) * cot0 * e12.squaredNorm()
577       Обновляет vertexArea1 операцией += с T(0.125) * cot2 * e01.squaredNorm()
578       Обновляет vertexArea2 операцией += с T(0.125) * cot0 * e12.squaredNorm()
579       Обновляет vertexArea2 операцией += с T(0.125) * cot1 * e20.squaredNorm()
581       Записывает в n0[i] значение vertexArea0 * unnormalizedNormal / doubleTriangleAreaSquared
582       Записывает в n1[i] значение vertexArea1 * unnormalizedNormal / doubleTriangleAreaSquared
583       Записывает в n2[i] значение vertexArea2 * unnormalizedNormal / doubleTriangleAreaSquared
```

<a id="sym-487154"></a>

## Mesh::CalculateVertexNormals

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 678 · function

```
void Mesh::CalculateVertexNormals(const Eigen::Matrix<T,3,-1> & vertices,Eigen::Matrix<T,3,-1> & normals,VertexNormalComputationType vertexNormalComputationType,bool stableNormalize,TaskThreadPool * taskThreadPool) const
```

AST · строки 678–696

```
684 Если (NumQuads() > 0)
686   Вызывает CARBON_CRITICAL("vertex normals can only be calculated for pure triangle meshes")
689 Если (vertices.cols() != m_vertices.cols())
691   Вызывает CARBON_CRITICAL("incorrect number of vertices")
694 Вызывает normals.resize(3, NumVertices())
695 Вызывает CalculateVertexNormalsRef(vertices, normals, vertexNormalComputationType, stableNormalize, taskThreadPool)
```

<a id="sym-487155"></a>

## EdgeCounting::EdgeCounting

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 704 · prototype

```
EdgeCounting::EdgeCounting(const int numVertices,const Eigen::Matrix<int,3,Eigen::Dynamic> & tris,const Eigen::Matrix<int,4,Eigen::Dynamic> & quads)
```

[Разбор связанной реализации](symbols-0488.md#sym-487159)

<a id="sym-487156"></a>

## EdgeCounting::ProcessEdges

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 711 · prototype

```
void EdgeCounting::ProcessEdges(const F & edgeCall) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487161)

Комментарий исходника

```
Calls @p edgeCall for each edge with signature void(int ID0, int vID1, int count).
Note that using a template parameter is more efficient than using std::function.
```

<a id="sym-487157"></a>

## EdgeCounting::NumEdges

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 713 · function

```
int EdgeCounting::NumEdges() const
```

AST · строки 713–713

```
713 Возвращает m_numEdges
```

<a id="sym-487158"></a>

## EdgeCounting::AddEdge

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 716 · prototype

```
void EdgeCounting::AddEdge(int vID0,int vID1)
```

[Разбор связанной реализации](symbols-0488.md#sym-487160)

<a id="sym-487159"></a>

## EdgeCounting::EdgeCounting

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 727 · function

```
EdgeCounting::EdgeCounting(const int numVertices,const Eigen::Matrix<int,3,Eigen::Dynamic> & tris,const Eigen::Matrix<int,4,Eigen::Dynamic> & quads)
```

AST · строки 727–764

```
728 Инициализирует — : m_numVertices(numVertices)
731 Объявляет — const int maxNumEdges = int(tris.cols()) * 3 + int(quads.cols()) * 4;
734 Записывает в m_numEdgesPerVertex значение std::max<int>(1, maxNumEdges / std::max<int>(numVertices, 1))
739 Записывает в m_lineSize значение (m_numEdgesPerVertex * 2 + 1)
740 Записывает в m_edgeCountingArray значение std::vector<int>(static_cast<int>(numVertices * 1.5) * m_lineSize, -1)
741 Записывает в m_nextFreeLine значение numVertices
742 Записывает в m_numEdges значение 0
744 Цикл — for (int i = 0; i < int(tris.cols()); ++i)
746   Объявляет — const int vID0 = tris.coeff(0, i);
747   Объявляет — const int vID1 = tris.coeff(1, i);
748   Объявляет — const int vID2 = tris.coeff(2, i);
749   Вызывает AddEdge(vID0, vID1)
750   Вызывает AddEdge(vID1, vID2)
751   Вызывает AddEdge(vID2, vID0)
753 Цикл — for (int i = 0; i < int(quads.cols()); ++i)
755   Объявляет — const int vID0 = quads.coeff(0, i);
756   Объявляет — const int vID1 = quads.coeff(1, i);
757   Объявляет — const int vID2 = quads.coeff(2, i);
758   Объявляет — const int vID3 = quads.coeff(3, i);
759   Вызывает AddEdge(vID0, vID1)
760   Вызывает AddEdge(vID1, vID2)
761   Вызывает AddEdge(vID2, vID3)
762   Вызывает AddEdge(vID3, vID0)
```

<a id="sym-487160"></a>

## EdgeCounting::AddEdge

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 766 · function

```
void EdgeCounting::AddEdge(int vID0,int vID1)
```

AST · строки 766–808

```
768 Если (vID0 > vID1)
768   Вызывает std::swap(vID0, vID1)
769 Объявляет — bool found = false;
770 Объявляет — int offset = vID0 * m_lineSize;
771 Цикл с условием — while (!found)
773   Цикл — for (int k = 0; k < m_numEdgesPerVertex; ++k)
775     Объявляет — const int savedvID = m_edgeCountingArray[offset + 2 * k + 0];
776     Если (savedvID < 0)
778       Записывает в m_edgeCountingArray[offset + 2 * k + 0] значение vID1
779       Записывает в m_edgeCountingArray[offset + 2 * k + 1] значение 1
780       Операция — m_numEdges++
781       Записывает в found значение true
782       Выходит из ближайшего цикла или switch — break;
784     Иначе
784       Если (savedvID == vID1)
786         Записывает в m_edgeCountingArray[offset + 2 * k + 1] значение 2
787         Записывает в found значение true
788         Выходит из ближайшего цикла или switch — break;
791   Если (!found)
793     Объявляет — int nextOffset = m_edgeCountingArray[offset + m_lineSize - 1];
794     Если (nextOffset < 0)
796       Записывает в nextOffset значение m_nextFreeLine * m_lineSize
797       Если (nextOffset == static_cast<int>(m_edgeCountingArray.size()))
800         Вызывает m_edgeCountingArray.resize(nextOffset + 100 * m_lineSize, -1)
802       Записывает в m_edgeCountingArray[offset + m_lineSize - 1] значение nextOffset
803       Операция — m_nextFreeLine++
805     Записывает в offset значение nextOffset
```

<a id="sym-487161"></a>

## EdgeCounting::ProcessEdges

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 811 · function

```
void EdgeCounting::ProcessEdges(const F & edgeCall) const
```

AST · строки 811–843

```
813 Цикл — for (int vID = 0; vID < m_numVertices; ++vID)
815   Объявляет — bool found = false;
816   Объявляет — int offset = vID * m_lineSize;
817   Цикл с условием — while (!found)
819     Цикл — for (int k = 0; k < m_numEdgesPerVertex; ++k)
821       Объявляет — const int savedvID = m_edgeCountingArray[offset + 2 * k + 0];
822       Если (savedvID < 0)
824         Записывает в found значение true
825         Выходит из ближайшего цикла или switch — break;
827       Иначе
829         Объявляет — const int count = m_edgeCountingArray[offset + 2 * k + 1];
830         Вызывает edgeCall(vID, savedvID, count)
833     Если (!found)
835       Записывает в offset значение m_edgeCountingArray[offset + m_lineSize - 1]
836       Если (offset < 0)
838         Записывает в found значение true
```

<a id="sym-487162"></a>

## Mesh::CalculateBorderVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 846 · function

```
std::vector<int> Mesh::CalculateBorderVertices() const
```

AST · строки 846–869

```
848 Объявляет — EdgeCounting edgeCounting(NumVertices(), m_tris, m_quads);
849 Объявляет — std::vector<bool> isBorder(NumVertices(), false);
851 Вызывает edgeCounting.ProcessEdges([&](int vID0, int vID1, int count){ if (count == 1) { isBorder[vID0] = true; isBorder[vID1] = true; } })
859 Объявляет — std::vector<int> borderIndices;
860 Цикл — for (size_t i = 0; i < isBorder.size(); ++i)
862   Если (isBorder[i])
864     Вызывает borderIndices.emplace_back(static_cast<int>(i))
868 Возвращает borderIndices
```

<a id="sym-487163"></a>

## Mesh::CalculateBorderVertices::__anon7726bfcf0302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 851 · function

```
Mesh::CalculateBorderVertices::__anon7726bfcf0302(int vID0, int vID1, int count)
```

Лямбда AST · строки 851–857

```
851 Захват лямбды — [&]
852 Если (count == 1)
854   Записывает в isBorder[vID0] значение true
855   Записывает в isBorder[vID1] значение true
```

<a id="sym-487164"></a>

## Mesh::GetEdges

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 872 · function

```
std::vector<std::pair<int,int>> Mesh::GetEdges(const std::vector<int> & vIDs) const
```

AST · строки 872–902

```
874 Если ((NumQuads() == 0) && (NumTriangles() == 0))
874   Возвращает {}
876 Объявляет — EdgeCounting edgeCounting(NumVertices(), m_tris, m_quads);
877 Объявляет — std::vector<std::pair<int, int>> edges;
878 Вызывает edges.reserve(edgeCounting.NumEdges())
880 Если (vIDs.size() > 0)
882   Объявляет — std::vector<bool> isUsed(NumVertices(), false);
883   Перебор — for (int vID : vIDs)
885     Записывает в isUsed[vID] значение true
887   Вызывает edgeCounting.ProcessEdges([&](int vID0, int vID1, int){ if (isUsed[vID0] && isUsed[vID1]) { edges.push_back({ vID0, vID1 }); } })
894 Иначе
896   Вызывает edgeCounting.ProcessEdges([&](int vID0, int vID1, int){ edges.push_back({ vID0, vID1 }); })
901 Возвращает edges
```

<a id="sym-487165"></a>

## Mesh::GetEdges::__anon7726bfcf0402

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 887 · function

```
Mesh::GetEdges::__anon7726bfcf0402(int vID0, int vID1, int)
```

Лямбда AST · строки 887–892

```
887 Захват лямбды — [&]
888 Если (isUsed[vID0] && isUsed[vID1])
890   Вызывает edges.push_back({ vID0, vID1 })
```

<a id="sym-487166"></a>

## Mesh::GetEdges::__anon7726bfcf0502

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 896 · function

```
Mesh::GetEdges::__anon7726bfcf0502(int vID0, int vID1, int)
```

Лямбда AST · строки 896–898

```
896 Захват лямбды — [&]
897 Вызывает edges.push_back({ vID0, vID1 })
```

<a id="sym-487167"></a>

## RemapFaces

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 905 · function

```
Eigen::Matrix<T,R,-1> RemapFaces(const Eigen::Matrix<T,R,-1> & faces,const std::vector<int> & oldToNewMap)
```

AST · строки 905–925

```
907 Объявляет — Eigen::Matrix<T, R, -1> newFaces = faces;
909 Объявляет — int currFace = 0;
910 Цикл — for (int id = 0; id < int(faces.cols()); ++id)
912   Объявляет — Eigen::Vector<int, R> ids = faces.col(id);
913   Цикл — for (int k = 0; k < R; ++k)
915     Записывает в ids[k] значение oldToNewMap[ids[k]]
917   Если (ids.minCoeff() >= 0)
919     Записывает в newFaces.col(currFace++) значение ids
922 Вызывает newFaces.conservativeResize(R, currFace)
924 Возвращает newFaces
```

<a id="sym-487168"></a>

## SelectColumns

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 928 · function

```
Eigen::Matrix<T,3,-1> SelectColumns(const Eigen::Matrix<T,3,-1> & matrixIn,const std::vector<int> & newToOldMap)
```

AST · строки 928–936

```
930 Объявляет — Eigen::Matrix<T, 3, -1> matrixOut(3, newToOldMap.size());
931 Цикл — for (int i = 0; i < int(newToOldMap.size()); ++i)
933   Записывает в matrixOut.col(i) значение matrixIn.col(newToOldMap[i])
935 Возвращает matrixOut
```

<a id="sym-487169"></a>

## Mesh::Resample

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 939 · function

```
void Mesh::Resample(const std::vector<int> & newToOldMap)
```

AST · строки 939–965

```
941 Объявляет — std::vector<int> oldToNewMap(NumVertices(), -1);
942 Цикл — for (int i = 0; i < int(newToOldMap.size()); ++i)
944   Записывает в oldToNewMap[newToOldMap[i]] значение i
949 Записывает в m_vertices значение SelectColumns(m_vertices, newToOldMap)
952 Если (m_normals.size() > 0)
955   Записывает в m_normals значение SelectColumns(m_normals, newToOldMap)
958 Записывает в m_tris значение RemapFaces(m_tris, oldToNewMap)
959 Записывает в m_quads значение RemapFaces(m_quads, oldToNewMap)
962 Вызывает m_texcoords.resize(2, 0)
963 Вызывает m_tex_tris.resize(3, 0)
964 Вызывает m_tex_quads.resize(4, 0)
```

<a id="sym-487170"></a>

## MaskPolygons

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 968 · function

```
std::vector<int> MaskPolygons(const Eigen::Matrix<int,R,-1> & polys,const Eigen::VectorX<T> & mask)
```

AST · строки 968–984

```
970 Объявляет — std::vector<int> validPolys;
971 Цикл — for (int i = 0; i < (int)polys.cols(); ++i)
973   Объявляет — bool valid = true;
974   Цикл — for (int k = 0; k < R; ++k)
976     Записывает в valid значение valid && (mask[polys(k, i)] > 0)
978   Если (valid)
980     Вызывает validPolys.push_back(i)
983 Возвращает validPolys
```

<a id="sym-487171"></a>

## Mesh::Mask

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 987 · function

```
void Mesh::Mask(const Eigen::VectorX<T> & mask)
```

AST · строки 987–1005

```
989 Если (NumVertices() != (int)mask.size())
991   Вызывает LOG_WARNING("mask does not match size of the mesh: {} vs {}", mask.size(), NumVertices())
993 Объявляет — const std::vector<int> validQuads = MaskPolygons<T, 4>(Quads(), mask);
994 Объявляет — const std::vector<int> validTris = MaskPolygons<T, 3>(Triangles(), mask);
995 Если (NumTexQuads() == NumQuads())
997   Записывает в m_tex_quads значение m_tex_quads(Eigen::all, validQuads).eval()
999 Если (NumTexTriangles() == NumTriangles())
1001   Записывает в m_tex_tris значение m_tex_tris(Eigen::all, validTris).eval()
1003 Записывает в m_quads значение m_quads(Eigen::all, validQuads).eval()
1004 Записывает в m_tris значение m_tris(Eigen::all, validTris).eval()
```

<a id="sym-487172"></a>

## Mesh::Mask

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshImpl.cpp, строка 1008 · function

```
void Mesh::Mask(const std::vector<int> & vIDs)
```

AST · строки 1008–1016

```
1010 Объявляет — Eigen::VectorX<T> mask = Eigen::VectorX<T>::Zero(NumVertices());
1011 Перебор — for (int vID : vIDs)
1013   Записывает в mask[vID] значение T(1)
1015 Вызывает Mask(mask)
```

<a id="sym-487173"></a>

## __anoneda4558e0111::UpdateEdgesMap

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 15 · function

```
void __anoneda4558e0111::UpdateEdgesMap(std::vector<std::vector<std::pair<int,float>>> & edgesMap,const Eigen::Matrix<float,3,-1> & vertices)
```

AST · строки 15–27

```
17 Если (edgesMap.size() != (size_t)vertices.cols())
19   Вызывает CARBON_CRITICAL("edge map and vertices are not matching")
22 Цикл — for (int vID0 = 0; vID0 < (int)edgesMap.size(); ++vID0)
23   Перебор — for (auto& [vID1, dist] : edgesMap[vID0])
24     Записывает в dist значение (vertices.col(vID0) - vertices.col(vID1)).norm()
```

<a id="sym-487174"></a>

## __anoneda4558e0111::CalculateEdgeMap

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 29 · function

```
std::vector<std::vector<std::pair<int,float>>> __anoneda4558e0111::CalculateEdgeMap(const Mesh<float> & topology,const Eigen::Matrix<float,3,-1> & vertices,bool allowDiagonalsInQuads)
```

AST · строки 29–83

```
31 Объявляет — std::vector<std::vector<std::pair<int, float>>> edgesMap;
34 Вызывает edgesMap.clear()
35 Вызывает edgesMap.resize(topology.NumVertices())
36 Объявляет — auto addEdge = [&](int vID0, int vID1) { if (vID0 > vID1) { edgesMap[vID0].push_back({vID1, 0.0f}); } else { edgesMap[vID1].push_back({vID0, 0.0f}); } };
47 Цикл — for (int i = 0; i < topology.NumQuads(); ++i)
48   Объявляет — const int vID0 = topology.Quads()(0, i);
49   Объявляет — const int vID1 = topology.Quads()(1, i);
50   Объявляет — const int vID2 = topology.Quads()(2, i);
51   Объявляет — const int vID3 = topology.Quads()(3, i);
52   Если (allowDiagonalsInQuads)
54     Вызывает edgesMap[vID0].push_back({vID2, 0.0f})
55     Вызывает edgesMap[vID1].push_back({vID3, 0.0f})
57   Вызывает addEdge(vID0, vID1)
58   Вызывает addEdge(vID1, vID2)
59   Вызывает addEdge(vID2, vID3)
60   Вызывает addEdge(vID3, vID0)
62 Цикл — for (int i = 0; i < topology.NumTriangles(); ++i)
63   Объявляет — const int vID0 = topology.Triangles()(0, i);
64   Объявляет — const int vID1 = topology.Triangles()(1, i);
65   Объявляет — const int vID2 = topology.Triangles()(2, i);
66   Вызывает addEdge(vID0, vID1)
67   Вызывает addEdge(vID1, vID2)
68   Вызывает addEdge(vID2, vID0)
71 Цикл — for (int vID0 = 0; vID0 < (int)edgesMap.size(); ++vID0)
73   Перебор — for (const auto& [vID1, _] : edgesMap[vID0])
76     Вызывает edgesMap[vID1].push_back({vID0, 0.0f})
80 Вызывает UpdateEdgesMap(edgesMap, vertices)
82 Возвращает edgesMap
```

<a id="sym-487175"></a>

## __anoneda4558e0111::CalculateEdgeMap::__anoneda4558e0202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 36 · function

```
__anoneda4558e0111::CalculateEdgeMap::__anoneda4558e0202(int vID0, int vID1)
```

Лямбда AST · строки 36–45

```
36 Захват лямбды — [&]
37 Если (vID0 > vID1)
39   Вызывает edgesMap[vID0].push_back({vID1, 0.0f})
41 Иначе
43   Вызывает edgesMap[vID1].push_back({vID0, 0.0f})
```

<a id="sym-487176"></a>

## __anoneda4558e0111::CalculateShortestPath

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 85 · function

```
std::vector<FaceCoord> __anoneda4558e0111::CalculateShortestPath(const Eigen::Matrix<float,3,-1> & vertices,const FaceCoord & startCoord,const FaceCoord & endCoord,const std::vector<std::vector<std::pair<int,float>>> & edgesMap)
```

AST · строки 85–145

```
87 Вызывает CARBON_ASSERT(startCoord.IsValid(), "start coord needs to be valid")
88 Вызывает CARBON_ASSERT(endCoord.IsValid(), "end coord needs to be valid")
90 Объявляет — const int numVertices = (int)vertices.cols();
91 Объявляет — std::vector<float> distances(numVertices, 1e9f);
92 Объявляет — std::vector<int> prev(numVertices, -1);
94 Объявляет — std::priority_queue<std::pair<float, int>, std::vector<std::pair<float, int>>, std::greater<std::pair<float, int>>> queue;
96 Цикл — for (size_t i = 0; i < startCoord.indices.size(); ++i)
97   Объявляет — const int vID = startCoord.indices[i];
98   Записывает в prev[vID] значение vID
99   Записывает в distances[vID] значение (startCoord.Evaluate(vertices) - vertices.col(vID)).norm()
100   Вызывает queue.push({distances[vID], vID})
103 Объявляет — int end = endCoord.IsVertex() ? endCoord.indices[0] : endCoord.ClosestVertex(vertices);
105 Цикл с условием — while (queue.size() > 0)
106   Объявляет — auto [currDist, id] = queue.top();
107   Вызывает queue.pop()
108   Если (id == end)
110     Выходит из ближайшего цикла или switch — break;
113   Перебор — for (const auto& [oid, dist] : edgesMap[id])
114     Если (currDist + dist < distances[oid])
115       Записывает в distances[oid] значение currDist + dist
116       Записывает в prev[oid] значение id
117       Вызывает queue.push({distances[oid], oid})
122 Объявляет — std::vector<FaceCoord> path = {endCoord};
123 Если (!endCoord.IsVertex())
125   Вызывает path.push_back(FaceCoord(end))
127 Объявляет — int currId = path.back().indices[0];
129 Цикл с условием — while (true)
131   Объявляет — int prevId = prev[currId];
132   Если (prevId == currId)
132     Выходит из ближайшего цикла или switch — break;
133   Записывает в currId значение prevId
134   Вызывает path.push_back(FaceCoord(currId))
137 Если (!startCoord.IsVertex())
139   Вызывает path.push_back(startCoord)
142 Вызывает std::reverse(path.begin(), path.end())
144 Возвращает path
```

<a id="sym-487177"></a>

## MeshTools::MeshTools

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 148 · prototype

```
MeshTools::MeshTools()
```

Явное объявление · строки 148–148

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487178"></a>

## MeshTools::~MeshTools

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 149 · prototype

```
MeshTools::~MeshTools()
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487179"></a>

## MeshTools::Prepare

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 151 · function

```
void MeshTools::Prepare(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh)
```

AST · строки 151–190

```
153 Если (m_topology != topology)
155   Записывает в m_topology значение topology
156   Вызывает m_triTopology.reset()
157   Вызывает m_halfEdgeTopology.reset()
158   Если (m_topology)
160     Если (m_topology->NumQuads() > 0)
162       Объявляет — auto triTopology = std::make_shared<Mesh<float>>(*m_topology);
163       Записывает в m_triToQuadMapping значение triTopology->Triangulate()
164       Записывает в m_triTopology значение triTopology
166     Иначе
168       Записывает в m_triTopology значение m_topology
169       Вызывает m_triToQuadMapping.resize(m_triTopology->NumTriangles())
170       Цикл — for (int i = 0; i < (int)m_triToQuadMapping.size(); ++i)
172         Записывает в m_triToQuadMapping[i] значение {i, false}
177   Вызывает m_aabbTree.reset()
178   Вызывает m_kdTree.reset()
179   Вызывает m_edgesMapNoDiagonals.clear()
180   Вызывает m_edgesMapIncludingDiagonals.clear()
182 Если (m_mesh != mesh)
184   Записывает в m_mesh значение mesh
185   Вызывает m_aabbTree.reset()
186   Вызывает m_kdTree.reset()
187   Записывает в m_requiresEdgesMapNoDiagonalsUpdate значение true
188   Записывает в m_requiresEdgesMapIncludingDiagonalsUpdate значение true
```

<a id="sym-487180"></a>

## MeshTools::PrepareHalfEdgeTopology

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 192 · function

```
void MeshTools::PrepareHalfEdgeTopology()
```

AST · строки 192–198

```
194 Если (m_topology && !m_halfEdgeTopology)
196   Записывает в m_halfEdgeTopology значение std::make_shared<HalfEdgeMesh<float>>(*m_topology)
```

<a id="sym-487181"></a>

## MeshTools::PrepareKdTree

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 200 · function

```
void MeshTools::PrepareKdTree()
```

AST · строки 200–213

```
202 Если (m_mesh)
204   Если (!m_kdTree)
206     Записывает в m_kdTree значение std::make_shared<KdTree<float>>(m_mesh->Vertices().transpose())
209 Иначе
211   Вызывает m_kdTree.reset()
```

<a id="sym-487182"></a>

## MeshTools::PrepareAabbTree

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 215 · function

```
void MeshTools::PrepareAabbTree()
```

AST · строки 215–228

```
217 Если (m_mesh)
219   Если (!m_aabbTree)
221     Записывает в m_aabbTree значение std::make_shared<AABBTree<float>>(m_mesh->Vertices().transpose(), m_triTopology->Triangles().transpose())
224 Иначе
226   Вызывает m_aabbTree.reset()
```

<a id="sym-487183"></a>

## MeshTools::PrepareEdgesMap

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 230 · function

```
void MeshTools::PrepareEdgesMap(bool withDiagonals)
```

AST · строки 230–257

```
232 Если (withDiagonals)
234   Если (m_edgesMapIncludingDiagonals.empty())
236     Записывает в m_edgesMapIncludingDiagonals значение CalculateEdgeMap(*m_topology, m_mesh->Vertices(), /*allowDiagonalsInQuads=*/true)
238   Иначе
240     Вызывает UpdateEdgesMap(m_edgesMapIncludingDiagonals, m_mesh->Vertices())
243   Записывает в m_requiresEdgesMapIncludingDiagonalsUpdate значение false
245 Иначе
247   Если (m_edgesMapNoDiagonals.empty())
249     Записывает в m_edgesMapNoDiagonals значение CalculateEdgeMap(*m_topology, m_mesh->Vertices(), /*allowDiagonalsInQuads=*/false)
251   Иначе
253     Вызывает UpdateEdgesMap(m_edgesMapNoDiagonals, m_mesh->Vertices())
255   Записывает в m_requiresEdgesMapNoDiagonalsUpdate значение false
```

<a id="sym-487184"></a>

## MeshTools::Select

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 260 · function

```
std::pair<int,FaceCoord> MeshTools::Select(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const Eigen::Vector3f & query,FaceCoord::Type type,float threshold)
```

AST · строки 260–372

```
267 Объявляет — std::pair<int, FaceCoord> selection = { -1, FaceCoord() };
269 Вызывает Prepare(topology, mesh)
270 Вызывает PrepareAabbTree()
271 Если (m_aabbTree)
273   Объявляет — const auto [tID, bc, dist] = m_aabbTree->getClosestPoint(query.transpose(), 1.0f);
274   Если (tID >= 0 && std::sqrt(dist) < threshold)
276     Если (type == FaceCoord::Type::Vertex)
278       Объявляет — int idx;
279       Вызывает bc.maxCoeff(&idx)
280       Объявляет — const int vID = m_triTopology->Triangles().col(tID)[idx];
281       Записывает в selection значение { vID, FaceCoord(vID) }
283     Иначе
286       Объявляет — const std::pair<int, bool> mapping = m_triToQuadMapping[tID];
287       Если (mapping.second)
290         Объявляет — const int quadID = mapping.first;
291         Объявляет — const Eigen::Vector4i faceIndices = m_topology->Quads().col(quadID);
293         Объявляет — Eigen::Matrix<float, 3, 4> faceVertices;
294         Цикл — for (int c = 0; c < 4; ++c)
296           Записывает в faceVertices.col(c) значение mesh->Vertices().col(faceIndices[c])
299         Если (type == FaceCoord::Type::Edge)
302           Объявляет — float bestDist = std::numeric_limits<float>::max();
303           Цикл — for (int eID = 0; eID < 4; ++eID)
305             Объявляет — Eigen::Vector2i edge(faceIndices[eID], faceIndices[(eID + 1) % faceIndices.size()]);
306             Объявляет — auto [t, edgeDist] = PointToSegment<float>(query, mesh->Vertices().col(edge[0]), mesh->Vertices().col(edge[1]));
307             Если (edgeDist < bestDist)
309               Записывает в bestDist значение edgeDist
310               Вызывает selection.second.indices.resize(2)
311               Записывает в Eigen::Map<Eigen::Vector2i>(selection.second.indices.data()) значение edge
312               Записывает в selection.second.weights значение { 1.0f - t, t }
315           Возвращает selection
317         Иначе
319           Вызывает CARBON_ASSERT(type == FaceCoord::Type::Face, "logical error")
321           Вызывает selection.second.indices.resize(4)
322           Записывает в Eigen::Map<Eigen::Vector4i>(selection.second.indices.data()) значение faceIndices
323           Вызывает selection.second.weights.resize(4)
324           Записывает в Eigen::Map<Eigen::Vector4f>(selection.second.weights.data()) значение MeanValueCoordinates<float, 4>(query, faceVertices)
325           Записывает в selection.first значение quadID
326           Возвращает selection
330       Иначе
333         Объявляет — const int triID = mapping.first;
334         Объявляет — const Eigen::Vector3f triWeights = bc.transpose();
335         Объявляет — const Eigen::Vector3i faceIndices = m_topology->Triangles().col(triID);
337         Если (type == FaceCoord::Type::Edge)
340           Объявляет — float bestDist = std::numeric_limits<float>::max();
341           Цикл — for (int eID = 0; eID < 3; ++eID)
343             Объявляет — Eigen::Vector2i edge(faceIndices[eID], faceIndices[(eID + 1) % faceIndices.size()]);
344             Объявляет — auto [t, edgeDist] = PointToSegment<float>(query, mesh->Vertices().col(edge[0]), mesh->Vertices().col(edge[1]));
345             Если (edgeDist < bestDist)
347               Записывает в bestDist значение edgeDist
348               Вызывает selection.second.indices.resize(2)
349               Записывает в Eigen::Map<Eigen::Vector2i>(selection.second.indices.data()) значение edge
350               Записывает в selection.second.weights значение { 1.0f - t, t }
354         Иначе
356           Вызывает CARBON_ASSERT(type == FaceCoord::Type::Face, "logical error")
358           Вызывает selection.second.indices.resize(3)
359           Записывает в Eigen::Map<Eigen::Vector3i>(selection.second.indices.data()) значение faceIndices
360           Вызывает selection.second.weights.resize(3)
361           Записывает в Eigen::Map<Eigen::Vector3f>(selection.second.weights.data()) значение triWeights
362           Записывает в selection.first значение triID
363           Возвращает selection
371 Возвращает selection
```

<a id="sym-487185"></a>

## MeshTools::ShortestPath

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 374 · function

```
std::vector<FaceCoord> MeshTools::ShortestPath(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,FaceCoord startCoord,FaceCoord endCoord)
```

AST · строки 374–379

```
376 Вызывает Prepare(topology, mesh)
377 Вызывает PrepareEdgesMap(false)
378 Возвращает CalculateShortestPath(mesh->Vertices(), startCoord, endCoord, m_edgesMapNoDiagonals)
```

<a id="sym-487186"></a>

## MeshTools::EuclideanDistance

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 381 · function

```
std::vector<std::pair<float,int>> MeshTools::EuclideanDistance(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const Eigen::Vector3f & query,float radius)
```

AST · строки 381–393

```
383 Вызывает Prepare(topology, mesh)
384 Вызывает PrepareKdTree()
385 Объявляет — const std::pair<std::vector<int64_t>, std::vector<float>> pointsInRadius = m_kdTree->getPointsInRadius(query.transpose(), radius);
386 Объявляет — std::vector<std::pair<float, int>> out;
387 Вызывает out.reserve(pointsInRadius.first.size())
388 Цикл — for (size_t i = 0; i < pointsInRadius.first.size(); ++i)
390   Вызывает out.push_back({std::sqrt(pointsInRadius.second[i]), (int)pointsInRadius.first[i]})
392 Возвращает out
```

<a id="sym-487187"></a>

## MeshTools::GeodesicDistance

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 395 · function

```
std::vector<std::pair<float,int>> MeshTools::GeodesicDistance(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const FaceCoord & rootCoord,float radius)
```

AST · строки 395–446

```
397 Если (!topology || !mesh)
397   Возвращает {}
398 Вызывает Prepare(topology, mesh)
399 Вызывает PrepareHalfEdgeTopology()
400 Вызывает PrepareEdgesMap(true)
402 Объявляет — const int numVertices = mesh->NumVertices();
403 Объявляет — std::vector<float> distances(numVertices, -1.0f);
408 Операция — typedef std::tuple<float, int> QueueElement;
409 Объявляет — std::priority_queue<QueueElement, std::vector<QueueElement>, std::greater<QueueElement>> queue;
412 Цикл — for (size_t i = 0; i < rootCoord.indices.size(); ++i)
414   Объявляет — const Eigen::Vector3f& coordPt = rootCoord.Evaluate(mesh->Vertices());
417   Если (rootCoord.weights[i] > 0)
419     Объявляет — const int vID = rootCoord.indices[i];
420     Записывает в distances[vID] значение (coordPt - mesh->Vertices().col(vID)).norm()
421     Вызывает queue.push({distances[vID], vID})
425 Цикл с условием — while (queue.size() > 0)
426   Объявляет — auto [currDist, vID] = queue.top();
427   Вызывает queue.pop()
428   Перебор — for (const auto& [oid, dist] : m_edgesMapIncludingDiagonals[vID])
429     Объявляет — float newDist = currDist + dist;
430     Если (newDist < radius && (distances[oid] < 0 || newDist < distances[oid]))
431       Записывает в distances[oid] значение currDist + dist
432       Вызывает queue.push({distances[oid], oid})
437 Объявляет — std::vector<std::pair<float, int>> result;
438 Цикл — for (int vID = 0; vID < (int)distances.size(); ++vID)
440   Если (distances[vID] >= 0 && distances[vID] < radius)
442     Вызывает result.push_back({distances[vID], vID})
445 Возвращает result
```

<a id="sym-487188"></a>

## MeshTools::ClosestFaceCoord

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 448 · function

```
FaceCoord MeshTools::ClosestFaceCoord(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const Eigen::Vector3f & query,const FaceCoord & initCoord,std::vector<FaceCoord> * path)
```

AST · строки 448–630

```
450 Вызывает Prepare(topology, mesh)
451 Вызывает PrepareHalfEdgeTopology()
454 Объявляет — int k = 0;
455 Вызывает Eigen::Map<const Eigen::VectorXf>(initCoord.weights.data(), (int)initCoord.weights.size()).maxCoeff(&k)
456 Объявляет — const int startVertexIndex = initCoord.indices[k];
458 Объявляет — const auto& heMesh = *m_halfEdgeTopology;
459 Объявляет — const Eigen::Matrix<float, 3, -1>& vertices = mesh->Vertices();
461 Объявляет — FaceCoord currCoord(startVertexIndex);
462 Объявляет — int currHalfEdge = heMesh.vertexEdge[startVertexIndex];
463 Объявляет — bool converged = false;
464 Объявляет — float bestDist = (currCoord.Evaluate(vertices) - query).norm();
466 Если (path)
466   Вызывает path->clear()
468 Цикл с условием — while (!converged)
470   Если (path)
470     Вызывает path->push_back(currCoord)
472   Записывает в converged значение true
473   Объявляет — FaceCoord nextCoord = currCoord;
474   Объявляет — int nextHalfEdge = currHalfEdge;
475   Если (currCoord.IsVertex())
477     Если (heMesh.halfEdges[currHalfEdge].v0 != currCoord.indices[0])
479       Вызывает CARBON_CRITICAL("half edge does not match vertex")
482     Объявляет — bool isBorderVertex = false;
483     Объявляет — int stepHalfEdge = currHalfEdge;
484     Тело цикла — do
486       Объявляет — const int vID0 = heMesh.halfEdges[stepHalfEdge].v0;
487       Если (vID0 != heMesh.halfEdges[currHalfEdge].v0)
489         Вызывает CARBON_CRITICAL("iteration over edge vertex edges failed")
491       Объявляет — const int vID1 = heMesh.halfEdges[stepHalfEdge].v1;
492       Объявляет — auto [t, dist] = PointToSegment<float>(query, vertices.col(vID0), vertices.col(vID1));
493       Если (dist < bestDist)
495         Если (t <= 0)
497           Вызывает CARBON_CRITICAL("this should not happen - vertex is already closest: {} {}", bestDist, dist)
500         Записывает в bestDist значение dist
501         Если (t <= 0)
503           Вызывает CARBON_CRITICAL("this should not happen - vertex is already closest")
505         Иначе
505           Если (t >= 1)
508             Записывает в nextCoord.indices значение { vID1 }
509             Записывает в nextCoord.weights значение { 1.0f }
510             Записывает в converged значение false
511             Записывает в nextHalfEdge значение heMesh.halfEdges[stepHalfEdge].next
513           Иначе
515             Записывает в nextCoord.indices значение { vID0, vID1 }
516             Записывает в nextCoord.weights значение { 1.0f - t, t }
517             Записывает в converged значение false
518             Записывает в nextHalfEdge значение stepHalfEdge
522       Записывает в stepHalfEdge значение heMesh.halfEdges[stepHalfEdge].dual
523       Если (stepHalfEdge < 0)
526         Если (isBorderVertex)
529           Записывает в stepHalfEdge значение currHalfEdge
531         Иначе
533           Записывает в isBorderVertex значение true
534           Записывает в stepHalfEdge значение currHalfEdge
536           Цикл с условием — while (heMesh.halfEdges[heMesh.halfEdges[stepHalfEdge].prev].dual >= 0)
538             Записывает в stepHalfEdge значение heMesh.halfEdges[heMesh.halfEdges[stepHalfEdge].prev].dual
542       Иначе
544         Записывает в stepHalfEdge значение heMesh.halfEdges[stepHalfEdge].next
484     Условие продолжения — (stepHalfEdge != currHalfEdge)
550   Иначе
550     Если (currCoord.IsEdge())
553       Объявляет — std::vector<int> faceHalfEdges = { currHalfEdge };
554       Если (heMesh.halfEdges[currHalfEdge].dual >= 0)
556         Вызывает faceHalfEdges.push_back(heMesh.halfEdges[currHalfEdge].dual)
558       Перебор — for (int faceHalfEdge : faceHalfEdges)
561         Объявляет — std::vector<int> indices;
562         Объявляет — int stepHalfEdge = faceHalfEdge;
563         Тело цикла — do
565           Вызывает indices.push_back(heMesh.halfEdges[stepHalfEdge].v0)
566           Записывает в stepHalfEdge значение heMesh.halfEdges[stepHalfEdge].next
563         Условие продолжения — (stepHalfEdge != faceHalfEdge)
570         Объявляет — FaceCoord faceCoord;
571         Записывает в faceCoord.indices значение indices
572         Записывает в faceCoord.weights значение MeanValueCoordinates(query, indices, vertices)
573         Объявляет — float dist = (faceCoord.Evaluate(vertices) - query).norm();
574         Если (dist < bestDist)
576           Записывает в bestDist значение dist
577           Записывает в nextCoord значение faceCoord
578           Записывает в converged значение false
579           Записывает в nextHalfEdge значение faceHalfEdge
584     Иначе
584       Если (currCoord.indices.size() > 2)
587         Объявляет — int stepHalfEdge = currHalfEdge;
588         Тело цикла — do
590           Объявляет — const int vID0 = heMesh.halfEdges[stepHalfEdge].v0;
591           Объявляет — const int vID1 = heMesh.halfEdges[stepHalfEdge].v1;
592           Объявляет — auto [t, dist] = PointToSegment<float>(query, vertices.col(vID0), vertices.col(vID1));
593           Если (dist < bestDist)
595             Записывает в bestDist значение dist
596             Если (t <= 0)
599               Записывает в nextCoord.indices значение { vID0 }
600               Записывает в nextCoord.weights значение { 1.0f }
601               Записывает в converged значение false
602               Записывает в nextHalfEdge значение stepHalfEdge
604             Иначе
604               Если (t >= 1)
607                 Записывает в nextCoord.indices значение { vID1 }
608                 Записывает в nextCoord.weights значение { 1.0f }
609                 Записывает в converged значение false
610                 Записывает в nextHalfEdge значение heMesh.halfEdges[stepHalfEdge].next
612               Иначе
614                 Записывает в nextCoord.indices значение { vID0, vID1 }
615                 Записывает в nextCoord.weights значение { 1.0f - t, t }
616                 Записывает в converged значение false
617                 Записывает в nextHalfEdge значение stepHalfEdge
620           Записывает в stepHalfEdge значение heMesh.halfEdges[stepHalfEdge].next
588         Условие продолжения — (stepHalfEdge != currHalfEdge)
625   Записывает в currCoord значение nextCoord
626   Записывает в currHalfEdge значение nextHalfEdge
629 Возвращает currCoord
```

<a id="sym-487189"></a>

## MeshTools::CalculateLineLength

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 633 · function

```
std::vector<float> MeshTools::CalculateLineLength(const std::shared_ptr<const Mesh<float>> & mesh,const std::vector<FaceCoord> & coords) const
```

AST · строки 633–647

```
635 Объявляет — std::vector<float> out;
636 Если (coords.empty() || !mesh)
636   Возвращает {}
637 Вызывает out.push_back(0)
638 Объявляет — Eigen::Vector3f curr;
639 Объявляет — Eigen::Vector3f prev = coords.front().Evaluate(mesh->Vertices());
640 Цикл — for (size_t j = 1; j < coords.size(); ++j)
642   Записывает в curr значение coords[j].Evaluate(mesh->Vertices())
643   Вызывает out.push_back((curr - prev).norm() + out.back())
644   Вызывает std::swap(prev, curr)
646 Возвращает out
```

<a id="sym-487190"></a>

## MeshTools::CalculateClosestCorrespondences

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 650 · function

```
std::vector<ContourCorrespondence> MeshTools::CalculateClosestCorrespondences(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const std::vector<FaceCoord> & coords,float maxRadius)
```

AST · строки 650–793

```
652 Если (coords.empty())
652   Возвращает {}
653 Если (!topology || !mesh)
653   Возвращает {}
655 Вызывает Prepare(topology, mesh)
656 Вызывает PrepareHalfEdgeTopology()
657 Вызывает PrepareEdgesMap(true)
659 Объявляет — const int numVertices = mesh->NumVertices();
660 Объявляет — std::vector<ContourCorrespondence> allCorrespondences(numVertices);
662 Цикл — for (int segment = 0; segment < (int)coords.size(); ++segment)
664   Объявляет — const auto& coord = coords[segment];
667   Цикл — for (size_t i = 0; i < coord.indices.size(); ++i)
669     Объявляет — const Eigen::Vector3f& coordPt = coord.Evaluate(mesh->Vertices());
672     Если (coord.weights[i] > 0)
674       Объявляет — const int vID = coord.indices[i];
675       Объявляет — const float distance = (coordPt - mesh->Vertices().col(vID)).norm();
676       Если (!allCorrespondences[vID].IsValid() || distance < allCorrespondences[vID].geodesicDistance)
678         Записывает в allCorrespondences[vID].euclideanDistance значение distance
679         Записывает в allCorrespondences[vID].geodesicDistance значение distance
680         Если (coords.size() > 1 && segment == (int)coords.size() - 1)
682           Записывает в allCorrespondences[vID].segment значение segment - 1
683           Записывает в allCorrespondences[vID].t значение 1.0f
685         Иначе
687           Записывает в allCorrespondences[vID].segment значение segment
688           Записывает в allCorrespondences[vID].t значение 0.0f
696 Цикл — for (int segment = 0; segment < (int)coords.size() - 1; ++segment)
698   Объявляет — std::vector<FaceCoord> shortestPath = CalculateShortestPath(mesh->Vertices(), coords[segment], coords[segment + 1], m_edgesMapIncludingDiagonals);
699   Объявляет — const Eigen::Vector3f pt1 = coords[segment].Evaluate(mesh->Vertices());
700   Объявляет — const Eigen::Vector3f pt2 = coords[segment + 1].Evaluate(mesh->Vertices());
702   Цикл — for (int j = 0; j < (int)shortestPath.size(); ++j)
705     Объявляет — auto getNextHalfEdge = [](const HalfEdgeMesh<float>& heMesh, int halfEdge) { if (heMesh.halfEdges[halfEdge].dual) { return heMesh.halfEdges[heMesh.halfEdges[halfEdge].dual].next; } else { // border vertex, so go backwards to find half edge that belongs to a border face while (heMesh.halfEdges[heMesh.halfEdges[halfEdge].prev].dual >= 0) { halfEdge = heMesh.halfEdges[heMesh.halfEdges[halfEdge].prev].dual; } return heMesh.halfEdges[halfEdge].prev; } };
721     Объявляет — std::vector<int> faces;
722     Объявляет — int halfEdge = m_halfEdgeTopology->vertexEdge[shortestPath[j].indices.front()];
723     Объявляет — int nextHalfEdge = halfEdge;
724     Тело цикла — do
725       Объявляет — int stepHalfEdge = nextHalfEdge;
726       Тело цикла — do
727         Объявляет — const int vID = m_halfEdgeTopology->halfEdges[stepHalfEdge].v0;
728         Объявляет — const Eigen::Vector3f query = mesh->Vertices().col(vID);
729         Объявляет — const auto [t, dist] = PointToSegment(query, pt1, pt2);
730         Если (allCorrespondences[vID].segment < 0 || dist < allCorrespondences[vID].euclideanDistance)
732           Записывает в allCorrespondences[vID].euclideanDistance значение dist
733           Записывает в allCorrespondences[vID].geodesicDistance значение dist
734           Записывает в allCorrespondences[vID].segment значение segment
735           Записывает в allCorrespondences[vID].t значение t
737         Записывает в stepHalfEdge значение m_halfEdgeTopology->halfEdges[stepHalfEdge].next
726       Условие продолжения — (stepHalfEdge != nextHalfEdge)
739       Записывает в nextHalfEdge значение getNextHalfEdge(*m_halfEdgeTopology, nextHalfEdge)
724     Условие продолжения — (nextHalfEdge != halfEdge)
748 Операция — typedef std::tuple<float, int, int> QueueElement;
749 Объявляет — std::priority_queue<QueueElement, std::vector<QueueElement>, std::greater<QueueElement>> queue;
751 Цикл — for (int vID = 0; vID < numVertices; ++vID)
753   Если (allCorrespondences[vID].IsValid())
755     Вызывает queue.push({allCorrespondences[vID].geodesicDistance, vID, vID})
759 Цикл с условием — while (queue.size() > 0)
760   Объявляет — auto [currDist, vID, origin] = queue.top();
761   Вызывает queue.pop()
762   Перебор — for (const auto& [oid, dist] : m_edgesMapIncludingDiagonals[vID])
763     Объявляет — float newDist = currDist + dist;
764     Если (newDist < maxRadius && (!allCorrespondences[oid].IsValid() || newDist < allCorrespondences[oid].geodesicDistance))
765       Записывает в allCorrespondences[oid].geodesicDistance значение currDist + dist
766       Записывает в allCorrespondences[oid].segment значение allCorrespondences[origin].segment
767       Записывает в allCorrespondences[oid].t значение allCorrespondences[origin].t
768       Вызывает queue.push({allCorrespondences[oid].geodesicDistance, oid, origin})
774 Цикл — for (int vID = 0; vID < numVertices; ++vID)
776   Объявляет — auto& correspondence = allCorrespondences[vID];
777   Если (correspondence.IsValid())
779     Если (correspondence.t > 0)
781       Объявляет — const Eigen::Vector3f pt1 = coords[correspondence.segment].Evaluate(mesh->Vertices());
782       Объявляет — const Eigen::Vector3f pt2 = coords[correspondence.segment + 1].Evaluate(mesh->Vertices());
783       Записывает в correspondence.euclideanDistance значение (((1.0f - correspondence.t) * pt1 + correspondence.t * pt2) - mesh->Vertices().col(vID)).norm()
785     Иначе
787       Записывает в correspondence.euclideanDistance значение (coords[correspondence.segment].Evaluate(mesh->Vertices()) - mesh->Vertices().col(vID)).norm()
792 Возвращает allCorrespondences
```

<a id="sym-487191"></a>

## MeshTools::CalculateClosestCorrespondences::__anoneda4558e0302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 705 · function

```
MeshTools::CalculateClosestCorrespondences::__anoneda4558e0302(const HalfEdgeMesh<float>& heMesh, int halfEdge)
```

Лямбда AST · строки 705–719

```
705 Захват лямбды — []
706 Если (heMesh.halfEdges[halfEdge].dual)
708   Возвращает heMesh.halfEdges[heMesh.halfEdges[halfEdge].dual].next
710 Иначе
713   Цикл с условием — while (heMesh.halfEdges[heMesh.halfEdges[halfEdge].prev].dual >= 0)
715     Записывает в halfEdge значение heMesh.halfEdges[heMesh.halfEdges[halfEdge].prev].dual
717   Возвращает heMesh.halfEdges[halfEdge].prev
```

<a id="sym-487192"></a>

## MeshTools::RefineContour

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 796 · function

```
Contour MeshTools::RefineContour(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const Contour & contour,const ContourRefinementOptions & options)
```

AST · строки 796–883

```
802 Если (contour.size() < 2)
802   Возвращает contour
804 Объявляет — std::vector<Eigen::Vector3f> fixedPoints;
805 Объявляет — std::vector<int> fixedPointIndices;
806 Цикл — for (int i = 0; i < (int)contour.size(); ++i)
808   Если (contour[i].fixed || (i == 0) || (i == (int)contour.size() - 1))
810     Вызывает fixedPoints.push_back(contour[i].Evaluate(mesh->Vertices()))
811     Вызывает fixedPointIndices.push_back(i)
814 Объявляет — const bool isClosed = contour.front().IsSamePosition(contour.back()) && fixedPointIndices.size() > 3;
816 Объявляет — const Eigen::Map<const Eigen::Matrix<float, 3, -1>> fixedPointsEigen((const float*)fixedPoints.data(), 3, (int)fixedPoints.size() - (isClosed ? 1 : 0));
817 Объявляет — CatmullRom<float, 3> spline(fixedPointsEigen, options.segments, isClosed);
818 Объявляет — std::vector<float> splineLengths;
819 Вызывает splineLengths.push_back(0)
820 Цикл — for (int i = 1; i < spline.SampledPoints().NumControlPoints(); ++i)
822   Вызывает splineLengths.push_back(splineLengths.back() + (spline.SampledPoints().ControlPoints().col(i) - spline.SampledPoints().ControlPoints().col(i-1)).norm())
825 Объявляет — std::vector<FaceCoord> newContour;
826 Цикл — for (int a = 0; a < (int)fixedPointIndices.size() - 1; ++a)
828   Объявляет — const int idx1 = fixedPointIndices[a];
829   Объявляет — const int idx2 = fixedPointIndices[a + 1];
831   Вызывает newContour.push_back(contour[idx1])
832   Объявляет — auto path = ShortestPath(m_topology, mesh, contour[idx1], contour[idx2]);
834   Если (path.size() > 1 && !options.edgesOnly)
836     Объявляет — const std::vector<float> lineLengths = CalculateLineLength(mesh, path);
837     Объявляет — const Eigen::Vector3f startPosition = path.front().Evaluate(mesh->Vertices());
838     Объявляет — const Eigen::Vector3f endPosition = path.back().Evaluate(mesh->Vertices());
839     Цикл — for (int j = 1; j < (int)path.size() - 1; ++j)
842       Объявляет — const float t = lineLengths[j] / lineLengths.back();
843       Объявляет — Eigen::Vector3f pos = (1.0f - t) * startPosition + t * endPosition;
846       Если (options.useSpline)
848         Объявляет — const int segmentStartIdx = a * options.segments;
849         Объявляет — const float splineSegmentStart = splineLengths[segmentStartIdx];
850         Объявляет — const float splineSegmentEnd = splineLengths[segmentStartIdx + options.segments];
851         Цикл — for (int k = 0; k < options.segments; ++k)
853           Объявляет — float ratio1 = (splineLengths[segmentStartIdx + k] - splineSegmentStart) / (splineSegmentEnd - splineSegmentStart);
854           Объявляет — float ratio2 = (splineLengths[segmentStartIdx + k + 1] - splineSegmentStart) / (splineSegmentEnd - splineSegmentStart);
855           Если (t >= ratio1 && t <= ratio2)
857             Записывает в pos значение spline.SampledPoints().EvaluatePoint(segmentStartIdx + k, (t - ratio1)/(ratio2 - ratio1))
862       Записывает в path[j] значение ClosestFaceCoord(topology, mesh, pos, path[j])
863       Вызывает newContour.push_back(path[j])
864       Записывает в newContour.back().fixed значение false
867   Иначе
870     Цикл — for (size_t j = 1; j < path.size() - 1; ++j)
872       Вызывает newContour.push_back(path[j])
873       Записывает в newContour.back().fixed значение false
876   Если (a == (int)fixedPointIndices.size() - 2)
878     Вызывает newContour.push_back(contour[idx2])
882 Возвращает newContour
```

<a id="sym-487193"></a>

## MeshTools::TopologicalSymmetry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/MeshTools.cpp, строка 885 · function

```
std::vector<int> MeshTools::TopologicalSymmetry(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const FaceCoord & coord)
```

AST · строки 885–930

```
887 Вызывает Prepare(topology, mesh)
888 Вызывает PrepareHalfEdgeTopology()
889 Если (m_halfEdgeTopology && coord.IsValid() && coord.IsEdge())
891   Объявляет — const int startEdge = m_halfEdgeTopology->vertexEdge[coord.indices[0]];
892   Объявляет — int nextEdge = startEdge;
893   Если (m_halfEdgeTopology->halfEdges[nextEdge].v1 == coord.indices[1])
895     Возвращает m_halfEdgeTopology->GetTopologicalSymmetry(nextEdge)
897   Тело цикла — do
898     Объявляет — int dual = m_halfEdgeTopology->halfEdges[nextEdge].dual;
899     Если (dual >= 0)
901       Записывает в nextEdge значение m_halfEdgeTopology->halfEdges[dual].next
903     Иначе
905       Записывает в nextEdge значение startEdge
907     Если (m_halfEdgeTopology->halfEdges[nextEdge].v1 == coord.indices[1])
909       Возвращает m_halfEdgeTopology->GetTopologicalSymmetry(nextEdge)
897   Условие продолжения — (nextEdge >= 0 && nextEdge != startEdge)
912   Тело цикла — do
913     Объявляет — int prev = m_halfEdgeTopology->halfEdges[nextEdge].prev;
914     Объявляет — int dual = m_halfEdgeTopology->halfEdges[prev].dual;
915     Если (dual >= 0)
917       Записывает в nextEdge значение dual
919     Иначе
921       Записывает в nextEdge значение startEdge
923     Если (m_halfEdgeTopology->halfEdges[nextEdge].v1 == coord.indices[1])
925       Возвращает m_halfEdgeTopology->GetTopologicalSymmetry(nextEdge)
912   Условие продолжения — (nextEdge >= 0 && nextEdge != startEdge)
929 Возвращает {}
```

<a id="sym-487194"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/RigidICP.cpp, строка 6 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 6–139

```
16 Объявляет — const float normalIncompatibilityThreshold = 0.5f;
17 Объявляет — const float normalIncompatibilityMultiplier = 1.0f / std::max<float>(1e-6f, (1.0f - normalIncompatibilityThreshold));
18 Объявляет — const float minimumDistanceThresholdSquared = 4.0f;
19 Объявляет — const float stoppingCriterionTranslationNorm = 1e-3f;
20 Объявляет — const float stoppingCriterionRotationAngle = 0.05f / 180.0f * float(CARBON_PI);
21 Объявляет — const float stoppingCriterionRotationW = cos(stoppingCriterionRotationAngle * 0.5f);
23 Объявляет — const std::ptrdiff_t numPts = srcIndices.size();
24 Если (numPts < 7)
26   Возвращает inputRigidMotion
30 Объявляет — Eigen::Matrix<float, 3, -1> sampledPts(3, numPts);
31 Объявляет — Eigen::Matrix<float, 3, -1> sampledNormals(3, numPts);
32 Объявляет — Eigen::Matrix<float, 3, -1> targetPts = Eigen::Matrix<float, 3, -1>::Zero(3, numPts);
33 Объявляет — Eigen::Matrix<float, 3, -1> targetNormals = Eigen::Matrix<float, 3, -1>::Zero(3, numPts);
34 Объявляет — Eigen::VectorX<float> weights(numPts);
36 Объявляет — Eigen::Vector3f gravity(0, 0, 0);
37 Цикл — for (std::ptrdiff_t i = 0; i < numPts; ++i)
39   Объявляет — Eigen::Vector3f pt = srcPts.col(srcIndices[i]);
40   Записывает в sampledPts.col(i) значение pt
41   Записывает в sampledNormals.col(i) значение srcNormals.col(srcIndices[i])
42   Обновляет gravity операцией += с pt
44 Обновляет gravity операцией /= с float(numPts)
45 Обновляет sampledPts.colwise() операцией -= с gravity
48 Объявляет — const QRigidMotion<float> cameraRigidMotion(targetCamera.Extrinsics().Matrix());
49 Объявляет — const Eigen::Matrix<float, 3, 3> K = targetCamera.Intrinsics();
50 Объявляет — Eigen::Matrix<float, 3, 3> modK = K;
52 Обновляет modK(0, 2) операцией -= с 0.5f
53 Обновляет modK(1, 2) операцией -= с 0.5f
54 Объявляет — const Eigen::Matrix<float, 3, 3> invK = modK.inverse();
56 Объявляет — QRigidMotion<float> rigidMotion = cameraRigidMotion * inputRigidMotion;
59 Записывает в rigidMotion.t значение rigidMotion.t + rigidMotion.q._transformVector(gravity)
61 Объявляет — float distanceThreshold = float(1e6);
62 Объявляет — float distanceMultiplier = 1.0f / distanceThreshold;
64 Цикл — for (int iter = 0; iter < numIterations; ++iter)
66   Объявляет — const Eigen::Transform<float, 3, Eigen::Affine> transform = rigidMotion.ToEigenTransform();
67   Объявляет — float totalWeight = 0;
68   Объявляет — float totalDistance = 0;
70   Цикл — for (std::ptrdiff_t vID = 0; vID < numPts; ++vID)
72     Объявляет — const Eigen::Vector3f vertex = transform * sampledPts.col(vID);
73     Объявляет — const Eigen::Vector3f normal = transform.linear() * sampledNormals.col(vID);
74     Объявляет — const Eigen::Vector3f pix = K * vertex;
77     Объявляет — const int x = int(pix[0] / pix[2]);
78     Объявляет — const int y = int(pix[1] / pix[2]);
79     Если ((x >= 0) && (x < targetCamera.Width()) && (y >= 0) && (y < targetCamera.Height()))
81       Объявляет — const int depthAndNormalIndex = y * targetCamera.Width() + x;
82       Объявляет — const Eigen::Vector4f depthAndNormal = targetDepthAndNormals.col(depthAndNormalIndex);
83       Если (depthAndNormal[0] > 0)
85         Объявляет — const Eigen::Vector3f targetVertex = invK * Eigen::Vector3f(float(x), float(y), 1.0f) * depthAndNormal[0];
86         Объявляет — const Eigen::Vector3f targetNormal = depthAndNormal.tail(3);
87         Объявляет — const float normalCompatibilityWeight = std::max<float>(0, (normal.dot( targetNormal) - normalIncompatibilityThreshold) * normalIncompatibilityMultiplier);
91         Объявляет — const float squaredDistance = (targetVertex - vertex).squaredNorm();
92         Объявляет — const float weight = normalCompatibilityWeight * std::max<float>(0, distanceMultiplier * (distanceThreshold - squaredDistance));
93         Обновляет totalDistance операцией += с weight * squaredDistance
94         Обновляет totalWeight операцией += с weight
95         Записывает в weights[vID] значение weight
96         Записывает в targetPts.col(vID) значение targetVertex
97         Записывает в targetNormals.col(vID) значение targetNormal
99       Иначе
101         Записывает в weights[vID] значение 0
104     Иначе
106       Записывает в weights[vID] значение 0
110   Записывает в distanceThreshold значение std::max<float>(minimumDistanceThresholdSquared, totalDistance / totalWeight)
111   Записывает в distanceMultiplier значение 1.0f / distanceThreshold
113   Если (iter > 0)
115     Объявляет — const QRigidMotion<float> deltaRigidMotion = SolveRigid<float>(sampledPts, targetPts, targetNormals, weights, rigidMotion, /*outputDeltaTransform=*/true);
122     Записывает в rigidMotion.q значение (deltaRigidMotion.q * rigidMotion.q).normalized()
123     Обновляет rigidMotion.t операцией += с deltaRigidMotion.t
125     Если ((deltaRigidMotion.q.w() >= stoppingCriterionRotationW) && (deltaRigidMotion.t.norm() < stoppingCriterionTranslationNorm))
127       Выходит из ближайшего цикла или switch — break;
133 Записывает в rigidMotion.t значение rigidMotion.t - rigidMotion.q._transformVector(gravity)
136 Записывает в rigidMotion значение cameraRigidMotion.Inverse() * rigidMotion
138 Возвращает rigidMotion
```

<a id="sym-487195"></a>

## RigidICPFast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/RigidICP.cpp, строка 141 · function

```
QRigidMotion<float> RigidICPFast(const Eigen::Matrix<float,3,-1> & srcPts,const Eigen::Matrix<float,3,-1> & srcNormals,const std::vector<int> & srcIndices,const Camera<float> & targetCamera,const Eigen::Matrix<float,4,-1> & targetDepthAndNormals,const QRigidMotion<float> & inputRigidMotion,const int numIterations)
```

AST · строки 141–455

```
149 Объявляет — const float normalIncompatibilityThreshold = 0.5f;
150 Объявляет — const float normalIncompatibilityMultiplier = 1.0f / std::max<float>(1e-6f, (1.0f - normalIncompatibilityThreshold));
151 Объявляет — const float minimumDistanceThresholdSquared = 4.0f;
152 Объявляет — const float stoppingCriterionTranslationNorm = 1e-3f;
153 Объявляет — const float stoppingCriterionRotationAngle = 0.05f / 180.0f * float(CARBON_PI);
154 Объявляет — const float stoppingCriterionRotationW = cos(stoppingCriterionRotationAngle * 0.5f);
156 Объявляет — SimdType mNormalIncompatibilityThreshold;
157 Вызывает mNormalIncompatibilityThreshold.Set(normalIncompatibilityThreshold)
158 Объявляет — SimdType mNormalIncompatibilityMultiplier;
159 Вызывает mNormalIncompatibilityMultiplier.Set(normalIncompatibilityMultiplier)
161 Объявляет — const int numPts = static_cast<int>(srcIndices.size());
162 Если (numPts < 7)
164   Возвращает inputRigidMotion
168 Объявляет — const int numPaddedPts = SimdType::Pad(numPts);
169 Объявляет — const int numSimdElements = numPaddedPts / SimdType::Size();
172 Объявляет — std::vector<SimdType> sampledPtsX(numSimdElements);
173 Объявляет — std::vector<SimdType> sampledPtsY(numSimdElements);
174 Объявляет — std::vector<SimdType> sampledPtsZ(numSimdElements);
175 Объявляет — std::vector<SimdType> sampledNormalsX(numSimdElements);
176 Объявляет — std::vector<SimdType> sampledNormalsY(numSimdElements);
177 Объявляет — std::vector<SimdType> sampledNormalsZ(numSimdElements);
178 Объявляет — std::vector<SimdType> targetPtsX(numSimdElements);
179 Объявляет — std::vector<SimdType> targetPtsY(numSimdElements);
180 Объявляет — std::vector<SimdType> targetPtsZ(numSimdElements);
181 Объявляет — std::vector<SimdType> targetNormalsX(numSimdElements);
182 Объявляет — std::vector<SimdType> targetNormalsY(numSimdElements);
183 Объявляет — std::vector<SimdType> targetNormalsZ(numSimdElements);
184 Объявляет — std::vector<SimdType> weights(numSimdElements);
186 Объявляет — SimdType gravityX, gravityY, gravityZ;
187 Вызывает gravityX.SetZero()
188 Вызывает gravityY.SetZero()
189 Вызывает gravityZ.SetZero()
191 Объявляет — alignas(SimdType::Alignment()) float ptX[SimdType::Size()];
192 Объявляет — alignas(SimdType::Alignment()) float ptY[SimdType::Size()];
193 Объявляет — alignas(SimdType::Alignment()) float ptZ[SimdType::Size()];
194 Объявляет — alignas(SimdType::Alignment()) float nX[SimdType::Size()];
195 Объявляет — alignas(SimdType::Alignment()) float nY[SimdType::Size()];
196 Объявляет — alignas(SimdType::Alignment()) float nZ[SimdType::Size()];
197 Цикл — for (int simdIndex = 0; simdIndex < numSimdElements; ++simdIndex)
199   Цикл — for (int k = 0; k < SimdType::Size(); ++k)
201     Объявляет — const int vID = simdIndex * SimdType::Size() + k;
202     Если (vID < numPts)
204       Объявляет — const auto& pt = srcPts.col(srcIndices[vID]);
205       Объявляет — const auto& normal = srcNormals.col(srcIndices[vID]);
207       Записывает в ptX[k] значение pt[0]
208       Записывает в ptY[k] значение pt[1]
209       Записывает в ptZ[k] значение pt[2]
210       Записывает в nX[k] значение normal[0]
211       Записывает в nY[k] значение normal[1]
212       Записывает в nZ[k] значение normal[2]
214     Иначе
216       Записывает в ptX[k] значение 0
217       Записывает в ptY[k] значение 0
218       Записывает в ptZ[k] значение 0
219       Записывает в nX[k] значение 0
220       Записывает в nY[k] значение 0
221       Записывает в nZ[k] значение 0
224   Вызывает sampledPtsX[simdIndex].LoadAligned(ptX)
225   Вызывает sampledPtsY[simdIndex].LoadAligned(ptY)
226   Вызывает sampledPtsZ[simdIndex].LoadAligned(ptZ)
227   Вызывает sampledNormalsX[simdIndex].LoadAligned(nX)
228   Вызывает sampledNormalsY[simdIndex].LoadAligned(nY)
229   Вызывает sampledNormalsZ[simdIndex].LoadAligned(nZ)
230   Обновляет gravityX операцией += с sampledPtsX[simdIndex]
231   Обновляет gravityY операцией += с sampledPtsY[simdIndex]
232   Обновляет gravityZ операцией += с sampledPtsZ[simdIndex]
235 Объявляет — Eigen::Vector3f gravity(gravityX.HorizontalSum() / float(numPts), gravityY.HorizontalSum() / float(numPts), gravityZ.HorizontalSum() / float(numPts));
236 Вызывает gravityX.Set(gravity[0])
237 Вызывает gravityY.Set(gravity[1])
238 Вызывает gravityZ.Set(gravity[2])
241 Цикл — for (int i = 0; i < numPaddedPts / SimdType::Size(); ++i)
243   Обновляет sampledPtsX[i] операцией -= с gravityX
244   Обновляет sampledPtsY[i] операцией -= с gravityY
245   Обновляет sampledPtsZ[i] операцией -= с gravityZ
250 Объявляет — const QRigidMotion<float> cameraRigidMotion(targetCamera.Extrinsics().Matrix());
251 Объявляет — const Eigen::Matrix<float, 3, 3> K = targetCamera.Intrinsics();
252 Объявляет — Eigen::Matrix<float, 3, 3> modK = K;
254 Обновляет modK(0, 2) операцией -= с 0.5f
255 Обновляет modK(1, 2) операцией -= с 0.5f
256 Объявляет — const Eigen::Matrix<float, 3, 3> invK = modK.inverse();
258 Объявляет — QRigidMotion<float> rigidMotion = cameraRigidMotion * inputRigidMotion;
261 Записывает в rigidMotion.t значение rigidMotion.t + rigidMotion.q._transformVector(gravity)
263 Объявляет — float distanceThreshold = float(1e6);
264 Объявляет — SimdType mDistanceThreshold;
265 Вызывает mDistanceThreshold.Set(distanceThreshold)
266 Объявляет — SimdType mDistanceMultiplier;
267 Вызывает mDistanceMultiplier.Set(1.0f / distanceThreshold)
269 Объявляет — Eigen::Matrix<SimdType, 3, 3> mK;
270 Цикл — for (int k = 0; k < 3; ++k)
272   Цикл — for (int j = 0; j < 3; ++j)
274     Вызывает mK(j, k).Set(K(j, k))
277 Объявляет — Eigen::Matrix<SimdType, 3, 3> mInvK;
278 Цикл — for (int k = 0; k < 3; ++k)
280   Цикл — for (int j = 0; j < 3; ++j)
282     Вызывает mInvK(j, k).Set(invK(j, k))
287 Объявляет — const SimdTypei mCameraWidth(targetCamera.Width());
288 Объявляет — const SimdTypei mCameraHeight(targetCamera.Height());
290 Цикл — for (int iter = 0; iter < numIterations; ++iter)
293   Объявляет — const Eigen::Matrix<float, 3, 3> rot = rigidMotion.q.toRotationMatrix();
294   Объявляет — SimdType mRot[3][3];
295   Цикл — for (int k = 0; k < 3; ++k)
297     Цикл — for (int j = 0; j < 3; ++j)
299       Вызывает mRot[k][j].Set(rot(k, j))
302   Объявляет — SimdType mT[3]{};
303   Вызывает mT[0].Set(rigidMotion.t[0])
304   Вызывает mT[1].Set(rigidMotion.t[1])
305   Вызывает mT[2].Set(rigidMotion.t[2])
307   Объявляет — SimdType mTotalWeight;
308   Вызывает mTotalWeight.SetZero()
309   Объявляет — SimdType mTotalDistance;
310   Вызывает mTotalDistance.SetZero()
312   Цикл — for (int vID4 = 0; vID4 < numSimdElements; ++vID4)
315     Объявляет — SimdType vertexX = mRot[0][0] * sampledPtsX[vID4] + mRot[0][1] * sampledPtsY[vID4] + mRot[0][2] * sampledPtsZ[vID4] + mT[0];
316     Объявляет — SimdType vertexY = mRot[1][0] * sampledPtsX[vID4] + mRot[1][1] * sampledPtsY[vID4] + mRot[1][2] * sampledPtsZ[vID4] + mT[1];
317     Объявляет — SimdType vertexZ = mRot[2][0] * sampledPtsX[vID4] + mRot[2][1] * sampledPtsY[vID4] + mRot[2][2] * sampledPtsZ[vID4] + mT[2];
320     Объявляет — SimdType normalX = mRot[0][0] * sampledNormalsX[vID4] + mRot[0][1] * sampledNormalsY[vID4] + mRot[0][2] * sampledNormalsZ[vID4];
321     Объявляет — SimdType normalY = mRot[1][0] * sampledNormalsX[vID4] + mRot[1][1] * sampledNormalsY[vID4] + mRot[1][2] * sampledNormalsZ[vID4];
322     Объявляет — SimdType normalZ = mRot[2][0] * sampledNormalsX[vID4] + mRot[2][1] * sampledNormalsY[vID4] + mRot[2][2] * sampledNormalsZ[vID4];
325     Объявляет — SimdType pixX = mK(0, 0) * vertexX + mK(0, 1) * vertexY + mK(0, 2) * vertexZ;
326     Объявляет — SimdType pixY = mK(1, 0) * vertexX + mK(1, 1) * vertexY + mK(1, 2) * vertexZ;
327     Объявляет — const SimdType pixZ = mK(2, 0) * vertexX + mK(2, 1) * vertexY + mK(2, 2) * vertexZ;
332     Объявляет — const SimdType invPixZ = pixZ.Reciprocal();
333     Обновляет pixX операцией *= с invPixZ
334     Обновляет pixY операцией *= с invPixZ
338     Объявляет — const SimdTypei pixXInt = pixX.ValueCast<int>();
339     Объявляет — const SimdTypei pixYInt = pixY.ValueCast<int>();
342     Объявляет — SimdTypeb valid = (SimdTypei::Zero() <= pixXInt) && (SimdTypei::Zero() <= pixYInt) && (pixXInt < mCameraWidth) && (pixYInt < mCameraHeight);
343     Объявляет — const SimdTypei mDepthAndNormalIndex = pixXInt + pixYInt * mCameraWidth;
344     Объявляет — alignas(SimdTypei::Alignment()) int depthAndNormalIndex[SimdType::Size()];
345     Вызывает mDepthAndNormalIndex.StoreAligned(depthAndNormalIndex)
347     Объявляет — alignas(SimdType::Alignment()) float depthAndNormalD[SimdType::Size()];
348     Объявляет — alignas(SimdType::Alignment()) float depthAndNormalNx[SimdType::Size()];
349     Объявляет — alignas(SimdType::Alignment()) float depthAndNormalNy[SimdType::Size()];
350     Объявляет — alignas(SimdType::Alignment()) float depthAndNormalNz[SimdType::Size()];
352     Объявляет — alignas(SimdTypeb::Alignment()) int isValid[SimdTypeb::Size()];
353     Вызывает valid.StoreAligned(isValid)
355     Цикл — for (int k = 0; k < SimdType::Size(); ++k)
357       Если (isValid[k])
359         Объявляет — const Eigen::Vector4f depthAndNormal = targetDepthAndNormals.col(depthAndNormalIndex[k]);
360         Записывает в depthAndNormalD[k] значение depthAndNormal[0]
361         Записывает в depthAndNormalNx[k] значение depthAndNormal[1]
362         Записывает в depthAndNormalNy[k] значение depthAndNormal[2]
363         Записывает в depthAndNormalNz[k] значение depthAndNormal[3]
365       Иначе
367         Записывает в depthAndNormalD[k] значение 0
368         Записывает в depthAndNormalNx[k] значение 0
369         Записывает в depthAndNormalNy[k] значение 0
370         Записывает в depthAndNormalNz[k] значение 0
374     Объявляет — SimdType mDepthAndNormalD, mDepthAndNormalNx, mDepthAndNormalNy, mDepthAndNormalNz;
375     Вызывает mDepthAndNormalD.LoadAligned(depthAndNormalD)
376     Вызывает mDepthAndNormalNx.LoadAligned(depthAndNormalNx)
377     Вызывает mDepthAndNormalNy.LoadAligned(depthAndNormalNy)
378     Вызывает mDepthAndNormalNz.LoadAligned(depthAndNormalNz)
380     Записывает в valid значение valid && (mDepthAndNormalD > SimdType::Zero())
383     Записывает в pixX значение pixXInt.ValueCast<float>()
384     Записывает в pixY значение pixYInt.ValueCast<float>()
385     Объявляет — const SimdType targetPtX = (mInvK(0, 0) * pixX + mInvK(0, 1) * pixY + mInvK(0, 2)) * mDepthAndNormalD;
386     Объявляет — const SimdType targetPtY = (mInvK(1, 0) * pixX + mInvK(1, 1) * pixY + mInvK(1, 2)) * mDepthAndNormalD;
387     Объявляет — const SimdType targetPtZ = (mInvK(2, 0) * pixX + mInvK(2, 1) * pixY + mInvK(2, 2)) * mDepthAndNormalD;
389     Записывает в targetPtsX[vID4] значение targetPtX
390     Записывает в targetPtsY[vID4] значение targetPtY
391     Записывает в targetPtsZ[vID4] значение targetPtZ
392     Записывает в targetNormalsX[vID4] значение mDepthAndNormalNx
393     Записывает в targetNormalsY[vID4] значение mDepthAndNormalNy
394     Записывает в targetNormalsZ[vID4] значение mDepthAndNormalNz
398     Объявляет — const SimdType normalCompatibilityWeight = (normalX * mDepthAndNormalNx + normalY * mDepthAndNormalNy + normalZ * mDepthAndNormalNz - mNormalIncompatibilityThreshold) * mNormalIncompatibilityMultiplier;
403     Объявляет — const SimdType squaredDistance = (targetPtX - vertexX).Square() + (targetPtY - vertexY).Square() + (targetPtZ - vertexZ).Square();
404     Объявляет — const SimdType distanceWeight = mDistanceMultiplier * (mDistanceThreshold - squaredDistance);
407     Записывает в valid значение valid && (normalCompatibilityWeight > SimdType::Zero())
408     Записывает в valid значение valid && (distanceWeight > SimdType::Zero())
409     Объявляет — SimdType weight = (distanceWeight * normalCompatibilityWeight).ConditionalMove(valid);
410     Записывает в weights[vID4] значение weight
412     Обновляет mTotalDistance операцией += с squaredDistance * weight
413     Обновляет mTotalWeight операцией += с weight
416   Записывает в distanceThreshold значение std::max<float>(minimumDistanceThresholdSquared, mTotalDistance.HorizontalSum() / mTotalWeight.HorizontalSum())
418   Вызывает mDistanceThreshold.Set(distanceThreshold)
419   Вызывает mDistanceMultiplier.Set(1.0f / distanceThreshold)
421   Если (iter > 0)
423     Объявляет — const QRigidMotion<float> deltaRigidMotion = SolveRigid(sampledPtsX.data(), sampledPtsY.data(), sampledPtsZ.data(), targetPtsX.data(), targetPtsY.data(), targetPtsZ.data(), targetNormalsX.data(), targetNormalsY.data(), targetNormalsZ.data(), weights.data(), static_cast<int>(numPaddedPts / SimdType::Size()), rigidMotion, /*outputDeltaTransform=*/true);
437     Записывает в rigidMotion.q значение (deltaRigidMotion.q * rigidMotion.q).normalized()
438     Обновляет rigidMotion.t операцией += с deltaRigidMotion.t
441     Если ((deltaRigidMotion.q.w() >= stoppingCriterionRotationW) && (deltaRigidMotion.t.norm() < stoppingCriterionTranslationNorm))
443       Выходит из ближайшего цикла или switch — break;
449 Записывает в rigidMotion.t значение rigidMotion.t - rigidMotion.q._transformVector(gravity)
452 Записывает в rigidMotion значение cameraRigidMotion.Inverse() * rigidMotion
454 Возвращает rigidMotion
```

<a id="sym-487196"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/RigidSolve.cpp, строка 6 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 6–75

```
16 Объявляет — Eigen::Quaternion<T> q = inputRigidMotion.q;
17 Объявляет — Eigen::Vector<T, 3> t = inputRigidMotion.t;
19 Объявляет — const Eigen::Matrix<T, 3, 3> rot = q.toRotationMatrix();
20 Объявляет — Eigen::Matrix<T, 6, 6> AtA = Eigen::Matrix<T, 6, 6>::Zero();
21 Объявляет — Eigen::Vector<T, 6> Atb = Eigen::Vector<T, 6>::Zero();
22 Цикл — for (std::ptrdiff_t vID = 0; vID < srcPts.cols(); ++vID)
24   Объявляет — const T weight = weights(vID);
25   Объявляет — const Eigen::Vector<T, 3> transformedSrcPt = rot * srcPts.col(vID);
26   Объявляет — const Eigen::Vector<T, 3> targetPt = targetPts.col(vID);
27   Объявляет — const Eigen::Vector<T, 3> targetNormal = targetNormals.col(vID);
31   Объявляет — const T b = -targetNormal.dot(transformedSrcPt + t - targetPt) * weight;
32   Объявляет — Eigen::Vector<T, 6> At;
34   Записывает в At[0] значение weight * (-T(2) * transformedSrcPt[2] * targetNormal[1] + T(2) * transformedSrcPt[1] * targetNormal[2])
35   Записывает в At[1] значение weight * (T(2) * transformedSrcPt[2] * targetNormal[0] - T(2) * transformedSrcPt[0] * targetNormal[2])
36   Записывает в At[2] значение weight * (-T(2) * transformedSrcPt[1] * targetNormal[0] + T(2) * transformedSrcPt[0] * targetNormal[1])
37   Записывает в At[3] значение weight * targetNormal[0]
38   Записывает в At[4] значение weight * targetNormal[1]
39   Записывает в At[5] значение weight * targetNormal[2]
40   Обновляет Atb операцией += с At * b
42   Обновляет AtA(0, 0) операцией += с At[0] * At[0]
43   Обновляет AtA(1, 0) операцией += с At[1] * At[0]
44   Обновляет AtA(2, 0) операцией += с At[2] * At[0]
45   Обновляет AtA(3, 0) операцией += с At[3] * At[0]
46   Обновляет AtA(4, 0) операцией += с At[4] * At[0]
47   Обновляет AtA(5, 0) операцией += с At[5] * At[0]
48   Обновляет AtA(1, 1) операцией += с At[1] * At[1]
49   Обновляет AtA(2, 1) операцией += с At[2] * At[1]
50   Обновляет AtA(3, 1) операцией += с At[3] * At[1]
51   Обновляет AtA(4, 1) операцией += с At[4] * At[1]
52   Обновляет AtA(5, 1) операцией += с At[5] * At[1]
53   Обновляет AtA(2, 2) операцией += с At[2] * At[2]
54   Обновляет AtA(3, 2) операцией += с At[3] * At[2]
55   Обновляет AtA(4, 2) операцией += с At[4] * At[2]
56   Обновляет AtA(5, 2) операцией += с At[5] * At[2]
57   Обновляет AtA(3, 3) операцией += с At[3] * At[3]
58   Обновляет AtA(4, 3) операцией += с At[4] * At[3]
59   Обновляет AtA(5, 3) операцией += с At[5] * At[3]
60   Обновляет AtA(4, 4) операцией += с At[4] * At[4]
61   Обновляет AtA(5, 4) операцией += с At[5] * At[4]
62   Обновляет AtA(5, 5) операцией += с At[5] * At[5]
64 Объявляет — const Eigen::Vector<T, 6> delta = Eigen::LDLT<Eigen::Matrix<T, 6, 6>, Eigen::Lower>(AtA).solve(Atb);
65 Если (outputDeltaTransform)
67   Возвращает QRigidMotion<T>{ Eigen::Quaternion<T>(T(1), delta[0], delta[1], delta[2]).normalized(), delta.segment(3, 3) }
69 Иначе
71   Записывает в q значение (Eigen::Quaternion<T>(T(1), delta[0], delta[1], delta[2]) * q).normalized()
72   Обновляет t операцией += с delta.segment(3, 3)
73   Возвращает QRigidMotion<T>{ q, t }
```

<a id="sym-487197"></a>

## SolveRigid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/RigidSolve.cpp, строка 77 · prototype

```
QRigidMotion SolveRigid(const Eigen::Matrix<float,3,-1> & srcPts,const Eigen::Matrix<float,3,-1> & targetPts,const Eigen::Matrix<float,3,-1> & targetNormals,const Eigen::Vector<float,-1> & weights,const QRigidMotion<float> & inputRigidMotion,bool outputDeltaTransform)
```

Реализация для этой записи пока не установлена.

<a id="sym-487198"></a>

## SolveRigid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/RigidSolve.cpp, строка 85 · prototype

```
QRigidMotion SolveRigid(const Eigen::Matrix<double,3,-1> & srcPts,const Eigen::Matrix<double,3,-1> & targetPts,const Eigen::Matrix<double,3,-1> & targetNormals,const Eigen::Vector<double,-1> & weights,const QRigidMotion<double> & inputRigidMotion,bool outputDeltaTransform)
```

Реализация для этой записи пока не установлена.

<a id="sym-487199"></a>

## SolveRigid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/RigidSolve.cpp, строка 95 · function

```
QRigidMotion<T> SolveRigid(const Eigen::Matrix<T,3,-1> & srcPts,const Eigen::Matrix<T,3,-1> & targetPts,const Eigen::Matrix<T,3,-1> & targetNormals,const Eigen::Vector<T,-1> & weights,const Eigen::Vector<bool,6> & dimensionsToOptimize)
```

AST · строки 95–157

```
101 Объявляет — Eigen::Matrix<T, 6, 6> AtA = Eigen::Matrix<T, 6, 6>::Zero();
102 Объявляет — Eigen::Vector<T, 6> Atb = Eigen::Vector<T, 6>::Zero();
103 Цикл — for (std::ptrdiff_t vID = 0; vID < srcPts.cols(); ++vID)
105   Объявляет — const T weight = weights(vID);
106   Объявляет — const Eigen::Vector<T, 3> transformedSrcPt = srcPts.col(vID);
107   Объявляет — const Eigen::Vector<T, 3> targetPt = targetPts.col(vID);
108   Объявляет — const Eigen::Vector<T, 3> targetNormal = targetNormals.col(vID);
112   Объявляет — const T b = -targetNormal.dot(transformedSrcPt - targetPt) * weight;
113   Объявляет — Eigen::Vector<T, 6> At;
115   Записывает в At[0] значение weight * (-T(2) * transformedSrcPt[2] * targetNormal[1] + T(2) * transformedSrcPt[1] * targetNormal[2])
116   Записывает в At[1] значение weight * (T(2) * transformedSrcPt[2] * targetNormal[0] - T(2) * transformedSrcPt[0] * targetNormal[2])
117   Записывает в At[2] значение weight * (-T(2) * transformedSrcPt[1] * targetNormal[0] + T(2) * transformedSrcPt[0] * targetNormal[1])
118   Записывает в At[3] значение weight * targetNormal[0]
119   Записывает в At[4] значение weight * targetNormal[1]
120   Записывает в At[5] значение weight * targetNormal[2]
121   Обновляет Atb операцией += с At * b
123   Обновляет AtA(0, 0) операцией += с At[0] * At[0]
124   Обновляет AtA(1, 0) операцией += с At[1] * At[0]
125   Обновляет AtA(2, 0) операцией += с At[2] * At[0]
126   Обновляет AtA(3, 0) операцией += с At[3] * At[0]
127   Обновляет AtA(4, 0) операцией += с At[4] * At[0]
128   Обновляет AtA(5, 0) операцией += с At[5] * At[0]
129   Обновляет AtA(1, 1) операцией += с At[1] * At[1]
130   Обновляет AtA(2, 1) операцией += с At[2] * At[1]
131   Обновляет AtA(3, 1) операцией += с At[3] * At[1]
132   Обновляет AtA(4, 1) операцией += с At[4] * At[1]
133   Обновляет AtA(5, 1) операцией += с At[5] * At[1]
134   Обновляет AtA(2, 2) операцией += с At[2] * At[2]
135   Обновляет AtA(3, 2) операцией += с At[3] * At[2]
136   Обновляет AtA(4, 2) операцией += с At[4] * At[2]
137   Обновляет AtA(5, 2) операцией += с At[5] * At[2]
138   Обновляет AtA(3, 3) операцией += с At[3] * At[3]
139   Обновляет AtA(4, 3) операцией += с At[4] * At[3]
140   Обновляет AtA(5, 3) операцией += с At[5] * At[3]
141   Обновляет AtA(4, 4) операцией += с At[4] * At[4]
142   Обновляет AtA(5, 4) операцией += с At[5] * At[4]
143   Обновляет AtA(5, 5) операцией += с At[5] * At[5]
145 Цикл — for (int i = 0; i < 6; ++i)
147   Если (!dimensionsToOptimize[i])
149     Вызывает AtA.row(i).setZero()
150     Вызывает AtA.col(i).setZero()
151     Записывает в Atb[i] значение 0
152     Записывает в AtA(i, i) значение 1
155 Объявляет — const Eigen::Vector<T, 6> delta = Eigen::LDLT<Eigen::Matrix<T, 6, 6>, Eigen::Lower>(AtA).solve(Atb);
156 Возвращает QRigidMotion<T>{ Eigen::Quaternion<T>(T(1), delta[0], delta[1], delta[2]).normalized(), delta.segment(3, 3) }
```

<a id="sym-487200"></a>

## SolveRigid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/RigidSolve.cpp, строка 159 · prototype

```
QRigidMotion SolveRigid(const Eigen::Matrix<float,3,-1> & srcPts,const Eigen::Matrix<float,3,-1> & targetPts,const Eigen::Matrix<float,3,-1> & targetNormals,const Eigen::Vector<float,-1> & weights,const Eigen::Vector<bool,6> & dimensionsToOptimize)
```

Реализация для этой записи пока не установлена.

<a id="sym-487201"></a>

## SolveRigid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/RigidSolve.cpp, строка 166 · prototype

```
QRigidMotion SolveRigid(const Eigen::Matrix<double,3,-1> & srcPts,const Eigen::Matrix<double,3,-1> & targetPts,const Eigen::Matrix<double,3,-1> & targetNormals,const Eigen::Vector<double,-1> & weights,const Eigen::Vector<bool,6> & dimensionsToOptimize)
```

Реализация для этой записи пока не установлена.

<a id="sym-487202"></a>

## SolveRigid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/RigidSolve.cpp, строка 174 · function

```
QRigidMotion<float> SolveRigid(const SimdType * srcPtsX,const SimdType * srcPtsY,const SimdType * srcPtsZ,const SimdType * targetPtsX,const SimdType * targetPtsY,const SimdType * targetPtsZ,const SimdType * targetNormalsX,const SimdType * targetNormalsY,const SimdType * targetNormalsZ,const SimdType * weights,const int numSimdElements,const QRigidMotion<float> & inputRigidMotion,bool outputDeltaTransform)
```

AST · строки 174–344

```
188 Объявляет — Eigen::Quaternion<float> q = inputRigidMotion.q;
189 Объявляет — Eigen::Vector<float, 3> t = inputRigidMotion.t;
193 Объявляет — SimdType mAtA_vec[21]{};
194 Объявляет — SimdType mAtb[6]{};
195 Цикл — for (int k = 0; k < 21; ++k)
197   Вызывает mAtA_vec[k].SetZero()
199 Цикл — for (int k = 0; k < 6; ++k)
201   Вызывает mAtb[k].SetZero()
204 Объявляет — const Eigen::Matrix<float, 3, 3> rot = q.toRotationMatrix();
205 Объявляет — SimdType mRot[3][3]{};
206 Цикл — for (int k = 0; k < 3; ++k)
208   Цикл — for (int j = 0; j < 3; ++j)
210     Вызывает mRot[k][j].Set(rot(k, j))
213 Объявляет — SimdType mT[3]{};
214 Вызывает mT[0].Set(t[0])
215 Вызывает mT[1].Set(t[1])
216 Вызывает mT[2].Set(t[2])
219 Объявляет — SimdType mAt[6]{};
221 Объявляет — SimdType mTwo{};
222 Вызывает mTwo.Set(2.0f)
224 Цикл — for (int vID = 0; vID < numSimdElements; ++vID)
227   Объявляет — const SimdType srcX = srcPtsX[vID];
228   Объявляет — const SimdType srcY = srcPtsY[vID];
229   Объявляет — const SimdType srcZ = srcPtsZ[vID];
231   Объявляет — SimdType ptX = mRot[0][0] * srcX;
232   Записывает в ptX значение ptX + mRot[0][1] * srcY
233   Записывает в ptX значение ptX + mRot[0][2] * srcZ
235   Объявляет — SimdType ptY = mRot[1][0] * srcX;
236   Записывает в ptY значение ptY + mRot[1][1] * srcY
237   Записывает в ptY значение ptY + mRot[1][2] * srcZ
239   Объявляет — SimdType ptZ = mRot[2][0] * srcX;
240   Записывает в ptZ значение ptZ + mRot[2][1] * srcY
241   Записывает в ptZ значение ptZ + mRot[2][2] * srcZ
244   Объявляет — const SimdType targetX = targetPtsX[vID];
245   Объявляет — const SimdType targetY = targetPtsY[vID];
246   Объявляет — const SimdType targetZ = targetPtsZ[vID];
249   Объявляет — const SimdType targetNormalX = targetNormalsX[vID];
250   Объявляет — const SimdType targetNormalY = targetNormalsY[vID];
251   Объявляет — const SimdType targetNormalZ = targetNormalsZ[vID];
253   Объявляет — const SimdType weight = weights[vID];
260   Объявляет — SimdType b = targetNormalX * (targetX - ptX - mT[0]);
261   Записывает в b значение b + targetNormalY * (targetY - ptY - mT[1])
262   Записывает в b значение b + targetNormalZ * (targetZ - ptZ - mT[2])
263   Записывает в b значение b * weight
272   Записывает в mAt[0] значение weight * (ptY * mTwo * targetNormalZ - ptZ * mTwo * targetNormalY)
273   Записывает в mAt[1] значение weight * (ptZ * mTwo * targetNormalX - ptX * mTwo * targetNormalZ)
274   Записывает в mAt[2] значение weight * (ptX * mTwo * targetNormalY - ptY * mTwo * targetNormalX)
275   Записывает в mAt[3] значение weight * targetNormalX
276   Записывает в mAt[4] значение weight * targetNormalY
277   Записывает в mAt[5] значение weight * targetNormalZ
280   Записывает в mAtb[0] значение mAtb[0] + mAt[0] * b
281   Записывает в mAtb[1] значение mAtb[1] + mAt[1] * b
282   Записывает в mAtb[2] значение mAtb[2] + mAt[2] * b
283   Записывает в mAtb[3] значение mAtb[3] + mAt[3] * b
284   Записывает в mAtb[4] значение mAtb[4] + mAt[4] * b
285   Записывает в mAtb[5] значение mAtb[5] + mAt[5] * b
293   Записывает в mAtA_vec[0] значение mAtA_vec[0] + mAt[0] * mAt[0]
294   Записывает в mAtA_vec[1] значение mAtA_vec[1] + mAt[1] * mAt[0]
295   Записывает в mAtA_vec[2] значение mAtA_vec[2] + mAt[2] * mAt[0]
296   Записывает в mAtA_vec[3] значение mAtA_vec[3] + mAt[3] * mAt[0]
297   Записывает в mAtA_vec[4] значение mAtA_vec[4] + mAt[4] * mAt[0]
298   Записывает в mAtA_vec[5] значение mAtA_vec[5] + mAt[5] * mAt[0]
299   Записывает в mAtA_vec[6] значение mAtA_vec[6] + mAt[1] * mAt[1]
300   Записывает в mAtA_vec[7] значение mAtA_vec[7] + mAt[2] * mAt[1]
301   Записывает в mAtA_vec[8] значение mAtA_vec[8] + mAt[3] * mAt[1]
302   Записывает в mAtA_vec[9] значение mAtA_vec[9] + mAt[4] * mAt[1]
303   Записывает в mAtA_vec[10] значение mAtA_vec[10] + mAt[5] * mAt[1]
304   Записывает в mAtA_vec[11] значение mAtA_vec[11] + mAt[2] * mAt[2]
305   Записывает в mAtA_vec[12] значение mAtA_vec[12] + mAt[3] * mAt[2]
306   Записывает в mAtA_vec[13] значение mAtA_vec[13] + mAt[4] * mAt[2]
307   Записывает в mAtA_vec[14] значение mAtA_vec[14] + mAt[5] * mAt[2]
308   Записывает в mAtA_vec[15] значение mAtA_vec[15] + mAt[3] * mAt[3]
309   Записывает в mAtA_vec[16] значение mAtA_vec[16] + mAt[4] * mAt[3]
310   Записывает в mAtA_vec[17] значение mAtA_vec[17] + mAt[5] * mAt[3]
311   Записывает в mAtA_vec[18] значение mAtA_vec[18] + mAt[4] * mAt[4]
312   Записывает в mAtA_vec[19] значение mAtA_vec[19] + mAt[5] * mAt[4]
313   Записывает в mAtA_vec[20] значение mAtA_vec[20] + mAt[5] * mAt[5]
316 Объявляет — Eigen::Matrix<float, 6, 6> AtA = Eigen::Matrix<float, 6, 6>::Zero();
318 Объявляет — int count = 0;
319 Цикл — for (int k = 0; k < 6; ++k)
321   Цикл — for (int j = k; j < 6; ++j)
323     Записывает в AtA(j, k) значение mAtA_vec[count++].HorizontalSum()
327 Объявляет — Eigen::Vector<float, 6> Atb;
328 Цикл — for (int k = 0; k < 6; ++k)
330   Записывает в Atb[k] значение mAtb[k].HorizontalSum()
333 Объявляет — const Eigen::Vector<float, 6> delta = Eigen::LDLT<Eigen::Matrix<float, 6, 6>, Eigen::Lower>(AtA).solve(Atb);
334 Если (outputDeltaTransform)
336   Возвращает QRigidMotion<float>{ Eigen::Quaternion<float>(float(1), delta[0], delta[1], delta[2]).normalized(), delta.segment(3, 3) }
338 Иначе
340   Записывает в q значение (Eigen::Quaternion<float>(float(1), delta[0], delta[1], delta[2]) * q).normalized()
341   Обновляет t операцией += с delta.segment(3, 3)
342   Возвращает QRigidMotion<float>{ q, t }
```

<a id="sym-487203"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/RotationManifold.cpp, строка 6 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 6–29

```
16 Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, SIZE, SIZE>> svd(M, Eigen::ComputeFullU | Eigen::ComputeFullV);
17 Если (svd.matrixU().determinant() * svd.matrixV().determinant() < 0)
20   Объявляет — Eigen::DiagonalMatrix<T, SIZE> diag;
21   Вызывает diag.setIdentity()
22   Записывает в diag.diagonal().coeffRef(SIZE - 1) значение T(-1)
23   Возвращает svd.matrixU() * diag * svd.matrixV().transpose()
25 Иначе
27   Возвращает svd.matrixU() * svd.matrixV().transpose()
```

<a id="sym-487204"></a>

## ProjectToClosestRotationMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/RotationManifold.cpp, строка 31 · prototype

```
Eigen::Matrix ProjectToClosestRotationMatrix(const Eigen::Matrix<float,2,2> & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-487205"></a>

## ProjectToClosestRotationMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/RotationManifold.cpp, строка 32 · prototype

```
Eigen::Matrix ProjectToClosestRotationMatrix(const Eigen::Matrix<float,3,3> & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-487206"></a>

## ProjectToClosestRotationMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/RotationManifold.cpp, строка 33 · prototype

```
Eigen::Matrix ProjectToClosestRotationMatrix(const Eigen::Matrix<double,2,2> & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-487207"></a>

## ProjectToClosestRotationMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/RotationManifold.cpp, строка 34 · prototype

```
Eigen::Matrix ProjectToClosestRotationMatrix(const Eigen::Matrix<double,3,3> & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-487208"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/SnapConfig.cpp, строка 5 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 5–55

```
10 Если (!element.IsObject())
12   Вызывает LOG_ERROR("snap_config json is not an object")
13   Возвращает false
16 Объявляет — const auto& snapConfigMap = element.Object();
18 Если (snapConfigMap.contains("source_mesh") && snapConfigMap.at("source_mesh").IsString())
20   Записывает в sourceMesh значение snapConfigMap.at("source_mesh").Get<std::string>()
22 Иначе
24   Вызывает LOG_ERROR("Failed to find snap config source_mesh parameter")
25   Возвращает false
28 Если (snapConfigMap.contains("source_verts") && snapConfigMap.at("source_verts").IsArray())
30   Записывает в sourceVertexIndices значение snapConfigMap.at("source_verts").Get<std::vector<int>>()
32 Иначе
34   Вызывает LOG_ERROR("Failed to find snap config source_verts parameter")
35   Возвращает false
38 Если (snapConfigMap.contains("target_verts") && snapConfigMap.at("target_verts").IsArray())
40   Записывает в targetVertexIndices значение snapConfigMap.at("target_verts").Get<std::vector<int>>()
42   Если (targetVertexIndices.size() != sourceVertexIndices.size())
44     Вызывает LOG_ERROR("source_verts and target_verts must contain the same number of indices")
45     Возвращает false
48 Иначе
50   Вызывает LOG_ERROR("Failed to find snap config target_verts parameter")
51   Возвращает false
54 Возвращает true
```

<a id="sym-487209"></a>

## SnapConfig::IsValid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/SnapConfig.cpp, строка 59 · function

```
bool SnapConfig::IsValid(const Eigen::Matrix<T,3,-1> & sourceVertices,const Eigen::Matrix<T,3,-1> & targetVertices) const
```

AST · строки 59–78

```
61 Перебор — for (const auto& srcVertexInd : sourceVertexIndices)
63   Если (srcVertexInd < 0 || srcVertexInd >= sourceVertices.cols())
65     Возвращает false
69 Перебор — for (const auto& targetVertexInd : targetVertexIndices)
71   Если (targetVertexInd < 0 || targetVertexInd >= targetVertices.cols())
73     Возвращает false
77 Возвращает true
```

<a id="sym-487210"></a>

## SnapConfig::Apply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/SnapConfig.cpp, строка 82 · function

```
void SnapConfig::Apply(const Eigen::Matrix<T,3,-1> & sourceVertices,Eigen::Matrix<T,3,-1> & targetVertices) const
```

AST · строки 82–93

```
84 Если (!IsValid(sourceVertices, targetVertices))
86   Вызывает CARBON_CRITICAL("SnapConfig is not compatible with the supplied sourceVertices and TargetVertices")
89 Цикл — for (size_t v = 0; v < sourceVertexIndices.size(); ++v)
91   Записывает в targetVertices.col(targetVertexIndices[v]) значение sourceVertices.col(sourceVertexIndices[v])
```

<a id="sym-487211"></a>

## SnapConfig::WriteJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/SnapConfig.cpp, строка 96 · function

```
void SnapConfig::WriteJson(JsonElement & json) const
```

AST · строки 96–116

```
98 Объявляет — JsonElement snapConfigJson(JsonElement::JsonType::Object);
99 Вызывает snapConfigJson.Insert("source_mesh", JsonElement(sourceMesh))
101 Объявляет — JsonElement sourceVertexIndicesJson(JsonElement::JsonType::Array);
102 Перебор — for (const auto& ind : sourceVertexIndices)
104   Вызывает sourceVertexIndicesJson.Append(JsonElement(ind))
106 Вызывает snapConfigJson.Insert("source_verts", std::move(sourceVertexIndicesJson))
108 Объявляет — JsonElement targetVertexIndicesJson(JsonElement::JsonType::Array);
109 Перебор — for (const auto& ind : targetVertexIndices)
111   Вызывает targetVertexIndicesJson.Append(JsonElement(ind))
113 Вызывает snapConfigJson.Insert("target_verts", std::move(targetVertexIndicesJson))
115 Вызывает json.Insert("snap_config", std::move(snapConfigJson))
```

<a id="sym-487212"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/SubdivisionMesh.cpp, строка 6 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 6–17

```
11 Записывает в m_stencilWeights значение stencilWeights
12 Записывает в m_subdivisionMesh значение subdivisionTopology
13 Записывает в m_triangulatedSubdivisionMesh значение m_subdivisionMesh
14 Вызывает m_triangulatedSubdivisionMesh.Triangulate()
15 Вызывает m_triangulatedSubdivisionMesh.CalculateVertexNormals()
16 Вызывает m_subdivisionMesh.SetVertexNormals(m_triangulatedSubdivisionMesh.VertexNormals())
```

<a id="sym-487213"></a>

## SubdivisionMesh::SetBaseMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/SubdivisionMesh.cpp, строка 21 · function

```
void SubdivisionMesh::SetBaseMesh(const Mesh<T> & mesh)
```

AST · строки 21–24

```
23 Вызывает SetBaseVertices(mesh.Vertices())
```

<a id="sym-487214"></a>

## SubdivisionMesh::SetBaseVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/SubdivisionMesh.cpp, строка 27 · function

```
void SubdivisionMesh::SetBaseVertices(const Eigen::Matrix<T,3,-1> & vertices)
```

AST · строки 27–37

```
29 Объявляет — Eigen::Matrix<T, 3, -1> newVertices = Eigen::Matrix<T, 3, -1>::Zero(3, m_subdivisionMesh.NumVertices());
30 Перебор — for (const auto& [subdiv_vID, base_vID, weight] : m_stencilWeights)
31   Обновляет newVertices.col(subdiv_vID) операцией += с weight * vertices.col(base_vID)
33 Вызывает m_triangulatedSubdivisionMesh.SetVertices(newVertices)
34 Вызывает m_triangulatedSubdivisionMesh.CalculateVertexNormals()
35 Вызывает m_subdivisionMesh.SetVertices(newVertices)
36 Вызывает m_subdivisionMesh.SetVertexNormals(m_triangulatedSubdivisionMesh.VertexNormals())
```

<a id="sym-487215"></a>

## SubdivisionMesh::EvaluateMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/SubdivisionMesh.cpp, строка 40 · function

```
Mesh<T> SubdivisionMesh::EvaluateMesh(Eigen::VectorX<T> vertexDisplacements) const
```

AST · строки 40–57

```
42 Объявляет — Mesh<T> newMesh = m_subdivisionMesh;
43 Объявляет — const bool hasDisplacements = (vertexDisplacements.size() > 0);
44 Если (hasDisplacements)
45   Объявляет — Eigen::Matrix<T, 3, -1> newVertices = m_subdivisionMesh.Vertices();
46   Цикл — for (int vID = 0; vID < m_triangulatedSubdivisionMesh.NumVertices(); ++vID)
47     Обновляет newVertices.col(vID) операцией += с vertexDisplacements[vID] * m_subdivisionMesh.VertexNormals().col(vID)
49   Объявляет — Mesh<T> triangulatedNewMesh = m_triangulatedSubdivisionMesh;
50   Вызывает triangulatedNewMesh.SetVertices(newVertices)
51   Вызывает triangulatedNewMesh.CalculateVertexNormals()
52   Вызывает newMesh.SetVertices(newVertices)
53   Вызывает newMesh.SetVertexNormals(triangulatedNewMesh.VertexNormals())
56 Возвращает newMesh
```

<a id="sym-487216"></a>

## SubdivisionMesh::EvaluateWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/SubdivisionMesh.cpp, строка 60 · function

```
Eigen::VectorX<T> SubdivisionMesh::EvaluateWeights(const Eigen::VectorX<T> & baseWeights) const
```

AST · строки 60–67

```
62 Объявляет — Eigen::VectorX<T> weights = Eigen::VectorX<T>::Zero(m_subdivisionMesh.NumVertices());
63 Перебор — for (const auto& [subdiv_vID, base_vID, weight] : m_stencilWeights)
64   Обновляет weights[subdiv_vID] операцией += с weight * baseWeights[base_vID]
66 Возвращает weights
```

<a id="sym-487217"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetConstraints.cpp, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–171

```
13 Объявляет — Eigen::Matrix<T, 3, 3> S;
14 Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, 3, 3>> svd(F, Eigen::ComputeFullU | Eigen::ComputeFullV);
15 Объявляет — const T det = F.determinant();
16 Если (det < 0)
18   Записывает в R значение svd.matrixU() * Eigen::Vector<T, 3>(1, 1, -1).asDiagonal() * svd.matrixV().transpose()
20 Иначе
22   Записывает в R значение svd.matrixU() * svd.matrixV().transpose()
25 Если (dRdF)
27   Если (det < 0)
29     Записывает в S значение svd.matrixV() * Eigen::Vector<T, 3>(1, 1, -1).asDiagonal() * svd.singularValues().asDiagonal() * svd.matrixV().transpose()
31   Иначе
33     Записывает в S значение svd.matrixV() * svd.singularValues().asDiagonal() * svd.matrixV().transpose()
36   Объявляет — const Eigen::Matrix<T, 3, 3> D = S.trace() * Eigen::Matrix<T, 3, 3>::Identity() - S;
37   Объявляет — Eigen::Matrix<T, 3, 3> Dinv;
38   Если (D.determinant() != 0)
40     Записывает в Dinv значение D.inverse()
42   Иначе
44     Записывает в Dinv значение Eigen::Matrix<T, 3, 3>::Zero()
89   Записывает в (*dRdF)(0, 0) значение +R(0, 2) * Dinv(1, 1) * R(0, 2) - R(0, 2) * Dinv(1, 2) * R(0, 1) - R(0, 1) * Dinv(2, 1) * R(0, 2) + R(0, 1) * Dinv(2, 2) * R(0, 1)
90   Записывает в (*dRdF)(0, 1) значение +R(0, 2) * Dinv(1, 1) * R(1, 2) - R(0, 2) * Dinv(1, 2) * R(1, 1) - R(0, 1) * Dinv(2, 1) * R(1, 2) + R(0, 1) * Dinv(2, 2) * R(1, 1)
91   Записывает в (*dRdF)(0, 2) значение +R(0, 2) * Dinv(1, 1) * R(2, 2) - R(0, 2) * Dinv(1, 2) * R(2, 1) - R(0, 1) * Dinv(2, 1) * R(2, 2) + R(0, 1) * Dinv(2, 2) * R(2, 1)
92   Записывает в (*dRdF)(0, 3) значение -R(0, 2) * Dinv(1, 0) * R(0, 2) + R(0, 2) * Dinv(1, 2) * R(0, 0) + R(0, 1) * Dinv(2, 0) * R(0, 2) - R(0, 1) * Dinv(2, 2) * R(0, 0)
93   Записывает в (*dRdF)(0, 4) значение -R(0, 2) * Dinv(1, 0) * R(1, 2) + R(0, 2) * Dinv(1, 2) * R(1, 0) + R(0, 1) * Dinv(2, 0) * R(1, 2) - R(0, 1) * Dinv(2, 2) * R(1, 0)
94   Записывает в (*dRdF)(0, 5) значение -R(0, 2) * Dinv(1, 0) * R(2, 2) + R(0, 2) * Dinv(1, 2) * R(2, 0) + R(0, 1) * Dinv(2, 0) * R(2, 2) - R(0, 1) * Dinv(2, 2) * R(2, 0)
95   Записывает в (*dRdF)(0, 6) значение +R(0, 2) * Dinv(1, 0) * R(0, 1) - R(0, 2) * Dinv(1, 1) * R(0, 0) - R(0, 1) * Dinv(2, 0) * R(0, 1) + R(0, 1) * Dinv(2, 1) * R(0, 0)
96   Записывает в (*dRdF)(0, 7) значение +R(0, 2) * Dinv(1, 0) * R(1, 1) - R(0, 2) * Dinv(1, 1) * R(1, 0) - R(0, 1) * Dinv(2, 0) * R(1, 1) + R(0, 1) * Dinv(2, 1) * R(1, 0)
97   Записывает в (*dRdF)(0, 8) значение +R(0, 2) * Dinv(1, 0) * R(2, 1) - R(0, 2) * Dinv(1, 1) * R(2, 0) - R(0, 1) * Dinv(2, 0) * R(2, 1) + R(0, 1) * Dinv(2, 1) * R(2, 0)
98   Записывает в (*dRdF)(1, 0) значение +R(1, 2) * Dinv(1, 1) * R(0, 2) - R(1, 2) * Dinv(1, 2) * R(0, 1) - R(1, 1) * Dinv(2, 1) * R(0, 2) + R(1, 1) * Dinv(2, 2) * R(0, 1)
99   Записывает в (*dRdF)(1, 1) значение +R(1, 2) * Dinv(1, 1) * R(1, 2) - R(1, 2) * Dinv(1, 2) * R(1, 1) - R(1, 1) * Dinv(2, 1) * R(1, 2) + R(1, 1) * Dinv(2, 2) * R(1, 1)
100   Записывает в (*dRdF)(1, 2) значение +R(1, 2) * Dinv(1, 1) * R(2, 2) - R(1, 2) * Dinv(1, 2) * R(2, 1) - R(1, 1) * Dinv(2, 1) * R(2, 2) + R(1, 1) * Dinv(2, 2) * R(2, 1)
101   Записывает в (*dRdF)(1, 3) значение -R(1, 2) * Dinv(1, 0) * R(0, 2) + R(1, 2) * Dinv(1, 2) * R(0, 0) + R(1, 1) * Dinv(2, 0) * R(0, 2) - R(1, 1) * Dinv(2, 2) * R(0, 0)
102   Записывает в (*dRdF)(1, 4) значение -R(1, 2) * Dinv(1, 0) * R(1, 2) + R(1, 2) * Dinv(1, 2) * R(1, 0) + R(1, 1) * Dinv(2, 0) * R(1, 2) - R(1, 1) * Dinv(2, 2) * R(1, 0)
103   Записывает в (*dRdF)(1, 5) значение -R(1, 2) * Dinv(1, 0) * R(2, 2) + R(1, 2) * Dinv(1, 2) * R(2, 0) + R(1, 1) * Dinv(2, 0) * R(2, 2) - R(1, 1) * Dinv(2, 2) * R(2, 0)
104   Записывает в (*dRdF)(1, 6) значение +R(1, 2) * Dinv(1, 0) * R(0, 1) - R(1, 2) * Dinv(1, 1) * R(0, 0) - R(1, 1) * Dinv(2, 0) * R(0, 1) + R(1, 1) * Dinv(2, 1) * R(0, 0)
105   Записывает в (*dRdF)(1, 7) значение +R(1, 2) * Dinv(1, 0) * R(1, 1) - R(1, 2) * Dinv(1, 1) * R(1, 0) - R(1, 1) * Dinv(2, 0) * R(1, 1) + R(1, 1) * Dinv(2, 1) * R(1, 0)
106   Записывает в (*dRdF)(1, 8) значение +R(1, 2) * Dinv(1, 0) * R(2, 1) - R(1, 2) * Dinv(1, 1) * R(2, 0) - R(1, 1) * Dinv(2, 0) * R(2, 1) + R(1, 1) * Dinv(2, 1) * R(2, 0)
107   Записывает в (*dRdF)(2, 0) значение +R(2, 2) * Dinv(1, 1) * R(0, 2) - R(2, 2) * Dinv(1, 2) * R(0, 1) - R(2, 1) * Dinv(2, 1) * R(0, 2) + R(2, 1) * Dinv(2, 2) * R(0, 1)
108   Записывает в (*dRdF)(2, 1) значение +R(2, 2) * Dinv(1, 1) * R(1, 2) - R(2, 2) * Dinv(1, 2) * R(1, 1) - R(2, 1) * Dinv(2, 1) * R(1, 2) + R(2, 1) * Dinv(2, 2) * R(1, 1)
109   Записывает в (*dRdF)(2, 2) значение +R(2, 2) * Dinv(1, 1) * R(2, 2) - R(2, 2) * Dinv(1, 2) * R(2, 1) - R(2, 1) * Dinv(2, 1) * R(2, 2) + R(2, 1) * Dinv(2, 2) * R(2, 1)
110   Записывает в (*dRdF)(2, 3) значение -R(2, 2) * Dinv(1, 0) * R(0, 2) + R(2, 2) * Dinv(1, 2) * R(0, 0) + R(2, 1) * Dinv(2, 0) * R(0, 2) - R(2, 1) * Dinv(2, 2) * R(0, 0)
111   Записывает в (*dRdF)(2, 4) значение -R(2, 2) * Dinv(1, 0) * R(1, 2) + R(2, 2) * Dinv(1, 2) * R(1, 0) + R(2, 1) * Dinv(2, 0) * R(1, 2) - R(2, 1) * Dinv(2, 2) * R(1, 0)
112   Записывает в (*dRdF)(2, 5) значение -R(2, 2) * Dinv(1, 0) * R(2, 2) + R(2, 2) * Dinv(1, 2) * R(2, 0) + R(2, 1) * Dinv(2, 0) * R(2, 2) - R(2, 1) * Dinv(2, 2) * R(2, 0)
113   Записывает в (*dRdF)(2, 6) значение +R(2, 2) * Dinv(1, 0) * R(0, 1) - R(2, 2) * Dinv(1, 1) * R(0, 0) - R(2, 1) * Dinv(2, 0) * R(0, 1) + R(2, 1) * Dinv(2, 1) * R(0, 0)
114   Записывает в (*dRdF)(2, 7) значение +R(2, 2) * Dinv(1, 0) * R(1, 1) - R(2, 2) * Dinv(1, 1) * R(1, 0) - R(2, 1) * Dinv(2, 0) * R(1, 1) + R(2, 1) * Dinv(2, 1) * R(1, 0)
115   Записывает в (*dRdF)(2, 8) значение +R(2, 2) * Dinv(1, 0) * R(2, 1) - R(2, 2) * Dinv(1, 1) * R(2, 0) - R(2, 1) * Dinv(2, 0) * R(2, 1) + R(2, 1) * Dinv(2, 1) * R(2, 0)
116   Записывает в (*dRdF)(3, 0) значение -R(0, 2) * Dinv(0, 1) * R(0, 2) + R(0, 2) * Dinv(0, 2) * R(0, 1) + R(0, 0) * Dinv(2, 1) * R(0, 2) - R(0, 0) * Dinv(2, 2) * R(0, 1)
117   Записывает в (*dRdF)(3, 1) значение -R(0, 2) * Dinv(0, 1) * R(1, 2) + R(0, 2) * Dinv(0, 2) * R(1, 1) + R(0, 0) * Dinv(2, 1) * R(1, 2) - R(0, 0) * Dinv(2, 2) * R(1, 1)
118   Записывает в (*dRdF)(3, 2) значение -R(0, 2) * Dinv(0, 1) * R(2, 2) + R(0, 2) * Dinv(0, 2) * R(2, 1) + R(0, 0) * Dinv(2, 1) * R(2, 2) - R(0, 0) * Dinv(2, 2) * R(2, 1)
119   Записывает в (*dRdF)(3, 3) значение +R(0, 2) * Dinv(0, 0) * R(0, 2) - R(0, 2) * Dinv(0, 2) * R(0, 0) - R(0, 0) * Dinv(2, 0) * R(0, 2) + R(0, 0) * Dinv(2, 2) * R(0, 0)
120   Записывает в (*dRdF)(3, 4) значение +R(0, 2) * Dinv(0, 0) * R(1, 2) - R(0, 2) * Dinv(0, 2) * R(1, 0) - R(0, 0) * Dinv(2, 0) * R(1, 2) + R(0, 0) * Dinv(2, 2) * R(1, 0)
121   Записывает в (*dRdF)(3, 5) значение +R(0, 2) * Dinv(0, 0) * R(2, 2) - R(0, 2) * Dinv(0, 2) * R(2, 0) - R(0, 0) * Dinv(2, 0) * R(2, 2) + R(0, 0) * Dinv(2, 2) * R(2, 0)
122   Записывает в (*dRdF)(3, 6) значение -R(0, 2) * Dinv(0, 0) * R(0, 1) + R(0, 2) * Dinv(0, 1) * R(0, 0) + R(0, 0) * Dinv(2, 0) * R(0, 1) - R(0, 0) * Dinv(2, 1) * R(0, 0)
123   Записывает в (*dRdF)(3, 7) значение -R(0, 2) * Dinv(0, 0) * R(1, 1) + R(0, 2) * Dinv(0, 1) * R(1, 0) + R(0, 0) * Dinv(2, 0) * R(1, 1) - R(0, 0) * Dinv(2, 1) * R(1, 0)
124   Записывает в (*dRdF)(3, 8) значение -R(0, 2) * Dinv(0, 0) * R(2, 1) + R(0, 2) * Dinv(0, 1) * R(2, 0) + R(0, 0) * Dinv(2, 0) * R(2, 1) - R(0, 0) * Dinv(2, 1) * R(2, 0)
125   Записывает в (*dRdF)(4, 0) значение -R(1, 2) * Dinv(0, 1) * R(0, 2) + R(1, 2) * Dinv(0, 2) * R(0, 1) + R(1, 0) * Dinv(2, 1) * R(0, 2) - R(1, 0) * Dinv(2, 2) * R(0, 1)
126   Записывает в (*dRdF)(4, 1) значение -R(1, 2) * Dinv(0, 1) * R(1, 2) + R(1, 2) * Dinv(0, 2) * R(1, 1) + R(1, 0) * Dinv(2, 1) * R(1, 2) - R(1, 0) * Dinv(2, 2) * R(1, 1)
127   Записывает в (*dRdF)(4, 2) значение -R(1, 2) * Dinv(0, 1) * R(2, 2) + R(1, 2) * Dinv(0, 2) * R(2, 1) + R(1, 0) * Dinv(2, 1) * R(2, 2) - R(1, 0) * Dinv(2, 2) * R(2, 1)
128   Записывает в (*dRdF)(4, 3) значение +R(1, 2) * Dinv(0, 0) * R(0, 2) - R(1, 2) * Dinv(0, 2) * R(0, 0) - R(1, 0) * Dinv(2, 0) * R(0, 2) + R(1, 0) * Dinv(2, 2) * R(0, 0)
129   Записывает в (*dRdF)(4, 4) значение +R(1, 2) * Dinv(0, 0) * R(1, 2) - R(1, 2) * Dinv(0, 2) * R(1, 0) - R(1, 0) * Dinv(2, 0) * R(1, 2) + R(1, 0) * Dinv(2, 2) * R(1, 0)
130   Записывает в (*dRdF)(4, 5) значение +R(1, 2) * Dinv(0, 0) * R(2, 2) - R(1, 2) * Dinv(0, 2) * R(2, 0) - R(1, 0) * Dinv(2, 0) * R(2, 2) + R(1, 0) * Dinv(2, 2) * R(2, 0)
131   Записывает в (*dRdF)(4, 6) значение -R(1, 2) * Dinv(0, 0) * R(0, 1) + R(1, 2) * Dinv(0, 1) * R(0, 0) + R(1, 0) * Dinv(2, 0) * R(0, 1) - R(1, 0) * Dinv(2, 1) * R(0, 0)
132   Записывает в (*dRdF)(4, 7) значение -R(1, 2) * Dinv(0, 0) * R(1, 1) + R(1, 2) * Dinv(0, 1) * R(1, 0) + R(1, 0) * Dinv(2, 0) * R(1, 1) - R(1, 0) * Dinv(2, 1) * R(1, 0)
133   Записывает в (*dRdF)(4, 8) значение -R(1, 2) * Dinv(0, 0) * R(2, 1) + R(1, 2) * Dinv(0, 1) * R(2, 0) + R(1, 0) * Dinv(2, 0) * R(2, 1) - R(1, 0) * Dinv(2, 1) * R(2, 0)
134   Записывает в (*dRdF)(5, 0) значение -R(2, 2) * Dinv(0, 1) * R(0, 2) + R(2, 2) * Dinv(0, 2) * R(0, 1) + R(2, 0) * Dinv(2, 1) * R(0, 2) - R(2, 0) * Dinv(2, 2) * R(0, 1)
135   Записывает в (*dRdF)(5, 1) значение -R(2, 2) * Dinv(0, 1) * R(1, 2) + R(2, 2) * Dinv(0, 2) * R(1, 1) + R(2, 0) * Dinv(2, 1) * R(1, 2) - R(2, 0) * Dinv(2, 2) * R(1, 1)
136   Записывает в (*dRdF)(5, 2) значение -R(2, 2) * Dinv(0, 1) * R(2, 2) + R(2, 2) * Dinv(0, 2) * R(2, 1) + R(2, 0) * Dinv(2, 1) * R(2, 2) - R(2, 0) * Dinv(2, 2) * R(2, 1)
137   Записывает в (*dRdF)(5, 3) значение +R(2, 2) * Dinv(0, 0) * R(0, 2) - R(2, 2) * Dinv(0, 2) * R(0, 0) - R(2, 0) * Dinv(2, 0) * R(0, 2) + R(2, 0) * Dinv(2, 2) * R(0, 0)
138   Записывает в (*dRdF)(5, 4) значение +R(2, 2) * Dinv(0, 0) * R(1, 2) - R(2, 2) * Dinv(0, 2) * R(1, 0) - R(2, 0) * Dinv(2, 0) * R(1, 2) + R(2, 0) * Dinv(2, 2) * R(1, 0)
139   Записывает в (*dRdF)(5, 5) значение +R(2, 2) * Dinv(0, 0) * R(2, 2) - R(2, 2) * Dinv(0, 2) * R(2, 0) - R(2, 0) * Dinv(2, 0) * R(2, 2) + R(2, 0) * Dinv(2, 2) * R(2, 0)
140   Записывает в (*dRdF)(5, 6) значение -R(2, 2) * Dinv(0, 0) * R(0, 1) + R(2, 2) * Dinv(0, 1) * R(0, 0) + R(2, 0) * Dinv(2, 0) * R(0, 1) - R(2, 0) * Dinv(2, 1) * R(0, 0)
141   Записывает в (*dRdF)(5, 7) значение -R(2, 2) * Dinv(0, 0) * R(1, 1) + R(2, 2) * Dinv(0, 1) * R(1, 0) + R(2, 0) * Dinv(2, 0) * R(1, 1) - R(2, 0) * Dinv(2, 1) * R(1, 0)
142   Записывает в (*dRdF)(5, 8) значение -R(2, 2) * Dinv(0, 0) * R(2, 1) + R(2, 2) * Dinv(0, 1) * R(2, 0) + R(2, 0) * Dinv(2, 0) * R(2, 1) - R(2, 0) * Dinv(2, 1) * R(2, 0)
143   Записывает в (*dRdF)(6, 0) значение +R(0, 1) * Dinv(0, 1) * R(0, 2) - R(0, 1) * Dinv(0, 2) * R(0, 1) - R(0, 0) * Dinv(1, 1) * R(0, 2) + R(0, 0) * Dinv(1, 2) * R(0, 1)
144   Записывает в (*dRdF)(6, 1) значение +R(0, 1) * Dinv(0, 1) * R(1, 2) - R(0, 1) * Dinv(0, 2) * R(1, 1) - R(0, 0) * Dinv(1, 1) * R(1, 2) + R(0, 0) * Dinv(1, 2) * R(1, 1)
145   Записывает в (*dRdF)(6, 2) значение +R(0, 1) * Dinv(0, 1) * R(2, 2) - R(0, 1) * Dinv(0, 2) * R(2, 1) - R(0, 0) * Dinv(1, 1) * R(2, 2) + R(0, 0) * Dinv(1, 2) * R(2, 1)
146   Записывает в (*dRdF)(6, 3) значение -R(0, 1) * Dinv(0, 0) * R(0, 2) + R(0, 1) * Dinv(0, 2) * R(0, 0) + R(0, 0) * Dinv(1, 0) * R(0, 2) - R(0, 0) * Dinv(1, 2) * R(0, 0)
147   Записывает в (*dRdF)(6, 4) значение -R(0, 1) * Dinv(0, 0) * R(1, 2) + R(0, 1) * Dinv(0, 2) * R(1, 0) + R(0, 0) * Dinv(1, 0) * R(1, 2) - R(0, 0) * Dinv(1, 2) * R(1, 0)
148   Записывает в (*dRdF)(6, 5) значение -R(0, 1) * Dinv(0, 0) * R(2, 2) + R(0, 1) * Dinv(0, 2) * R(2, 0) + R(0, 0) * Dinv(1, 0) * R(2, 2) - R(0, 0) * Dinv(1, 2) * R(2, 0)
149   Записывает в (*dRdF)(6, 6) значение +R(0, 1) * Dinv(0, 0) * R(0, 1) - R(0, 1) * Dinv(0, 1) * R(0, 0) - R(0, 0) * Dinv(1, 0) * R(0, 1) + R(0, 0) * Dinv(1, 1) * R(0, 0)
150   Записывает в (*dRdF)(6, 7) значение +R(0, 1) * Dinv(0, 0) * R(1, 1) - R(0, 1) * Dinv(0, 1) * R(1, 0) - R(0, 0) * Dinv(1, 0) * R(1, 1) + R(0, 0) * Dinv(1, 1) * R(1, 0)
151   Записывает в (*dRdF)(6, 8) значение +R(0, 1) * Dinv(0, 0) * R(2, 1) - R(0, 1) * Dinv(0, 1) * R(2, 0) - R(0, 0) * Dinv(1, 0) * R(2, 1) + R(0, 0) * Dinv(1, 1) * R(2, 0)
152   Записывает в (*dRdF)(7, 0) значение +R(1, 1) * Dinv(0, 1) * R(0, 2) - R(1, 1) * Dinv(0, 2) * R(0, 1) - R(1, 0) * Dinv(1, 1) * R(0, 2) + R(1, 0) * Dinv(1, 2) * R(0, 1)
153   Записывает в (*dRdF)(7, 1) значение +R(1, 1) * Dinv(0, 1) * R(1, 2) - R(1, 1) * Dinv(0, 2) * R(1, 1) - R(1, 0) * Dinv(1, 1) * R(1, 2) + R(1, 0) * Dinv(1, 2) * R(1, 1)
154   Записывает в (*dRdF)(7, 2) значение +R(1, 1) * Dinv(0, 1) * R(2, 2) - R(1, 1) * Dinv(0, 2) * R(2, 1) - R(1, 0) * Dinv(1, 1) * R(2, 2) + R(1, 0) * Dinv(1, 2) * R(2, 1)
155   Записывает в (*dRdF)(7, 3) значение -R(1, 1) * Dinv(0, 0) * R(0, 2) + R(1, 1) * Dinv(0, 2) * R(0, 0) + R(1, 0) * Dinv(1, 0) * R(0, 2) - R(1, 0) * Dinv(1, 2) * R(0, 0)
156   Записывает в (*dRdF)(7, 4) значение -R(1, 1) * Dinv(0, 0) * R(1, 2) + R(1, 1) * Dinv(0, 2) * R(1, 0) + R(1, 0) * Dinv(1, 0) * R(1, 2) - R(1, 0) * Dinv(1, 2) * R(1, 0)
157   Записывает в (*dRdF)(7, 5) значение -R(1, 1) * Dinv(0, 0) * R(2, 2) + R(1, 1) * Dinv(0, 2) * R(2, 0) + R(1, 0) * Dinv(1, 0) * R(2, 2) - R(1, 0) * Dinv(1, 2) * R(2, 0)
158   Записывает в (*dRdF)(7, 6) значение +R(1, 1) * Dinv(0, 0) * R(0, 1) - R(1, 1) * Dinv(0, 1) * R(0, 0) - R(1, 0) * Dinv(1, 0) * R(0, 1) + R(1, 0) * Dinv(1, 1) * R(0, 0)
159   Записывает в (*dRdF)(7, 7) значение +R(1, 1) * Dinv(0, 0) * R(1, 1) - R(1, 1) * Dinv(0, 1) * R(1, 0) - R(1, 0) * Dinv(1, 0) * R(1, 1) + R(1, 0) * Dinv(1, 1) * R(1, 0)
160   Записывает в (*dRdF)(7, 8) значение +R(1, 1) * Dinv(0, 0) * R(2, 1) - R(1, 1) * Dinv(0, 1) * R(2, 0) - R(1, 0) * Dinv(1, 0) * R(2, 1) + R(1, 0) * Dinv(1, 1) * R(2, 0)
161   Записывает в (*dRdF)(8, 0) значение +R(2, 1) * Dinv(0, 1) * R(0, 2) - R(2, 1) * Dinv(0, 2) * R(0, 1) - R(2, 0) * Dinv(1, 1) * R(0, 2) + R(2, 0) * Dinv(1, 2) * R(0, 1)
162   Записывает в (*dRdF)(8, 1) значение +R(2, 1) * Dinv(0, 1) * R(1, 2) - R(2, 1) * Dinv(0, 2) * R(1, 1) - R(2, 0) * Dinv(1, 1) * R(1, 2) + R(2, 0) * Dinv(1, 2) * R(1, 1)
163   Записывает в (*dRdF)(8, 2) значение +R(2, 1) * Dinv(0, 1) * R(2, 2) - R(2, 1) * Dinv(0, 2) * R(2, 1) - R(2, 0) * Dinv(1, 1) * R(2, 2) + R(2, 0) * Dinv(1, 2) * R(2, 1)
164   Записывает в (*dRdF)(8, 3) значение -R(2, 1) * Dinv(0, 0) * R(0, 2) + R(2, 1) * Dinv(0, 2) * R(0, 0) + R(2, 0) * Dinv(1, 0) * R(0, 2) - R(2, 0) * Dinv(1, 2) * R(0, 0)
165   Записывает в (*dRdF)(8, 4) значение -R(2, 1) * Dinv(0, 0) * R(1, 2) + R(2, 1) * Dinv(0, 2) * R(1, 0) + R(2, 0) * Dinv(1, 0) * R(1, 2) - R(2, 0) * Dinv(1, 2) * R(1, 0)
166   Записывает в (*dRdF)(8, 5) значение -R(2, 1) * Dinv(0, 0) * R(2, 2) + R(2, 1) * Dinv(0, 2) * R(2, 0) + R(2, 0) * Dinv(1, 0) * R(2, 2) - R(2, 0) * Dinv(1, 2) * R(2, 0)
167   Записывает в (*dRdF)(8, 6) значение +R(2, 1) * Dinv(0, 0) * R(0, 1) - R(2, 1) * Dinv(0, 1) * R(0, 0) - R(2, 0) * Dinv(1, 0) * R(0, 1) + R(2, 0) * Dinv(1, 1) * R(0, 0)
168   Записывает в (*dRdF)(8, 7) значение +R(2, 1) * Dinv(0, 0) * R(1, 1) - R(2, 1) * Dinv(0, 1) * R(1, 0) - R(2, 0) * Dinv(1, 0) * R(1, 1) + R(2, 0) * Dinv(1, 1) * R(1, 0)
169   Записывает в (*dRdF)(8, 8) значение +R(2, 1) * Dinv(0, 0) * R(2, 1) - R(2, 1) * Dinv(0, 1) * R(2, 0) - R(2, 0) * Dinv(1, 0) * R(2, 1) + R(2, 0) * Dinv(1, 1) * R(2, 0)
```

<a id="sym-487218"></a>

## TetConstraints::SetRestPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetConstraints.cpp, строка 177 · function

```
void TetConstraints::SetRestPose(const Eigen::Matrix<T,3,-1> & vertices,bool allowInvertedTets)
```

AST · строки 177–210

```
179 Объявляет — const int numTets = int(m_tets.cols());
180 Записывает в m_numVertices значение int(vertices.cols())
182 Вызывает m_invRestFrame.resize(size_t(numTets))
183 Вызывает m_sqrtRestVolume.resize(size_t(numTets))
185 Цикл — for (int t = 0; t < numTets; t++)
187   Объявляет — const int v[4] = { m_tets(0, t), m_tets(1, t), m_tets(2, t), m_tets(3, t) };
188   Объявляет — const Eigen::Vector3<T>& v0 = vertices.col(v[0]);
189   Объявляет — const Eigen::Vector3<T>& v1 = vertices.col(v[1]);
190   Объявляет — const Eigen::Vector3<T>& v2 = vertices.col(v[2]);
191   Объявляет — const Eigen::Vector3<T>& v3 = vertices.col(v[3]);
193   Объявляет — Eigen::Matrix<T, 3, 3> restFrame;
194   Записывает в restFrame.col(0) значение v1 - v0
195   Записывает в restFrame.col(1) значение v2 - v0
196   Записывает в restFrame.col(2) значение v3 - v0
198   Объявляет — const T restDet = restFrame.determinant();
199   Если (!allowInvertedTets && (restDet < T(1e-9)))
199     Вызывает CARBON_CRITICAL("Tet with tiny or even negative volume in the rest pose")
200   Записывает в m_sqrtRestVolume[t] значение sqrt(abs(restDet) / T(6.0))
201   Если (m_sqrtRestVolume[t] > 1e-12)
203     Записывает в m_invRestFrame[t] значение restFrame.inverse()
205   Иначе
207     Вызывает m_invRestFrame[t].setZero()
```

<a id="sym-487219"></a>

## TetConstraints::SetTetsMask

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetConstraints.cpp, строка 213 · function

```
void TetConstraints::SetTetsMask(const Eigen::Vector<int,-1> & mask)
```

AST · строки 213–221

```
215 Объявляет — const int numTets = int(m_tets.cols());
216 Если (static_cast<int>(mask.size()) != numTets)
218   Вызывает CARBON_CRITICAL("The mask should have one entry for each tet.")
220 Записывает в m_mask значение mask
```

<a id="sym-487220"></a>

## TetConstraints::EvaluateStrainCorotated

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetConstraints.cpp, строка 224 · function

```
DiffData<T> TetConstraints::EvaluateStrainCorotated(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight) const
```

AST · строки 224–305

```
226 Объявляет — const int numTets = int(m_tets.cols());
227 Если (vertices.Cols() != m_numVertices)
227   Вызывает CARBON_CRITICAL("Incorrect number of vertices")
228 Если (int(m_invRestFrame.size()) != numTets)
228   Вызывает CARBON_CRITICAL("Incorrect number of tets")
230 Объявляет — Vector<T> outputValue(numTets * 9);
231 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
232 Если (vertices.HasJacobian())
232   Вызывает triplets.reserve(size_t(numTets) * 36)
234 Объявляет — const T strainWeightSqrt = sqrt(strainWeight);
236 Цикл — for (int t = 0; t < numTets; t++)
238   Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[t] == 0))
238     Переходит к следующей итерации — continue;
240   Объявляет — const int v[4] = { m_tets(0, t), m_tets(1, t), m_tets(2, t), m_tets(3, t) };
241   Объявляет — const Eigen::Matrix<T, 3, 3> F = EvaluateDeformationGradient(vertices, v, t);
242   Объявляет — Eigen::Matrix<T, 9, 9> dRdF;
243   Объявляет — Eigen::Matrix<T, 3, 3> R;
244   Вызывает FtoR(F, R, vertices.HasJacobian() ? &dRdF : nullptr)
246   Объявляет — const T coefficient = strainWeightSqrt * m_sqrtRestVolume[t];
247   Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(outputValue.segment(9 * t, 9).data()) значение coefficient * (F - R)
249   Если (vertices.HasJacobian())
251     Объявляет — Eigen::Matrix<T, 9, 9> dResdF = Eigen::Matrix<T, 9, 9>::Identity() - dRdF;
253     Цикл — for (int i = 0; i < 3; i++) // dv1, dv2, dv3
255       Объявляет — Eigen::Matrix<T, 9, 3> dFdx = Eigen::Matrix<T, 9, 3>::Zero();
256       Цикл — for (int j = 0; j < 3; j++) // x, y, z
258         Цикл — for (int c = 0; c < 3; c++)
260           Записывает в dFdx(3 * j + c, c) значение coefficient * m_invRestFrame[t](i, j)
263       Объявляет — const Eigen::Matrix<T, 9, 3> dResdx = dResdF * dFdx;
264       Цикл — for (int k = 0; k < 9; k++) // x, y, z
266         Цикл — for (int c = 0; c < 3; c++)
268           Вызывает triplets.push_back(Eigen::Triplet<T>(9 * t + k, 3 * v[i + 1] + c, dResdx(k, c)))
274     Объявляет — const Eigen::Vector<T, 3> sum = Eigen::Matrix<T, 1, 3>(T(-1.0), T(-1.0), T(-1.0)) * coefficient * m_invRestFrame[t];
275     Объявляет — Eigen::Matrix<T, 9, 3> dFdx = Eigen::Matrix<T, 9, 3>::Zero();
276     Цикл — for (int j = 0; j < 3; j++) // x, y, z
278       Цикл — for (int c = 0; c < 3; c++)
280         Записывает в dFdx(3 * j + c, c) значение sum[j]
283     Объявляет — const Eigen::Matrix<T, 9, 3> dResdx = dResdF * dFdx;
284     Цикл — for (int k = 0; k < 9; k++) // x, y, z
286       Цикл — for (int c = 0; c < 3; c++)
288         Вызывает triplets.push_back(Eigen::Triplet<T>(9 * t + k, 3 * v[0] + c, dResdx(k, c)))
295 Объявляет — JacobianConstPtr<T> Jacobian;
297 Если (vertices.HasJacobian())
299   Объявляет — SparseMatrix<T> localJacobian(int(outputValue.size()), vertices.Size());
300   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
301   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
304 Возвращает DiffData<T>(std::move(outputValue), Jacobian)
```

<a id="sym-487221"></a>

## TetConstraints::SetupStrain

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetConstraints.cpp, строка 308 · function

```
void TetConstraints::SetupStrain(const Eigen::Matrix<T,3,-1> & vertices,const T strainWeight,VertexConstraintsExt<T,9,4> & vertexConstraints) const
```

AST · строки 308–368

```
310 Объявляет — const int numTets = (int)m_tets.cols();
311 Если ((int)vertices.cols() != m_numVertices)
311   Вызывает CARBON_CRITICAL("Incorrect number of vertices")
312 Если ((int)m_invRestFrame.size() != numTets)
312   Вызывает CARBON_CRITICAL("Incorrect number of tets")
314 Вызывает vertexConstraints.ResizeToFitAdditionalConstraints(numTets)
315 Объявляет — const T strainWeightSqrt = sqrt(strainWeight);
317 Объявляет — Eigen::Matrix<T, 9, 9> dRdF;
318 Объявляет — Eigen::Matrix<T, 3, 3> R;
319 Объявляет — Eigen::Matrix<T, 3, 3> currFrame;
320 Объявляет — Eigen::Vector<T, 9> residual;
321 Объявляет — Eigen::Matrix<T, 9, 3 * 4> jac;
322 Объявляет — Eigen::Matrix<T, 3, 3> F;
323 Объявляет — Eigen::Matrix<T, 9, 9> dResdF;
325 Цикл — for (int t = 0; t < numTets; t++)
327   Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[t] == 0))
327     Переходит к следующей итерации — continue;
329   Объявляет — const auto tet = m_tets.col(t);
330   Объявляет — const auto v0 = vertices.col(tet[0]);
331   Объявляет — const auto v1 = vertices.col(tet[1]);
332   Объявляет — const auto v2 = vertices.col(tet[2]);
333   Объявляет — const auto v3 = vertices.col(tet[3]);
335   Записывает в currFrame.col(0).noalias() значение v1 - v0
336   Записывает в currFrame.col(1).noalias() значение v2 - v0
337   Записывает в currFrame.col(2).noalias() значение v3 - v0
339   Записывает в F.noalias() значение currFrame * m_invRestFrame[t]
340   Вызывает FtoR(F, R, &dRdF)
342   Объявляет — const T coefficient = strainWeightSqrt * m_sqrtRestVolume[t];
343   Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(residual.data()).noalias() значение coefficient * (F - R)
344   Записывает в dResdF.noalias() значение Eigen::Matrix<T, 9, 9>::Identity() - dRdF
346   Вызывает jac.setZero()
348   Объявляет — const Eigen::RowVector3<T> sum = Eigen::RowVector3<T>(T(-1.0), T(-1.0), T(-1.0)) * coefficient * m_invRestFrame[t];
349   Цикл — for (int j = 0; j < 3; ++j)
351     Цикл — for (int k = 0; k < 3; ++k)
353       Обновляет jac.col(3 * 0 + k) операцией += с dResdF.col(3 * j + k) * sum[j]
356   Цикл — for (int i = 0; i < 3; ++i)
358     Цикл — for (int j = 0; j < 3; ++j)
360       Цикл — for (int k = 0; k < 3; ++k)
362         Обновляет jac.col(3 * (i + 1) + k).noalias() операцией += с dResdF.col(3 * j + k) * coefficient * m_invRestFrame[t](i, j)
366   Вызывает vertexConstraints.AddConstraint(tet, residual, jac)
```

<a id="sym-487222"></a>

## TetConstraints::EvaluateStrainLinearProjective

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetConstraints.cpp, строка 371 · function

```
DiffData<T> TetConstraints::EvaluateStrainLinearProjective(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight,ElasticityModel elModel,T minRange,T maxRange) const
```

AST · строки 371–468

```
378 Если (validElModels.find(elModel) == validElModels.end() )
379   Вызывает CARBON_CRITICAL("Incorrect elasticity model")
381 Объявляет — const int numTets = int(m_tets.cols());
382 Если (vertices.Cols() != m_numVertices)
382   Вызывает CARBON_CRITICAL("Incorrect number of vertices")
383 Если (int(m_invRestFrame.size()) != numTets)
383   Вызывает CARBON_CRITICAL("Incorrect number of tets")
385 Объявляет — Vector<T> outputValue(numTets * 9);
386 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
387 Если (vertices.HasJacobian())
387   Вызывает triplets.reserve(size_t(numTets) * 36)
389 Объявляет — const T strainWeightSqrt = sqrt(strainWeight);
391 Цикл — for (int t = 0; t < numTets; t++)
393   Объявляет — const int v[4] = { m_tets(0, t), m_tets(1, t), m_tets(2, t), m_tets(3, t) };
394   Объявляет — const Eigen::Matrix<T, 3, 3> F = EvaluateDeformationGradient(vertices, v, t);
395   Объявляет — Eigen::Matrix<T, 3, 3> Fdash;
396   Если (elModel == Corotated)
398     Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[t] == 0))
398       Переходит к следующей итерации — continue;
400     Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, 3, 3>> svd(F, Eigen::ComputeFullU | Eigen::ComputeFullV);
401     Объявляет — Eigen::Vector3<T> S;
402     Если ((minRange != T(1)) || (maxRange != T(1)))
404       Записывает в S значение svd.singularValues()
405       Записывает в S[0] значение std::clamp(S[0], minRange, maxRange)
406       Записывает в S[1] значение std::clamp(S[1], minRange, maxRange)
407       Записывает в S[2] значение std::clamp(S[2], minRange, maxRange)
409     Иначе
411       Записывает в S значение Eigen::Vector3<T>::Ones()
414     Если (F.determinant() < 0)
417       Записывает в S[2] значение -S[2]
420     Записывает в Fdash значение svd.matrixU() * S.asDiagonal() * svd.matrixV().transpose()
422   Иначе
422     Если (elModel == Linear)
424       Записывает в Fdash значение Eigen::Matrix<T, 3, 3>::Identity()
426     Иначе
428       Вызывает CARBON_CRITICAL("The provided material model is defined only for the projective strain")
431   Объявляет — const T coefficient = strainWeightSqrt * m_sqrtRestVolume[t];
432   Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(outputValue.segment(9 * t, 9).data()) значение coefficient * (F - Fdash)
434   Если (vertices.HasJacobian())
436     Цикл — for (int i = 0; i < 3; i++) // dv1, dv2, dv3
438       Цикл — for (int j = 0; j < 3; j++) // x, y, z
440         Цикл — for (int c = 0; c < 3; c++)
442           Вызывает triplets.push_back(Eigen::Triplet<T>(9 * t + 3 * j + c, 3 * v[i + 1] + c, coefficient * m_invRestFrame[t](i, j)))
447     Объявляет — const Eigen::Vector<T, 3> sum = Eigen::Matrix<T, 1, 3>(T(-1.0), T(-1.0), T(-1.0)) * coefficient * m_invRestFrame[t];
448     Цикл — for (int j = 0; j < 3; j++) // x, y, z
450       Цикл — for (int c = 0; c < 3; c++)
452         Вызывает triplets.push_back(Eigen::Triplet<T>(9 * t + 3 * j + c, 3 * v[0] + c, sum[j]))
458 Объявляет — JacobianConstPtr<T> Jacobian;
460 Если (vertices.HasJacobian())
462   Объявляет — SparseMatrix<T> localJacobian(int(outputValue.size()), vertices.Size());
463   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
464   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
467 Возвращает DiffData<T>(std::move(outputValue), Jacobian)
```

<a id="sym-487223"></a>

## TetConstraints::EvaluateVolumeLoss

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetConstraints.cpp, строка 471 · function

```
DiffData<T> TetConstraints::EvaluateVolumeLoss(const DiffDataMatrix<T,3,-1> & vertices,T volumeWeight) const
```

AST · строки 471–539

```
473 Объявляет — const int numTets = int(m_tets.cols());
474 Если (vertices.Cols() != m_numVertices)
474   Вызывает CARBON_CRITICAL("Incorrect number of vertices")
475 Если (int(m_invRestFrame.size()) != numTets)
475   Вызывает CARBON_CRITICAL("Incorrect number of tets")
477 Объявляет — Vector<T> outputValue(numTets);
478 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
479 Если (vertices.HasJacobian())
479   Вызывает triplets.reserve(size_t(numTets) * 36)
481 Объявляет — const T volumeWeightSqrt = sqrt(volumeWeight);
483 Цикл — for (int t = 0; t < numTets; t++)
485   Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[t] == 0))
485     Переходит к следующей итерации — continue;
487   Объявляет — const int v[4] = { m_tets(0, t), m_tets(1, t), m_tets(2, t), m_tets(3, t) };
488   Объявляет — const Eigen::Matrix<T, 3, 3> F = EvaluateDeformationGradient(vertices, v, t);
489   Объявляет — const T V = F.determinant();
491   Объявляет — const T coefficient = volumeWeightSqrt * m_sqrtRestVolume[t];
492   Записывает в outputValue[t] значение volumeWeightSqrt * m_sqrtRestVolume[t] * (V - T(1))
494   Если (vertices.HasJacobian())
496     Объявляет — Eigen::Matrix<T, 3, 3> dVdF;
497     Записывает в dVdF(0, 0) значение F(1, 1) * F(2, 2) - F(2, 1) * F(1, 2)
498     Записывает в dVdF(0, 1) значение F(2, 0) * F(1, 2) - F(1, 0) * F(2, 2)
499     Записывает в dVdF(0, 2) значение F(1, 0) * F(2, 1) - F(2, 0) * F(1, 1)
500     Записывает в dVdF(1, 0) значение F(2, 1) * F(0, 2) - F(0, 1) * F(2, 2)
501     Записывает в dVdF(1, 1) значение F(0, 0) * F(2, 2) - F(2, 0) * F(0, 2)
502     Записывает в dVdF(1, 2) значение F(2, 0) * F(0, 1) - F(0, 0) * F(2, 1)
503     Записывает в dVdF(2, 0) значение F(0, 1) * F(1, 2) - F(1, 1) * F(0, 2)
504     Записывает в dVdF(2, 1) значение F(1, 0) * F(0, 2) - F(0, 0) * F(1, 2)
505     Записывает в dVdF(2, 2) значение F(0, 0) * F(1, 1) - F(1, 0) * F(0, 1)
507     Цикл — for (int i = 0; i < 3; i++) // dv1, dv2, dv3
509       Цикл — for (int j = 0; j < 3; j++) // x, y, z
511         Цикл — for (int c = 0; c < 3; c++)
513           Вызывает triplets.push_back(Eigen::Triplet<T>(t, 3 * v[i + 1] + c, dVdF(c, j) * coefficient * m_invRestFrame[t](i, j)))
518     Объявляет — const Eigen::Vector<T, 3> sum = Eigen::Matrix<T, 1, 3>(T(-1.0), T(-1.0), T(-1.0)) * coefficient * m_invRestFrame[t];
519     Цикл — for (int j = 0; j < 3; j++) // x, y, z
521       Цикл — for (int c = 0; c < 3; c++)
523         Вызывает triplets.push_back(Eigen::Triplet<T>(t, 3 * v[0] + c, dVdF(c, j) * sum[j]))
529 Объявляет — JacobianConstPtr<T> Jacobian;
531 Если (vertices.HasJacobian())
533   Объявляет — SparseMatrix<T> localJacobian(int(outputValue.size()), vertices.Size());
534   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
535   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
538 Возвращает DiffData<T>(std::move(outputValue), Jacobian)
```

<a id="sym-487224"></a>

## TetConstraints::EvaluateVolumeLossProjective

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetConstraints.cpp, строка 542 · function

```
DiffData<T> TetConstraints::EvaluateVolumeLossProjective(const DiffDataMatrix<T,3,-1> & vertices,T volumeWeight,T minRange,T maxRange) const
```

AST · строки 542–632

```
548 Объявляет — const int numTets = int(m_tets.cols());
549 Если (vertices.Cols() != m_numVertices)
549   Вызывает CARBON_CRITICAL("Incorrect number of vertices")
550 Если (int(m_invRestFrame.size()) != numTets)
550   Вызывает CARBON_CRITICAL("Incorrect number of tets")
552 Объявляет — Vector<T> outputValue(numTets * 9);
553 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
554 Если (vertices.HasJacobian())
554   Вызывает triplets.reserve(size_t(numTets) * 36)
556 Объявляет — const T volumeWeightSqrt = sqrt(volumeWeight);
558 Цикл — for (int t = 0; t < numTets; t++)
560   Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[t] == 0))
560     Переходит к следующей итерации — continue;
562   Объявляет — const int v[4] = { m_tets(0, t), m_tets(1, t), m_tets(2, t), m_tets(3, t) };
563   Объявляет — const Eigen::Matrix<T, 3, 3> F = EvaluateDeformationGradient(vertices, v, t);
564   Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, 3, 3>> svd(F, Eigen::ComputeFullU | Eigen::ComputeFullV);
565   Объявляет — Eigen::Vector3<T> S = svd.singularValues();
567   Объявляет — constexpr int innerIterations = 4;
568   Объявляет — Eigen::Vector3<T> d = Eigen::Vector3<T>::Zero();
569   Цикл — for (int i = 0; i < innerIterations; ++i)
571     Объявляет — const T currentVolume = S[0] * S[1] * S[2];
573     Объявляет — T f = T(0);
574     Если ((minRange != T(0)) || (maxRange != T(0)))
578       Записывает в f значение currentVolume - clamp(currentVolume, minRange, maxRange)
580     Иначе
582       Записывает в f значение currentVolume - T(1)
584     Объявляет — Eigen::Vector3<T> g(S[1] * S[2], S[0] * S[2], S[0] * S[1]);
585     Записывает в d значение -((f - g.dot(d)) / g.dot(g)) * g
586     Записывает в S значение svd.singularValues() + d
588   Если (F.determinant() < 0)
591     Записывает в S[2] значение -S[2]
593   Объявляет — const Eigen::Matrix<T, 3, 3> Fdash = svd.matrixU() * S.asDiagonal() * svd.matrixV().transpose();
595   Объявляет — const T coefficient = volumeWeightSqrt * m_sqrtRestVolume[t];
596   Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(outputValue.segment(9 * t, 9).data()) значение coefficient * (F - Fdash)
598   Если (vertices.HasJacobian())
600     Цикл — for (int i = 0; i < 3; i++) // dv1, dv2, dv3
602       Цикл — for (int j = 0; j < 3; j++) // x, y, z
604         Цикл — for (int c = 0; c < 3; c++)
606           Вызывает triplets.push_back(Eigen::Triplet<T>(9 * t + 3 * j + c, 3 * v[i + 1] + c, coefficient * m_invRestFrame[t](i, j)))
611     Объявляет — const Eigen::Vector<T, 3> sum = Eigen::Matrix<T, 1, 3>(T(-1.0), T(-1.0), T(-1.0)) * coefficient * m_invRestFrame[t];
612     Цикл — for (int j = 0; j < 3; j++) // x, y, z
614       Цикл — for (int c = 0; c < 3; c++)
616         Вызывает triplets.push_back(Eigen::Triplet<T>(9 * t + 3 * j + c, 3 * v[0] + c, sum[j]))
622 Объявляет — JacobianConstPtr<T> Jacobian;
624 Если (vertices.HasJacobian())
626   Объявляет — SparseMatrix<T> localJacobian(int(outputValue.size()), vertices.Size());
627   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
628   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
631 Возвращает DiffData<T>(std::move(outputValue), Jacobian)
```

<a id="sym-487225"></a>

## TetConstraints::EvaluateDeformationGradient

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetConstraints.cpp, строка 635 · function

```
DiffDataMatrix<T,9,-1> TetConstraints::EvaluateDeformationGradient(const DiffDataMatrix<T,3,-1> & vertices,bool volumeWeighted,const std::vector<T> & perTetWeight) const
```

AST · строки 635–695

```
639 Объявляет — const int numTets = int(m_tets.cols());
640 Если (vertices.Cols() != m_numVertices)
640   Вызывает CARBON_CRITICAL("Incorrect number of vertices")
641 Если (int(m_invRestFrame.size()) != numTets)
641   Вызывает CARBON_CRITICAL("Incorrect number of tets")
643 Объявляет — Vector<T> outputValue(numTets * 9);
644 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
645 Если (vertices.HasJacobian())
645   Вызывает triplets.reserve(size_t(numTets) * 36)
647 Цикл — for (int t = 0; t < numTets; t++)
649   Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[t] == 0))
649     Переходит к следующей итерации — continue;
651   Объявляет — const int v[4] = { m_tets(0, t), m_tets(1, t), m_tets(2, t), m_tets(3, t) };
652   Объявляет — const Eigen::Matrix<T, 3, 3> F = EvaluateDeformationGradient(vertices, v, t);
654   Объявляет — T coefficient = volumeWeighted ? m_sqrtRestVolume[t] : T(1);
655   Если (static_cast<int>(perTetWeight.size()) == numTets)
657     Обновляет coefficient операцией *= с perTetWeight[t]
659   Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(outputValue.segment(9 * t, 9).data()) значение coefficient * F
661   Если (vertices.HasJacobian())
663     Цикл — for (int i = 0; i < 3; i++) // dv1, dv2, dv3
665       Цикл — for (int j = 0; j < 3; j++) // x, y, z
667         Цикл — for (int c = 0; c < 3; c++)
669           Вызывает triplets.push_back(Eigen::Triplet<T>(9 * t + 3 * j + c, 3 * v[i + 1] + c, coefficient * m_invRestFrame[t](i, j)))
674     Объявляет — const Eigen::Vector<T, 3> sum = Eigen::Matrix<T, 1, 3>(T(-1.0), T(-1.0), T(-1.0)) * coefficient * m_invRestFrame[t];
675     Цикл — for (int j = 0; j < 3; j++) // x, y, z
677       Цикл — for (int c = 0; c < 3; c++)
679         Вызывает triplets.push_back(Eigen::Triplet<T>(9 * t + 3 * j + c, 3 * v[0] + c, sum[j]))
685 Объявляет — JacobianConstPtr<T> Jacobian;
687 Если (vertices.HasJacobian())
689   Объявляет — SparseMatrix<T> localJacobian(int(outputValue.size()), vertices.Size());
690   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
691   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
694 Возвращает DiffDataMatrix<T, 9, -1>(9, numTets, DiffData<T>(std::move(outputValue), Jacobian))
```

<a id="sym-487226"></a>

## TetConstraints::EvaluateStrain

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetConstraints.cpp, строка 698 · function

```
DiffData<T> TetConstraints::EvaluateStrain(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight,ElasticityModel elModel) const
```

AST · строки 698–716

```
700 Если (validElModels.find(elModel) == validElModels.end())
701   Вызывает CARBON_CRITICAL("Incorrect elasticity model")
703 Если (elModel == NeoHookean)
705   Возвращает EvaluateStrainNH(vertices, strainWeight)
707 Иначе
707   Если (elModel == Corotated)
709     Возвращает EvaluateStrainCorotated(vertices, strainWeight)
711   Иначе
713     Вызывает CARBON_CRITICAL("The provided material model is defined only for the projective strain")
```

<a id="sym-487227"></a>

## TetConstraints::EvaluateStrainNH

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetConstraints.cpp, строка 719 · function

```
DiffData<T> TetConstraints::EvaluateStrainNH(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight) const
```

AST · строки 719–800

```
722 Объявляет — const int numTets = int(m_tets.cols());
723 Если (vertices.Cols() != m_numVertices)
723   Вызывает CARBON_CRITICAL("Incorrect number of vertices")
724 Если (int(m_invRestFrame.size()) != numTets)
724   Вызывает CARBON_CRITICAL("Incorrect number of tets")
726 Объявляет — Vector<T> outputValue(numTets);
727 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
728 Если (vertices.HasJacobian())
728   Вызывает triplets.reserve(size_t(numTets) * 36)
730 Объявляет — const T strainWeightSqrt = sqrt(strainWeight);
732 Цикл — for (int t = 0; t < numTets; t++)
734   Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[t] == 0))
734     Переходит к следующей итерации — continue;
736   Объявляет — const int v[4] = { m_tets(0, t), m_tets(1, t), m_tets(2, t), m_tets(3, t) };
737   Объявляет — const Eigen::Matrix<T, 3, 3> F = EvaluateDeformationGradient(vertices, v, t);
738   Объявляет — T trC = F.array().square().sum();
739   Объявляет — T sqrtTrC = std::sqrt(trC);
740   Объявляет — T invSqrtTrC = T(1) / sqrtTrC;
742   Объявляет — const T coefficient = strainWeightSqrt * m_sqrtRestVolume[t];
743   Записывает в outputValue[t] значение coefficient * (sqrtTrC - std::sqrt(T(3)))
745   Если (vertices.HasJacobian())
747     Объявляет — Eigen::Vector<T, 9> dtrCdF;
748     Цикл — for(int i = 0; i < 3; i++)
749       Цикл — for(int j = 0; j < 3; j++)
750         Записывает в dtrCdF(i * 3 + j) значение invSqrtTrC * F(j, i)
754     Цикл — for (int i = 0; i < 3; i++) // dv1, dv2, dv3
756       Объявляет — Eigen::Matrix<T, 9, 3> dFdx = Eigen::Matrix<T, 9, 3>::Zero();
757       Цикл — for (int j = 0; j < 3; j++) // x, y, z
759         Цикл — for (int c = 0; c < 3; c++)
761           Записывает в dFdx(3 * j + c, c) значение coefficient * m_invRestFrame[t](i, j)
764       Объявляет — const Eigen::Vector<T, 3> dWdx = dFdx.transpose() * dtrCdF;
765       Цикл — for (int c = 0; c < 3; c++)
767         Вызывает triplets.push_back(Eigen::Triplet<T>(t, 3 * v[i + 1] + c, dWdx(c)))
772     Объявляет — const Eigen::Vector<T, 3> sum = Eigen::Matrix<T, 1, 3>(T(-1.0), T(-1.0), T(-1.0)) * coefficient * m_invRestFrame[t];
773     Объявляет — Eigen::Matrix<T, 9, 3> dFdx = Eigen::Matrix<T, 9, 3>::Zero();
774     Цикл — for (int j = 0; j < 3; j++) // x, y, z
776       Цикл — for (int c = 0; c < 3; c++)
778         Записывает в dFdx(3 * j + c, c) значение sum[j]
781     Объявляет — const Eigen::Vector<T, 3> dWdx = dFdx.transpose() * dtrCdF;
782     Цикл — for (int c = 0; c < 3; c++)
784       Вызывает triplets.push_back(Eigen::Triplet<T>(t, 3 * v[0] + c, dWdx(c)))
790 Объявляет — JacobianConstPtr<T> Jacobian;
792 Если (vertices.HasJacobian())
794   Объявляет — SparseMatrix<T> localJacobian(int(outputValue.size()), vertices.Size());
795   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
796   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
799 Возвращает DiffData<T>(std::move(outputValue), Jacobian)
```

<a id="sym-487228"></a>

## TetConstraints::EvaluateStrainActivation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetConstraints.cpp, строка 803 · function

```
DiffData<T> TetConstraints::EvaluateStrainActivation(const DiffDataMatrix<T,3,-1> & vertices,const Eigen::Matrix<T,9,-1> & activations,const T strainWeight) const
```

AST · строки 803–901

```
808 Объявляет — const int numTets = int(m_tets.cols());
809 Если (vertices.Cols() != m_numVertices)
809   Вызывает CARBON_CRITICAL("Incorrect number of vertices")
810 Если (int(m_invRestFrame.size()) != numTets)
810   Вызывает CARBON_CRITICAL("Incorrect number of tets")
811 Если (int(activations.cols()) != numTets)
811   Вызывает CARBON_CRITICAL("Incorrect number of activations")
813 Объявляет — Vector<T> outputValue(numTets * 9);
814 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
815 Если (vertices.HasJacobian())
815   Вызывает triplets.reserve(size_t(numTets) * 36)
817 Объявляет — const T strainWeightSqrt = sqrt(strainWeight);
819 Цикл — for (int t = 0; t < numTets; t++)
821   Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[t] == 0))
821     Переходит к следующей итерации — continue;
823   Объявляет — const int v[4] = { m_tets(0, t), m_tets(1, t), m_tets(2, t), m_tets(3, t) };
824   Объявляет — const Eigen::Matrix<T, 3, 3> F = EvaluateDeformationGradient(vertices, v, t);
825   Объявляет — Eigen::Matrix<T, 9, 9> dRdF;
826   Объявляет — Eigen::Matrix<T, 3, 3> R;
827   Вызывает FtoR(F, R, vertices.HasJacobian() ? &dRdF : nullptr)
829   Объявляет — Eigen::Vector<T, 9> AVector = activations.col(t);
830   Объявляет — const Eigen::Matrix<T, 3, 3> A = Eigen::Map<Eigen::Matrix<T, 3, 3>>(AVector.data());
832   Объявляет — const T coefficient = strainWeightSqrt * m_sqrtRestVolume[t];
833   Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(outputValue.segment(9 * t, 9).data()) значение coefficient * (F - R * A)
835   Если (vertices.HasJacobian())
837     Цикл — for (int i = 0; i < 3; i++) // dv1, dv2, dv3
839       Объявляет — Eigen::Matrix<T, 9, 3> dFdx = Eigen::Matrix<T, 9, 3>::Zero();
840       Цикл — for (int j = 0; j < 3; j++) // x, y, z
842         Цикл — for (int c = 0; c < 3; c++)
844           Записывает в dFdx(3 * j + c, c) значение coefficient * m_invRestFrame[t](i, j)
847       Объявляет — Eigen::Matrix<T, 9, 3> dRdx = dRdF * dFdx;
848       Объявляет — Eigen::Matrix<T, 9, 3> dRdx_A;
849       Цикл — for(int m = 0; m < 3; m++)
850         Объявляет — const Eigen::Matrix<T, 3, 3>& dRdx_m = Eigen::Map<Eigen::Matrix<T, 3, 3>>(dRdx.col(m).data());
851         Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(dRdx_A.col(m).data()) значение dRdx_m * A
853       Объявляет — Eigen::Matrix<T, 9, 3> dResdx = dFdx - dRdx_A;
854       Цикл — for (int k = 0; k < 9; k++) // x, y, z
856         Цикл — for (int c = 0; c < 3; c++)
858           Вызывает triplets.push_back(Eigen::Triplet<T>(9 * t + k, 3 * v[i + 1] + c, dResdx(k, c)))
864     Объявляет — const Eigen::Vector<T, 3> sum = Eigen::Matrix<T, 1, 3>(T(-1.0), T(-1.0), T(-1.0)) * coefficient * m_invRestFrame[t];
865     Объявляет — Eigen::Matrix<T, 9, 3> dFdx = Eigen::Matrix<T, 9, 3>::Zero();
866     Цикл — for (int j = 0; j < 3; j++) // x, y, z
868       Цикл — for (int c = 0; c < 3; c++)
870         Записывает в dFdx(3 * j + c, c) значение sum[j]
873     Объявляет — Eigen::Matrix<T, 9, 3> dRdx = dRdF * dFdx;
874     Объявляет — Eigen::Matrix<T, 9, 3> dRdx_A;
875     Цикл — for(int m = 0; m < 3; m++)
876       Объявляет — const Eigen::Matrix<T, 3, 3>& dRdx_m = Eigen::Map<Eigen::Matrix<T, 3, 3>>(dRdx.col(m).data());
877       Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(dRdx_A.col(m).data()) значение dRdx_m * A
879     Объявляет — Eigen::Matrix<T, 9, 3> dResdx = dFdx - dRdx_A;
880     Цикл — for (int k = 0; k < 9; k++) // x, y, z
882       Цикл — for (int c = 0; c < 3; c++)
884         Вызывает triplets.push_back(Eigen::Triplet<T>(9 * t + k, 3 * v[0] + c, dResdx(k, c)))
891 Объявляет — JacobianConstPtr<T> Jacobian;
893 Если (vertices.HasJacobian())
895   Объявляет — SparseMatrix<T> localJacobian(int(outputValue.size()), vertices.Size());
896   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
897   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
900 Возвращает DiffData<T>(std::move(outputValue), Jacobian)
```

<a id="sym-487229"></a>

## TetConstraints::EvaluateDeformationGradientLossProjective

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetConstraints.cpp, строка 904 · function

```
DiffDataMatrix<T,9,-1> TetConstraints::EvaluateDeformationGradientLossProjective(const DiffDataMatrix<T,3,-1> & vertices,const Eigen::Matrix<T,9,-1> & targetGradients,bool volumeWeighted) const
```

AST · строки 904–938

```
909 Объявляет — const int numTets = int(m_tets.cols());
910 Если (vertices.Cols() != m_numVertices)
910   Вызывает CARBON_CRITICAL("Incorrect number of vertices")
911 Если (int(m_invRestFrame.size()) != numTets)
911   Вызывает CARBON_CRITICAL("Incorrect number of tets")
912 Если (int(targetGradients.cols()) != numTets)
912   Вызывает CARBON_CRITICAL("Incorrect number of target deformation gradients")
914 Объявляет — const DiffDataMatrix<T, 9, -1> currentGradientsDiffData = EvaluateDeformationGradient(vertices, volumeWeighted);
915 Объявляет — const Eigen::Matrix<T, 9, -1> currentGradients = currentGradientsDiffData.Matrix();
916 Объявляет — Eigen::Matrix<T, 9, -1> modifiedTargetGradients = targetGradients;
918 Цикл — for (int t = 0; t < numTets; t++)
920   Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[t] == 0))
920     Переходит к следующей итерации — continue;
922   Объявляет — Eigen::Matrix<T, 3, 3> FTarget, FCurr;
923   Записывает в Eigen::Map<Eigen::Vector<T, 9>>(FTarget.data()) значение targetGradients.col(t)
924   Записывает в Eigen::Map<Eigen::Vector<T, 9>>(FCurr.data()) значение currentGradients.col(t)
926   Если ( (FCurr.determinant() < 0) )
928     Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, 3, 3>> svd(FTarget, Eigen::ComputeFullU | Eigen::ComputeFullV);
929     Объявляет — Eigen::Vector3<T> S = svd.singularValues();
930     Записывает в S[2] значение -S[2]
932     Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(modifiedTargetGradients.col(t).data()) значение svd.matrixU() * S.asDiagonal() * svd.matrixV().transpose()
936 Объявляет — DiffDataMatrix<T, 9, -1> modifiedTargetGradientsDiffData(modifiedTargetGradients);
937 Возвращает currentGradientsDiffData - modifiedTargetGradientsDiffData
```

<a id="sym-487230"></a>

## TetConstraints::EvaluateGravityPotential

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetConstraints.cpp, строка 941 · function

```
DiffData<T> TetConstraints::EvaluateGravityPotential(const DiffDataMatrix<T,3,-1> & vertices,const T acceleration,const T density,const int hAxis) const
```

AST · строки 941–1001

```
948 Если (hAxis < 0 || hAxis >= 3)
950   Вызывает CARBON_CRITICAL("The height axis {} is out of bounds", hAxis)
953 Объявляет — const int NumPoints = static_cast<int>(vertices.Cols());
954 Объявляет — const int NumTets = static_cast<int>(m_tets.cols());
956 Объявляет — Eigen::Vector<T, -1> output = Eigen::Vector<T, -1>::Zero(NumPoints);
957 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
958 Если (vertices.HasJacobian())
960   Вызывает triplets.reserve(4 * NumTets + NumPoints)
963 Объявляет — const T sqrtDensity = std::sqrt(density);
964 Объявляет — const T sqrtAcceleration = std::sqrt(std::abs(acceleration));
965 Цикл — for (int i = 0; i < NumTets; ++i)
967   Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[i] == 0))
967     Переходит к следующей итерации — continue;
969   Объявляет — const T sqrtTetForce = m_sqrtRestVolume[i] * sqrtDensity * sqrtAcceleration;
971   Цикл — for (int k = 0; k < 4; ++k)
973     Объявляет — const T signedHeight = vertices.Matrix()(hAxis, m_tets(k, i));
974     Если (signedHeight > 0)
976       Объявляет — const T sqrtHeight = std::sqrt(signedHeight);
977       Обновляет output[m_tets(k, i)] операцией += с T(0.25) * sqrtTetForce * sqrtHeight
979       Если (vertices.HasJacobian())
981         Объявляет — const T f = T(0.125) /*T(0.5) * T(0.25)*/ * sqrtTetForce * (T(1) / sqrtHeight);
982         Вызывает triplets.push_back(Eigen::Triplet<T>(m_tets(k, i), m_tets(k, i) * 3 + 1, f))
992 Объявляет — JacobianConstPtr<T> Jacobian;
993 Если (vertices.HasJacobian())
995   Объявляет — SparseMatrix<T> localJacobian(NumPoints, 3 * NumPoints);
996   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
997   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
1000 Возвращает DiffData<T>(std::move(output), Jacobian)
```

<a id="sym-487231"></a>

## TetConstraints::EvaluateCauchyGreenStrainTensor

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetConstraints.cpp, строка 1004 · function

```
Eigen::VectorX<T> TetConstraints::EvaluateCauchyGreenStrainTensor(const DiffDataMatrix<T,3,-1> & vertices) const
```

AST · строки 1004–1027

```
1007 Объявляет — const int numTets = int(m_tets.cols());
1008 Если (vertices.Cols() != m_numVertices)
1008   Вызывает CARBON_CRITICAL("Incorrect number of vertices")
1009 Если (int(m_invRestFrame.size()) != numTets)
1009   Вызывает CARBON_CRITICAL("Incorrect number of tets")
1011 Объявляет — Vector<T> outputValue(numTets * 9);
1012 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
1013 Если (vertices.HasJacobian())
1013   Вызывает triplets.reserve(size_t(numTets) * 36)
1015 Цикл — for (int t = 0; t < numTets; t++)
1017   Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[t] == 0))
1017     Переходит к следующей итерации — continue;
1019   Объявляет — const int v[4] = { m_tets(0, t), m_tets(1, t), m_tets(2, t), m_tets(3, t) };
1020   Объявляет — const Eigen::Matrix<T, 3, 3> F = EvaluateDeformationGradient(vertices, v, t);
1021   Объявляет — const T coefficient = m_sqrtRestVolume[t];
1022   Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(outputValue.segment(9 * t, 9).data()) значение coefficient * T(0.5) * (F.transpose() * F - Eigen::Matrix<T, 3, 3>::Identity(3, 3))
1026 Возвращает outputValue
```

<a id="sym-487232"></a>

## TetConstraints::EvaluateDeformationGradient

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetConstraints.cpp, строка 1030 · function

```
Eigen::Matrix<T,3,3> TetConstraints::EvaluateDeformationGradient(const DiffDataMatrix<T,3,-1> & vertices,const int * v,const int t) const
```

AST · строки 1030–1043

```
1032 Объявляет — const Eigen::Vector3<T>& v0 = vertices.Matrix().col(v[0]);
1033 Объявляет — const Eigen::Vector3<T>& v1 = vertices.Matrix().col(v[1]);
1034 Объявляет — const Eigen::Vector3<T>& v2 = vertices.Matrix().col(v[2]);
1035 Объявляет — const Eigen::Vector3<T>& v3 = vertices.Matrix().col(v[3]);
1037 Объявляет — Eigen::Matrix<T, 3, 3> currFrame;
1038 Записывает в currFrame.col(0) значение v1 - v0
1039 Записывает в currFrame.col(1) значение v2 - v0
1040 Записывает в currFrame.col(2) значение v3 - v0
1042 Возвращает currFrame * m_invRestFrame[t]
```

<a id="sym-487233"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetMesh.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 7–16

```
12 Объявляет — Eigen::Matrix<double, 3, -1> vertices;
13 Вызывает TITAN_NAMESPACE::npy::LoadMatrixFromNpy(vertices_fname, vertices)
14 Записывает в m_vertices значение vertices.template cast<T>()
15 Вызывает TITAN_NAMESPACE::npy::LoadMatrixFromNpy(tets_fname, m_tets)
```

<a id="sym-487234"></a>

## TetMesh::SaveToNPY

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetMesh.cpp, строка 19 · function

```
void TetMesh::SaveToNPY(std::string vertices_fname,std::string tets_fname) const
```

AST · строки 19–23

```
21 Вызывает TITAN_NAMESPACE::npy::SaveMatrixAsNpy(vertices_fname, m_vertices.template cast<double>().eval())
22 Вызывает TITAN_NAMESPACE::npy::SaveMatrixAsNpy(tets_fname, m_tets)
```

<a id="sym-487235"></a>

## TetMesh::BoundingBox

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetMesh.cpp, строка 26 · function

```
void TetMesh::BoundingBox(Eigen::Vector3<T> & bbmin,Eigen::Vector3<T> & bbmax) const
```

AST · строки 26–36

```
28 Объявляет — const int numVertices = NumVertices();
29 Если (!numVertices)
31   Вызывает CARBON_CRITICAL("Bounding box of empty mesh is undefined")
34 Записывает в bbmin значение m_vertices.rowwise().minCoeff()
35 Записывает в bbmax значение m_vertices.rowwise().maxCoeff()
```

<a id="sym-487236"></a>

## TetMesh::CropByPlane

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetMesh.cpp, строка 39 · function

```
void TetMesh::CropByPlane(std::vector<bool> & tetMask,const Eigen::Vector<T,3> & normal,T offset) const
```

AST · строки 39–54

```
41 Объявляет — const size_t numTets = NumTets();
42 Если (tetMask.size() != numTets)
42   Вызывает CARBON_CRITICAL("Wrong size of tetMask")
44 Цикл — for (size_t t = 0; t < numTets; t++)
46   Объявляет — const int v[4] = { m_tets(0, t), m_tets(1, t), m_tets(2, t), m_tets(3, t) };
48   Цикл — for (int c = 0; c < 4; c++)
50     Объявляет — const T dp = m_vertices.col(v[c]).dot(normal);
51     Если (dp < offset)
51       Записывает в tetMask[t] значение false
```

<a id="sym-487237"></a>

## TetMesh::FullVisualizationMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetMesh.cpp, строка 57 · function

```
void TetMesh::FullVisualizationMesh(Eigen::Matrix<T,3,-1> & visVertices,Eigen::Matrix<int,3,-1> & visTriangles) const
```

AST · строки 57–97

```
59 Объявляет — const int numTets = NumTets();
61 Вызывает visVertices.resize(3, numTets * 12)
62 Вызывает visTriangles.resize(3, numTets * 4)
64 Цикл — for (int t = 0; t < numTets; t++)
66   Объявляет — const int vID0 = m_tets(0, t);
67   Объявляет — const int vID1 = m_tets(1, t);
68   Объявляет — const int vID2 = m_tets(2, t);
69   Объявляет — const int vID3 = m_tets(3, t);
72   Записывает в visVertices.col(12 * t + 0) значение m_vertices.col(vID0)
73   Записывает в visVertices.col(12 * t + 1) значение m_vertices.col(vID2)
74   Записывает в visVertices.col(12 * t + 2) значение m_vertices.col(vID1)
77   Записывает в visVertices.col(12 * t + 3) значение m_vertices.col(vID0)
78   Записывает в visVertices.col(12 * t + 4) значение m_vertices.col(vID1)
79   Записывает в visVertices.col(12 * t + 5) значение m_vertices.col(vID3)
82   Записывает в visVertices.col(12 * t + 6) значение m_vertices.col(vID0)
83   Записывает в visVertices.col(12 * t + 7) значение m_vertices.col(vID3)
84   Записывает в visVertices.col(12 * t + 8) значение m_vertices.col(vID2)
87   Записывает в visVertices.col(12 * t + 9) значение m_vertices.col(vID1)
88   Записывает в visVertices.col(12 * t + 10) значение m_vertices.col(vID2)
89   Записывает в visVertices.col(12 * t + 11) значение m_vertices.col(vID3)
92   Записывает в visTriangles.col(4 * t + 0) значение Eigen::Vector3i(12 * t + 0, 12 * t + 1, 12 * t + 2)
93   Записывает в visTriangles.col(4 * t + 1) значение Eigen::Vector3i(12 * t + 3, 12 * t + 4, 12 * t + 5)
94   Записывает в visTriangles.col(4 * t + 2) значение Eigen::Vector3i(12 * t + 6, 12 * t + 7, 12 * t + 8)
95   Записывает в visTriangles.col(4 * t + 3) значение Eigen::Vector3i(12 * t + 9, 12 * t + 10, 12 * t + 11)
```

<a id="sym-487238"></a>

## Tuple3iHash::operator ()

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetMesh.cpp, строка 103 · function

```
std::size_t Tuple3iHash::operator ()(const Tuple3i & p) const
```

AST · строки 103–109

```
105 Объявляет — auto h1 = std::hash<int>{}(std::get<0>(p));
106 Объявляет — auto h2 = std::hash<int>{}(std::get<1>(p));
107 Объявляет — auto h3 = std::hash<int>{}(std::get<2>(p));
108 Возвращает h1 ^ h2 ^ h3
```

<a id="sym-487239"></a>

## TetMesh::BoundaryTets

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetMesh.cpp, строка 115 · function

```
std::vector<int> TetMesh::BoundaryTets() const
```

AST · строки 115–162

```
117 Объявляет — const size_t numTets = NumTets();
118 Объявляет — TriMapType triangleCnt;
119 Вызывает triangleCnt.reserve(numTets * 4)
121 Объявляет — auto createSortedTuple = [](int a, int b, int c) { if (a > b) { std::swap(a, b); } if (a > c) { std::swap(a, c); } if (b > c) { std::swap(b, c); } return Tuple3i(a, b, c); };
129 Цикл — for (size_t t = 0; t < numTets; t++)
131   Объявляет — const int v0 = m_tets(0, t);
132   Объявляет — const int v1 = m_tets(1, t);
133   Объявляет — const int v2 = m_tets(2, t);
134   Объявляет — const int v3 = m_tets(3, t);
136   Операция — triangleCnt[createSortedTuple(v0, v2, v1)]++
137   Операция — triangleCnt[createSortedTuple(v0, v1, v3)]++
138   Операция — triangleCnt[createSortedTuple(v0, v3, v2)]++
139   Операция — triangleCnt[createSortedTuple(v1, v2, v3)]++
143 Объявляет — std::vector<int> boundaryTets;
144 Цикл — for (size_t t = 0; t < numTets; t++)
146   Объявляет — bool hasBoundaryTriangle = false;
147   Объявляет — const int v0 = m_tets(0, t);
148   Объявляет — const int v1 = m_tets(1, t);
149   Объявляет — const int v2 = m_tets(2, t);
150   Объявляет — const int v3 = m_tets(3, t);
152   Если (triangleCnt[createSortedTuple(v0, v2, v1)] == 1)
152     Записывает в hasBoundaryTriangle значение true
153   Если (triangleCnt[createSortedTuple(v0, v1, v3)] == 1)
153     Записывает в hasBoundaryTriangle значение true
154   Если (triangleCnt[createSortedTuple(v0, v3, v2)] == 1)
154     Записывает в hasBoundaryTriangle значение true
155   Если (triangleCnt[createSortedTuple(v1, v2, v3)] == 1)
155     Записывает в hasBoundaryTriangle значение true
156   Если (hasBoundaryTriangle)
158     Вызывает boundaryTets.push_back((int)t)
161 Возвращает boundaryTets
```

<a id="sym-487240"></a>

## TetMesh::BoundaryTets::__anon6d4c7a0a0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetMesh.cpp, строка 121 · function

```
TetMesh::BoundaryTets::__anon6d4c7a0a0102(int a, int b, int c)
```

Лямбда AST · строки 121–126

```
121 Захват лямбды — []
122 Если (a > b)
122   Вызывает std::swap(a, b)
123 Если (a > c)
123   Вызывает std::swap(a, c)
124 Если (b > c)
124   Вызывает std::swap(b, c)
125 Возвращает Tuple3i(a, b, c)
```

<a id="sym-487241"></a>

## TetMesh::BoundaryMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetMesh.cpp, строка 165 · function

```
void TetMesh::BoundaryMesh(Eigen::Matrix<T,3,-1> & visVertices,Eigen::Matrix<int,3,-1> & visTriangles,std::vector<bool> * tetPresent) const
```

AST · строки 165–227

```
167 Объявляет — const size_t numTets = NumTets();
168 Если (tetPresent && (tetPresent->size() != numTets))
168   Вызывает CARBON_CRITICAL("Incorrect size of tetPresent")
169 Объявляет — TriMapType triangleCnt;
170 Вызывает triangleCnt.reserve(numTets * 4)
172 Объявляет — auto createSortedTuple = [](int a, int b, int c) { if (a > b) { std::swap(a, b); } if (a > c) { std::swap(a, c); } if (b > c) { std::swap(b, c); } return Tuple3i(a, b, c); };
180 Цикл — for (size_t t = 0; t < numTets; t++)
182   Если (tetPresent && !(*tetPresent)[t])
182     Переходит к следующей итерации — continue;
184   Объявляет — const int v0 = m_tets(0, t);
185   Объявляет — const int v1 = m_tets(1, t);
186   Объявляет — const int v2 = m_tets(2, t);
187   Объявляет — const int v3 = m_tets(3, t);
189   Операция — triangleCnt[createSortedTuple(v0, v2, v1)]++
190   Операция — triangleCnt[createSortedTuple(v0, v1, v3)]++
191   Операция — triangleCnt[createSortedTuple(v0, v3, v2)]++
192   Операция — triangleCnt[createSortedTuple(v1, v2, v3)]++
196 Объявляет — std::vector<Tuple3i> boundary_tri;
197 Цикл — for (size_t t = 0; t < numTets; t++)
199   Если (tetPresent && !(*tetPresent)[t])
199     Переходит к следующей итерации — continue;
201   Объявляет — const int v0 = m_tets(0, t);
202   Объявляет — const int v1 = m_tets(1, t);
203   Объявляет — const int v2 = m_tets(2, t);
204   Объявляет — const int v3 = m_tets(3, t);
206   Если (triangleCnt[createSortedTuple(v0, v2, v1)] == 1)
206     Вызывает boundary_tri.push_back(Tuple3i(v0, v2, v1))
207   Если (triangleCnt[createSortedTuple(v0, v1, v3)] == 1)
207     Вызывает boundary_tri.push_back(Tuple3i(v0, v1, v3))
208   Если (triangleCnt[createSortedTuple(v0, v3, v2)] == 1)
208     Вызывает boundary_tri.push_back(Tuple3i(v0, v3, v2))
209   Если (triangleCnt[createSortedTuple(v1, v2, v3)] == 1)
209     Вызывает boundary_tri.push_back(Tuple3i(v1, v2, v3))
211 Объявляет — const size_t numVisTriangles = boundary_tri.size();
213 Вызывает visVertices.resize(3, numVisTriangles * 3)
214 Вызывает visTriangles.resize(3, numVisTriangles)
215 Цикл — for (size_t t = 0; t < numVisTriangles; t++)
217   Объявляет — const int v0 = std::get<0>(boundary_tri[t]);
218   Объявляет — const int v1 = std::get<1>(boundary_tri[t]);
219   Объявляет — const int v2 = std::get<2>(boundary_tri[t]);
221   Записывает в visVertices.col(3 * t + 0) значение m_vertices.col(v0)
222   Записывает в visVertices.col(3 * t + 1) значение m_vertices.col(v1)
223   Записывает в visVertices.col(3 * t + 2) значение m_vertices.col(v2)
225   Записывает в visTriangles.col(t) значение Eigen::Vector3i(int(3 * t), int(3 * t + 1), int(3 * t + 2))
```

<a id="sym-487242"></a>

## TetMesh::BoundaryMesh::__anon6d4c7a0a0202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetMesh.cpp, строка 172 · function

```
TetMesh::BoundaryMesh::__anon6d4c7a0a0202(int a, int b, int c)
```

Лямбда AST · строки 172–177

```
172 Захват лямбды — []
173 Если (a > b)
173   Вызывает std::swap(a, b)
174 Если (a > c)
174   Вызывает std::swap(a, c)
175 Если (b > c)
175   Вызывает std::swap(b, c)
176 Возвращает Tuple3i(a, b, c)
```

<a id="sym-487243"></a>

## TetMesh::BoundaryMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetMesh.cpp, строка 230 · function

```
void TetMesh::BoundaryMesh(Eigen::Matrix<int,3,-1> & visTriangles,std::vector<bool> * tetPresent) const
```

AST · строки 230–286

```
232 Объявляет — const size_t numTets = NumTets();
233 Если (tetPresent && (tetPresent->size() != numTets))
233   Вызывает CARBON_CRITICAL("Incorrect size of tetPresent")
234 Объявляет — TriMapType triangleCnt;
235 Вызывает triangleCnt.reserve(numTets * 4)
237 Объявляет — auto createSortedTuple = [](int a, int b, int c) { if (a > b) { std::swap(a, b); } if (a > c) { std::swap(a, c); } if (b > c) { std::swap(b, c); } return Tuple3i(a, b, c); };
245 Цикл — for (size_t t = 0; t < numTets; t++)
247   Если (tetPresent && !(*tetPresent)[t])
247     Переходит к следующей итерации — continue;
249   Объявляет — const int v0 = m_tets(0, t);
250   Объявляет — const int v1 = m_tets(1, t);
251   Объявляет — const int v2 = m_tets(2, t);
252   Объявляет — const int v3 = m_tets(3, t);
254   Операция — triangleCnt[createSortedTuple(v0, v2, v1)]++
255   Операция — triangleCnt[createSortedTuple(v0, v1, v3)]++
256   Операция — triangleCnt[createSortedTuple(v0, v3, v2)]++
257   Операция — triangleCnt[createSortedTuple(v1, v2, v3)]++
261 Объявляет — std::vector<Tuple3i> boundary_tri;
262 Цикл — for (size_t t = 0; t < numTets; t++)
264   Если (tetPresent && !(*tetPresent)[t])
264     Переходит к следующей итерации — continue;
266   Объявляет — const int v0 = m_tets(0, t);
267   Объявляет — const int v1 = m_tets(1, t);
268   Объявляет — const int v2 = m_tets(2, t);
269   Объявляет — const int v3 = m_tets(3, t);
271   Если (triangleCnt[createSortedTuple(v0, v2, v1)] == 1)
271     Вызывает boundary_tri.push_back(Tuple3i(v0, v2, v1))
272   Если (triangleCnt[createSortedTuple(v0, v1, v3)] == 1)
272     Вызывает boundary_tri.push_back(Tuple3i(v0, v1, v3))
273   Если (triangleCnt[createSortedTuple(v0, v3, v2)] == 1)
273     Вызывает boundary_tri.push_back(Tuple3i(v0, v3, v2))
274   Если (triangleCnt[createSortedTuple(v1, v2, v3)] == 1)
274     Вызывает boundary_tri.push_back(Tuple3i(v1, v2, v3))
276 Объявляет — const size_t numVisTriangles = boundary_tri.size();
278 Вызывает visTriangles.resize(3, numVisTriangles)
279 Цикл — for (size_t t = 0; t < numVisTriangles; t++)
281   Объявляет — const int v0 = std::get<0>(boundary_tri[t]);
282   Объявляет — const int v1 = std::get<1>(boundary_tri[t]);
283   Объявляет — const int v2 = std::get<2>(boundary_tri[t]);
284   Записывает в visTriangles.col(t) значение Eigen::Vector3i(v0, v1, v2)
```

<a id="sym-487244"></a>

## TetMesh::BoundaryMesh::__anon6d4c7a0a0302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetMesh.cpp, строка 237 · function

```
TetMesh::BoundaryMesh::__anon6d4c7a0a0302(int a, int b, int c)
```

Лямбда AST · строки 237–242

```
237 Захват лямбды — []
238 Если (a > b)
238   Вызывает std::swap(a, b)
239 Если (a > c)
239   Вызывает std::swap(a, c)
240 Если (b > c)
240   Вызывает std::swap(b, c)
241 Возвращает Tuple3i(a, b, c)
```

<a id="sym-487245"></a>

## TetMesh::TetVolumes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetMesh.cpp, строка 289 · function

```
Eigen::VectorX<T> TetMesh::TetVolumes() const
```

AST · строки 289–309

```
291 Объявляет — const size_t numTets = NumTets();
292 Объявляет — Eigen::VectorX<T> volumes(numTets);
293 Цикл — for (size_t t = 0; t < numTets; t++)
295   Объявляет — const Eigen::Vector3<T>& v0 = m_vertices.col(m_tets(0, t));
296   Объявляет — const Eigen::Vector3<T>& v1 = m_vertices.col(m_tets(1, t));
297   Объявляет — const Eigen::Vector3<T>& v2 = m_vertices.col(m_tets(2, t));
298   Объявляет — const Eigen::Vector3<T>& v3 = m_vertices.col(m_tets(3, t));
300   Объявляет — Eigen::Matrix<T, 3, 3> restFrame;
301   Записывает в restFrame.col(0) значение v1 - v0
302   Записывает в restFrame.col(1) значение v2 - v0
303   Записывает в restFrame.col(2) значение v3 - v0
305   Записывает в volumes[t] значение restFrame.determinant() / T(6.0)
308 Возвращает volumes
```

<a id="sym-487246"></a>

## TetMesh::TetVolumeStatistics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TetMesh.cpp, строка 312 · function

```
void TetMesh::TetVolumeStatistics(T & minVol,T & avgVol,T & maxVol,bool absValue) const
```

AST · строки 312–319

```
314 Объявляет — Eigen::VectorX<T> volumes = TetVolumes();
315 Если (absValue)
315   Записывает в volumes значение volumes.cwiseAbs()
316 Записывает в minVol значение volumes.minCoeff()
317 Записывает в maxVol значение volumes.maxCoeff()
318 Записывает в avgVol значение volumes.mean()
```

<a id="sym-487247"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TriangleBending.cpp, строка 9 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Выполняет присваивание m_triangles из triangles. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 9–12

```
12 Записывает в m_triangles значение triangles
```

<a id="sym-487248"></a>

## TriangleBending::SetRestPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TriangleBending.cpp, строка 16 · function

```
void TriangleBending::SetRestPose(const Eigen::Matrix<T,3,-1> & vertices)
```

AST · строки 16–148

```
18 Записывает в m_numVertices значение int(vertices.cols())
21 Цикл — for (int i = 0; i < int(m_triangles.cols()); i++)
23   Объявляет — const int vID0 = m_triangles(0, i);
24   Объявляет — const int vID1 = m_triangles(1, i);
25   Объявляет — const int vID2 = m_triangles(2, i);
26   Объявляет — const Eigen::Vector3<T>& v0 = vertices.col(vID0);
27   Объявляет — const Eigen::Vector3<T>& v1 = vertices.col(vID1);
28   Объявляет — const Eigen::Vector3<T>& v2 = vertices.col(vID2);
29   Если ((v1 - v0).cross(v2 - v0).norm() <= T(1e-10))
31     Вызывает CARBON_CRITICAL("Bending energy is not possible if triangles have degenerate triangles.")
34   Если ((vID0 < 0) || (vID0 >= m_numVertices) || (vID1 < 0) || (vID1 >= m_numVertices) || (vID2 < 0) || (vID2 > m_numVertices))
36     Вызывает CARBON_CRITICAL("Triangle index out of boudns.")
41 Операция — typedef std::pair<int, int> HalfEdge;
43 Объявляет — std::map<HalfEdge, int> halfEdgeMapping;
44 Цикл — for (int i = 0; i < int(m_triangles.cols()); i++)
46   Объявляет — const int vID0 = m_triangles(0, i);
47   Объявляет — const int vID1 = m_triangles(1, i);
48   Объявляет — const int vID2 = m_triangles(2, i);
49   Записывает в halfEdgeMapping[HalfEdge(vID0, vID1)] значение vID2
50   Записывает в halfEdgeMapping[HalfEdge(vID1, vID2)] значение vID0
51   Записывает в halfEdgeMapping[HalfEdge(vID2, vID0)] значение vID1
55 Объявляет — int numConstraints = 0;
57 Перебор — for (auto&& edgeToVertex : halfEdgeMapping)
59   Объявляет — const int vID0 = edgeToVertex.first.first;
60   Объявляет — const int vID1 = edgeToVertex.first.second;
62   Если (vID0 < vID1)
64     Объявляет — auto it = halfEdgeMapping.find(HalfEdge(vID1, vID0));
65     Если (it != halfEdgeMapping.end())
67       Операция — numConstraints++
73 Вызывает m_trianglePairs.resize(4, numConstraints)
74 Вызывает m_K.resize(4, numConstraints)
75 Вызывает m_restBendingEnergy.resize(numConstraints)
76 Вызывает m_restAngle.resize(numConstraints)
77 Вызывает m_restEdgeAreaSqrt.resize(numConstraints)
78 Вызывает m_restOneOverEdgeAreaSqrt.resize(numConstraints)
79 Вызывает m_restEdgeLength.resize(numConstraints)
81 Объявляет — int constraint = 0;
82 Перебор — for (auto&& edgeToVertex : halfEdgeMapping)
84   Объявляет — const int vID0 = edgeToVertex.first.first;
85   Объявляет — const int vID1 = edgeToVertex.first.second;
86   Объявляет — const int vID2 = edgeToVertex.second;
88   Если (vID0 < vID1)
90     Объявляет — auto it = halfEdgeMapping.find(HalfEdge(vID1, vID0));
91     Если (it != halfEdgeMapping.end())
93       Объявляет — const int vID3 = it->second;
95       Объявляет — const Eigen::Vector3<T>& v0 = vertices.col(vID0);
96       Объявляет — const Eigen::Vector3<T>& v1 = vertices.col(vID1);
97       Объявляет — const Eigen::Vector3<T>& v2 = vertices.col(vID2);
98       Объявляет — const Eigen::Vector3<T>& v3 = vertices.col(vID3);
100       Объявляет — const Eigen::Vector3<T> e0 = v1 - v0;
101       Объявляет — const Eigen::Vector3<T> e1 = v2 - v0;
102       Объявляет — const Eigen::Vector3<T> e2 = v3 - v0;
103       Объявляет — const Eigen::Vector3<T> e3 = v2 - v1;
104       Объявляет — const Eigen::Vector3<T> e4 = v3 - v1;
108       Объявляет — const T A1 = e0.cross(e1).norm() / T(2);
109       Объявляет — const T A2 = e0.cross(e2).norm() / T(2);
110       Объявляет — const T c01 = cotangent<T>(e0, e1);
111       Объявляет — const T c02 = cotangent<T>(e0, e2);
112       Объявляет — const T c03 = cotangent<T>(-e0, e3);
113       Объявляет — const T c04 = cotangent<T>(-e0, e4);
114       Объявляет — const T K0 = c03 + c04;
115       Объявляет — const T K1 = c01 + c02;
116       Объявляет — const T K2 = -c01 - c03;
117       Объявляет — const T K3 = -c02 - c04;
118       Объявляет — const T oneOverEdgeAreaSqrt = std::sqrt(T(3) / (A1 + A2));
119       Объявляет — const T w = oneOverEdgeAreaSqrt;
121       Записывает в m_trianglePairs.col(constraint) значение Eigen::Vector4i(vID0, vID1, vID2, vID3)
122       Записывает в m_K.col(constraint) значение Eigen::Vector4<T>(K0 * w, K1 * w, K2 * w, K3 * w)
124       Объявляет — const Eigen::Vector3<T>& bendingTerm = m_K(0, constraint) * v0 + m_K(1, constraint) * v1 + m_K(2, constraint) * v2 + m_K(3, constraint) * v3;
129       Записывает в m_restBendingEnergy[constraint] значение bendingTerm.norm()
132       Объявляет — const Eigen::Vector3<T>& n1 = e0.cross(e1);
133       Объявляет — const Eigen::Vector3<T>& n2 = e2.cross(e0);
134       Объявляет — T angle = clamped_acos(n1.normalized().dot(n2.normalized()));
135       Если (n1.cross(n2).dot(e0) > 0)
137         Записывает в angle значение -angle
139       Записывает в m_restAngle[constraint] значение angle
140       Записывает в m_restEdgeLength[constraint] значение e0.norm()
141       Записывает в m_restOneOverEdgeAreaSqrt[constraint] значение oneOverEdgeAreaSqrt
142       Записывает в m_restEdgeAreaSqrt[constraint] значение T(1) / oneOverEdgeAreaSqrt
144       Операция — constraint++
```

<a id="sym-487249"></a>

## TriangleBending::EvaluateQuadratic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TriangleBending.cpp, строка 151 · function

```
DiffData<T> TriangleBending::EvaluateQuadratic(const DiffDataMatrix<T,3,-1> & vertices,const T bendingWeight) const
```

AST · строки 151–232

```
153 Объявляет — Vector<T> outputData(NumBendingTerms() * 3);
155 Объявляет — const T bendingWeightSqrt = std::sqrt(bendingWeight);
157 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
158 Если (vertices.HasJacobian())
160   Вызывает triplets.reserve(NumBendingTerms() * 12)
163 Цикл — for (int i = 0; i < NumBendingTerms(); i++)
165   Объявляет — const int vID0 = m_trianglePairs(0, i);
166   Объявляет — const int vID1 = m_trianglePairs(1, i);
167   Объявляет — const int vID2 = m_trianglePairs(2, i);
168   Объявляет — const int vID3 = m_trianglePairs(3, i);
170   Объявляет — const Eigen::Vector3<T>& v0 = vertices.Matrix().col(vID0);
171   Объявляет — const Eigen::Vector3<T>& v1 = vertices.Matrix().col(vID1);
172   Объявляет — const Eigen::Vector3<T>& v2 = vertices.Matrix().col(vID2);
173   Объявляет — const Eigen::Vector3<T>& v3 = vertices.Matrix().col(vID3);
175   Объявляет — const Eigen::Vector3<T>& bendingTerm = m_K(0, i) * v0 + m_K(1, i) * v1 + m_K(2, i) * v2 + m_K(3, i) * v3;
179   Объявляет — const T bendingEnergy = bendingTerm.norm();
180   Объявляет — const T restBendingEnergy = m_restBendingEnergy[i];
182   Объявляет — Eigen::Vector3<T> targetBendingTerm = bendingTerm;
184   Если (bendingEnergy > 0)
186     Объявляет — const T ratio = restBendingEnergy / bendingEnergy;
187     Записывает в targetBendingTerm значение ratio * bendingTerm
189   Иначе
192     Записывает в targetBendingTerm значение (v1 - v0).cross(v2 - v0) + (v3 - v0).cross(v1 - v0)
193     Объявляет — const T l = targetBendingTerm.norm();
194     Если (l > T(1e-6))
196       Обновляет targetBendingTerm операцией *= с restBendingEnergy / l
198     Иначе
200       Записывает в targetBendingTerm значение Eigen::Vector3<T>(restBendingEnergy, 0, 0)
204   Записывает в outputData.segment(3 * i, 3) значение bendingWeightSqrt * (bendingTerm - targetBendingTerm)
206   Если (vertices.HasJacobian())
212     Цикл — for (int j = 0; j < 3; j++)
214       Вызывает triplets.push_back(Eigen::Triplet<T>(3 * i + j, 3 * vID0 + j, bendingWeightSqrt * m_K(0, i)))
215       Вызывает triplets.push_back(Eigen::Triplet<T>(3 * i + j, 3 * vID1 + j, bendingWeightSqrt * m_K(1, i)))
216       Вызывает triplets.push_back(Eigen::Triplet<T>(3 * i + j, 3 * vID2 + j, bendingWeightSqrt * m_K(2, i)))
217       Вызывает triplets.push_back(Eigen::Triplet<T>(3 * i + j, 3 * vID3 + j, bendingWeightSqrt * m_K(3, i)))
222 Объявляет — JacobianConstPtr<T> Jacobian;
224 Если (vertices.HasJacobian())
226   Объявляет — SparseMatrix<T> localJacobian(int(outputData.size()), vertices.Size());
227   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
228   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
231 Возвращает DiffData<T>(std::move(outputData), Jacobian)
```

<a id="sym-487250"></a>

## TriangleBending::EvaluateDihedral

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TriangleBending.cpp, строка 235 · function

```
DiffData<T> TriangleBending::EvaluateDihedral(const DiffDataMatrix<T,3,-1> & vertices,const T bendingWeight) const
```

AST · строки 235–317

```
237 Объявляет — Vector<T> outputData(NumBendingTerms());
239 Объявляет — const T bendingWeightSqrt = std::sqrt(bendingWeight);
241 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
242 Если (vertices.HasJacobian())
244   Вызывает triplets.reserve(NumBendingTerms() * 12)
247 Цикл — for (int i = 0; i < NumBendingTerms(); i++)
249   Объявляет — const int vID0 = m_trianglePairs(0, i);
250   Объявляет — const int vID1 = m_trianglePairs(1, i);
251   Объявляет — const int vID2 = m_trianglePairs(2, i);
252   Объявляет — const int vID3 = m_trianglePairs(3, i);
254   Объявляет — const Eigen::Vector3<T>& v0 = vertices.Matrix().col(vID0);
255   Объявляет — const Eigen::Vector3<T>& v1 = vertices.Matrix().col(vID1);
256   Объявляет — const Eigen::Vector3<T>& v2 = vertices.Matrix().col(vID2);
257   Объявляет — const Eigen::Vector3<T>& v3 = vertices.Matrix().col(vID3);
259   Объявляет — const Eigen::Vector3<T> e0 = v1 - v0;
260   Объявляет — const Eigen::Vector3<T> e1 = v2 - v0;
261   Объявляет — const Eigen::Vector3<T> e2 = v3 - v0;
262   Объявляет — const Eigen::Vector3<T> e3 = v2 - v1;
263   Объявляет — const Eigen::Vector3<T> e4 = v3 - v1;
265   Объявляет — const Eigen::Vector3<T>& n1 = e0.cross(e1);
266   Объявляет — const Eigen::Vector3<T>& n2 = e2.cross(e0);
267   Объявляет — T angle = clamped_acos(n1.normalized().dot(n2.normalized()));
268   Если (n1.cross(n2).dot(e0) > 0)
270     Записывает в angle значение -angle
275   Объявляет — const T w = bendingWeightSqrt * m_restEdgeLength[i] * m_restOneOverEdgeAreaSqrt[i];
276   Записывает в outputData[i] значение w * (angle - m_restAngle[i])
278   Если (vertices.HasJacobian())
284     Объявляет — const Eigen::Vector3<T> ddx1 = w * (e3.dot(e0) / (e0.norm() * n1.squaredNorm()) * n1 + e4.dot(e0) / (e0.norm() * n2.squaredNorm()) * n2);
285     Объявляет — const Eigen::Vector3<T> ddx2 = -w * (e1.dot(e0) / (e0.norm() * n1.squaredNorm()) * n1 + e2.dot(e0) / (e0.norm() * n2.squaredNorm()) * n2);
286     Объявляет — const Eigen::Vector3<T> ddx3 = w * e0.norm() / n1.squaredNorm() * n1;
287     Объявляет — const Eigen::Vector3<T> ddx4 = w * e0.norm() / n2.squaredNorm() * n2;
288     Цикл — for (int k = 0; k < 3; k++)
290       Вызывает triplets.push_back(Eigen::Triplet<T>(i, 3 * vID0 + k, ddx1[k]))
292     Цикл — for (int k = 0; k < 3; k++)
294       Вызывает triplets.push_back(Eigen::Triplet<T>(i, 3 * vID1 + k, ddx2[k]))
296     Цикл — for (int k = 0; k < 3; k++)
298       Вызывает triplets.push_back(Eigen::Triplet<T>(i, 3 * vID2 + k, ddx3[k]))
300     Цикл — for (int k = 0; k < 3; k++)
302       Вызывает triplets.push_back(Eigen::Triplet<T>(i, 3 * vID3 + k, ddx4[k]))
307 Объявляет — JacobianConstPtr<T> Jacobian;
309 Если (vertices.HasJacobian() && (triplets.size() > 0))
311   Объявляет — SparseMatrix<T> localJacobian(int(outputData.size()), vertices.Size());
312   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
313   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
316 Возвращает DiffData<T>(std::move(outputData), Jacobian)
```

<a id="sym-487251"></a>

## TriangleBending::EvaluateAngles

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TriangleBending.cpp, строка 320 · function

```
Eigen::VectorX<T> TriangleBending::EvaluateAngles(const Eigen::Matrix<T,3,-1> & vertices) const
```

AST · строки 320–347

```
322 Объявляет — const int numBendingTerms = int(m_trianglePairs.cols());
323 Объявляет — Eigen::VectorX<T> angles(numBendingTerms);
325 Цикл — for (int i = 0; i < NumBendingTerms(); i++)
327   Объявляет — const int vID0 = m_trianglePairs(0, i);
328   Объявляет — const int vID1 = m_trianglePairs(1, i);
329   Объявляет — const int vID2 = m_trianglePairs(2, i);
330   Объявляет — const int vID3 = m_trianglePairs(3, i);
332   Объявляет — const Eigen::Vector3<T>& v0 = vertices.col(vID0);
333   Объявляет — const Eigen::Vector3<T>& v1 = vertices.col(vID1);
334   Объявляет — const Eigen::Vector3<T>& v2 = vertices.col(vID2);
335   Объявляет — const Eigen::Vector3<T>& v3 = vertices.col(vID3);
337   Объявляет — const Eigen::Vector3<T>& n1 = (v1 - v0).cross(v2 - v0);
338   Объявляет — const Eigen::Vector3<T>& n2 = (v3 - v0).cross(v1 - v0);
339   Записывает в angles[i] значение clamped_acos(n1.normalized().dot(n2.normalized()))
340   Если (n1.cross(n2).dot(v1 - v0) > 0)
342     Записывает в angles[i] значение -angles[i]
346 Возвращает angles
```

<a id="sym-487252"></a>

## TriangleBending::EvaluateQuadraticPerVertex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TriangleBending.cpp, строка 350 · function

```
Eigen::VectorX<T> TriangleBending::EvaluateQuadraticPerVertex(const DiffDataMatrix<T,3,-1> & vertices) const
```

AST · строки 350–364

```
352 Объявляет — const Eigen::VectorX<T> quadraticBending = EvaluateQuadratic(vertices, T(1)).Value();
354 Объявляет — Eigen::VectorX<T> verticesQuadraticBending = Eigen::VectorX<T>::Zero(m_numVertices);
355 Цикл — for (int i = 0; i < int(m_trianglePairs.cols()); i++)
357   Объявляет — const int vID0 = m_trianglePairs(0, i);
358   Объявляет — const int vID1 = m_trianglePairs(1, i);
359   Записывает в verticesQuadraticBending[vID0] значение std::max<T>(verticesQuadraticBending[vID0], quadraticBending[i])
360   Записывает в verticesQuadraticBending[vID1] значение std::max<T>(verticesQuadraticBending[vID1], quadraticBending[i])
363 Возвращает verticesQuadraticBending
```

<a id="sym-487253"></a>

## TriangleBending::EvaluateDihedralPerVertex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TriangleBending.cpp, строка 367 · function

```
Eigen::VectorX<T> TriangleBending::EvaluateDihedralPerVertex(const DiffDataMatrix<T,3,-1> & vertices) const
```

AST · строки 367–381

```
369 Объявляет — const Eigen::VectorX<T> dihedralBending = EvaluateDihedral(vertices, T(1)).Value();
371 Объявляет — Eigen::VectorX<T> verticesDihedralBending = Eigen::VectorX<T>::Zero(m_numVertices);
372 Цикл — for (int i = 0; i < int(m_trianglePairs.cols()); i++)
374   Объявляет — const int vID0 = m_trianglePairs(0, i);
375   Объявляет — const int vID1 = m_trianglePairs(1, i);
376   Записывает в verticesDihedralBending[vID0] значение std::max<T>(verticesDihedralBending[vID0], dihedralBending[i])
377   Записывает в verticesDihedralBending[vID1] значение std::max<T>(verticesDihedralBending[vID1], dihedralBending[i])
380 Возвращает verticesDihedralBending
```

<a id="sym-487254"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TriangleDeformationGradient.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Выполняет присваивание m_triangles из triangles. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 7–10

```
10 Записывает в m_triangles значение triangles
```

<a id="sym-487255"></a>

## TriangleDeformationGradient::SetRestPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TriangleDeformationGradient.cpp, строка 14 · function

```
void TriangleDeformationGradient::SetRestPose(const Eigen::Matrix<T,3,-1> & vertices)
```

AST · строки 14–50

```
17 Цикл — for (int i = 0; i < NumTriangles(); i++)
19   Объявляет — const int vID0 = m_triangles(0, i);
20   Объявляет — const int vID1 = m_triangles(1, i);
21   Объявляет — const int vID2 = m_triangles(2, i);
22   Объявляет — const Eigen::Vector3<T>& v0 = vertices.col(vID0);
23   Объявляет — const Eigen::Vector3<T>& v1 = vertices.col(vID1);
24   Объявляет — const Eigen::Vector3<T>& v2 = vertices.col(vID2);
25   Если ((v1 - v0).cross(v2 - v0).norm() <= T(1e-10))
27     Вызывает CARBON_CRITICAL("Deformation gradients are invalid if triangles have degenerate triangles.")
31 Вызывает m_invRestFrame3D.clear()
32 Вызывает m_invRestFrame3D.reserve(NumTriangles())
34 Цикл — for (int i = 0; i < NumTriangles(); i++)
37   Объявляет — const Eigen::Vector3<T>& v0 = vertices.col(m_triangles(0, i));
38   Объявляет — const Eigen::Vector3<T>& v1 = vertices.col(m_triangles(1, i));
39   Объявляет — const Eigen::Vector3<T>& v2 = vertices.col(m_triangles(2, i));
40   Объявляет — Eigen::Vector3<T> n3 = (v1 - v0).cross((v2 - v0));
41   Обновляет n3 операцией /= с std::sqrt(n3.norm())
43   Объявляет — Eigen::Matrix<T, 3, 3> restFrame3D;
44   Записывает в restFrame3D.col(0) значение v1 - v0
45   Записывает в restFrame3D.col(1) значение v2 - v0
46   Записывает в restFrame3D.col(2) значение n3
48   Вызывает m_invRestFrame3D.push_back(restFrame3D.inverse())
```

<a id="sym-487256"></a>

## TriangleDeformationGradient::DeformationGradient3D

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TriangleDeformationGradient.cpp, строка 53 · function

```
Eigen::Matrix<T,9,-1> TriangleDeformationGradient::DeformationGradient3D(const Eigen::Matrix<T,3,-1> & vertices) const
```

AST · строки 53–84

```
55 Если (int(m_invRestFrame3D.size()) != NumTriangles())
57   Вызывает CARBON_CRITICAL("first call SetRestPose before calculating the deformation gradient")
60 Объявляет — Eigen::Matrix<T, 9, -1> gradients(9, NumTriangles());
62 Цикл — for (int i = 0; i < NumTriangles(); i++)
65   Объявляет — const Eigen::Vector3<T>& v0 = vertices.col(m_triangles(0, i));
66   Объявляет — const Eigen::Vector3<T>& v1 = vertices.col(m_triangles(1, i));
67   Объявляет — const Eigen::Vector3<T>& v2 = vertices.col(m_triangles(2, i));
68   Объявляет — Eigen::Vector3<T> n3 = (v1 - v0).cross((v2 - v0));
69   Если (n3.norm() > 0)
71     Обновляет n3 операцией /= с std::sqrt(n3.norm())
74   Объявляет — Eigen::Matrix<T, 3, 3> currFrame3D;
75   Записывает в currFrame3D.col(0) значение v1 - v0
76   Записывает в currFrame3D.col(1) значение v2 - v0
77   Записывает в currFrame3D.col(2) значение n3
79   Объявляет — Eigen::Matrix<T, 3, 3> G = currFrame3D * m_invRestFrame3D[i];
80   Записывает в gradients.col(i) значение Eigen::Map<const Eigen::Vector<T, 9>>(G.data(), G.size())
83 Возвращает gradients
```

<a id="sym-487257"></a>

## TriangleDeformationGradient::DeformationGradient3D

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TriangleDeformationGradient.cpp, строка 87 · function

```
DiffDataMatrix<T,9,-1> TriangleDeformationGradient::DeformationGradient3D(const DiffDataMatrix<T,3,-1> & vertices) const
```

AST · строки 87–146

```
89 Если (int(m_invRestFrame3D.size()) != NumTriangles())
91   Вызывает CARBON_CRITICAL("first call SetRestPose before calculating the deformation gradient")
94 Объявляет — Vector<T> gradients(9 * NumTriangles());
95 Объявляет — std::vector<Eigen::Triplet<T>> tripletsVertices;
96 Объявляет — const bool calculateJacobian = vertices.HasJacobian();
98 Цикл — for (int i = 0; i < NumTriangles(); i++)
101   Объявляет — const int vID0 = m_triangles(0, i);
102   Объявляет — const int vID1 = m_triangles(1, i);
103   Объявляет — const int vID2 = m_triangles(2, i);
104   Объявляет — const Eigen::Vector3<T>& v0 = vertices.Matrix().col(vID0);
105   Объявляет — const Eigen::Vector3<T>& v1 = vertices.Matrix().col(vID1);
106   Объявляет — const Eigen::Vector3<T>& v2 = vertices.Matrix().col(vID2);
107   Объявляет — Eigen::Vector3<T> n3 = (v1 - v0).cross((v2 - v0));
108   Если (n3.norm() > 0)
110     Обновляет n3 операцией /= с std::sqrt(n3.norm())
113   Объявляет — Eigen::Matrix<T, 3, 3> currFrame3D;
114   Записывает в currFrame3D.col(0) значение v1 - v0
115   Записывает в currFrame3D.col(1) значение v2 - v0
116   Записывает в currFrame3D.col(2) значение n3
118   Объявляет — Eigen::Matrix<T, 3, 3> G = currFrame3D * m_invRestFrame3D[i];
119   Записывает в gradients.segment(9 * i, 9) значение Eigen::Map<const Eigen::Vector<T, 9>>(G.data(), G.size())
121   Если (calculateJacobian)
123     Цикл — for (int k = 0; k < 3; k++)
125       Цикл — for (int j = 0; j < 3; j++)
127         Объявляет — const int row = 9 * i + 3 * k + j;
128         Вызывает tripletsVertices.push_back(Eigen::Triplet<T>(row, 3 * vID0 + j, -m_invRestFrame3D[i](0, k) - m_invRestFrame3D[i](1, k)))
129         Вызывает tripletsVertices.push_back(Eigen::Triplet<T>(row, 3 * vID1 + j, m_invRestFrame3D[i](0, k)))
130         Вызывает tripletsVertices.push_back(Eigen::Triplet<T>(row, 3 * vID2 + j, m_invRestFrame3D[i](1, k)))
136 Объявляет — JacobianConstPtr<T> Jacobian;
138 Если (calculateJacobian)
140   Объявляет — SparseMatrix<T> localJacobian(9 * NumTriangles(), vertices.Size());
141   Вызывает localJacobian.setFromTriplets(tripletsVertices.begin(), tripletsVertices.end())
142   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
145 Возвращает DiffDataMatrix<T, 9, -1>(9, NumTriangles(), DiffData<T>(std::move(gradients), Jacobian))
```

<a id="sym-487258"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TriangleStrain.cpp, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Выполняет присваивание m_triangles из triangles. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 8–11

```
11 Записывает в m_triangles значение triangles
```

<a id="sym-487259"></a>

## TriangleStrain::SetRestPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TriangleStrain.cpp, строка 15 · function

```
void TriangleStrain::SetRestPose(const Eigen::Matrix<T,3,-1> & vertices,bool useAreaWeight)
```

AST · строки 15–77

```
17 Объявляет — const int numTriangles = int(m_triangles.cols());
18 Записывает в m_numVertices значение int(vertices.cols())
20 Если (useAreaWeight)
22   Вызывает m_sqrtRestArea.resize(size_t(numTriangles))
24 Иначе
26   Вызывает m_sqrtRestArea.clear()
30 Цикл — for (int i = 0; i < int(m_triangles.cols()); i++)
32   Объявляет — const int vID0 = m_triangles(0, i);
33   Объявляет — const int vID1 = m_triangles(1, i);
34   Объявляет — const int vID2 = m_triangles(2, i);
35   Объявляет — const Eigen::Vector3<T>& v0 = vertices.col(vID0);
36   Объявляет — const Eigen::Vector3<T>& v1 = vertices.col(vID1);
37   Объявляет — const Eigen::Vector3<T>& v2 = vertices.col(vID2);
39   Объявляет — T doubleArea = (v1 - v0).cross(v2 - v0).norm();
40   Если (doubleArea <= T(1e-10))
42     Вызывает CARBON_CRITICAL("Strain energy is not possible if triangles have degenerate triangles.")
44   Если ((vID0 < 0) || (vID0 >= m_numVertices) || (vID1 < 0) || (vID1 >= m_numVertices) || (vID2 < 0) || (vID2 > m_numVertices))
46     Вызывает CARBON_CRITICAL("Triangle index out of bounds.")
49   Если (useAreaWeight)
50     Записывает в m_sqrtRestArea[i] значение sqrt(abs(doubleArea) * T(0.5))
54 Вызывает m_invRestFrame2D.clear()
55 Вызывает m_invRestFrame2D.reserve(numTriangles)
57 Цикл — for (int i = 0; i < int(m_triangles.cols()); i++)
60   Объявляет — const Eigen::Vector3<T>& v0 = vertices.col(m_triangles(0, i));
61   Объявляет — const Eigen::Vector3<T>& v1 = vertices.col(m_triangles(1, i));
62   Объявляет — const Eigen::Vector3<T>& v2 = vertices.col(m_triangles(2, i));
65   Объявляет — Eigen::Matrix<T, 3, 2> restFrame;
66   Записывает в restFrame.col(0) значение v1 - v0
67   Записывает в restFrame.col(1) значение v2 - v0
70   Объявляет — Eigen::Matrix<T, 3, 2> coord2D;
71   Записывает в coord2D.col(0) значение restFrame.col(0).normalized()
72   Записывает в coord2D.col(1) значение (restFrame.col(1) - restFrame.col(1).dot(coord2D.col(0)) * coord2D.col(0)).normalized()
73   Объявляет — const Eigen::Matrix<T, 2, 3> proj2D = coord2D.transpose();
75   Вызывает m_invRestFrame2D.push_back((proj2D * restFrame).inverse())
```

<a id="sym-487260"></a>

## TriangleStrain::EvaluateProjectiveStrain

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TriangleStrain.cpp, строка 80 · function

```
DiffData<T> TriangleStrain::EvaluateProjectiveStrain(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight,const Eigen::Vector<T,-1> & inversionCheck,const T minLambda,const T maxLambda) const
```

AST · строки 80–162

```
82 Объявляет — const int numTriangles = int(m_triangles.cols());
83 Объявляет — Vector<T> outputData(numTriangles * 6);
85 Если ( (inversionCheck.size() > 0) && (inversionCheck.size() != m_triangles.cols()) )
86   Вызывает CARBON_CRITICAL("Size of input vector (for inversions check) is different from the number of triangles")
89 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
90 Если (vertices.HasJacobian())
92   Вызывает triplets.reserve(numTriangles * 18)
95 Объявляет — const T strainWeightSqrt = sqrt(strainWeight);
97 Цикл — for (int i = 0; i < numTriangles; i++)
99   Объявляет — T coefficient = strainWeightSqrt;
100   Если (m_sqrtRestArea.size() > 1)
101     Записывает в coefficient значение coefficient * m_sqrtRestArea[i]
105   Объявляет — const int vID0 = m_triangles(0, i);
106   Объявляет — const int vID1 = m_triangles(1, i);
107   Объявляет — const int vID2 = m_triangles(2, i);
109   Объявляет — const Eigen::Vector3<T>& v0 = vertices.Matrix().col(vID0);
110   Объявляет — const Eigen::Vector3<T>& v1 = vertices.Matrix().col(vID1);
111   Объявляет — const Eigen::Vector3<T>& v2 = vertices.Matrix().col(vID2);
114   Объявляет — Eigen::Matrix<T, 3, 2> currFrame;
115   Записывает в currFrame.col(0) значение v1 - v0
116   Записывает в currFrame.col(1) значение v2 - v0
119   Объявляет — const Eigen::Matrix<T, 3, 2> F = currFrame * m_invRestFrame2D[i];
120   Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, -1, -1>> svd(F, Eigen::ComputeThinU | Eigen::ComputeThinV);
121   Объявляет — Eigen::Vector2<T> S = svd.singularValues();
122   Записывает в S[0] значение std::clamp(S[0], minLambda, maxLambda)
123   Записывает в S[1] значение std::clamp(S[1], minLambda, maxLambda)
125   Если ((inversionCheck.size() > 0) && (inversionCheck[i] < 0))
128     Записывает в S[1] значение -S[1]
131   Объявляет — const Eigen::Matrix<T, 3, 2> Fdash = svd.matrixU() * S.asDiagonal() * svd.matrixV().transpose();
133   Объявляет — const Eigen::Matrix<T, 3, 2> residual = coefficient * (currFrame * m_invRestFrame2D[i] - Fdash);
135   Записывает в outputData.segment(6 * i, 6) значение Eigen::Map<const Eigen::Vector<T, 6>>(residual.data(), residual.size())
137   Если (vertices.HasJacobian())
139     Цикл — for (int j = 0; j < 2; j++)
141       Цикл — for (int k = 0; k < 3; k++)
143         Вызывает triplets.push_back(Eigen::Triplet<T>(6 * i + 3 * j + k, 3 * vID0 + k, -coefficient * (m_invRestFrame2D[i](0, j) + m_invRestFrame2D[i](1, j))))
145         Вызывает triplets.push_back(Eigen::Triplet<T>(6 * i + 3 * j + k, 3 * vID1 + k, coefficient * m_invRestFrame2D[i](0, j)))
146         Вызывает triplets.push_back(Eigen::Triplet<T>(6 * i + 3 * j + k, 3 * vID2 + k, coefficient * m_invRestFrame2D[i](1, j)))
152 Объявляет — JacobianConstPtr<T> Jacobian;
154 Если (vertices.HasJacobian())
156   Объявляет — SparseMatrix<T> localJacobian(int(outputData.size()), vertices.Size());
157   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
158   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
161 Возвращает DiffData<T>(std::move(outputData), Jacobian)
```

<a id="sym-487261"></a>

## TriangleStrain::EvaluateGreenStrain

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TriangleStrain.cpp, строка 165 · function

```
DiffData<T> TriangleStrain::EvaluateGreenStrain(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight) const
```

AST · строки 165–301

```
167 Объявляет — const int numTriangles = int(m_triangles.cols());
168 Объявляет — Vector<T> outputData(numTriangles * 3);
170 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
171 Если (vertices.HasJacobian())
173   Вызывает triplets.reserve(numTriangles * 27)
176 Цикл — for (int i = 0; i < numTriangles; i++)
179   Объявляет — T coefficient = strainWeight;
180   Если (m_sqrtRestArea.size() > 1)
181     Записывает в coefficient значение coefficient * m_sqrtRestArea[i]
205   Объявляет — const int vID0 = m_triangles(0, i);
206   Объявляет — const int vID1 = m_triangles(1, i);
207   Объявляет — const int vID2 = m_triangles(2, i);
209   Объявляет — const Eigen::Vector3<T>& v0 = vertices.Matrix().col(vID0);
210   Объявляет — const Eigen::Vector3<T>& v1 = vertices.Matrix().col(vID1);
211   Объявляет — const Eigen::Vector3<T>& v2 = vertices.Matrix().col(vID2);
223   Объявляет — const T e1e1 = (v1 - v0).dot(v1 - v0);
224   Объявляет — const T e2e2 = (v2 - v0).dot(v2 - v0);
225   Объявляет — const T e1e2 = (v1 - v0).dot(v2 - v0);
227   Объявляет — const Eigen::Matrix<T, 2, 2> K = m_invRestFrame2D[i];
228   Объявляет — Eigen::Vector<T, 3> GreenStrain2Db;
229   Записывает в GreenStrain2Db[0] значение coefficient * (e1e1 * K(0, 0) * K(0, 0) + T(2) * e1e2 * K(1, 0) * K(0, 0) + e2e2 * K(1, 0) * K(1, 0) - T(1.0))
230   Записывает в GreenStrain2Db[1] значение coefficient * (e1e1 * K(0, 1) * K(0, 1) + T(2) * e1e2 * K(1, 1) * K(0, 1) + e2e2 * K(1, 1) * K(1, 1) - T(1.0))
231   Записывает в GreenStrain2Db[2] значение coefficient * (std::sqrt(T(2)) * (e1e1 * K(0, 0) * K(0, 1) + e1e2 * K(1, 0) * K(0, 1) + e1e2 * K(0, 0) * K(1, 1) + e2e2 * K(1, 0) * K(1, 1)))
236   Записывает в outputData.segment(3 * i, 3) значение GreenStrain2Db
238   Если (vertices.HasJacobian())
240     Объявляет — Eigen::Matrix<T, 3, 3> dG_dE;
241     Записывает в dG_dE(0, 0) значение coefficient * K(0, 0) * K(0, 0)
242     Записывает в dG_dE(0, 1) значение coefficient * K(1, 0) * K(1, 0)
243     Записывает в dG_dE(0, 2) значение coefficient * T(2) * K(1, 0) * K(0, 0)
245     Записывает в dG_dE(1, 0) значение coefficient * K(0, 1) * K(0, 1)
246     Записывает в dG_dE(1, 1) значение coefficient * K(1, 1) * K(1, 1)
247     Записывает в dG_dE(1, 2) значение coefficient * T(2) * K(1, 1) * K(0, 1)
249     Записывает в dG_dE(2, 0) значение coefficient * std::sqrt(T(2)) * K(0, 0) * K(0, 1)
250     Записывает в dG_dE(2, 1) значение coefficient * std::sqrt(T(2)) * K(1, 0) * K(1, 1)
251     Записывает в dG_dE(2, 2) значение coefficient * std::sqrt(T(2)) * (K(1, 0) * K(0, 1) + K(0, 0) * K(1, 1))
261     Объявляет — Eigen::Matrix<T, 3, 9> dE_dV;
262     Цикл — for (int k = 0; k < 3; k++)
265       Записывает в dE_dV(0, 0 + k) значение T(2) * v0[k] - T(2) * v1[k]
266       Записывает в dE_dV(0, 3 + k) значение -dE_dV(0, 0 + k)
267       Записывает в dE_dV(0, 6 + k) значение T(0)
269       Записывает в dE_dV(1, 0 + k) значение T(2) * v0[k] - T(2) * v2[k]
270       Записывает в dE_dV(1, 3 + k) значение T(0)
271       Записывает в dE_dV(1, 6 + k) значение -dE_dV(1, 0 + k)
273       Записывает в dE_dV(2, 0 + k) значение T(2) * v0[k] - v1[k] - v2[k]
274       Записывает в dE_dV(2, 3 + k) значение v2[k] - v0[k]
275       Записывает в dE_dV(2, 6 + k) значение v1[k] - v0[k]
278     Объявляет — const Eigen::Matrix<T, 3, 9> dG_dV = dG_dE * dE_dV;
279     Цикл — for (int j = 0; j < 3; j++)
281       Цикл — for (int k = 0; k < 3; k++)
283         Вызывает triplets.push_back(Eigen::Triplet<T>(3 * i + j, 3 * vID0 + k, dG_dV(j, 0 + k)))
284         Вызывает triplets.push_back(Eigen::Triplet<T>(3 * i + j, 3 * vID1 + k, dG_dV(j, 3 + k)))
285         Вызывает triplets.push_back(Eigen::Triplet<T>(3 * i + j, 3 * vID2 + k, dG_dV(j, 6 + k)))
291 Объявляет — JacobianConstPtr<T> Jacobian;
293 Если (vertices.HasJacobian() && (triplets.size() > 0))
295   Объявляет — SparseMatrix<T> localJacobian(int(outputData.size()), vertices.Size());
296   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
297   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
300 Возвращает DiffData<T>(std::move(outputData), Jacobian)
```

<a id="sym-487262"></a>

## TriangleStrain::EvaluateNHStrain

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TriangleStrain.cpp, строка 304 · function

```
DiffData<T> TriangleStrain::EvaluateNHStrain(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight) const
```

AST · строки 304–410

```
306 Объявляет — const int numTriangles = int(m_triangles.cols());
307 Объявляет — Vector<T> outputData(numTriangles);
309 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
310 Если (vertices.HasJacobian())
312   Вызывает triplets.reserve(numTriangles * 9)
315 Объявляет — const T strainWeightSqrt = sqrt(strainWeight);
317 Цикл — for (int tri = 0; tri < numTriangles; tri++)
324   Объявляет — const int vIDs[3] = {m_triangles(0, tri), m_triangles(1, tri), m_triangles(2, tri)};
326   Объявляет — const Eigen::Vector3<T>& v0 = vertices.Matrix().col(vIDs[0]);
327   Объявляет — const Eigen::Vector3<T>& v1 = vertices.Matrix().col(vIDs[1]);
328   Объявляет — const Eigen::Vector3<T>& v2 = vertices.Matrix().col(vIDs[2]);
330   Объявляет — Eigen::Matrix<T, 3, 2> currFrame;
331   Записывает в currFrame.col(0) значение v1 - v0
332   Записывает в currFrame.col(1) значение v2 - v0
334   Объявляет — const Eigen::Matrix<T, 2, 2> K = m_invRestFrame2D[tri];
335   Объявляет — const Eigen::Matrix<T, 3, 2> F = currFrame * K;
337   Объявляет — Eigen::Vector<T, 3> FtF;
338   Записывает в FtF[0] значение F(0, 0) * F(0, 0) + F(1, 0) * F(1, 0) + F(2, 0) * F(2, 0)
339   Записывает в FtF[1] значение F(0, 1) * F(0, 1) + F(1, 1) * F(1, 1) + F(2, 1) * F(2, 1)
340   Записывает в FtF[2] значение F(0, 0) * F(0, 1) + F(1, 0) * F(1, 1) + F(2, 0) * F(2, 1)
342   Объявляет — T trC = FtF[0] + FtF[1];
344   Если (trC < T(0))
345     Записывает в trC значение T(0)
347   Объявляет — T sqrtTrC = std::sqrt(trC);
349   Объявляет — T coefficient = strainWeightSqrt;
350   Если (m_sqrtRestArea.size() > 1)
351     Записывает в coefficient значение coefficient * m_sqrtRestArea[tri]
353   Записывает в outputData[tri] значение coefficient * (sqrtTrC - sqrt(T(2)))
355   Если (vertices.HasJacobian())
357     Объявляет — T invSqrtTrC = T(1) / sqrtTrC;
358     Объявляет — Eigen::Vector<T, 6> dCdF_linear = Eigen::Vector<T, 6>::Zero(6);
359     Записывает в dCdF_linear.segment(0, 3) значение F.col(0) * invSqrtTrC
360     Записывает в dCdF_linear.segment(3, 3) значение F.col(1) * invSqrtTrC
362     Цикл — for (int i = 0; i < 2; i++) // dv1, dv2
364       Объявляет — Eigen::Matrix<T, 6, 3> dFdx = Eigen::Matrix<T, 6, 3>::Zero();
365       Цикл — for (int j = 0; j < 2; j++) // x, y, z
367         Цикл — for (int c = 0; c < 3; c++)
369           Записывает в dFdx(3 * j + c, c) значение coefficient * m_invRestFrame2D[tri](i, j)
372       Объявляет — const Eigen::Vector<T, 3> dWdx = dFdx.transpose() * dCdF_linear;
374       Цикл — for (int c = 0; c < 3; c++)
376         Вызывает triplets.push_back(Eigen::Triplet<T>(tri, 3 * vIDs[i + 1] + c, dWdx(c)))
382     Объявляет — const Eigen::Vector<T, 2> sum = Eigen::Matrix<T, 1, 2>(T(-1.0), T(-1.0)) * coefficient * m_invRestFrame2D[tri];
383     Объявляет — Eigen::Matrix<T, 6, 3> dFdx = Eigen::Matrix<T, 6, 3>::Zero();
384     Цикл — for (int j = 0; j < 2; j++) // x, y, z
386       Цикл — for (int c = 0; c < 3; c++)
388         Записывает в dFdx(3 * j + c, c) значение sum[j]
391     Объявляет — const Eigen::Vector<T, 3> dWdx = dFdx.transpose() * dCdF_linear;
392     Цикл — for (int c = 0; c < 3; c++)
394       Вызывает triplets.push_back(Eigen::Triplet<T>(tri, 3 * vIDs[0] + c, dWdx(c)))
400 Объявляет — JacobianConstPtr<T> Jacobian;
402 Если (vertices.HasJacobian() && (triplets.size() > 0))
404   Объявляет — SparseMatrix<T> localJacobian(int(outputData.size()), vertices.Size());
405   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
406   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
409 Возвращает DiffData<T>(std::move(outputData), Jacobian)
```

<a id="sym-487263"></a>

## TriangleStrain::EvaluateProjectiveStrainPerVertex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TriangleStrain.cpp, строка 413 · function

```
Eigen::VectorX<T> TriangleStrain::EvaluateProjectiveStrainPerVertex(const DiffDataMatrix<T,3,-1> & vertices) const
```

AST · строки 413–429

```
415 Объявляет — const Eigen::VectorX<T> projectiveStrain = EvaluateProjectiveStrain(vertices, T(1)).Value();
416 Объявляет — Eigen::VectorX<T> verticesProjectiveStrain = Eigen::VectorX<T>::Zero(m_numVertices);
418 Цикл — for (int i = 0; i < int(m_triangles.cols()); i++)
420   Объявляет — const int vID0 = m_triangles(0, i);
421   Объявляет — const int vID1 = m_triangles(1, i);
422   Объявляет — const int vID2 = m_triangles(2, i);
423   Записывает в verticesProjectiveStrain[vID0] значение std::max<T>(verticesProjectiveStrain[vID0], projectiveStrain[i])
424   Записывает в verticesProjectiveStrain[vID1] значение std::max<T>(verticesProjectiveStrain[vID1], projectiveStrain[i])
425   Записывает в verticesProjectiveStrain[vID2] значение std::max<T>(verticesProjectiveStrain[vID2], projectiveStrain[i])
428 Возвращает verticesProjectiveStrain
```

<a id="sym-487264"></a>

## TriangleStrain::EvaluateGreenStrainPerVertex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TriangleStrain.cpp, строка 432 · function

```
Eigen::VectorX<T> TriangleStrain::EvaluateGreenStrainPerVertex(const DiffDataMatrix<T,3,-1> & vertices) const
```

AST · строки 432–448

```
434 Объявляет — const Eigen::VectorX<T> greenStrain = EvaluateGreenStrain(vertices, T(1)).Value();
435 Объявляет — Eigen::VectorX<T> verticesGreenStrain = Eigen::VectorX<T>::Zero(m_numVertices);
437 Цикл — for (int i = 0; i < int(m_triangles.cols()); i++)
439   Объявляет — const int vID0 = m_triangles(0, i);
440   Объявляет — const int vID1 = m_triangles(1, i);
441   Объявляет — const int vID2 = m_triangles(2, i);
442   Записывает в verticesGreenStrain[vID0] значение std::max<T>(verticesGreenStrain[vID0], greenStrain[i])
443   Записывает в verticesGreenStrain[vID1] значение std::max<T>(verticesGreenStrain[vID1], greenStrain[i])
444   Записывает в verticesGreenStrain[vID2] значение std::max<T>(verticesGreenStrain[vID2], greenStrain[i])
447 Возвращает verticesGreenStrain
```

<a id="sym-487265"></a>

## TriangleStrain::EvaluateAreaLoss

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TriangleStrain.cpp, строка 451 · function

```
DiffData<T> TriangleStrain::EvaluateAreaLoss(const DiffDataMatrix<T,3,-1> & vertices,T areaWeight) const
```

AST · строки 451–562

```
452 Объявляет — const int numTriangles = int(m_triangles.cols());
453 Объявляет — Vector<T> outputData(numTriangles);
455 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
456 Если (vertices.HasJacobian())
458   Вызывает triplets.reserve(numTriangles * 9)
461 Объявляет — const T areaWeightSqrt = sqrt(areaWeight);
463 Цикл — for (int tri = 0; tri < numTriangles; tri++)
470   Объявляет — const int vIDs[3] = {m_triangles(0, tri), m_triangles(1, tri), m_triangles(2, tri)};
472   Объявляет — const Eigen::Vector3<T>& v0 = vertices.Matrix().col(vIDs[0]);
473   Объявляет — const Eigen::Vector3<T>& v1 = vertices.Matrix().col(vIDs[1]);
474   Объявляет — const Eigen::Vector3<T>& v2 = vertices.Matrix().col(vIDs[2]);
476   Объявляет — Eigen::Matrix<T, 3, 2> currFrame;
477   Записывает в currFrame.col(0) значение v1 - v0
478   Записывает в currFrame.col(1) значение v2 - v0
480   Объявляет — const Eigen::Matrix<T, 2, 2> K = m_invRestFrame2D[tri];
481   Объявляет — const Eigen::Matrix<T, 3, 2> F = currFrame * K;
483   Объявляет — Eigen::Vector<T, 3> FtF;
484   Записывает в FtF[0] значение F(0, 0) * F(0, 0) + F(1, 0) * F(1, 0) + F(2, 0) * F(2, 0)
485   Записывает в FtF[1] значение F(0, 1) * F(0, 1) + F(1, 1) * F(1, 1) + F(2, 1) * F(2, 1)
486   Записывает в FtF[2] значение F(0, 0) * F(0, 1) + F(1, 0) * F(1, 1) + F(2, 0) * F(2, 1)
488   Объявляет — T coefficient = areaWeightSqrt;
489   Если (m_sqrtRestArea.size() > 1)
490     Записывает в coefficient значение coefficient * m_sqrtRestArea[tri]
493   Объявляет — T determinant = FtF[0] * FtF[1] - FtF[2] * FtF[2];
494   Если (determinant < 0)
496     Записывает в determinant значение T(0)
498   Объявляет — T sqrtDeterminant = sqrt(determinant);
499   Записывает в outputData[tri] значение coefficient * (sqrtDeterminant - T(1))
501   Если (vertices.HasJacobian())
504     Объявляет — Eigen::Matrix<T, 2, 2> adjFtF;
505     Записывает в adjFtF(0, 0) значение FtF[1]
506     Записывает в adjFtF(0, 1) значение - FtF[2]
507     Записывает в adjFtF(1, 0) значение - FtF[2]
508     Записывает в adjFtF(1, 1) значение FtF[0]
510     Объявляет — Eigen::Vector<T, 6> dCdF_linear = Eigen::Vector<T, 6>::Zero(6);
511     Записывает в dCdF_linear.segment(0, 3) значение F * adjFtF.col(0) / sqrtDeterminant
512     Записывает в dCdF_linear.segment(3, 3) значение F * adjFtF.col(1) / sqrtDeterminant
514     Цикл — for (int i = 0; i < 2; i++) // dv1, dv2
516       Объявляет — Eigen::Matrix<T, 6, 3> dFdx = Eigen::Matrix<T, 6, 3>::Zero();
517       Цикл — for (int j = 0; j < 2; j++) // x, y, z
519         Цикл — for (int c = 0; c < 3; c++)
521           Записывает в dFdx(3 * j + c, c) значение coefficient * m_invRestFrame2D[tri](i, j)
524       Объявляет — const Eigen::Vector<T, 3> dWdx = dFdx.transpose() * dCdF_linear;
526       Цикл — for (int c = 0; c < 3; c++)
528         Вызывает triplets.push_back(Eigen::Triplet<T>(tri, 3 * vIDs[i + 1] + c, dWdx(c)))
534     Объявляет — const Eigen::Vector<T, 2> sum = Eigen::Matrix<T, 1, 2>(T(-1.0), T(-1.0)) * coefficient * m_invRestFrame2D[tri];
535     Объявляет — Eigen::Matrix<T, 6, 3> dFdx = Eigen::Matrix<T, 6, 3>::Zero();
536     Цикл — for (int j = 0; j < 2; j++) // x, y, z
538       Цикл — for (int c = 0; c < 3; c++)
540         Записывает в dFdx(3 * j + c, c) значение sum[j]
543     Объявляет — const Eigen::Vector<T, 3> dWdx = dFdx.transpose() * dCdF_linear;
544     Цикл — for (int c = 0; c < 3; c++)
546       Вызывает triplets.push_back(Eigen::Triplet<T>(tri, 3 * vIDs[0] + c, dWdx(c)))
552 Объявляет — JacobianConstPtr<T> Jacobian;
554 Если (vertices.HasJacobian() && (triplets.size() > 0))
556   Объявляет — SparseMatrix<T> localJacobian(int(outputData.size()), vertices.Size());
557   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
558   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
561 Возвращает DiffData<T>(std::move(outputData), Jacobian)
```

<a id="sym-487266"></a>

## TriangleStrain::EvaluateAreaLossProjective

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/TriangleStrain.cpp, строка 565 · function

```
DiffData<T> TriangleStrain::EvaluateAreaLossProjective(const DiffDataMatrix<T,3,-1> & vertices,const T areaWeight,const Eigen::Vector<T,-1> & inversionCheck,const T minLambda,const T maxLambda) const
```

AST · строки 565–660

```
567 Объявляет — const int numTriangles = int(m_triangles.cols());
568 Объявляет — Vector<T> outputData(numTriangles * 6);
570 Если ((inversionCheck.size() > 0) && (inversionCheck.size() != m_triangles.cols()))
571   Вызывает CARBON_CRITICAL("Size of input vector (for inversions check) is different from the number of triangles")
574 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
575 Если (vertices.HasJacobian())
577   Вызывает triplets.reserve(numTriangles * 18)
580 Объявляет — const T areaWeightSqrt = sqrt(areaWeight);
582 Цикл — for (int i = 0; i < numTriangles; i++)
584   Объявляет — T coefficient = areaWeightSqrt;
585   Если (m_sqrtRestArea.size() > 1)
586     Записывает в coefficient значение coefficient * m_sqrtRestArea[i]
590   Объявляет — const int vID0 = m_triangles(0, i);
591   Объявляет — const int vID1 = m_triangles(1, i);
592   Объявляет — const int vID2 = m_triangles(2, i);
594   Объявляет — const Eigen::Vector3<T>& v0 = vertices.Matrix().col(vID0);
595   Объявляет — const Eigen::Vector3<T>& v1 = vertices.Matrix().col(vID1);
596   Объявляет — const Eigen::Vector3<T>& v2 = vertices.Matrix().col(vID2);
599   Объявляет — Eigen::Matrix<T, 3, 2> currFrame;
600   Записывает в currFrame.col(0) значение v1 - v0
601   Записывает в currFrame.col(1) значение v2 - v0
604   Объявляет — const Eigen::Matrix<T, 3, 2> F = currFrame * m_invRestFrame2D[i];
605   Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, -1, -1>> svd(F, Eigen::ComputeThinU | Eigen::ComputeThinV);
606   Объявляет — Eigen::Vector2<T> S = svd.singularValues();
608   Объявляет — constexpr int innerIterations = 8;
609   Объявляет — Eigen::Vector2<T> d = Eigen::Vector<T, 2>::Zero();
610   Цикл — for (int it = 0; it < innerIterations; ++it)
612     Объявляет — const T currentArea = S[0] * S[1];
616     Объявляет — T f = T(0);
617     Если (currentArea < minLambda)
617       Записывает в f значение currentArea - minLambda
618     Если (currentArea > maxLambda)
618       Записывает в f значение currentArea - maxLambda
621     Объявляет — Eigen::Vector2<T> g(S[1], S[0]);
622     Записывает в d значение -((f - g.dot(d)) / g.dot(g)) * g
623     Записывает в S значение svd.singularValues() + d
625   Если ((inversionCheck.size() > 0) && (inversionCheck[i] < 0))
628     Записывает в S[1] значение -S[1]
631   Объявляет — const Eigen::Matrix<T, 3, 2> Fdash = svd.matrixU() * S.asDiagonal() * svd.matrixV().transpose();
632   Объявляет — const Eigen::Matrix<T, 3, 2> residual = coefficient * (currFrame * m_invRestFrame2D[i] - Fdash);
633   Записывает в outputData.segment(6 * i, 6) значение Eigen::Map<const Eigen::Vector<T, 6>>(residual.data(), residual.size())
635   Если (vertices.HasJacobian())
637     Цикл — for (int j = 0; j < 2; j++)
639       Цикл — for (int k = 0; k < 3; k++)
641         Вызывает triplets.push_back(Eigen::Triplet<T>(6 * i + 3 * j + k, 3 * vID0 + k, -coefficient * (m_invRestFrame2D[i](0, j) + m_invRestFrame2D[i](1, j))))
643         Вызывает triplets.push_back(Eigen::Triplet<T>(6 * i + 3 * j + k, 3 * vID1 + k, coefficient * m_invRestFrame2D[i](0, j)))
644         Вызывает triplets.push_back(Eigen::Triplet<T>(6 * i + 3 * j + k, 3 * vID2 + k, coefficient * m_invRestFrame2D[i](1, j)))
650 Объявляет — JacobianConstPtr<T> Jacobian;
652 Если (vertices.HasJacobian())
654   Объявляет — SparseMatrix<T> localJacobian(int(outputData.size()), vertices.Size());
655   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
656   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
659 Возвращает DiffData<T>(std::move(outputData), Jacobian)
```

<a id="sym-487267"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/VertexLaplacian.cpp, строка 5 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 5–129

```
10 Объявляет — Mesh<T> triMesh = mesh;
11 Вызывает triMesh.Triangulate()
13 Объявляет — const Eigen::VectorX<T> vertexAreas = triMesh.VertexAreas();
14 Объявляет — Eigen::VectorX<T> normalizationWeights = Eigen::VectorX<T>::Zero(triMesh.NumVertices());
16 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
17 Вызывает triplets.reserve(triMesh.NumTriangles() * 12)
19 Цикл — for (int i = 0; i < triMesh.NumTriangles(); ++i)
21   Объявляет — const int vID0 = triMesh.Triangles()(0, i);
22   Объявляет — const int vID1 = triMesh.Triangles()(1, i);
23   Объявляет — const int vID2 = triMesh.Triangles()(2, i);
24   Объявляет — const Eigen::Vector3<T> v0 = triMesh.Vertices().col(vID0);
25   Объявляет — const Eigen::Vector3<T> v1 = triMesh.Vertices().col(vID1);
26   Объявляет — const Eigen::Vector3<T> v2 = triMesh.Vertices().col(vID2);
27   Объявляет — const Eigen::Vector3<T> e01 = v1 - v0;
28   Объявляет — const Eigen::Vector3<T> e12 = v2 - v1;
29   Объявляет — const Eigen::Vector3<T> e20 = v0 - v2;
30   Если ((type == Type::COTAN) || (type == Type::UNIFORM))
32     Объявляет — T w0 = (type == Type::COTAN) ? cotangent<T>(e01, -e20) : T(1);
33     Объявляет — T w1 = (type == Type::COTAN) ? cotangent<T>(e12, -e01) : T(1);
34     Объявляет — T w2 = (type == Type::COTAN) ? cotangent<T>(e20, -e12) : T(1);
36     Обновляет normalizationWeights[vID0] операцией += с (w1 + w2)
37     Вызывает triplets.push_back(Eigen::Triplet<T>(vID0, vID0, w1))
38     Вызывает triplets.push_back(Eigen::Triplet<T>(vID0, vID2, -w1))
39     Вызывает triplets.push_back(Eigen::Triplet<T>(vID0, vID0, w2))
40     Вызывает triplets.push_back(Eigen::Triplet<T>(vID0, vID1, -w2))
42     Обновляет normalizationWeights[vID1] операцией += с (w0 + w2)
43     Вызывает triplets.push_back(Eigen::Triplet<T>(vID1, vID1, w0))
44     Вызывает triplets.push_back(Eigen::Triplet<T>(vID1, vID2, -w0))
45     Вызывает triplets.push_back(Eigen::Triplet<T>(vID1, vID1, w2))
46     Вызывает triplets.push_back(Eigen::Triplet<T>(vID1, vID0, -w2))
48     Обновляет normalizationWeights[vID2] операцией += с (w0 + w1)
49     Вызывает triplets.push_back(Eigen::Triplet<T>(vID2, vID2, w0))
50     Вызывает triplets.push_back(Eigen::Triplet<T>(vID2, vID1, -w0))
51     Вызывает triplets.push_back(Eigen::Triplet<T>(vID2, vID2, w1))
52     Вызывает triplets.push_back(Eigen::Triplet<T>(vID2, vID0, -w1))
54   Иначе
54     Если (type == Type::MEANVALUE)
56       Объявляет — T cos0 = e01.dot(-e20);
57       Если (cos0 > 0)
57         Обновляет cos0 операцией /= с e01.norm() * e20.norm()
58       Объявляет — T cos1 = -e01.dot(e12);
59       Если (cos1 > 0)
59         Обновляет cos1 операцией /= с e01.norm() * e12.norm()
60       Объявляет — T cos2 = e20.dot(-e12);
61       Если (cos2 > 0)
61         Обновляет cos2 операцией /= с e20.norm() * e12.norm()
63       Объявляет — auto safe_tan_half = [] (T cosAngle) { if (cosAngle >= 1) { return T(0); } else if (cosAngle <= -1) { return T(1e6); // arbitrary high number } else { return T(sqrt((T(1) - cosAngle) / (T(1) + cosAngle))); } };
78       Объявляет — constexpr T eps = T(1e-6);
79       Объявляет — const T w01 = safe_tan_half(cos0) / std::max<T>(eps, e01.norm());
80       Объявляет — const T w02 = safe_tan_half(cos0) / std::max<T>(eps, e20.norm());
82       Объявляет — const T w10 = safe_tan_half(cos1) / std::max<T>(eps, e01.norm());
83       Объявляет — const T w12 = safe_tan_half(cos1) / std::max<T>(eps, e12.norm());
85       Объявляет — const T w20 = safe_tan_half(cos2) / std::max<T>(eps, e20.norm());
86       Объявляет — const T w21 = safe_tan_half(cos2) / std::max<T>(eps, e12.norm());
88       Обновляет normalizationWeights[vID0] операцией += с (w01 + w02)
89       Вызывает triplets.push_back(Eigen::Triplet<T>(vID0, vID0, w02))
90       Вызывает triplets.push_back(Eigen::Triplet<T>(vID0, vID2, -w02))
91       Вызывает triplets.push_back(Eigen::Triplet<T>(vID0, vID0, w01))
92       Вызывает triplets.push_back(Eigen::Triplet<T>(vID0, vID1, -w01))
94       Обновляет normalizationWeights[vID1] операцией += с (w10 + w12)
95       Вызывает triplets.push_back(Eigen::Triplet<T>(vID1, vID1, w12))
96       Вызывает triplets.push_back(Eigen::Triplet<T>(vID1, vID2, -w12))
97       Вызывает triplets.push_back(Eigen::Triplet<T>(vID1, vID1, w10))
98       Вызывает triplets.push_back(Eigen::Triplet<T>(vID1, vID0, -w10))
100       Обновляет normalizationWeights[vID2] операцией += с (w20 + w21)
101       Вызывает triplets.push_back(Eigen::Triplet<T>(vID2, vID2, w21))
102       Вызывает triplets.push_back(Eigen::Triplet<T>(vID2, vID1, -w21))
103       Вызывает triplets.push_back(Eigen::Triplet<T>(vID2, vID2, w20))
104       Вызывает triplets.push_back(Eigen::Triplet<T>(vID2, vID0, -w20))
108 Объявляет — std::vector<Eigen::Triplet<T>> extendedDimensionTriplets;
109 Вызывает extendedDimensionTriplets.reserve(triplets.size() * dim)
110 Перебор — for (const Eigen::Triplet<T>& triplet : triplets)
112   Объявляет — const int vID0 = triplet.row();
113   Объявляет — const int vID1 = triplet.col();
115   Объявляет — const T normalizedValue = triplet.value() / normalizationWeights[vID0];
118   Объявляет — const T areaWeightedValue = (vertexAreas[vID0] > 0) ? (normalizedValue / sqrt(vertexAreas[vID0])) : 0;
120   Цикл — for (int k = 0; k < dim; k++)
122     Вызывает extendedDimensionTriplets.push_back(Eigen::Triplet<T>(dim * vID0 + k, dim * vID1 + k, areaWeightedValue))
126 Объявляет — SparseMatrix<T> laplacianMatrix(triMesh.NumVertices() * dim, triMesh.NumVertices() * dim);
127 Вызывает laplacianMatrix.setFromTriplets(extendedDimensionTriplets.begin(), extendedDimensionTriplets.end())
128 Возвращает laplacianMatrix
```

<a id="sym-487268"></a>

## CARBON_NAMESPACE_BEGIN::__anone2f2caf30102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/VertexLaplacian.cpp, строка 63 · function

```
CARBON_NAMESPACE_BEGIN::__anone2f2caf30102(T cosAngle)
```

Лямбда AST · строки 63–76

```
63 Захват лямбды — []
64 Если (cosAngle >= 1)
66   Возвращает T(0)
68 Иначе
68   Если (cosAngle <= -1)
70     Возвращает T(1e6)
72   Иначе
74     Возвращает T(sqrt((T(1) - cosAngle) / (T(1) + cosAngle)))
```

<a id="sym-487269"></a>

## VertexLaplacian::SetRestPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/VertexLaplacian.cpp, строка 132 · function

```
void VertexLaplacian::SetRestPose(const Mesh<T> & mesh,Type type)
```

AST · строки 132–132

```
132 Записывает в m_laplacianMatrix значение LaplacianMatrix(mesh, type, 3)
```

<a id="sym-487270"></a>

## VertexLaplacian::EvaluateLaplacianOnOffsets

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/VertexLaplacian.cpp, строка 136 · function

```
DiffDataMatrix<T,3,-1> VertexLaplacian::EvaluateLaplacianOnOffsets(const DiffDataMatrix<T,3,-1> & vertexOffsets,const T laplacianWeight) const
```

AST · строки 136–162

```
138 Если (vertexOffsets.Size() != m_laplacianMatrix.rows())
140   Вызывает CARBON_CRITICAL("size of vertex offsets and laplacian matrix does not match: {} vs {}", vertexOffsets.Size(), m_laplacianMatrix.rows())
143 Объявляет — const T laplacianWeightSqrt = std::sqrt(laplacianWeight);
144 Объявляет — Vector<T> outputData = laplacianWeightSqrt * (m_laplacianMatrix * vertexOffsets.Value());
146 Объявляет — JacobianConstPtr<T> Jacobian;
148 Если (vertexOffsets.HasJacobian())
150   Если (laplacianWeightSqrt != T(1))
152     Объявляет — SparseMatrix<T> localJacobian = laplacianWeightSqrt * m_laplacianMatrix;
153     Записывает в Jacobian значение vertexOffsets.Jacobian().Premultiply(localJacobian)
155   Иначе
157     Записывает в Jacobian значение vertexOffsets.Jacobian().Premultiply(m_laplacianMatrix)
161 Возвращает DiffDataMatrix<T, 3, -1>(3, vertexOffsets.Cols(), DiffData<T>(std::move(outputData), Jacobian))
```

<a id="sym-487271"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 7–110

```
12 Если (!element.IsObject())
14   Вызывает LOG_ERROR("params json is not an object")
15   Возвращает false
18 Объявляет — const auto& paramsMap = element.Object();
20 Если (paramsMap.contains("falloff_type") && paramsMap.at("falloff_type").IsString())
22   Объявляет — const std::string falloffTypeStr = paramsMap.at("falloff_type").Get<std::string>();
23   Если (falloffTypeStr == "Volume")
25     Записывает в falloffType значение FalloffType::Volume
27   Иначе
27     Если (falloffTypeStr == "Surface")
29       Записывает в falloffType значение FalloffType::Surface
31     Иначе
33       Вызывает LOG_ERROR("Unrecognized falloff_type parameter {}", falloffTypeStr)
34       Возвращает false
37 Иначе
39   Вызывает LOG_ERROR("Failed to find falloff_type parameter")
40   Возвращает false
43 Если (paramsMap.contains("exclusive_bind"))
45   Записывает в bExclusiveBind значение paramsMap.at("exclusive_bind").Boolean()
47 Иначе
49   Вызывает LOG_ERROR("Failed to find exclusive_bind parameter")
50   Возвращает false
54 Если (paramsMap.contains("max_distance") && paramsMap.at("max_distance").IsNumber())
56   Записывает в maxDistance значение static_cast<T>(paramsMap.at("max_distance").Get<float>())
58 Иначе
60   Вызывает LOG_ERROR("Failed to find max_distance parameter")
61   Возвращает false
64 Если (paramsMap.contains("weight_threshold") && paramsMap.at("weight_threshold").IsNumber())
66   Записывает в weightThreshold значение static_cast<T>(paramsMap.at("weight_threshold").Get<float>())
68 Иначе
70   Вызывает LOG_ERROR("Failed to find weight_threshold parameter")
71   Возвращает false
74 Если (paramsMap.contains("auto_weight_threshold"))
76   Записывает в bAutoWeightThreshold значение paramsMap.at("auto_weight_threshold").Boolean()
78 Иначе
80   Вызывает LOG_ERROR("Failed to find auto_weight_threshold parameter")
81   Возвращает false
84 Если (paramsMap.contains("normal_offset") && paramsMap.at("normal_offset").IsNumber())
86   Записывает в normalOffset значение static_cast<T>(paramsMap.at("normal_offset").Get<float>())
88 Иначе
90   Вызывает LOG_INFO("Optional normal_offset parameter not present")
91   Записывает в normalOffset значение 0
94 Если (paramsMap.contains("wrapped_mesh_vertex_indices_to_apply_to") && paramsMap.at("wrapped_mesh_vertex_indices_to_apply_to").IsArray())
96   Объявляет — std::vector<int> wrappedMeshVertexIndicesToApplyToVec = paramsMap.at("wrapped_mesh_vertex_indices_to_apply_to").Get<std::vector<int>>();
97   Записывает в wrappedMeshVertexIndicesToApplyTo значение Eigen::VectorXi(int(wrappedMeshVertexIndicesToApplyToVec.size()))
98   Цикл — for (size_t i = 0; i < wrappedMeshVertexIndicesToApplyToVec.size(); ++i)
100     Записывает в wrappedMeshVertexIndicesToApplyTo(static_cast<int>(i)) значение wrappedMeshVertexIndicesToApplyToVec[i]
103 Иначе
105   Вызывает LOG_INFO("Optional wrapped_mesh_vertex_indices_to_apply_to parameter not present")
106   Записывает в wrappedMeshVertexIndicesToApplyTo значение Eigen::VectorXi()
109 Возвращает true
```

<a id="sym-487272"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 113 · function

```
bool ToBinaryFile(FILE * pFile,const WrapDeformerParams<T> & params)
```

AST · строки 113–125

```
115 Объявляет — bool success = true;
116 Обновляет success операцией &= с io::ToBinaryFile(pFile, params.version)
117 Обновляет success операцией &= с io::ToBinaryFile(pFile, params.bExclusiveBind)
118 Обновляет success операцией &= с io::ToBinaryFile(pFile, static_cast<int>(params.falloffType))
119 Обновляет success операцией &= с io::ToBinaryFile(pFile, params.maxDistance)
120 Обновляет success операцией &= с io::ToBinaryFile(pFile, params.weightThreshold)
121 Обновляет success операцией &= с io::ToBinaryFile(pFile, params.bAutoWeightThreshold)
122 Обновляет success операцией &= с io::ToBinaryFile(pFile, params.normalOffset)
123 Обновляет success операцией &= с io::ToBinaryFile(pFile, params.wrappedMeshVertexIndicesToApplyTo)
124 Возвращает success
```

<a id="sym-487273"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 128 · function

```
bool FromBinaryFile(FILE * pFile,WrapDeformerParams<T> & params)
```

AST · строки 128–162

```
130 Объявляет — bool success = true;
131 Объявляет — int32_t version;
132 Обновляет success операцией &= с io::FromBinaryFile(pFile, version)
133 Если (success && version == 2)
135   Обновляет success операцией &= с io::FromBinaryFile(pFile, params.bExclusiveBind)
136   Объявляет — int falloffType;
137   Обновляет success операцией &= с io::FromBinaryFile(pFile, falloffType)
138   Записывает в params.falloffType значение static_cast<typename WrapDeformerParams<T>::FalloffType>(falloffType)
139   Обновляет success операцией &= с io::FromBinaryFile(pFile, params.maxDistance)
140   Обновляет success операцией &= с io::FromBinaryFile(pFile, params.weightThreshold)
141   Обновляет success операцией &= с io::FromBinaryFile(pFile, params.bAutoWeightThreshold)
142   Обновляет success операцией &= с io::FromBinaryFile(pFile, params.normalOffset)
143   Обновляет success операцией &= с io::FromBinaryFile(pFile, params.wrappedMeshVertexIndicesToApplyTo)
145 Иначе
145   Если (success && version == 1)
147     Обновляет success операцией &= с io::FromBinaryFile(pFile, params.bExclusiveBind)
148     Объявляет — int falloffType;
149     Обновляет success операцией &= с io::FromBinaryFile(pFile, falloffType)
150     Записывает в params.falloffType значение static_cast<typename WrapDeformerParams<T>::FalloffType>(falloffType)
151     Обновляет success операцией &= с io::FromBinaryFile(pFile, params.maxDistance)
152     Обновляет success операцией &= с io::FromBinaryFile(pFile, params.weightThreshold)
153     Обновляет success операцией &= с io::FromBinaryFile(pFile, params.bAutoWeightThreshold)
154     Записывает в params.normalOffset значение 0
155     Записывает в params.wrappedMeshVertexIndicesToApplyTo значение Eigen::VectorXi()
157   Иначе
159     Записывает в success значение false
161 Возвращает success
```

<a id="sym-487274"></a>

## WrapDeformer::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 165 · function

```
void WrapDeformer::Init(const std::shared_ptr<const Mesh<T>> & driverMesh,const std::shared_ptr<const Mesh<T>> & wrappedMesh,const WrapDeformerParams<T> & params)
```

AST · строки 165–169

```
167 Вызывает SetMeshes(driverMesh, wrappedMesh)
168 Вызывает Init(params)
```

<a id="sym-487275"></a>

## WrapDeformer::SetMeshes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 172 · function

```
void WrapDeformer::SetMeshes(const std::shared_ptr<const Mesh<T>> & driverMesh,const std::shared_ptr<const Mesh<T>> & wrappedMesh)
```

AST · строки 172–181

```
174 Записывает в m_driverMesh значение driverMesh
175 Записывает в m_wrappedMesh значение wrappedMesh
177 Если (driverMesh && driverMesh->NumQuads() > 0)
179   Вызывает CARBON_CRITICAL("Driver mesh must contain triangles only; please re-triangulate it")
```

<a id="sym-487276"></a>

## WrapDeformer::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 184 · function

```
void WrapDeformer::Init(const WrapDeformerParams<T> & params)
```

AST · строки 184–320

```
186 Если (!m_driverMesh || !m_wrappedMesh)
188   Вызывает CARBON_CRITICAL("driver and wrapped meshes must be initialized in order to Initialize the WrapDeformer")
191 Записывает в m_wrappingParams значение params
193 Если (m_wrappingParams.falloffType != WrapDeformerParams<T>::FalloffType::Volume)
195   Вызывает CARBON_CRITICAL("Only a FalloffType of Volume is implemented currently; Surface falloff is not allowed")
199 Цикл — for (int i = 0; i < params.wrappedMeshVertexIndicesToApplyTo.size(); ++i)
201   Если (params.wrappedMeshVertexIndicesToApplyTo(i) >= m_wrappedMesh->NumVertices() || params.wrappedMeshVertexIndicesToApplyTo(i) < 0)
203     Вызывает CARBON_CRITICAL("wrappedMeshVertexIndicesToApplyTo value {} is out of range for the wrappedMesh", params.wrappedMeshVertexIndicesToApplyTo(i))
207 Объявляет — AABBTree<T> driverAabbTree(m_driverMesh->Vertices().transpose(), m_driverMesh->Triangles().transpose());
209 Вызывает m_driverMeshCorrespondenceClosestPointData.clear()
210 Вызывает m_driverMeshCorrespondenceClosestPointData.resize(m_wrappedMesh->Vertices().cols(), {})
213 Объявляет — T maxDistance = m_wrappingParams.maxDistance;
216 Если (std::fabs(m_wrappingParams.maxDistance) < std::numeric_limits<T>::epsilon())
218   Записывает в maxDistance значение std::numeric_limits<T>::max()
221 Если (m_wrappingParams.bExclusiveBind)
223   Цикл — for (int vID = 0; vID < m_wrappedMesh->Vertices().cols(); ++vID)
225     Объявляет — auto [tID, bcWeights, dist] = driverAabbTree.getClosestPoint(m_wrappedMesh->Vertices().col(vID).transpose(), maxDistance);
226     Если (tID >= 0)
228       Объявляет — BarycentricCoordinates<T> bc(m_driverMesh->Triangles().col(tID), bcWeights.transpose());
229       Записывает в m_driverMeshCorrespondenceClosestPointData[vID] значение { ClosestPointData<T>(m_driverMesh->Vertices(), m_wrappedMesh->Vertices().col(vID).transpose(), bc, 1) }
231     Иначе
233       Вызывает LOG_WARNING("No closest point found in range for vertex {}", vID)
237 Иначе
239   Если (m_wrappingParams.bAutoWeightThreshold)
244     Объявляет — T maxMinDistanceSq = 0;
245     Цикл — for (int vID = 0; vID < m_wrappedMesh->Vertices().cols(); ++vID)
247       Объявляет — auto [tID, bcWeights, distSq] = driverAabbTree.getClosestPoint(m_wrappedMesh->Vertices().col(vID).transpose(), std::numeric_limits<T>::max());
248       Если (distSq > maxMinDistanceSq)
250         Записывает в maxMinDistanceSq значение distSq
254     Записывает в maxDistance значение std::sqrt(maxMinDistanceSq)
259   Цикл — for (int vID = 0; vID < m_wrappedMesh->Vertices().cols(); ++vID)
261     Объявляет — auto closestPoints = driverAabbTree.getAllPointsWithinDistance(m_wrappedMesh->Vertices().col(vID).transpose(), maxDistance + std::numeric_limits<T>::epsilon());
263     Если (closestPoints.empty())
265       Записывает в m_driverMeshCorrespondenceClosestPointData[vID] значение {}
267     Иначе
269       Объявляет — T totalWeight = 0;
270       Вызывает m_driverMeshCorrespondenceClosestPointData[vID].resize(closestPoints.size())
271       Цикл — for (size_t i = 0; i < closestPoints.size(); ++i)
273         Объявляет — BarycentricCoordinates<T> bc(m_driverMesh->Triangles().col(std::get<0>(closestPoints[i])), std::get<1>(closestPoints[i]).transpose());
274         Объявляет — const T dist = std::sqrt(std::get<2>(closestPoints[i]));
276         Если (dist < std::numeric_limits<T>::epsilon())
278           Записывает в m_driverMeshCorrespondenceClosestPointData[vID] значение { ClosestPointData<T>(m_driverMesh->Vertices(), m_wrappedMesh->Vertices().col(vID).transpose(), bc, 1.0f) }
280           Записывает в totalWeight значение 1.0f
281           Выходит из ближайшего цикла или switch — break;
283         Иначе
285           Записывает в m_driverMeshCorrespondenceClosestPointData[vID][i] значение ClosestPointData<T>(m_driverMesh->Vertices(), m_wrappedMesh->Vertices().col(vID).transpose(), bc, 1 / dist)
287           Обновляет totalWeight операцией += с m_driverMeshCorrespondenceClosestPointData[vID][i].weight
292       Объявляет — T newTotalWeight = 0;
293       Объявляет — std::vector<size_t> pointsToUse;
294       Цикл — for (size_t i = 0; i < m_driverMeshCorrespondenceClosestPointData[vID].size(); ++i)
296         Обновляет m_driverMeshCorrespondenceClosestPointData[vID][i].weight операцией /= с totalWeight
297         Если (m_driverMeshCorrespondenceClosestPointData[vID][i].weight >= m_wrappingParams.weightThreshold)
299           Обновляет newTotalWeight операцией += с m_driverMeshCorrespondenceClosestPointData[vID][i].weight
300           Вызывает pointsToUse.emplace_back(i)
305       Если (!m_wrappingParams.bAutoWeightThreshold)
308         Объявляет — std::vector<ClosestPointData<T>> finalNormalizedPoints;
309         Цикл — for (size_t i = 0; i < pointsToUse.size(); ++i)
311           Объявляет — ClosestPointData<T> reweightedData = m_driverMeshCorrespondenceClosestPointData[vID][pointsToUse[i]];
312           Обновляет reweightedData.weight операцией /= с newTotalWeight
313           Вызывает finalNormalizedPoints.emplace_back(reweightedData)
315         Записывает в m_driverMeshCorrespondenceClosestPointData[vID] значение finalNormalizedPoints
```

<a id="sym-487277"></a>

## WrapDeformer::Params

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 323 · function

```
const WrapDeformerParams<T> & WrapDeformer::Params() const
```

Границы Ctags · строки 323–326

```
325 Возвращает m_wrappingParams
```

<a id="sym-487278"></a>

## WrapDeformer::GetDriverMeshClosestPointBarycentricCoordinates

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 329 · function

```
void WrapDeformer::GetDriverMeshClosestPointBarycentricCoordinates(std::vector<BarycentricCoordinates<T>> & driverMeshClosestPointBarycentricCoordinates) const
```

AST · строки 329–349

```
331 Если (!m_driverMesh)
333   Вызывает CARBON_CRITICAL("wrap deformer is not initialized")
336 Вызывает driverMeshClosestPointBarycentricCoordinates.resize(m_driverMeshCorrespondenceClosestPointData.size())
337 Цикл — for (size_t i = 0; i < m_driverMeshCorrespondenceClosestPointData.size(); ++i)
339   Объявляет — T highestWeight = 0;
340   Цикл — for (size_t j = 0; j < m_driverMeshCorrespondenceClosestPointData[i].size(); ++j)
342     Если (m_driverMeshCorrespondenceClosestPointData[i][j].weight >= highestWeight)
344       Записывает в highestWeight значение m_driverMeshCorrespondenceClosestPointData[i][j].weight
345       Записывает в driverMeshClosestPointBarycentricCoordinates[i] значение m_driverMeshCorrespondenceClosestPointData[i][j].bcs
```

<a id="sym-487279"></a>

## WrapDeformer::Deform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 353 · function

```
void WrapDeformer::Deform(const Eigen::Matrix<T,3,-1> & deformedDriverMeshVertices,Eigen::Matrix<T,3,-1> & deformedWrappedMeshVertices) const
```

AST · строки 353–400

```
355 Если (!m_driverMesh)
357   Вызывает CARBON_CRITICAL("wrap deformer is not initialized")
360 Если (deformedDriverMeshVertices.cols() != m_driverMesh->Vertices().cols())
362   Вызывает CARBON_CRITICAL("incorrect number of driver vertices for wrap deformer")
365 Объявляет — Eigen::Matrix<T, 3, -1> origVertices = deformedWrappedMeshVertices;
367 Если (deformedWrappedMeshVertices.cols() == 0)
369   Записывает в deformedWrappedMeshVertices значение m_wrappedMesh->Vertices()
371 Иначе
371   Если (deformedWrappedMeshVertices.cols() != m_wrappedMesh->Vertices().cols())
373     Вызывает CARBON_CRITICAL("deformedWrappedMeshVertices must either be empty or the correct size for the wrapped mesh")
377 Объявляет — Eigen::VectorXi wrappedMeshVertexIndicesToApplyTo = m_wrappingParams.wrappedMeshVertexIndicesToApplyTo;
378 Если (m_wrappingParams.wrappedMeshVertexIndicesToApplyTo.size() == 0)
380   Вызывает wrappedMeshVertexIndicesToApplyTo.resize(deformedWrappedMeshVertices.cols())
381   Цикл — for (int i = 0; i < wrappedMeshVertexIndicesToApplyTo.size(); ++i)
383     Записывает в wrappedMeshVertexIndicesToApplyTo[i] значение i
386 Цикл — for (int j = 0; j < wrappedMeshVertexIndicesToApplyTo.size(); ++j)
388   Объявляет — int vID = wrappedMeshVertexIndicesToApplyTo(j);
390   Если (m_driverMeshCorrespondenceClosestPointData[vID].size() > 0)
392     Объявляет — Eigen::Vector<T, 3> weightedSum = Eigen::Vector<T, 3>::Zero();
393     Цикл — for (size_t i = 0; i < m_driverMeshCorrespondenceClosestPointData[vID].size(); ++i)
395       Обновляет weightedSum операцией += с m_driverMeshCorrespondenceClosestPointData[vID][i].CalculateTransformedPoint(deformedDriverMeshVertices, m_wrappingParams.normalOffset) * m_driverMeshCorrespondenceClosestPointData[vID][i].weight
397     Записывает в deformedWrappedMeshVertices.col(vID) значение weightedSum
```

<a id="sym-487280"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 403 · function

```
bool ToBinaryFile(FILE * pFile,const WrapDeformer<T> & wrapDeformer)
```

AST · строки 403–412

```
405 Объявляет — bool success = true;
406 Обновляет success операцией &= с io::ToBinaryFile(pFile, wrapDeformer.m_version)
407 Обновляет success операцией &= с io::ToBinaryFile(pFile, wrapDeformer.m_driverMesh)
408 Обновляет success операцией &= с io::ToBinaryFile(pFile, wrapDeformer.m_wrappedMesh)
409 Обновляет success операцией &= с io::ToBinaryFile(pFile, wrapDeformer.m_driverMeshCorrespondenceClosestPointData)
410 Обновляет success операцией &= с ToBinaryFile(pFile, wrapDeformer.m_wrappingParams)
411 Возвращает success
```

<a id="sym-487281"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 415 · function

```
bool FromBinaryFile(FILE * pFile,WrapDeformer<T> & wrapDeformer)
```

AST · строки 415–445

```
417 Объявляет — bool success = true;
418 Объявляет — int32_t version;
419 Обновляет success операцией &= с io::FromBinaryFile<int32_t>(pFile, version)
420 Если (success && version == 2)
422   Объявляет — std::shared_ptr<Mesh<T>> driverMesh, wrappedMesh;
423   Обновляет success операцией &= с io::FromBinaryFile(pFile, driverMesh)
424   Обновляет success операцией &= с io::FromBinaryFile(pFile, wrappedMesh)
425   Вызывает wrapDeformer.SetMeshes(driverMesh, wrappedMesh)
426   Обновляет success операцией &= с io::FromBinaryFile(pFile, wrapDeformer.m_driverMeshCorrespondenceClosestPointData)
427   Обновляет success операцией &= с FromBinaryFile(pFile, wrapDeformer.m_wrappingParams)
429 Иначе
429   Если (success && version == 1)
431     Объявляет — std::shared_ptr<Mesh<T>> driverMesh = std::make_shared<Mesh<T>>();
432     Обновляет success операцией &= с io::FromBinaryFile(pFile, *driverMesh)
433     Записывает в wrapDeformer.m_driverMesh значение driverMesh
434     Объявляет — std::shared_ptr<Mesh<T>> wrappedMesh = std::make_shared<Mesh<T>>();
435     Обновляет success операцией &= с io::FromBinaryFile(pFile, *wrappedMesh)
436     Записывает в wrapDeformer.m_wrappedMesh значение wrappedMesh
437     Обновляет success операцией &= с io::FromBinaryFile(pFile, wrapDeformer.m_driverMeshCorrespondenceClosestPointData)
438     Обновляет success операцией &= с FromBinaryFile(pFile, wrapDeformer.m_wrappingParams)
440   Иначе
442     Записывает в success значение false
444 Возвращает success
```

<a id="sym-487282"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 468 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,WrapDeformerParams<T> & params)
```

AST · строки 468–510

```
470 Если (!stream)
472   Возвращает false
475 Объявляет — bool success = true;
476 Объявляет — int32_t version;
478 Обновляет success операцией &= с io::FromBinaryFile(stream, version)
480 Если (success && version == 2)
482   Обновляет success операцией &= с io::FromBinaryFile(stream, params.bExclusiveBind)
483   Объявляет — int falloffType;
484   Обновляет success операцией &= с io::FromBinaryFile(stream, falloffType)
485   Записывает в params.falloffType значение static_cast<typename WrapDeformerParams<T>::FalloffType>(falloffType)
486   Обновляет success операцией &= с io::FromBinaryFile(stream, params.maxDistance)
487   Обновляет success операцией &= с io::FromBinaryFile(stream, params.weightThreshold)
488   Обновляет success операцией &= с io::FromBinaryFile(stream, params.bAutoWeightThreshold)
489   Обновляет success операцией &= с io::FromBinaryFile(stream, params.normalOffset)
490   Обновляет success операцией &= с io::FromBinaryFile(stream, params.wrappedMeshVertexIndicesToApplyTo)
492 Иначе
492   Если (success && version == 1)
494     Обновляет success операцией &= с io::FromBinaryFile(stream, params.bExclusiveBind)
495     Объявляет — int falloffType;
496     Обновляет success операцией &= с io::FromBinaryFile(stream, falloffType)
497     Записывает в params.falloffType значение static_cast<typename WrapDeformerParams<T>::FalloffType>(falloffType)
498     Обновляет success операцией &= с io::FromBinaryFile(stream, params.maxDistance)
499     Обновляет success операцией &= с io::FromBinaryFile(stream, params.weightThreshold)
500     Обновляет success операцией &= с io::FromBinaryFile(stream, params.bAutoWeightThreshold)
501     Записывает в params.normalOffset значение 0
502     Записывает в params.wrappedMeshVertexIndicesToApplyTo значение Eigen::VectorXi()
504   Иначе
506     Записывает в success значение false
509 Возвращает success
```

<a id="sym-487283"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 513 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,WrapDeformer<T> & wrapDeformer)
```

AST · строки 513–551

```
515 Если (!stream)
517   Возвращает false
520 Объявляет — bool success = true;
521 Объявляет — int32_t version;
523 Обновляет success операцией &= с io::FromBinaryFile(stream, version)
525 Если (success && version == 2)
527   Объявляет — std::shared_ptr<Mesh<T>> driverMesh, wrappedMesh;
528   Обновляет success операцией &= с io::FromBinaryFile(stream, driverMesh)
529   Обновляет success операцией &= с io::FromBinaryFile(stream, wrappedMesh)
530   Вызывает wrapDeformer.SetMeshes(driverMesh, wrappedMesh)
531   Обновляет success операцией &= с io::FromBinaryFile(stream, wrapDeformer.m_driverMeshCorrespondenceClosestPointData)
532   Обновляет success операцией &= с FromBinaryFile(stream, wrapDeformer.m_wrappingParams)
534 Иначе
534   Если (success && version == 1)
536     Объявляет — std::shared_ptr<Mesh<T>> driverMesh = std::make_shared<Mesh<T>>();
537     Обновляет success операцией &= с io::FromBinaryFile(stream, *driverMesh)
538     Записывает в wrapDeformer.m_driverMesh значение driverMesh
539     Объявляет — std::shared_ptr<Mesh<T>> wrappedMesh = std::make_shared<Mesh<T>>();
540     Обновляет success операцией &= с io::FromBinaryFile(stream, *wrappedMesh)
541     Записывает в wrapDeformer.m_wrappedMesh значение wrappedMesh
542     Обновляет success операцией &= с io::FromBinaryFile(stream, wrapDeformer.m_driverMeshCorrespondenceClosestPointData)
543     Обновляет success операцией &= с FromBinaryFile(stream, wrapDeformer.m_wrappingParams)
545   Иначе
547     Записывает в success значение false
550 Возвращает success
```

<a id="sym-487284"></a>

## impl::CreateMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/MKLWrapper.cpp, строка 13 · prototype

```
sparse_status_t impl::CreateMKLSparseMatrix(const Eigen::SparseMatrix<T,Options> & A,sparse_matrix_t & mklA)
```

Реализация для этой записи пока не установлена.

<a id="sym-487285"></a>

## impl::CreateMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/MKLWrapper.cpp, строка 16 · function

```
sparse_status_t impl::CreateMKLSparseMatrix(const Eigen::SparseMatrix<float,Eigen::ColMajor> & A,sparse_matrix_t & mklA)
```

AST · строки 16–20

```
18 Возвращает mkl_sparse_s_create_csc(&mklA, SPARSE_INDEX_BASE_ZERO, int(A.rows()), int(A.cols()), (int*)A.outerIndexPtr(), (int*)A.outerIndexPtr() + 1, (int*)A.innerIndexPtr(), (float*)A.valuePtr())
```

<a id="sym-487286"></a>

## impl::CreateMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/MKLWrapper.cpp, строка 23 · function

```
sparse_status_t impl::CreateMKLSparseMatrix(const Eigen::SparseMatrix<float,Eigen::RowMajor> & A,sparse_matrix_t & mklA)
```

AST · строки 23–27

```
25 Возвращает mkl_sparse_s_create_csr(&mklA, SPARSE_INDEX_BASE_ZERO, int(A.rows()), int(A.cols()), (int*)A.outerIndexPtr(), (int*)A.outerIndexPtr() + 1, (int*)A.innerIndexPtr(), (float*)A.valuePtr())
```

<a id="sym-487287"></a>

## impl::CreateMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/MKLWrapper.cpp, строка 30 · function

```
sparse_status_t impl::CreateMKLSparseMatrix(const Eigen::SparseMatrix<double,Eigen::ColMajor> & A,sparse_matrix_t & mklA)
```

AST · строки 30–34

```
32 Возвращает mkl_sparse_d_create_csc(&mklA, SPARSE_INDEX_BASE_ZERO, int(A.rows()), int(A.cols()), (int*)A.outerIndexPtr(), (int*)A.outerIndexPtr() + 1, (int*)A.innerIndexPtr(), (double*)A.valuePtr())
```

<a id="sym-487288"></a>

## impl::CreateMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/MKLWrapper.cpp, строка 37 · function

```
sparse_status_t impl::CreateMKLSparseMatrix(const Eigen::SparseMatrix<double,Eigen::RowMajor> & A,sparse_matrix_t & mklA)
```

AST · строки 37–41

```
39 Возвращает mkl_sparse_d_create_csr(&mklA, SPARSE_INDEX_BASE_ZERO, int(A.rows()), int(A.cols()), (int*)A.outerIndexPtr(), (int*)A.outerIndexPtr() + 1, (int*)A.innerIndexPtr(), (double*)A.valuePtr())
```

<a id="sym-487289"></a>

## impl::ExportMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/MKLWrapper.cpp, строка 44 · prototype

```
sparse_status_t impl::ExportMKLSparseMatrix(sparse_matrix_t A,sparse_index_base_t * indexing,MKL_INT * rows,MKL_INT * cols,MKL_INT ** inner_start,MKL_INT ** inner_end,MKL_INT ** inner_index,T ** values)
```

Реализация для этой записи пока не установлена.

<a id="sym-487290"></a>

## impl::ExportMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/MKLWrapper.cpp, строка 54 · function

```
sparse_status_t impl::ExportMKLSparseMatrix(sparse_matrix_t A,sparse_index_base_t * indexing,MKL_INT * rows,MKL_INT * cols,MKL_INT ** inner_start,MKL_INT ** inner_end,MKL_INT ** inner_index,float ** values)
```

Возвращает результат mkl_sparse_s_export_csc с аргументами A, indexing, rows, cols, inner_start, inner_end, inner_index, values. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–64

```
63 Возвращает mkl_sparse_s_export_csc(A, indexing, rows, cols, inner_start, inner_end, inner_index, values)
```

<a id="sym-487291"></a>

## impl::ExportMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/MKLWrapper.cpp, строка 67 · function

```
sparse_status_t impl::ExportMKLSparseMatrix(sparse_matrix_t A,sparse_index_base_t * indexing,MKL_INT * rows,MKL_INT * cols,MKL_INT ** inner_start,MKL_INT ** inner_end,MKL_INT ** inner_index,float ** values)
```

Возвращает результат mkl_sparse_s_export_csr с аргументами A, indexing, rows, cols, inner_start, inner_end, inner_index, values. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–77

```
76 Возвращает mkl_sparse_s_export_csr(A, indexing, rows, cols, inner_start, inner_end, inner_index, values)
```

<a id="sym-487292"></a>

## impl::ExportMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/MKLWrapper.cpp, строка 80 · function

```
sparse_status_t impl::ExportMKLSparseMatrix(sparse_matrix_t A,sparse_index_base_t * indexing,MKL_INT * rows,MKL_INT * cols,MKL_INT ** inner_start,MKL_INT ** inner_end,MKL_INT ** inner_index,double ** values)
```

Возвращает результат mkl_sparse_d_export_csc с аргументами A, indexing, rows, cols, inner_start, inner_end, inner_index, values. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–90

```
89 Возвращает mkl_sparse_d_export_csc(A, indexing, rows, cols, inner_start, inner_end, inner_index, values)
```

<a id="sym-487293"></a>

## impl::ExportMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/MKLWrapper.cpp, строка 93 · function

```
sparse_status_t impl::ExportMKLSparseMatrix(sparse_matrix_t A,sparse_index_base_t * indexing,MKL_INT * rows,MKL_INT * cols,MKL_INT ** inner_start,MKL_INT ** inner_end,MKL_INT ** inner_index,double ** values)
```

Возвращает результат mkl_sparse_d_export_csr с аргументами A, indexing, rows, cols, inner_start, inner_end, inner_index, values. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–103

```
102 Возвращает mkl_sparse_d_export_csr(A, indexing, rows, cols, inner_start, inner_end, inner_index, values)
```

<a id="sym-487294"></a>

## impl::CreateEigenSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/MKLWrapper.cpp, строка 107 · function

```
void impl::CreateEigenSparseMatrix(int rows,int cols,int * inner_start,int * inner_end,int * inner_index,T * values,Eigen::SparseMatrix<T,Options> & A)
```

AST · строки 107–126

```
109 Вызывает A.resize(rows, cols)
110 Объявляет — int totalNonZeros = 0;
111 Цикл — for (int i = 0; i < int(A.outerSize()); i++)
113   Обновляет totalNonZeros операцией += с inner_end[i] - inner_start[i]
115 Вызывает A.resizeNonZeros(totalNonZeros)
116 Объявляет — int counter = 0;
117 Цикл — for (int i = 0; i < int(A.outerSize()); i++)
119   Записывает в A.outerIndexPtr()[i] значение counter
120   Объявляет — const int nonZeros = inner_end[i] - inner_start[i];
121   Вызывает memcpy(A.innerIndexPtr() + counter, inner_index + inner_start[i], sizeof(int) * nonZeros)
122   Вызывает memcpy(A.valuePtr() + counter, values + inner_start[i], sizeof(T) * nonZeros)
123   Обновляет counter операцией += с nonZeros
125 Записывает в A.outerIndexPtr()[A.outerSize()] значение totalNonZeros
```

<a id="sym-487295"></a>

## CreateMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/MKLWrapper.cpp, строка 132 · function

```
sparse_matrix_t CreateMKLSparseMatrix(const Eigen::SparseMatrix<T,Options> & A)
```

AST · строки 132–147

```
134 Объявляет — sparse_matrix_t mklA = nullptr;
135 Если (!A.isCompressed())
137   Вызывает CARBON_CRITICAL("can only convert compressed matrice to mkl")
140 Объявляет — sparse_status_t status = impl::CreateMKLSparseMatrix(A, mklA);
142 Если (status != SPARSE_STATUS_SUCCESS)
144   Вызывает CARBON_CRITICAL("failure to allocate mkl matrix {}", status)
146 Возвращает mklA
```

<a id="sym-487296"></a>

## CreateEigenSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/MKLWrapper.cpp, строка 156 · function

```
void CreateEigenSparseMatrix(sparse_matrix_t mklA,Eigen::SparseMatrix<T,Options> & A)
```

AST · строки 156–171

```
158 Объявляет — sparse_index_base_t indexing;
159 Объявляет — MKL_INT rows, cols;
160 Объявляет — MKL_INT* inner_start;
161 Объявляет — MKL_INT* inner_end;
162 Объявляет — MKL_INT* inner_index;
163 Объявляет — T* values;
165 Объявляет — sparse_status_t status = impl::ExportMKLSparseMatrix<T, Options>(mklA, &indexing, &rows, &cols, &inner_start, &inner_end, &inner_index, &values);
166 Если ((status != SPARSE_STATUS_SUCCESS) || (indexing == SPARSE_INDEX_BASE_ONE))
168   Вызывает CARBON_CRITICAL("failure to export mkl matrix {}", status)
170 Вызывает impl::CreateEigenSparseMatrix<T>(rows, cols, inner_start, inner_end, inner_index, values, A)
```

<a id="sym-487297"></a>

## ComputeAtA

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/MKLWrapper.cpp, строка 180 · function

```
void ComputeAtA(const Eigen::SparseMatrix<T,Options> & A,Eigen::SparseMatrix<T,Options> & AtA)
```

AST · строки 180–203

```
182 Объявляет — sparse_matrix_t mklA = CreateMKLSparseMatrix(A);
184 Объявляет — sparse_matrix_t mklAtA = nullptr;
185 Объявляет — matrix_descr descrA { SPARSE_MATRIX_TYPE_GENERAL, {}, {} };
186 Объявляет — sparse_status_t status = mkl_sparse_sp2m(SPARSE_OPERATION_TRANSPOSE, descrA, mklA, SPARSE_OPERATION_NON_TRANSPOSE, descrA, mklA, SPARSE_STAGE_FULL_MULT, &mklAtA);
190 Если (status != SPARSE_STATUS_SUCCESS)
192   Вызывает mkl_sparse_destroy(mklA)
193   Вызывает CARBON_CRITICAL("failure to perform sparse AtA {}", std::to_string(status))
197 Вызывает mkl_sparse_order(mklAtA)
199 Вызывает CreateEigenSparseMatrix(mklAtA, AtA)
201 Вызывает mkl_sparse_destroy(mklA)
202 Вызывает mkl_sparse_destroy(mklAtA)
```

<a id="sym-487298"></a>

## ComputeAAt

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/MKLWrapper.cpp, строка 212 · function

```
void ComputeAAt(const Eigen::SparseMatrix<T,Options> & A,Eigen::SparseMatrix<T,Options> & AAt)
```

AST · строки 212–235

```
214 Объявляет — sparse_matrix_t mklA = CreateMKLSparseMatrix(A);
216 Объявляет — sparse_matrix_t mklAAt = nullptr;
217 Объявляет — matrix_descr descrA { SPARSE_MATRIX_TYPE_GENERAL, {}, {} };
218 Объявляет — sparse_status_t status = mkl_sparse_sp2m(SPARSE_OPERATION_NON_TRANSPOSE, descrA, mklA, SPARSE_OPERATION_TRANSPOSE, descrA, mklA, SPARSE_STAGE_FULL_MULT, &mklAAt);
222 Если (status != SPARSE_STATUS_SUCCESS)
224   Вызывает mkl_sparse_destroy(mklA)
225   Вызывает CARBON_CRITICAL("failure to perform sparse AtA {}", status)
229 Вызывает mkl_sparse_order(mklAAt)
231 Вызывает CreateEigenSparseMatrix(mklAAt, AAt)
233 Вызывает mkl_sparse_destroy(mklA)
234 Вызывает mkl_sparse_destroy(mklAAt)
```

<a id="sym-487299"></a>

## ComputeAAt_UpperOnly

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/MKLWrapper.cpp, строка 244 · function

```
void ComputeAAt_UpperOnly(const Eigen::SparseMatrix<T,Eigen::RowMajor> & A,Eigen::SparseMatrix<T,Eigen::RowMajor> & AAt)
```

AST · строки 244–264

```
246 Объявляет — sparse_matrix_t mklA = CreateMKLSparseMatrix(A);
248 Объявляет — sparse_matrix_t mklAAt = nullptr;
249 Объявляет — sparse_status_t status = mkl_sparse_syrk(SPARSE_OPERATION_NON_TRANSPOSE, mklA, &mklAAt);
251 Если (status != SPARSE_STATUS_SUCCESS)
253   Вызывает mkl_sparse_destroy(mklA)
254   Вызывает CARBON_CRITICAL("failure to perform sparse AtA {}", status)
258 Вызывает mkl_sparse_order(mklAAt)
260 Вызывает CreateEigenSparseMatrix(mklAAt, AAt)
262 Вызывает mkl_sparse_destroy(mklA)
263 Вызывает mkl_sparse_destroy(mklAAt)
```

<a id="sym-487300"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/ParallelBLAS.cpp, строка 6 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 6–43

```
14 Вызывает CARBON_PRECONDITION(A.rows() == out.size(), "Number of rows of A ({}) does not match size of output ({})", A.rows(), out.size())
15 Вызывает CARBON_PRECONDITION(A.cols() == x.size(), "Number of columns of A ({}) does not match size of x ({}).", A.cols(), x.size())
17 Ветка препроцессора — #if defined(EIGEN_USE_BLAS)
19   Записывает в out.noalias() значение A * x
20   Ветка препроцессора — #else
21     Если (taskThreadPool && (A.rows() > 1000))
23       Объявляет — const int numAvailableThreads = std::max(int(taskThreadPool->NumThreads()), 1);
24       Объявляет — const int blockSize = int(A.rows()) / numAvailableThreads;
25       Объявляет — const int lastBlockSize = int(A.rows()) - (numAvailableThreads - 1) * blockSize;
27       Объявляет — TaskFutures taskFutures;
28       Вызывает taskFutures.Reserve(numAvailableThreads)
29       Цикл — for (int ri = 0; ri < numAvailableThreads; ++ri)
31         Вызывает taskFutures.Add(taskThreadPool->AddTask(std::bind([&](int r){ const int rb = (r == numAvailableThreads - 1) ? lastBlockSize : blockSize; out.segment(r * blockSize, rb).noalias() = A.block(r * blockSize, 0, rb, A.cols()) * x; }, ri)))
36       Вызывает taskFutures.Wait()
38     Иначе
40       Записывает в out.noalias() значение A * x
```

<a id="sym-487301"></a>

## CARBON_NAMESPACE_BEGIN::__anonae37ce9d0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/ParallelBLAS.cpp, строка 31 · function

```
CARBON_NAMESPACE_BEGIN::__anonae37ce9d0102(int r)
```

Лямбда AST · строки 31–34

```
31 Захват лямбды — [&]
32 Объявляет — const int rb = (r == numAvailableThreads - 1) ? lastBlockSize : blockSize;
33 Записывает в out.segment(r * blockSize, rb).noalias() значение A.block(r * blockSize, 0, rb, A.cols()) * x
```

<a id="sym-487302"></a>

## ParallelNoAliasGEMV

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/ParallelBLAS.cpp, строка 50 · function

```
void ParallelNoAliasGEMV(Eigen::Ref<Eigen::Matrix<T,-1,1>,0,Eigen::InnerStride<1>> out,const Eigen::Ref<const Eigen::Matrix<T,-1,1>,0,Eigen::InnerStride<1>> & b,const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>,0,Eigen::OuterStride<-1>> & A,const Eigen::Ref<const Eigen::Matrix<T,-1,1>,0,Eigen::InnerStride<1>> & x,TaskThreadPool * taskThreadPool)
```

AST · строки 50–89

```
58 Вызывает CARBON_PRECONDITION(out.size() == b.size(), "Size of output ({}) does not match size of b ({})", out.size(), b.size())
59 Вызывает CARBON_PRECONDITION(A.rows() == b.size(), "Number of rows of A ({}) does not match size of b ({})", A.rows(), b.size())
60 Вызывает CARBON_PRECONDITION(A.cols() == x.size(), "Number of columns of A ({}) does not match size of x ({}).", A.cols(), x.size())
62 Ветка препроцессора — #if defined(EIGEN_USE_BLAS)
64   Записывает в out.noalias() значение A * x + b
65   Ветка препроцессора — #else
67     Если (taskThreadPool && (A.rows() > 1000))
69       Объявляет — const int numAvailableThreads = std::max(int(taskThreadPool->NumThreads()), 1);
70       Объявляет — const int blockSize = int(A.rows()) / numAvailableThreads;
71       Объявляет — const int lastBlockSize = int(A.rows()) - (numAvailableThreads - 1) * blockSize;
73       Объявляет — TaskFutures taskFutures;
74       Вызывает taskFutures.Reserve(numAvailableThreads)
75       Цикл — for (int ri = 0; ri < numAvailableThreads; ++ri)
77         Вызывает taskFutures.Add(taskThreadPool->AddTask(std::bind([&](int r){ const int rb = (r == numAvailableThreads - 1) ? lastBlockSize : blockSize; out.segment(r * blockSize, rb).noalias() = b.segment(r * blockSize, rb) + A.block(r * blockSize, 0, rb, A.cols()) * x; }, ri)))
82       Вызывает taskFutures.Wait()
84     Иначе
86       Записывает в out.noalias() значение A * x + b
```

<a id="sym-487303"></a>

## ParallelNoAliasGEMV::__anonae37ce9d0202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/ParallelBLAS.cpp, строка 77 · function

```
ParallelNoAliasGEMV::__anonae37ce9d0202(int r)
```

Лямбда AST · строки 77–80

```
77 Захват лямбды — [&]
78 Объявляет — const int rb = (r == numAvailableThreads - 1) ? lastBlockSize : blockSize;
79 Записывает в out.segment(r * blockSize, rb).noalias() значение b.segment(r * blockSize, rb) + A.block(r * blockSize, 0, rb, A.cols()) * x
```

<a id="sym-487304"></a>

## ParallelNoAliasGEMV

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/ParallelBLAS.cpp, строка 93 · function

```
void ParallelNoAliasGEMV(Eigen::Ref<Eigen::Matrix<T,-1,1>,0,Eigen::InnerStride<1>> out,const Eigen::SparseMatrix<T,Eigen::RowMajor> & A,const Eigen::Ref<const Eigen::Matrix<T,-1,1>,0,Eigen::InnerStride<1>> & x,TaskThreadPool * taskThreadPool)
```

AST · строки 93–113

```
98 Вызывает CARBON_PRECONDITION(A.rows() == out.size(), "Number of rows of A ({}) does not match size of output ({})", A.rows(), out.size())
99 Вызывает CARBON_PRECONDITION(A.cols() == x.size(), "Number of columns of A ({}) does not match size of x ({}).", A.cols(), x.size())
102 Если (taskThreadPool && (A.rows() > 1000))
104   Объявляет — auto func = [&](int start, int end) { out.segment(start, end - start).noalias() = A.block(start, 0, end - start, A.cols()) * x; };
107   Вызывает taskThreadPool->AddTaskRangeAndWait((int)A.rows(), func)
109 Иначе
111   Записывает в out.noalias() значение A * x
```

<a id="sym-487305"></a>

## ParallelNoAliasGEMV::__anonae37ce9d0302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/ParallelBLAS.cpp, строка 104 · function

```
ParallelNoAliasGEMV::__anonae37ce9d0302(int start, int end)
```

Лямбда AST · строки 104–106

```
104 Захват лямбды — [&]
105 Записывает в out.segment(start, end - start).noalias() значение A.block(start, 0, end - start, A.cols()) * x
```

<a id="sym-487306"></a>

## ParallelAtALowerAdd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/ParallelBLAS.cpp, строка 121 · function

```
void ParallelAtALowerAdd(Eigen::Ref<Eigen::Matrix<T,-1,-1>> AtA,const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>,0,Eigen::OuterStride<-1>> & A,TaskThreadPool * taskThreadPool)
```

AST · строки 121–171

```
125 Вызывает CARBON_PRECONDITION(AtA.rows() == AtA.cols(), "AtA is not square: {}x{}", AtA.rows(), AtA.cols())
126 Вызывает CARBON_PRECONDITION(AtA.rows() == A.cols(), "Number of columns of A ({}) does not match AtA ({})", A.cols(), AtA.cols())
128 Ветка препроцессора — #if defined(EIGEN_USE_BLAS)
130   Обновляет AtA.template triangularView<Eigen::Lower>() операцией += с A.transpose() * A
131   Ветка препроцессора — #else
133     Если (taskThreadPool && (A.rows() > 1000))
135       Объявляет — const int numAvailableThreads = std::max(int(taskThreadPool->NumThreads()), 1);
137       Объявляет — const int numSplits = std::max(int((-1.0f + sqrt(1.0f + 8.0f * float(numAvailableThreads))) / 2.0f), 1);
138       Объявляет — const int blockSize = int(AtA.rows()) / numSplits;
139       Объявляет — const int lastBlockSize = int(AtA.rows()) - (numSplits - 1) * blockSize;
141       Объявляет — TaskFutures taskFutures;
142       Вызывает taskFutures.Reserve(numSplits * (numSplits + 1) / 2)
143       Цикл — for (int ri = 0; ri < numSplits; ++ri)
145         Цикл — for (int ci = 0; ci <= ri; ++ci)
147           Вызывает taskFutures.Add(taskThreadPool->AddTask(std::bind([&](int r, int c){ const int rb = (r == numSplits - 1) ? lastBlockSize : blockSize; const int cb = (c == numSplits - 1) ? lastBlockSize : blockSize; if (r == c) { AtA.block(r * blockSize, c * blockSize, rb, cb).template triangularView<Eigen::Lower>() += A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb); } else { AtA.block(r * blockSize, c * blockSize, rb, cb).noalias() += A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb); } }, ri, ci)))
164       Вызывает taskFutures.Wait()
166     Иначе
168       Обновляет AtA.template triangularView<Eigen::Lower>() операцией += с A.transpose() * A
```

<a id="sym-487307"></a>

## ParallelAtALowerAdd::__anonae37ce9d0402

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/ParallelBLAS.cpp, строка 147 · function

```
ParallelAtALowerAdd::__anonae37ce9d0402(int r, int c)
```

Лямбда AST · строки 147–161

```
147 Захват лямбды — [&]
148 Объявляет — const int rb = (r == numSplits - 1) ? lastBlockSize : blockSize;
149 Объявляет — const int cb = (c == numSplits - 1) ? lastBlockSize : blockSize;
150 Если (r == c)
152   Обновляет AtA.block(r * blockSize, c * blockSize, rb, cb).template triangularView<Eigen::Lower>() операцией += с A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb)
156 Иначе
158   Обновляет AtA.block(r * blockSize, c * blockSize, rb, cb).noalias() операцией += с A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb)
```

<a id="sym-487308"></a>

## ParallelAtALowerAdd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/ParallelBLAS.cpp, строка 179 · function

```
void ParallelAtALowerAdd(Eigen::Ref<Eigen::Matrix<T,-1,-1>> AtA,const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>,0,Eigen::OuterStride<-1>> & A,T scale,TaskThreadPool * taskThreadPool)
```

AST · строки 179–230

```
184 Вызывает CARBON_PRECONDITION(AtA.rows() == AtA.cols(), "AtA is not square: {}x{}", AtA.rows(), AtA.cols())
185 Вызывает CARBON_PRECONDITION(AtA.rows() == A.cols(), "Number of columns of A ({}) does not match AtA ({})", A.cols(), AtA.cols())
187 Ветка препроцессора — #if defined(EIGEN_USE_BLAS)
189   Обновляет AtA.template triangularView<Eigen::Lower>() операцией += с scale * (A.transpose() * A)
190   Ветка препроцессора — #else
192     Если (taskThreadPool && (A.rows() > 1000))
194       Объявляет — const int numAvailableThreads = std::max(int(taskThreadPool->NumThreads()), 1);
196       Объявляет — const int numSplits = std::max(int((-1.0f + sqrt(1.0f + 8.0f * float(numAvailableThreads))) / 2.0f), 1);
197       Объявляет — const int blockSize = int(AtA.rows()) / numSplits;
198       Объявляет — const int lastBlockSize = int(AtA.rows()) - (numSplits - 1) * blockSize;
200       Объявляет — TaskFutures taskFutures;
201       Вызывает taskFutures.Reserve(numSplits * (numSplits + 1) / 2)
202       Цикл — for (int ri = 0; ri < numSplits; ++ri)
204         Цикл — for (int ci = 0; ci <= ri; ++ci)
206           Вызывает taskFutures.Add(taskThreadPool->AddTask(std::bind([&](int r, int c){ const int rb = (r == numSplits - 1) ? lastBlockSize : blockSize; const int cb = (c == numSplits - 1) ? lastBlockSize : blockSize; if (r == c) { AtA.block(r * blockSize, c * blockSize, rb, cb).template triangularView<Eigen::Lower>() += scale * (A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb)); } else { AtA.block(r * blockSize, c * blockSize, rb, cb).noalias() += scale * (A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb)); } }, ri, ci)))
223       Вызывает taskFutures.Wait()
225     Иначе
227       Обновляет AtA.template triangularView<Eigen::Lower>() операцией += с scale * (A.transpose() * A)
```

<a id="sym-487309"></a>

## ParallelAtALowerAdd::__anonae37ce9d0502

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/ParallelBLAS.cpp, строка 206 · function

```
ParallelAtALowerAdd::__anonae37ce9d0502(int r, int c)
```

Лямбда AST · строки 206–220

```
206 Захват лямбды — [&]
207 Объявляет — const int rb = (r == numSplits - 1) ? lastBlockSize : blockSize;
208 Объявляет — const int cb = (c == numSplits - 1) ? lastBlockSize : blockSize;
209 Если (r == c)
211   Обновляет AtA.block(r * blockSize, c * blockSize, rb, cb).template triangularView<Eigen::Lower>() операцией += с scale * (A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb))
215 Иначе
217   Обновляет AtA.block(r * blockSize, c * blockSize, rb, cb).noalias() операцией += с scale * (A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb))
```

<a id="sym-487310"></a>

## ParallelAtALower

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/ParallelBLAS.cpp, строка 233 · function

```
void ParallelAtALower(Eigen::Ref<Eigen::Matrix<T,-1,-1>> AtA,const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>,0,Eigen::OuterStride<-1>> & A,TaskThreadPool * taskThreadPool)
```

AST · строки 233–283

```
237 Вызывает CARBON_PRECONDITION(AtA.rows() == AtA.cols(), "AtA is not square: {}x{}", AtA.rows(), AtA.cols())
238 Вызывает CARBON_PRECONDITION(AtA.rows() == A.cols(), "Number of columns of A ({}) does not match AtA ({})", A.cols(), AtA.cols())
240 Ветка препроцессора — #if defined(EIGEN_USE_BLAS)
242   Записывает в AtA.template triangularView<Eigen::Lower>() значение A.transpose() * A
243   Ветка препроцессора — #else
245     Если (taskThreadPool && (A.rows() > 1000))
247       Объявляет — const int numAvailableThreads = std::max(int(taskThreadPool->NumThreads()), 1);
249       Объявляет — const int numSplits = std::max(int((-1.0f + sqrt(1.0f + 8.0f * float(numAvailableThreads))) / 2.0f), 1);
250       Объявляет — const int blockSize = int(AtA.rows()) / numSplits;
251       Объявляет — const int lastBlockSize = int(AtA.rows()) - (numSplits - 1) * blockSize;
253       Объявляет — TaskFutures taskFutures;
254       Вызывает taskFutures.Reserve(numSplits * (numSplits + 1) / 2)
255       Цикл — for (int ri = 0; ri < numSplits; ++ri)
257         Цикл — for (int ci = 0; ci <= ri; ++ci)
259           Вызывает taskFutures.Add(taskThreadPool->AddTask(std::bind([&](int r, int c){ const int rb = (r == numSplits - 1) ? lastBlockSize : blockSize; const int cb = (c == numSplits - 1) ? lastBlockSize : blockSize; if (r == c) { AtA.block(r * blockSize, c * blockSize, rb, cb).template triangularView<Eigen::Lower>() = A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb); } else { AtA.block(r * blockSize, c * blockSize, rb, cb).noalias() = A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb); } }, ri, ci)))
276       Вызывает taskFutures.Wait()
278     Иначе
280       Записывает в AtA.template triangularView<Eigen::Lower>() значение A.transpose() * A
```

<a id="sym-487311"></a>

## ParallelAtALower::__anonae37ce9d0602

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/math/ParallelBLAS.cpp, строка 259 · function

```
ParallelAtALower::__anonae37ce9d0602(int r, int c)
```

Лямбда AST · строки 259–273

```
259 Захват лямбды — [&]
260 Объявляет — const int rb = (r == numSplits - 1) ? lastBlockSize : blockSize;
261 Объявляет — const int cb = (c == numSplits - 1) ? lastBlockSize : blockSize;
262 Если (r == c)
264   Записывает в AtA.block(r * blockSize, c * blockSize, rb, cb).template triangularView<Eigen::Lower>() значение A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb)
268 Иначе
270   Записывает в AtA.block(r * blockSize, c * blockSize, rb, cb).noalias() значение A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb)
```

<a id="sym-487312"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 10 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 10–94

```
15 Объявляет — JsonElement json = ReadJson(ReadFile(filename));
16 Если (!json.IsArray())
17   Вызывает LOG_ERROR("json camera file should contains an array as top level")
18   Возвращает false
21 Объявляет — std::vector<MetaShapeCamera<T>> newCameras;
22 Объявляет — int cameraCounter = 0;
23 Цикл — for (int i = 0; i < static_cast<int>(json.Size()); ++i)
24   Если (!json[i].Contains("metadata"))
25     Вызывает LOG_ERROR("json camera file should contain an array of objects that have a metadata field")
26     Возвращает false
29   Если (json[i]["metadata"]["type"].Get<std::string>() == "camera")
31     Объявляет — MetaShapeCamera<T> camera;
32     Вызывает camera.SetCameraID(cameraCounter)
33     Обновляет cameraCounter операцией += с 1
35     Вызывает camera.SetLabel(json[i]["metadata"]["name"].Get<std::string>())
36     Вызывает camera.SetWidth(json[i]["image_size_x"].Get<int>())
37     Вызывает camera.SetHeight(json[i]["image_size_y"].Get<int>())
38     Объявляет — Eigen::Matrix<T, 3, 3> intrinsics = Eigen::Matrix<T, 3, 3>::Identity();
39     Если (json[i].Contains("fx") && json[i].Contains("fy") && json[i].Contains("cx") && json[i].Contains("cy"))
40       Записывает в intrinsics(0, 0) значение json[i]["fy"].Get<T>()
41       Записывает в intrinsics(1, 1) значение json[i]["fy"].Get<T>()
42       Записывает в intrinsics(0, 2) значение json[i]["cx"].Get<T>()
43       Записывает в intrinsics(1, 2) значение json[i]["cy"].Get<T>()
44       Вызывает camera.SetIntrinsics(intrinsics)
45     Иначе
46       Вызывает LOG_ERROR("camera calibration is missing one of fx, fy, cx, cy")
47       Возвращает false
50     Объявляет — Eigen::Matrix<T, 4, 4> extrinsics;
51     Цикл — for (int c = 0; c < 4; ++c)
52       Цикл — for (int r = 0; r < 4; ++r)
53         Записывает в extrinsics(r, c) значение json[i]["transform"][4 * r + c].Get<T>()
57     Вызывает camera.SetExtrinsics(extrinsics)
59     Если (json[i]["distortion_model"].Get<std::string>() == "opencv")
60       Объявляет — auto valueOrNull = [](const JsonElement& j, const char* label) { return j.Contains(label) ? j[label].Get<T>() : T(0); };
61       Объявляет — const T k1 = valueOrNull(json[i], "k1");
62       Объявляет — const T k2 = valueOrNull(json[i], "k2");
63       Объявляет — const T k3 = valueOrNull(json[i], "k3");
64       Объявляет — const T k4 = valueOrNull(json[i], "k4");
65       Объявляет — const T k5 = valueOrNull(json[i], "k5");
66       Объявляет — const T k6 = valueOrNull(json[i], "k6");
67       Объявляет — const T p1 = valueOrNull(json[i], "p1");
68       Объявляет — const T p2 = valueOrNull(json[i], "p2");
69       Объявляет — const T b1 = (json[i]["fx"].Get<T>() - json[i]["fy"].Get<T>());
70       Объявляет — const T b2 = valueOrNull(json[i], "s");
71       Если ( k5 != T(0) || k6 != T(0))
72         Вызывает LOG_ERROR("metashape camera does not support k5, and k6 parameter")
73         Возвращает false
75       Если (k4 != T(0))
76         Вызывает camera.SetRadialDistortion(Eigen::Vector<T, 4>(k1, k2, k3, k4))
78       Иначе
79         Вызывает camera.SetRadialDistortion(Eigen::Vector<T, 4>(k1, k2, k3, T(0)))
81       Вызывает camera.SetTangentialDistortion(Eigen::Vector<T, 4>(p2, p1, T(0), T(0)))
82       Вызывает camera.SetSkew(Eigen::Vector<T, 2>(T(b1), T(b2)))
83     Иначе
84       Вызывает LOG_ERROR("no valid distortion model defined")
85       Возвращает false
88     Вызывает newCameras.push_back(camera)
92 Вызывает cameras.swap(newCameras)
93 Возвращает true
```

<a id="sym-487313"></a>

## CARBON_NAMESPACE_BEGIN::__anon095d55a90102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 60 · function

```
CARBON_NAMESPACE_BEGIN::__anon095d55a90102(const JsonElement& j, const char* label)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — []
60 Возвращает j.Contains(label) ? j[label].Get<T>() : T(0)
```

<a id="sym-487314"></a>

## WriteMetaShapeCamerasToJsonFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 100 · function

```
bool WriteMetaShapeCamerasToJsonFile(const std::string & filename,const std::vector<MetaShapeCamera<T>> & cameras)
```

AST · строки 100–164

```
102 Объявляет — JsonElement json(JsonElement::JsonType::Array);
103 Перебор — for (const MetaShapeCamera<T>& camera : cameras)
105   Объявляет — JsonElement jsonMeta(JsonElement::JsonType::Object);
106   Вызывает jsonMeta.Insert("type", JsonElement("camera"))
107   Вызывает jsonMeta.Insert("version", JsonElement(0))
108   Вызывает jsonMeta.Insert("name", JsonElement(camera.Label()))
109   Вызывает jsonMeta.Insert("camera", JsonElement(camera.Label()))
111   Объявляет — JsonElement jsonCamera(JsonElement::JsonType::Object);
112   Вызывает jsonCamera.Insert("metadata", std::move(jsonMeta))
114   Вызывает jsonCamera.Insert("image_size_x", JsonElement(camera.Width()))
115   Вызывает jsonCamera.Insert("image_size_y", JsonElement(camera.Height()))
117   Если (camera.Skew().squaredNorm() > 0)
118     Вызывает jsonCamera.Insert("fx", JsonElement(camera.Intrinsics()(0, 0) + camera.Skew()[0]))
119     Вызывает jsonCamera.Insert("fy", JsonElement(camera.Intrinsics()(1, 1)))
120     Вызывает jsonCamera.Insert("s", JsonElement(camera.Skew()[1]))
122   Иначе
123     Вызывает jsonCamera.Insert("fx", JsonElement(camera.Intrinsics()(0, 0)))
124     Вызывает jsonCamera.Insert("fy", JsonElement(camera.Intrinsics()(1, 1)))
126   Вызывает jsonCamera.Insert("cx", JsonElement(camera.Intrinsics()(0,2)))
127   Вызывает jsonCamera.Insert("cy", JsonElement(camera.Intrinsics()(1,2)))
129   Если (camera.Intrinsics()(0, 1) != T(0))
130     Вызывает LOG_ERROR("failed to write camera parameters as intrinsics skew is not supported")
131     Возвращает false
134   Вызывает jsonCamera.Insert("distortion_model", JsonElement("opencv"))
135   Вызывает jsonCamera.Insert("k1", JsonElement(camera.RadialDistortion()[0]))
136   Вызывает jsonCamera.Insert("k2", JsonElement(camera.RadialDistortion()[1]))
137   Вызывает jsonCamera.Insert("k3", JsonElement(camera.RadialDistortion()[2]))
139   Если (camera.RadialDistortion()[3] != T(0))
140     Вызывает jsonCamera.Insert("k4", JsonElement(camera.RadialDistortion()[3]))
143   Вызывает jsonCamera.Insert("p1", JsonElement(camera.TangentialDistortion()[1]))
144   Вызывает jsonCamera.Insert("p2", JsonElement(camera.TangentialDistortion()[0]))
145   Если (camera.TangentialDistortion()[2] != T(0) || camera.TangentialDistortion()[3] != T(0))
146     Вызывает LOG_ERROR("failed to write camera parameters as extended tangential distortion is not supported")
147     Возвращает false
150   Объявляет — JsonElement jsonTransform(JsonElement::JsonType::Array);
151   Объявляет — const Eigen::Matrix<T, 4, 4> transform = camera.Extrinsics().Matrix();
152   Цикл — for (int r = 0; r < 4; ++r)
153     Цикл — for (int c = 0; c < 4; ++c)
154       Вызывает jsonTransform.Append(JsonElement(transform(r, c)))
157   Вызывает jsonCamera.Insert("transform", std::move(jsonTransform))
158   Вызывает json.Append(std::move(jsonCamera))
161 Вызывает WriteFile(filename, WriteJson(json, /*tabs=*/1))
163 Возвращает true
```

<a id="sym-487315"></a>

## writeXmp

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 170 · function

```
void writeXmp(const std::string & filename,const std::string & calibrationPrior,const int group,T rcFocalLength,T principalPointU,T principalPointV,T skew,T aspectRatio,const Eigen::Vector<T,4> & radialDistortion,const Eigen::Vector<T,4> & tangentialDistortion,const Eigen::Matrix3<T> & rotation,const Eigen::Vector3<T> & translation)
```

AST · строки 170–253

```
183 Объявляет — std::ofstream file;
184 Вызывает file.open(filename)
186 Объявляет — auto position = -rotation.transpose() * translation;
188 Операция — file << "<x:xmpmeta xmlns:x=\"adobe:ns:meta / \">" << std::endl
189 Операция — file << "  "
190 Операция — file << "<rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">" << std::endl
191 Операция — file << "    "
192 Операция — file << "<rdf:Description xcr:Version=\"3\" xcr:PosePrior=\"" << calibrationPrior << "\"" << " xcr:DistortionPrior=\"" << calibrationPrior << "\"" << " xcr:Coordinates=\"absolute\"" << std::endl
195 Операция — file << "       "
196 Операция — file << "xcr:DistortionModel=\"brown3t2\"" << std::endl
197 Операция — file << "       "
198 Операция — file << "xcr:FocalLength35mm=\"" << std::setprecision(8) << rcFocalLength << "\" xcr:Skew=\"" << skew << "\"" << std::endl
199 Операция — file << "       "
200 Операция — file << "xcr:AspectRatio=\"" << std::setprecision(8) << aspectRatio << "\" xcr:PrincipalPointU=\"" << std::setprecision(8) << principalPointU << "\"" << std::endl
202 Операция — file << "       "
203 Операция — file << "xcr:PrincipalPointV=\"" << std::setprecision(8) << principalPointV << "\" xcr:CalibrationPrior=\"" << calibrationPrior << "\"" << std::endl
205 Операция — file << "       "
206 Операция — file << "xcr:CalibrationGroup=\"" << group << "\" xcr:DistortionGroup=\"" << group << "\"" << " xcr:LockedPoseGroup=\"" << group << "\"" << " xcr:InTexturing=\"" << group << "\"" << std::endl
209 Операция — file << "       "
210 Операция — file << "xcr:InMeshing=\"" << group << "\" xmlns:xcr=\"http://www.capturingreality.com/ns/xcr/1.1#\">" << std::endl
211 Операция — file << "      "
212 Операция — file << "<xcr:Rotation>"
213 Цикл — for (int j = 0; j < rotation.rows(); j++)
215   Цикл — for (int k = 0; k < rotation.cols(); k++)
217     Если ((j == 2) && (k == 2))
219       Операция — file << std::setprecision(8) << std::to_string(rotation(j, k))
221     Иначе
223       Операция — file << std::setprecision(8) << rotation(j, k) << " "
227 Операция — file << "</xcr:Rotation>" << std::endl
228 Операция — file << "      "
229 Операция — file << "<xcr:Position>"
230 Цикл — for (int j = 0; j < position.size(); j++)
232   Если (j == 2)
234     Операция — file << std::setprecision(8) << std::to_string(position(j))
236   Иначе
238     Операция — file << std::setprecision(8) << position(j) << " "
241 Операция — file << "</xcr:Position>" << std::endl
242 Операция — file << "      "
243 Операция — file << "<xcr:DistortionCoeficients>"
244 Операция — file << radialDistortion(0) << " " << radialDistortion(1) << " " << radialDistortion(2) << " " << radialDistortion(3) << " " << tangentialDistortion(0) << " " << tangentialDistortion(1) << "</xcr:DistortionCoeficients>" << std::endl
246 Операция — file << "    "
247 Операция — file << "</rdf:Description>" << std::endl
248 Операция — file << "  "
249 Операция — file << "</rdf:RDF>" << std::endl
250 Операция — file << "</x:xmpmeta>" << std::endl
252 Вызывает file.close()
```

<a id="sym-487316"></a>

## WriteMetaShapeCamerasToXmpFolder

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 256 · function

```
bool WriteMetaShapeCamerasToXmpFolder(const std::string & folderPath,const std::vector<MetaShapeCamera<T>> & cameras,int type)
```

AST · строки 256–300

```
258 Объявляет — std::string calibrationPrior = "exact";
260 Если (type == 0)
262   Записывает в calibrationPrior значение "initial"
265 Объявляет — const int group = 1;
266 Объявляет — const T rcSensorWidth = 36.0;
268 Перебор — for (const auto &camera : cameras)
270   Объявляет — T f = camera.Intrinsics()(0, 0) + camera.Skew()(0);
272   Объявляет — T cameraImageWidth = (T)(std::max(camera.Width(), camera.Height()));
273   Объявляет — T rcPixelSize = rcSensorWidth / cameraImageWidth;
274   Объявляет — T rcFocalLength = f * rcPixelSize;
275   Объявляет — T aspectRatio = camera.Intrinsics()(1, 1) / f;
277   Объявляет — T principalPointU = (camera.Intrinsics()(0, 2) - (T)camera.Width() / T(2)) / cameraImageWidth;
278   Объявляет — T principalPointV = (camera.Intrinsics()(1, 2) - (T)camera.Height() / T(2)) / cameraImageWidth;
279   Объявляет — const T skew = T(camera.Skew()(1) / cameraImageWidth);
280   Объявляет — Eigen::Matrix3<T> rotation = camera.Extrinsics().Linear();
281   Объявляет — Eigen::Vector3<T> translation = camera.Extrinsics().Translation();
282   Объявляет — auto radialDistortion = camera.RadialDistortion();
283   Объявляет — auto tangentialDistortion = camera.TangentialDistortion();
284   Объявляет — std::string filename = folderPath + camera.Label() + ".xmp";
285   Вызывает writeXmp<T>(filename, calibrationPrior, group, rcFocalLength, principalPointU, principalPointV, skew, aspectRatio, radialDistortion, tangentialDistortion, rotation, translation)
299 Возвращает true
```

<a id="sym-487317"></a>

## ExtractAttr

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 305 · function

```
bool ExtractAttr(const std::string & s,const std::string & key,std::string & out)
```

AST · строки 305–316

```
307 Объявляет — std::string pattern = key + "=\"([^\"]*)\"";
308 Объявляет — std::regex r(pattern, std::regex_constants::ECMAScript);
309 Объявляет — std::smatch m;
310 Если (std::regex_search(s, m, r))
312   Записывает в out значение m[1]
313   Возвращает true
315 Возвращает false
```

<a id="sym-487318"></a>

## ExtractTag

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 318 · function

```
bool ExtractTag(const std::string & s,const std::string & tag,std::string & out)
```

AST · строки 318–329

```
320 Объявляет — std::string pattern = "<" + tag + R"(>\s*([^<]*)\s*</)" + tag + ">";
321 Объявляет — std::regex r(pattern, std::regex_constants::ECMAScript);
322 Объявляет — std::smatch m;
323 Если (std::regex_search(s, m, r))
325   Записывает в out значение m[1]
326   Возвращает true
328 Возвращает false
```

<a id="sym-487319"></a>

## ParseDoubles

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 331 · function

```
std::vector<double> ParseDoubles(const std::string & s)
```

AST · строки 331–338

```
333 Объявляет — std::vector<double> v;
334 Объявляет — std::istringstream iss(s);
335 Объявляет — std::string tok;
336 Цикл с условием — while (iss >> tok)
336   Вызывает v.push_back(std::stod(tok))
337 Возвращает v
```

<a id="sym-487320"></a>

## ParseDouble

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 340 · function

```
double ParseDouble(const std::string & s)
```

AST · строки 340–340

```
340 Возвращает s.empty() ? 0.0 : std::stod(s)
```

<a id="sym-487321"></a>

## ParseRealityCaptureXmp

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 343 · function

```
RealityCaptureCamera<T> ParseRealityCaptureXmp(const std::string & path)
```

AST · строки 343–389

```
345 Объявляет — std::string xml = ReadFile(path);
346 Объявляет — RealityCaptureCamera<T> c;
347 Вызывает c.rotation.setIdentity()
348 Вызывает c.position.setZero()
349 Записывает в c.distortion значение Eigen::VectorX<T>::Zero(6)
350 Объявляет — std::string v;
351 Если (ExtractAttr(xml, "xcr:FocalLength35mm", v))
351   Записывает в c.focalLength35mm значение static_cast<T>(ParseDouble(v))
352 Если (ExtractAttr(xml, "xcr:Skew", v))
352   Записывает в c.skew значение static_cast<T>(ParseDouble(v))
353 Если (ExtractAttr(xml, "xcr:AspectRatio", v))
353   Записывает в c.aspectRatio значение static_cast<T>(ParseDouble(v))
354 Если (ExtractAttr(xml, "xcr:PrincipalPointU", v))
354   Записывает в c.principalPointU значение static_cast<T>(ParseDouble(v))
355 Если (ExtractAttr(xml, "xcr:PrincipalPointV", v))
355   Записывает в c.principalPointV значение static_cast<T>(ParseDouble(v))
356 Если (ExtractTag(xml, "xcr:Rotation", v))
358   Объявляет — auto d = ParseDoubles(v);
359   Если (d.size() >= 9)
361     Объявляет — Eigen::Matrix<T, 3, 3> Rr;
362     Цикл — for (int i = 0; i < 3; i++)
364       Цикл — for (int j = 0; j < 3; j++)
366         Записывает в Rr(i, j) значение (T)d[i * 3 + j]
369     Записывает в c.rotation значение Rr
372 Если (ExtractTag(xml, "xcr:Position", v))
374   Объявляет — auto d = ParseDoubles(v);
375   Если (d.size() >= 3)
377     Операция — c.position << (T)d[0], (T)d[1], (T)d[2]
380 Если (ExtractTag(xml, "xcr:DistortionCoeficients", v))
382   Объявляет — auto d = ParseDoubles(v);
383   Цикл — for (size_t i = 0; i < std::min(d.size(), static_cast<size_t>(c.distortion.size())); i++)
385     Записывает в c.distortion(i) значение (T)d[i]
388 Возвращает c
```

<a id="sym-487322"></a>

## ParseRealityCaptureXmp

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 391 · prototype

```
RealityCaptureCamera ParseRealityCaptureXmp(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-487323"></a>

## ParseRealityCaptureXmp

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 392 · prototype

```
RealityCaptureCamera ParseRealityCaptureXmp(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-487324"></a>

## RealityCaptureToMetashapeCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 395 · function

```
MetaShapeCamera<T> RealityCaptureToMetashapeCamera(T width,T height,const RealityCaptureCamera<T> & rc)
```

AST · строки 395–433

```
397 Объявляет — const T rcSensorWidth = T(36);
398 Объявляет — T cameraImageWidth = std::max(width, height);
399 Объявляет — T rcPixelSize = rcSensorWidth / cameraImageWidth;
400 Объявляет — T f = rc.focalLength35mm / rcPixelSize;
401 Объявляет — Eigen::Matrix3<T> K = Eigen::Matrix3<T>::Identity();
402 Записывает в K(0, 0) значение f
403 Записывает в K(1, 1) значение rc.aspectRatio * f
404 Записывает в K(0, 2) значение rc.principalPointU * cameraImageWidth + width / T(2)
405 Записывает в K(1, 2) значение rc.principalPointV * cameraImageWidth + height / T(2)
407 Объявляет — Eigen::Vector2<T> s = Eigen::Vector2<T>::Zero();
408 Записывает в s[1] значение rc.skew * cameraImageWidth
409 Объявляет — Eigen::Matrix3<T> R = rc.rotation;
410 Объявляет — Eigen::Vector3<T> C = rc.position;
411 Объявляет — Eigen::Vector3<T> t = -R * C;
413 Объявляет — Affine<T, 3, 3> extrinsics;
414 Вызывает extrinsics.SetLinear(R)
415 Вызывает extrinsics.SetTranslation(t)
416 Объявляет — MetaShapeCamera<T> out;
417 Вызывает out.SetIntrinsics(K)
418 Вызывает out.SetSkew(s)
419 Вызывает out.SetExtrinsics(extrinsics)
421 Объявляет — Eigen::Vector4<T> radDist = Eigen::Vector4<T>::Zero();
422 Записывает в radDist(0) значение rc.distortion(0)
423 Записывает в radDist(1) значение rc.distortion(1)
424 Записывает в radDist(2) значение rc.distortion(2)
425 Вызывает out.SetRadialDistortion(radDist)
427 Объявляет — Eigen::Vector4<T> dist = Eigen::Vector4<T>::Zero();
428 Записывает в dist(0) значение rc.distortion(3)
429 Записывает в dist(1) значение rc.distortion(4)
430 Вызывает out.SetTangentialDistortion(dist)
432 Возвращает out
```

<a id="sym-487325"></a>

## RealityCaptureToMetashapeCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 435 · prototype

```
MetaShapeCamera RealityCaptureToMetashapeCamera(float width,float height,const RealityCaptureCamera<float> & rc)
```

Реализация для этой записи пока не установлена.

<a id="sym-487326"></a>

## RealityCaptureToMetashapeCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 436 · prototype

```
MetaShapeCamera RealityCaptureToMetashapeCamera(double width,double height,const RealityCaptureCamera<double> & rc)
```

Реализация для этой записи пока не установлена.

<a id="sym-487327"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/MetaShapeSerialization.cpp, строка 18 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 18–48

```
23 Объявляет — std::ifstream stream(filename);
24 Если (!stream.is_open())
26   Возвращает false
29 Объявляет — T tx, ty, tz;
30 Объявляет — T rx, ry, rz;
31 Объявляет — T sx, sy, sz;
32 Операция — stream >> tx >> ty >> tz >> rx >> ry >> rz >> sx >> sy >> sz
33 Если (stream.bad())
35   Возвращает false
38 Объявляет — constexpr T deg2rad = T(CARBON_PI / 180.0);
39 Вызывает transform.SetLinear(EulerXYZ<T>(deg2rad * rx, deg2rad * ry, deg2rad * rz))
40 Вызывает transform.SetTranslation(Eigen::Vector3<T>(tx, ty, tz))
41 Записывает в scale значение sx
42 Если ((fabs(sx - sy) > T(1e-6)) || (fabs(sx - sz) > T(1e-6)))
44   Вызывает CARBON_CRITICAL("assymmetric scaling is not supported")
47 Возвращает true
```

<a id="sym-487328"></a>

## ReadMetaShapeCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/MetaShapeSerialization.cpp, строка 51 · function

```
bool ReadMetaShapeCameras(const std::string & filename,std::vector<MetaShapeCamera<T>> & cameras,const Affine<T,3,3> & metashapeToWorldTransform,const T metashapeToWorldScale)
```

AST · строки 51–224

```
56 Объявляет — using namespace TITAN_NAMESPACE;
58 Вызывает cameras.clear()
60 Объявляет — std::map<int, MetaShapeCamera<T>> sensors;
62 Объявляет — XMLElement element = ReadXML(TITAN_NAMESPACE::ReadFile(filename));
63 Если (element.Name() != "document")
65   Вызывает CARBON_CRITICAL("xml file does not start with root node \"document\", but {}", element.Name())
67 Объявляет — XMLElement* xmlChunk = element.UniqueChild("chunk");
68 Объявляет — XMLElement* xmlSensors = xmlChunk->UniqueChild("sensors");
69 Объявляет — std::vector<XMLElement*> allXmlSensor = xmlSensors->ChildrenWithName("sensor");
71 Перебор — for (auto xmlSensor : allXmlSensor)
73   Объявляет — const int id = std::stoi(xmlSensor->Attribute("id"));
74   Объявляет — XMLElement* xmlResolution = xmlSensor->UniqueChild("resolution");
75   Объявляет — const int width = std::stoi(xmlResolution->Attribute("width"));
76   Объявляет — const int height = std::stoi(xmlResolution->Attribute("height"));
77   Объявляет — XMLElement* xmlCalibration = xmlSensor->UniqueChild("calibration");
78   Объявляет — auto GetDoubleValueFromElementIfExists = [](XMLElement* node, const std::string& name) { double value = 0; XMLElement* child = node->UniqueChild</*failIfNotUnique=*/false>(name); if (child) { value = std::stod(child->Text()); } return value; };
87   Объявляет — const double f = GetDoubleValueFromElementIfExists(xmlCalibration, "f");
88   Объявляет — const double cx = GetDoubleValueFromElementIfExists(xmlCalibration, "cx");
89   Объявляет — const double cy = GetDoubleValueFromElementIfExists(xmlCalibration, "cy");
90   Объявляет — const double b1 = GetDoubleValueFromElementIfExists(xmlCalibration, "b1");
91   Объявляет — const double b2 = GetDoubleValueFromElementIfExists(xmlCalibration, "b2");
92   Объявляет — const double k1 = GetDoubleValueFromElementIfExists(xmlCalibration, "k1");
93   Объявляет — const double k2 = GetDoubleValueFromElementIfExists(xmlCalibration, "k2");
94   Объявляет — const double k3 = GetDoubleValueFromElementIfExists(xmlCalibration, "k3");
95   Объявляет — const double k4 = GetDoubleValueFromElementIfExists(xmlCalibration, "k4");
96   Объявляет — const double p1 = GetDoubleValueFromElementIfExists(xmlCalibration, "p1");
97   Объявляет — const double p2 = GetDoubleValueFromElementIfExists(xmlCalibration, "p2");
98   Объявляет — const double p3 = GetDoubleValueFromElementIfExists(xmlCalibration, "p3");
99   Объявляет — const double p4 = GetDoubleValueFromElementIfExists(xmlCalibration, "p4");
101   Объявляет — MetaShapeCamera<T> sensor;
102   Вызывает sensor.SetWidth(width)
103   Вызывает sensor.SetHeight(height)
104   Объявляет — Eigen::Matrix<T, 3, 3> intrinsics = Eigen::Matrix<T, 3, 3>::Identity();
105   Записывает в intrinsics(0, 0) значение T(f)
106   Записывает в intrinsics(1, 1) значение T(f)
107   Записывает в intrinsics(0, 2) значение T(width) / T(2) + T(cx)
108   Записывает в intrinsics(1, 2) значение T(height) / T(2) + T(cy)
109   Вызывает sensor.SetIntrinsics(intrinsics)
110   Вызывает sensor.SetRadialDistortion(Eigen::Vector<T, 4>(T(k1), T(k2), T(k3), T(k4)))
111   Вызывает sensor.SetTangentialDistortion(Eigen::Vector<T, 4>(T(p1), T(p2), T(p3), T(p4)))
112   Вызывает sensor.SetSkew(Eigen::Vector<T, 2>(T(b1), T(b2)))
113   Вызывает sensor.SetSensorID(id)
115   Записывает в sensors[id] значение sensor
119 Объявляет — double scale = 1.0;
120 Объявляет — Eigen::Matrix4d globalTransform = Eigen::Matrix4d::Identity();
122 Объявляет — XMLElement* transformElement = xmlChunk->UniqueChild</*failIfNotUnique=*/false>("transform");
123 Если (transformElement)
125   Объявляет — XMLElement* rotationElement = transformElement->UniqueChild</*failIfNotUnique=*/false>("rotation");
126   Если (rotationElement)
128     Объявляет — std::stringstream ss;
129     Операция — ss << rotationElement->Text()
130     Цикл — for (int j = 0; j < 3; j++)
132       Цикл — for (int i = 0; i < 3; i++)
134         Объявляет — double t;
135         Операция — ss >> t
136         Записывает в globalTransform(j, i) значение t
140   Объявляет — XMLElement* translationElement = transformElement->UniqueChild</*failIfNotUnique=*/false>("translation");
141   Если (translationElement)
143     Объявляет — std::stringstream ss;
144     Операция — ss << translationElement->Text()
145     Объявляет — Eigen::Vector3d translation;
146     Цикл — for (int j = 0; j < 3; j++)
148       Объявляет — double t;
149       Операция — ss >> t
150       Записывает в globalTransform(j, 3) значение t
153   Объявляет — XMLElement* scaleElement = transformElement->UniqueChild</*failIfNotUnique=*/false>("scale");
154   Если (scaleElement)
156     Записывает в scale значение std::stod(scaleElement->Text())
160 Объявляет — XMLElement* xmlCameras = xmlChunk->UniqueChild</*failIfNotUnique=*/false>("cameras");
161 Объявляет — std::vector<XMLElement*> allXmlCamera = xmlCameras->ChildrenWithName("camera");
164 Объявляет — std::vector<XMLElement*> allXmlGroup = xmlCameras->ChildrenWithName("group");
165 Перебор — for (XMLElement* xmlGroup : allXmlGroup)
167   Объявляет — std::vector<XMLElement*> allGroupXmlCamera = xmlGroup->ChildrenWithName("camera");
168   Вызывает allXmlCamera.insert(allXmlCamera.end(), allGroupXmlCamera.begin(), allGroupXmlCamera.end())
172 Перебор — for (XMLElement* xmlCamera : allXmlCamera)
174   Объявляет — const int sensorId = std::stoi(xmlCamera->Attribute("sensor_id"));
175   Если (sensors.find(sensorId) == sensors.end())
177     Вызывает CARBON_CRITICAL("sensor id {} does not exist", sensorId)
180   Объявляет — MetaShapeCamera<T> camera = sensors[sensorId];
182   Вызывает camera.SetLabel(xmlCamera->Attribute("label"))
183   Объявляет — const int cameraId = std::stoi(xmlCamera->Attribute("id"));
184   Вызывает camera.SetCameraID(cameraId)
186   Объявляет — XMLElement* cameraTransformElement = xmlCamera->UniqueChild</*failIfNotUnique=*/false>("transform");
187   Если (cameraTransformElement)
189     Объявляет — std::stringstream ss;
190     Операция — ss << cameraTransformElement->Text()
191     Объявляет — Eigen::Matrix4d transform;
192     Цикл — for (int j = 0; j < 4; j++)
194       Цикл — for (int i = 0; i < 4; i++)
196         Объявляет — double t;
197         Операция — ss >> t
198         Записывает в transform(j, i) значение t
204     Обновляет transform(0, 3) операцией *= с scale
205     Обновляет transform(1, 3) операцией *= с scale
206     Обновляет transform(2, 3) операцией *= с scale
207     Записывает в transform значение globalTransform * transform
210     Обновляет transform(0, 3) операцией *= с double(metashapeToWorldScale)
211     Обновляет transform(1, 3) операцией *= с double(metashapeToWorldScale)
212     Обновляет transform(2, 3) операцией *= с double(metashapeToWorldScale)
213     Записывает в transform значение metashapeToWorldTransform.Matrix().template cast<double>() * transform
216     Объявляет — Affine<T, 3, 3> aff;
217     Вызывает aff.SetMatrix(transform.inverse().cast<T>())
218     Вызывает camera.SetExtrinsics(aff)
220   Вызывает cameras.push_back(camera)
223 Возвращает true
```

<a id="sym-487329"></a>

## ReadMetaShapeCameras::__anonf52faa180102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/MetaShapeSerialization.cpp, строка 78 · function

```
ReadMetaShapeCameras::__anonf52faa180102(XMLElement* node, const std::string& name)
```

Лямбда AST · строки 78–86

```
78 Захват лямбды — []
79 Объявляет — double value = 0;
80 Объявляет — XMLElement* child = node->UniqueChild</*failIfNotUnique=*/false>(name);
81 Если (child)
83   Записывает в value значение std::stod(child->Text())
85 Возвращает value
```

<a id="sym-487330"></a>

## WriteMetaShapeCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/MetaShapeSerialization.cpp, строка 227 · function

```
bool WriteMetaShapeCameras(const std::string & filename,const std::vector<MetaShapeCamera<T>> & cameras)
```

AST · строки 227–292

```
229 Объявляет — using namespace TITAN_NAMESPACE;
231 Объявляет — XMLElement xmlRoot("document");
232 Объявляет — XMLElement& xmlChunk = xmlRoot.AddChild("chunk");
233 Объявляет — XMLElement& xmlSensors = xmlChunk.AddChild("sensors");
234 Объявляет — XMLElement& xmlCameras = xmlChunk.AddChild("cameras");
236 Объявляет — auto CreateAndAddElement = [&](XMLElement& parent, const char* name, T value) { XMLElement& p = parent.AddChild(name); p.SetText(fmt::to_string(value)); };
241 Цикл — for (int i = 0; i < int(cameras.size()); ++i)
243   Объявляет — const MetaShapeCamera<T>& camera = cameras[i];
244   Объявляет — XMLElement& xmlSensor = xmlSensors.AddChild("sensor");
245   Вызывает xmlSensor.AddAttribute("id", fmt::to_string(i))
246   Объявляет — XMLElement& xmlResolution = xmlSensor.AddChild("resolution");
247   Вызывает xmlResolution.AddAttribute("width", fmt::to_string(camera.Width()))
248   Вызывает xmlResolution.AddAttribute("height", fmt::to_string(camera.Height()))
249   Объявляет — XMLElement& xmlCalibration = xmlSensor.AddChild("calibration");
250   Объявляет — const auto& intrinsics = camera.Intrinsics();
251   Объявляет — const auto& radialDistortion = camera.RadialDistortion();
252   Объявляет — const auto& tangentialDistortion = camera.TangentialDistortion();
253   Объявляет — const auto& skew = camera.Skew();
254   Если (intrinsics(0, 0) != intrinsics(1, 1))
256     Вызывает CARBON_CRITICAL("metashape camera only supports the same focal length for fx and fy")
258   Вызывает CreateAndAddElement(xmlCalibration, "f", intrinsics(0, 0))
259   Вызывает CreateAndAddElement(xmlCalibration, "cx", intrinsics(0, 2) - camera.Width() / T(2))
260   Вызывает CreateAndAddElement(xmlCalibration, "cy", intrinsics(1, 2) - camera.Height() / T(2))
261   Вызывает CreateAndAddElement(xmlCalibration, "k1", radialDistortion(0))
262   Вызывает CreateAndAddElement(xmlCalibration, "k2", radialDistortion(1))
263   Вызывает CreateAndAddElement(xmlCalibration, "k3", radialDistortion(2))
264   Вызывает CreateAndAddElement(xmlCalibration, "k4", radialDistortion(3))
265   Вызывает CreateAndAddElement(xmlCalibration, "p1", tangentialDistortion(0))
266   Вызывает CreateAndAddElement(xmlCalibration, "p2", tangentialDistortion(1))
267   Вызывает CreateAndAddElement(xmlCalibration, "p3", tangentialDistortion(2))
268   Вызывает CreateAndAddElement(xmlCalibration, "p4", tangentialDistortion(3))
269   Вызывает CreateAndAddElement(xmlCalibration, "b1", skew(0))
270   Вызывает CreateAndAddElement(xmlCalibration, "b2", skew(1))
272   Объявляет — XMLElement& xmlCamera = xmlCameras.AddChild("camera");
273   Вызывает xmlCamera.AddAttribute("sensor_id", fmt::to_string(i))
274   Вызывает xmlCamera.AddAttribute("label", camera.Label())
275   Вызывает xmlCamera.AddAttribute("id", fmt::to_string(camera.CameraID()))
276   Объявляет — XMLElement& xmlTransform = xmlCamera.AddChild("transform");
277   Объявляет — Eigen::Matrix<T, 4, 4> aff = camera.Extrinsics().Matrix().inverse();
278   Объявляет — std::stringstream ss;
279   Цикл — for (int j = 0; j < 4; ++j)
281     Цикл — for (int k = 0; k < 4; ++k)
283       Операция — ss << aff(j, k) << " "
286   Вызывает xmlTransform.SetText(ss.str())
289 Вызывает TITAN_NAMESPACE::WriteFile(filename, WriteXML(xmlRoot))
291 Возвращает true
```

<a id="sym-487331"></a>

## WriteMetaShapeCameras::__anonf52faa180202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/MetaShapeSerialization.cpp, строка 236 · function

```
WriteMetaShapeCameras::__anonf52faa180202(XMLElement& parent, const char* name, T value)
```

Лямбда AST · строки 236–239

```
236 Захват лямбды — [&]
237 Объявляет — XMLElement& p = parent.AddChild(name);
238 Вызывает p.SetText(fmt::to_string(value))
```

<a id="sym-487332"></a>

## ObjParseHelper::parse

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 28 · prototype

```
void ObjParseHelper::parse(const char * data,size_t size)
```

[Разбор связанной реализации](symbols-0488.md#sym-487364)

<a id="sym-487333"></a>

## ObjParseHelper::hasError

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 30 · function

```
bool ObjParseHelper::hasError() const
```

AST · строки 30–30

```
30 Возвращает (m_error != ObjFileReader<T>::ErrorType::NONE)
```

<a id="sym-487334"></a>

## ObjParseHelper::getError

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 31 · function

```
ObjFileReader<T>::ErrorType ObjParseHelper::getError() const
```

AST · строки 31–31

```
31 Возвращает m_error
```

<a id="sym-487335"></a>

## ObjParseHelper::NumVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 33 · function

```
size_t ObjParseHelper::NumVertices() const
```

Возвращает результат m_vertices.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает m_vertices.size()
```

<a id="sym-487336"></a>

## ObjParseHelper::NumColors

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 34 · function

```
size_t ObjParseHelper::NumColors() const
```

Возвращает результат m_colors.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает m_colors.size()
```

<a id="sym-487337"></a>

## ObjParseHelper::NumNormals

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 35 · function

```
size_t ObjParseHelper::NumNormals() const
```

Возвращает результат m_normals.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает m_normals.size()
```

<a id="sym-487338"></a>

## ObjParseHelper::NumTexcoords

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 36 · function

```
size_t ObjParseHelper::NumTexcoords() const
```

Возвращает результат m_uvs.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает m_uvs.size()
```

<a id="sym-487339"></a>

## ObjParseHelper::NumTris

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 37 · function

```
size_t ObjParseHelper::NumTris() const
```

Возвращает результат m_tris.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает m_tris.size()
```

<a id="sym-487340"></a>

## ObjParseHelper::NumQuads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 38 · function

```
size_t ObjParseHelper::NumQuads() const
```

Возвращает результат m_quads.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает m_quads.size()
```

<a id="sym-487341"></a>

## ObjParseHelper::NumTexTris

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 39 · function

```
size_t ObjParseHelper::NumTexTris() const
```

Возвращает результат m_tex_tris.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает m_tex_tris.size()
```

<a id="sym-487342"></a>

## ObjParseHelper::NumTexQuads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 40 · function

```
size_t ObjParseHelper::NumTexQuads() const
```

Возвращает результат m_tex_quads.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает m_tex_quads.size()
```

<a id="sym-487343"></a>

## ObjParseHelper::Vertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 42 · function

```
Eigen::Map<const Eigen::Matrix<T,3,-1>> ObjParseHelper::Vertices() const
```

AST · строки 42–45

```
44 Возвращает Eigen::Map<const Eigen::Matrix<T, 3, -1>>((const T*)m_vertices.data(), 3, m_vertices.size())
```

<a id="sym-487344"></a>

## ObjParseHelper::Colors

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 47 · function

```
Eigen::Map<const Eigen::Matrix<T,3,-1>> ObjParseHelper::Colors() const
```

AST · строки 47–50

```
49 Возвращает Eigen::Map<const Eigen::Matrix<T, 3, -1>>((const T*)m_colors.data(), 3, m_colors.size())
```

<a id="sym-487345"></a>

## ObjParseHelper::Normals

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 52 · function

```
Eigen::Map<const Eigen::Matrix<T,3,-1>> ObjParseHelper::Normals() const
```

AST · строки 52–55

```
54 Возвращает Eigen::Map<const Eigen::Matrix<T, 3, -1>>((const T*)m_normals.data(), 3, m_normals.size())
```

<a id="sym-487346"></a>

## ObjParseHelper::Texcoords

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 57 · function

```
Eigen::Map<const Eigen::Matrix<T,2,-1>> ObjParseHelper::Texcoords() const
```

AST · строки 57–57

```
57 Возвращает Eigen::Map<const Eigen::Matrix<T, 2, -1>>((const T*)m_uvs.data(), 2, m_uvs.size())
```

<a id="sym-487347"></a>

## ObjParseHelper::Tris

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 58 · function

```
Eigen::Map<const Eigen::Matrix<int,3,-1>> ObjParseHelper::Tris() const
```

AST · строки 58–61

```
60 Возвращает Eigen::Map<const Eigen::Matrix<int, 3, -1>>((const int*)m_tris.data(), 3, m_tris.size())
```

<a id="sym-487348"></a>

## ObjParseHelper::Quads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 63 · function

```
Eigen::Map<const Eigen::Matrix<int,4,-1>> ObjParseHelper::Quads() const
```

AST · строки 63–66

```
65 Возвращает Eigen::Map<const Eigen::Matrix<int, 4, -1>>((const int*)m_quads.data(), 4, m_quads.size())
```

<a id="sym-487349"></a>

## ObjParseHelper::TexTris

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 68 · function

```
Eigen::Map<const Eigen::Matrix<int,3,-1>> ObjParseHelper::TexTris() const
```

AST · строки 68–71

```
70 Возвращает Eigen::Map<const Eigen::Matrix<int, 3, -1>>((const int*)m_tex_tris.data(), 3, m_tex_tris.size())
```

<a id="sym-487350"></a>

## ObjParseHelper::TexQuads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 73 · function

```
Eigen::Map<const Eigen::Matrix<int,4,-1>> ObjParseHelper::TexQuads() const
```

AST · строки 73–76

```
75 Возвращает Eigen::Map<const Eigen::Matrix<int, 4, -1>>((const int*)m_tex_quads.data(), 4, m_tex_quads.size())
```

<a id="sym-487351"></a>

## ObjParseHelper::getChar

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 85 · prototype

```
int ObjParseHelper::getChar()
```

[Разбор связанной реализации](symbols-0488.md#sym-487365)

<a id="sym-487352"></a>

## ObjParseHelper::putBackChar

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 86 · prototype

```
void ObjParseHelper::putBackChar()
```

[Разбор связанной реализации](symbols-0488.md#sym-487366)

<a id="sym-487353"></a>

## ObjParseHelper::eatWhiteSpace

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 87 · prototype

```
void ObjParseHelper::eatWhiteSpace()
```

[Разбор связанной реализации](symbols-0488.md#sym-487367)

<a id="sym-487354"></a>

## ObjParseHelper::expectEndOfLineOrFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 88 · prototype

```
void ObjParseHelper::expectEndOfLineOrFile()
```

[Разбор связанной реализации](symbols-0488.md#sym-487369)

<a id="sym-487355"></a>

## ObjParseHelper::isAtEndOfLineOrFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 89 · prototype

```
bool ObjParseHelper::isAtEndOfLineOrFile()
```

[Разбор связанной реализации](symbols-0488.md#sym-487368)

<a id="sym-487356"></a>

## ObjParseHelper::checkSlash

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 90 · prototype

```
bool ObjParseHelper::checkSlash()
```

[Разбор связанной реализации](symbols-0488.md#sym-487370)

<a id="sym-487357"></a>

## ObjParseHelper::getTokenFromStream

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 91 · prototype

```
TokenType ObjParseHelper::getTokenFromStream()
```

[Разбор связанной реализации](symbols-0488.md#sym-487371)

<a id="sym-487358"></a>

## ObjParseHelper::parseVertex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 92 · prototype

```
void ObjParseHelper::parseVertex()
```

[Разбор связанной реализации](symbols-0488.md#sym-487374)

<a id="sym-487359"></a>

## ObjParseHelper::parseNormal

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 93 · prototype

```
void ObjParseHelper::parseNormal()
```

[Разбор связанной реализации](symbols-0488.md#sym-487375)

<a id="sym-487360"></a>

## ObjParseHelper::parseUV

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 94 · prototype

```
void ObjParseHelper::parseUV()
```

[Разбор связанной реализации](symbols-0488.md#sym-487376)

<a id="sym-487361"></a>

## ObjParseHelper::parseFace

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 95 · prototype

```
void ObjParseHelper::parseFace()
```

[Разбор связанной реализации](symbols-0488.md#sym-487377)

<a id="sym-487362"></a>

## ObjParseHelper::getValueFromStream

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 96 · prototype

```
T ObjParseHelper::getValueFromStream()
```

[Разбор связанной реализации](symbols-0488.md#sym-487372)

<a id="sym-487363"></a>

## ObjParseHelper::getIndexFromStream

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 97 · prototype

```
int ObjParseHelper::getIndexFromStream()
```

[Разбор связанной реализации](symbols-0488.md#sym-487373)

<a id="sym-487364"></a>

## ObjParseHelper::parse

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 118 · function

```
void ObjParseHelper::parse(const char * data,size_t size)
```

AST · строки 118–166

```
120 Вызывает m_vertices.clear()
121 Вызывает m_colors.clear()
122 Вызывает m_normals.clear()
123 Вызывает m_uvs.clear()
124 Вызывает m_tris.clear()
125 Вызывает m_quads.clear()
126 Вызывает m_tex_tris.clear()
127 Вызывает m_tex_quads.clear()
129 Записывает в m_data значение data
130 Записывает в m_size значение size
131 Записывает в m_pos значение 0
132 Записывает в m_error значение ObjFileReader<T>::ErrorType::NONE
134 Цикл с условием — while (!hasError())
136   Объявляет — TokenType tok = getTokenFromStream();
139   Выбор ветви — switch (tok)
141     Ветка NONE_TOK
142       Выходит из ближайшего цикла или switch — break;
143     Ветка VERTEX_TOK
144       Вызывает parseVertex()
145       Выходит из ближайшего цикла или switch — break;
146     Ветка UV_TOK
147       Вызывает parseUV()
148       Выходит из ближайшего цикла или switch — break;
149     Ветка NORMAL_TOK
150       Вызывает parseNormal()
151       Выходит из ближайшего цикла или switch — break;
152     Ветка FACE_TOK
153       Вызывает parseFace()
154       Выходит из ближайшего цикла или switch — break;
155     Ветка NEW_LINE_TOK
156       Выходит из ближайшего цикла или switch — break;
157     Ветка COMMENT_TOK
158       Выходит из ближайшего цикла или switch — break;
159     Ветка EOF_TOK
160       Завершает вызов без значения
161     Ветка default
162       Записывает в m_error значение ObjFileReader<T>::ErrorType::SYNTAX
163       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-487365"></a>

## ObjParseHelper::getChar

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 169 · function

```
int ObjParseHelper::getChar()
```

AST · строки 169–173

```
171 Если (m_pos == m_size)
171   Возвращает EOF
172 Возвращает m_data[m_pos++]
```

<a id="sym-487366"></a>

## ObjParseHelper::putBackChar

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 176 · function

```
void ObjParseHelper::putBackChar()
```

AST · строки 176–176

```
176 Операция — --m_pos
```

<a id="sym-487367"></a>

## ObjParseHelper::eatWhiteSpace

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 179 · function

```
void ObjParseHelper::eatWhiteSpace()
```

AST · строки 179–190

```
181 Объявляет — int c = getChar();
182 Цикл с условием — while (c == ' ' || c == '\t')
184   Записывает в c значение getChar()
186 Если (c != EOF)
188   Вызывает putBackChar()
```

<a id="sym-487368"></a>

## ObjParseHelper::isAtEndOfLineOrFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 193 · function

```
bool ObjParseHelper::isAtEndOfLineOrFile()
```

AST · строки 193–203

```
195 Вызывает eatWhiteSpace()
196 Объявляет — int c = getChar();
197 Если ((c == '\n') || (c == '\r') || (c == EOF))
199   Возвращает true
201 Вызывает putBackChar()
202 Возвращает false
```

<a id="sym-487369"></a>

## ObjParseHelper::expectEndOfLineOrFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 206 · function

```
void ObjParseHelper::expectEndOfLineOrFile()
```

AST · строки 206–212

```
208 Если (!isAtEndOfLineOrFile())
210   Записывает в m_error значение ObjFileReader<T>::ErrorType::UNEXPECTED_TOK
```

<a id="sym-487370"></a>

## ObjParseHelper::checkSlash

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 215 · function

```
bool ObjParseHelper::checkSlash()
```

AST · строки 215–228

```
217 Вызывает eatWhiteSpace()
218 Если (m_pos < m_size)
220   Если (m_data[m_pos] == '/')
222     Операция — m_pos++
223     Возвращает true
225   Возвращает false
227 Возвращает false
```

<a id="sym-487371"></a>

## ObjParseHelper::getTokenFromStream

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 231 · function

```
ObjParseHelper<T>::TokenType ObjParseHelper::getTokenFromStream()
```

AST · строки 231–304

```
233 Вызывает eatWhiteSpace()
234 Объявляет — int c = getChar();
235 Если (c == EOF)
237   Возвращает EOF_TOK
240 Если ((c >= 'a') && (c <= 'z'))
242   Если (c == 'v')
244     Записывает в c значение getChar()
245     Если (c == 't')
247       Возвращает UV_TOK
249     Иначе
249       Если (c == 'n')
251         Возвращает NORMAL_TOK
253       Иначе
255         Возвращает VERTEX_TOK
258   Иначе
258     Если (c == 'f')
260       Возвращает FACE_TOK
263   Записывает в c значение getChar()
264   Цикл с условием — while (c != '\n' && c != '\r' && c != EOF)
266     Записывает в c значение getChar()
268   Если (c != EOF)
270     Вызывает putBackChar()
272   Возвращает COMMENT_TOK
274 Если (c == '#')
276   Цикл — for (;;)
278     Записывает в c значение getChar()
279     Если ((c == '\n') || (c == '\r') || (c == EOF))
281       Если (c != EOF)
283         Вызывает putBackChar()
285       Возвращает COMMENT_TOK
289 Если (c == '/')
291   Возвращает SLASH_TOK
293 Если ((c == '\r') || (c == '\n'))
295   Возвращает NEW_LINE_TOK
297 Если (c == 0)
299   Возвращает EOF_TOK
301 Записывает в m_error значение ObjFileReader<T>::ErrorType::LEXER
303 Возвращает NONE_TOK
```

<a id="sym-487372"></a>

## ObjParseHelper::getValueFromStream

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 307 · function

```
T ObjParseHelper::getValueFromStream()
```

AST · строки 307–332

```
309 Вызывает eatWhiteSpace()
310 Объявляет — int c = getChar();
311 Если ((c == '-') || (c == '+') || ((c >= '0') && (c <= '9')) || (c == '.'))
313   Вызывает m_buffer.clear()
314   Цикл с условием — while (c == '-' || c == '+' || (c >= '0' && c <= '9') || c == '.' || c == 'e' || c == 'E')
316     Вызывает m_buffer.push_back((char)c)
317     Записывает в c значение getChar()
319   Если (c != EOF)
321     Вызывает putBackChar()
323   Вызывает m_buffer.push_back(0)
324   Объявляет — T value = T(atof(&m_buffer[0]));
325   Возвращает value
327 Иначе
329   Записывает в m_error значение ObjFileReader<T>::ErrorType::UNEXPECTED_TOK
330   Возвращает 0
```

<a id="sym-487373"></a>

## ObjParseHelper::getIndexFromStream

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 335 · function

```
int ObjParseHelper::getIndexFromStream()
```

AST · строки 335–358

```
337 Вызывает eatWhiteSpace()
338 Объявляет — int c = getChar();
339 Если ((c >= '0') && (c <= '9'))
341   Объявляет — int value = 0;
342   Цикл с условием — while (c >= '0' && c <= '9')
344     Записывает в value значение value * 10 + (c - '0')
345     Записывает в c значение getChar()
347   Если (c != EOF)
349     Вызывает putBackChar()
351   Возвращает value
353 Иначе
355   Записывает в m_error значение ObjFileReader<T>::ErrorType::UNEXPECTED_TOK
356   Возвращает -1
```

<a id="sym-487374"></a>

## ObjParseHelper::parseVertex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 361 · function

```
void ObjParseHelper::parseVertex()
```

AST · строки 361–384

```
363 Объявляет — T x = getValueFromStream();
364 Объявляет — T y = getValueFromStream();
365 Объявляет — T z = getValueFromStream();
367 Если (hasError())
367   Завершает вызов без значения
369 Вызывает m_vertices.push_back(Eigen::Vector3<T>(x, y, z))
371 Если (isAtEndOfLineOrFile())
373   Завершает вызов без значения
377 Объявляет — T r = getValueFromStream();
378 Объявляет — T g = getValueFromStream();
379 Объявляет — T b = getValueFromStream();
380 Вызывает expectEndOfLineOrFile()
381 Если (hasError())
381   Завершает вызов без значения
383 Вызывает m_colors.push_back(Eigen::Vector3<T>(r, g, b))
```

<a id="sym-487375"></a>

## ObjParseHelper::parseNormal

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 387 · function

```
void ObjParseHelper::parseNormal()
```

AST · строки 387–396

```
389 Объявляет — T x = getValueFromStream();
390 Объявляет — T y = getValueFromStream();
391 Объявляет — T z = getValueFromStream();
392 Вызывает expectEndOfLineOrFile()
393 Если (hasError())
393   Завершает вызов без значения
395 Вызывает m_normals.push_back(Eigen::Vector3<T>(x, y, z))
```

<a id="sym-487376"></a>

## ObjParseHelper::parseUV

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 399 · function

```
void ObjParseHelper::parseUV()
```

AST · строки 399–408

```
401 Объявляет — T u = getValueFromStream();
402 Объявляет — T v = getValueFromStream();
404 Вызывает expectEndOfLineOrFile()
405 Если (hasError())
405   Завершает вызов без значения
407 Вызывает m_uvs.push_back(Eigen::Vector2<T>(u, T(1) - v))
```

<a id="sym-487377"></a>

## ObjParseHelper::parseFace

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 411 · function

```
void ObjParseHelper::parseFace()
```

AST · строки 411–459

```
413 Объявляет — std::vector<Eigen::Vector3i> face;
414 Цикл — for (; !hasError();)
416   Если (isAtEndOfLineOrFile())
418     Выходит из ближайшего цикла или switch — break;
421   Объявляет — const int vID = getIndexFromStream();
422   Объявляет — Eigen::Vector3i vertex(vID - 1, -1, -1);
423   Если (checkSlash())
425     Если (checkSlash())
428       Записывает в vertex[2] значение getIndexFromStream() - 1
430     Иначе
433       Записывает в vertex[1] значение getIndexFromStream() - 1
434       Если (checkSlash())
437         Записывает в vertex[2] значение getIndexFromStream() - 1
442   Вызывает face.push_back(vertex)
445 Если (face.size() == 3)
447   Вызывает m_tris.push_back(Eigen::Vector3i(face[0][0], face[1][0], face[2][0]))
448   Вызывает m_tex_tris.push_back(Eigen::Vector3i(face[0][1], face[1][1], face[2][1]))
450 Иначе
450   Если (face.size() == 4)
452     Вызывает m_quads.push_back(Eigen::Vector4i(face[0][0], face[1][0], face[2][0], face[3][0]))
453     Вызывает m_tex_quads.push_back(Eigen::Vector4i(face[0][1], face[1][1], face[2][1], face[3][1]))
455   Иначе
457     Записывает в m_error значение ObjFileReader<T>::ErrorType::UNEXPECTED_FACE_SIZE
```

<a id="sym-487378"></a>

## splitStringEvenlyBasedOnWhitespace

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 461 · function

```
std::vector<size_t> splitStringEvenlyBasedOnWhitespace(const std::string & data,size_t numParts)
```

AST · строки 461–481

```
463 Если (numParts <= 1)
465   Возвращает { 0, data.size() }
467 Объявляет — std::vector<size_t> splitPositions = { 0 };
468 Объявляет — const size_t totalSize = data.size();
469 Объявляет — const size_t partSize = totalSize / numParts;
470 Цикл — for (size_t k = 1; k < numParts; ++k)
472   Объявляет — size_t proposedSplit = k * partSize;
473   Цикл с условием — while (proposedSplit < totalSize && data[proposedSplit] != '\n' && data[proposedSplit] != '\r')
475     Операция — proposedSplit++
477   Вызывает splitPositions.push_back(proposedSplit)
479 Вызывает splitPositions.push_back(totalSize)
480 Возвращает splitPositions
```

<a id="sym-487379"></a>

## ObjFileReader::readObj

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 484 · function

```
bool ObjFileReader::readObj(const std::string & filename,Mesh<T> & mesh,const std::shared_ptr<TITAN_NAMESPACE::TaskThreadPool> & taskThreadPool)
```

AST · строки 484–492

```
486 Объявляет — const bool success = readObjFromString(ReadFile(filename), mesh, taskThreadPool);
487 Если (!success)
489   Вызывает LOG_ERROR("failed to read obj from file {}", filename)
491 Возвращает success
```

<a id="sym-487380"></a>

## ObjFileReader::readObjFromString

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 495 · function

```
bool ObjFileReader::readObjFromString(const std::string & streamData,Mesh<T> & mesh,const std::shared_ptr<TITAN_NAMESPACE::TaskThreadPool> & taskThreadPool)
```

AST · строки 495–599

```
497 Объявляет — const size_t numParts = taskThreadPool ? taskThreadPool->NumThreads() : 1U;
498 Объявляет — const std::vector<size_t> splits = splitStringEvenlyBasedOnWhitespace(streamData, numParts);
500 Объявляет — std::vector<ObjParseHelper<T>> multipleHelpers(splits.size() - 1);
501 Объявляет — auto parseFunc = [&](size_t i){ multipleHelpers[i].parse(streamData.data() + splits[i], splits[i + 1] - splits[i]); };
505 Объявляет — TITAN_NAMESPACE::TaskFutures taskFutures;
506 Цикл — for (size_t k = 0; k < multipleHelpers.size(); ++k)
508   Если (taskThreadPool)
510     Вызывает taskFutures.Add(taskThreadPool->AddTask(std::bind(parseFunc, k)))
512   Иначе
514     Вызывает parseFunc(k)
517 Если (taskThreadPool)
519   Вызывает taskFutures.Wait()
521 Цикл — for (size_t k = 0; k < multipleHelpers.size(); ++k)
523   Если (multipleHelpers[k].hasError())
525     Вызывает LOG_ERROR("error reading obj: {} ({})", ErrorTypeToString(multipleHelpers[k].getError()), multipleHelpers[k].getError())
526     Возвращает false
531 Объявляет — Mesh<T> newMesh;
532 Объявляет — size_t numVertices = 0;
533 Объявляет — size_t numTriangles = 0;
534 Объявляет — size_t numQuads = 0;
535 Объявляет — size_t numTexcoords = 0;
536 Объявляет — size_t numTexTris = 0;
537 Объявляет — size_t numTexQuads = 0;
538 Цикл — for (size_t k = 0; k < multipleHelpers.size(); ++k)
540   Обновляет numVertices операцией += с multipleHelpers[k].NumVertices()
541   Обновляет numTriangles операцией += с multipleHelpers[k].NumTris()
542   Обновляет numQuads операцией += с multipleHelpers[k].NumQuads()
543   Обновляет numTexcoords операцией += с multipleHelpers[k].NumTexcoords()
544   Обновляет numTexTris операцией += с multipleHelpers[k].NumTexTris()
545   Обновляет numTexQuads операцией += с multipleHelpers[k].NumTexQuads()
548 Объявляет — Eigen::Matrix<T, 3, -1> vertices(3, numVertices);
549 Объявляет — Eigen::Matrix<int, 3, -1> tris(3, numTriangles);
550 Объявляет — Eigen::Matrix<int, 4, -1> quads(4, numQuads);
551 Объявляет — Eigen::Matrix<T, 2, -1> texcoords(2, numTexcoords);
552 Объявляет — Eigen::Matrix<int, 3, -1> tex_tris(3, numTexTris);
553 Объявляет — Eigen::Matrix<int, 4, -1> tex_quads(4, numTexQuads);
555 Объявляет — size_t indexVertices = 0;
556 Объявляет — size_t indexTriangles = 0;
557 Объявляет — size_t indexQuads = 0;
558 Объявляет — size_t indexTexcoords = 0;
559 Объявляет — size_t indexTexTris = 0;
560 Объявляет — size_t indexTexQuads = 0;
561 Цикл — for (size_t k = 0; k < multipleHelpers.size(); ++k)
563   Записывает в vertices.block(0, indexVertices, 3, multipleHelpers[k].NumVertices()) значение multipleHelpers[k].Vertices()
564   Обновляет indexVertices операцией += с multipleHelpers[k].NumVertices()
565   Записывает в tris.block(0, indexTriangles, 3, multipleHelpers[k].NumTris()) значение multipleHelpers[k].Tris()
566   Обновляет indexTriangles операцией += с multipleHelpers[k].NumTris()
567   Записывает в quads.block(0, indexQuads, 4, multipleHelpers[k].NumQuads()) значение multipleHelpers[k].Quads()
568   Обновляет indexQuads операцией += с multipleHelpers[k].NumQuads()
569   Записывает в texcoords.block(0, indexTexcoords, 2, multipleHelpers[k].NumTexcoords()) значение multipleHelpers[k].Texcoords()
570   Обновляет indexTexcoords операцией += с multipleHelpers[k].NumTexcoords()
571   Записывает в tex_tris.block(0, indexTexTris, 3, multipleHelpers[k].NumTexTris()) значение multipleHelpers[k].TexTris()
572   Обновляет indexTexTris операцией += с multipleHelpers[k].NumTexTris()
573   Записывает в tex_quads.block(0, indexTexQuads, 4, multipleHelpers[k].NumTexQuads()) значение multipleHelpers[k].TexQuads()
574   Обновляет indexTexQuads операцией += с multipleHelpers[k].NumTexQuads()
577 Вызывает newMesh.SetVertices(vertices)
578 Вызывает newMesh.SetTriangles(tris)
579 Вызывает newMesh.SetQuads(quads)
580 Если (texcoords.cols() > 0)
582   Вызывает newMesh.SetTexcoords(texcoords)
583   Вызывает newMesh.SetTexTriangles(tex_tris)
584   Вызывает newMesh.SetTexQuads(tex_quads)
587 Если (newMesh.HasTexcoords())
589   Если ((newMesh.TexTriangles().cols() != newMesh.Triangles().cols()) || (newMesh.TexQuads().cols() != newMesh.Quads().cols()))
592     Вызывает LOG_ERROR("error reading obj: {} ({})", ErrorTypeToString(ErrorType::FACES_WITHOUT_UVS), ErrorType::FACES_WITHOUT_UVS)
593     Возвращает false
596 Вызывает std::swap(mesh, newMesh)
598 Возвращает true
```

<a id="sym-487381"></a>

## ObjFileReader::readObjFromString::__anon10f761e60102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 501 · function

```
ObjFileReader::readObjFromString::__anon10f761e60102(size_t i)
```

Лямбда AST · строки 501–503

```
501 Захват лямбды — [&]
502 Вызывает multipleHelpers[i].parse(streamData.data() + splits[i], splits[i + 1] - splits[i])
```

<a id="sym-487382"></a>

## ObjFileReader::ErrorTypeToString

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 602 · function

```
const char * ObjFileReader::ErrorTypeToString(ErrorType errorType)
```

AST · строки 602–614

```
604 Выбор ветви — switch (errorType)
606   Ветка ErrorType::NONE
606     Возвращает "no error"
607   Ветка ErrorType::LEXER
607     Возвращает "lexer error"
608   Ветка ErrorType::SYNTAX
608     Возвращает "syntax error"
609   Ветка ErrorType::FACES_WITHOUT_UVS
609     Возвращает "faces are missing uvs"
610   Ветка ErrorType::UNEXPECTED_TOK
610     Возвращает "unexpected token"
611   Ветка ErrorType::UNEXPECTED_FACE_SIZE
611     Возвращает "unsupported face size"
612   Ветка default
612     Возвращает "unknown error"
```

<a id="sym-487383"></a>

## ObjFileWriter::writeObj

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 617 · function

```
void ObjFileWriter::writeObj(const Mesh<T> & mesh,const std::string & filename,bool withTexture,bool withNormals)
```

AST · строки 617–717

```
619 Объявляет — FILE* pFile = nullptr;
620 Ветка препроцессора — #ifdef _MSC_VER
621   Вызывает fopen_s(&pFile, filename.c_str(), "w")
622   Ветка препроцессора — #else
623     Записывает в pFile значение fopen(filename.c_str(), "w")
625 Если (pFile)
627   Вызывает fprintf(pFile, "# This file is generated by ObjFileWriter.\n")
628   Вызывает fprintf(pFile, "# number of vertices: %d\n", mesh.NumVertices())
629   Вызывает fprintf(pFile, "# number of tris: %d\n", mesh.NumTriangles())
630   Вызывает fprintf(pFile, "# number of quads: %d\n", mesh.NumQuads())
632   Цикл — for (int i = 0; i < mesh.NumVertices(); i++)
634     Вызывает fprintf(pFile, "v %f %f %f\n", mesh.Vertices()(0, i), mesh.Vertices()(1, i), mesh.Vertices()(2, i))
637   Если (withTexture)
639     Цикл — for (int i = 0; i < (int)mesh.Texcoords().cols(); i++)
641       Вызывает fprintf(pFile, "vt %f %f\n", mesh.Texcoords()(0, i), (T(1) - mesh.Texcoords()(1, i)))
645   Записывает в withNormals значение withNormals && mesh.HasVertexNormals()
646   Если (withNormals)
648     Цикл — for (int i = 0; i < mesh.NumVertices(); i++)
650       Вызывает fprintf(pFile, "vn %f %f %f\n", mesh.VertexNormals()(0, i), mesh.VertexNormals()(1, i), mesh.VertexNormals()(2, i))
654   Цикл — for (int i = 0; i < mesh.NumTriangles(); i++)
656     Если (withNormals)
658       Если (withTexture && (mesh.Triangles().cols() == mesh.TexTriangles().cols()))
660         Вызывает fprintf(pFile, "f %d/%d/%d %d/%d/%d %d/%d/%d\n", (mesh.Triangles()(0, i) + 1), (mesh.TexTriangles()(0, i) + 1), (mesh.Triangles()(0, i) + 1), (mesh.Triangles()(1, i) + 1), (mesh.TexTriangles()(1, i) + 1), (mesh.Triangles()(1, i) + 1), (mesh.Triangles()(2, i) + 1), (mesh.TexTriangles()(2, i) + 1), (mesh.Triangles()(2, i) + 1))
665       Иначе
667         Вызывает fprintf(pFile, "f %d//%d %d//%d %d//%d\n", (mesh.Triangles()(0, i) + 1), (mesh.Triangles()(0, i) + 1), (mesh.Triangles()(1, i) + 1), (mesh.Triangles()(1, i) + 1), (mesh.Triangles()(2, i) + 1), (mesh.Triangles()(2, i) + 1))
673     Иначе
675       Если (withTexture && (mesh.Triangles().cols() == mesh.TexTriangles().cols()))
677         Вызывает fprintf(pFile, "f %d/%d %d/%d %d/%d\n", (mesh.Triangles()(0, i) + 1), (mesh.TexTriangles()(0, i) + 1), (mesh.Triangles()(1, i) + 1), (mesh.TexTriangles()(1, i) + 1), (mesh.Triangles()(2, i) + 1), (mesh.TexTriangles()(2, i) + 1))
682       Иначе
684         Вызывает fprintf(pFile, "f %d %d %d\n", (mesh.Triangles()(0, i) + 1), (mesh.Triangles()(1, i) + 1), (mesh.Triangles()(2, i) + 1))
692   Цикл — for (int i = 0; i < mesh.NumQuads(); i++)
694     Если (withTexture && (mesh.Quads().cols() == mesh.TexQuads().cols()))
696       Вызывает fprintf(pFile, "f %d/%d %d/%d %d/%d %d/%d\n", (mesh.Quads()(0, i) + 1), (mesh.TexQuads()(0, i) + 1), (mesh.Quads()(1, i) + 1), (mesh.TexQuads()(1, i) + 1), (mesh.Quads()(2, i) + 1), (mesh.TexQuads()(2, i) + 1), (mesh.Quads()(3, i) + 1), (mesh.TexQuads()(3, i) + 1))
702     Иначе
704       Вызывает fprintf(pFile, "f %d %d %d %d\n", (mesh.Quads()(0, i) + 1), (mesh.Quads()(1, i) + 1), (mesh.Quads()(2, i) + 1), (mesh.Quads()(3, i) + 1))
711   Вызывает fclose(pFile)
713 Иначе
715   Вызывает LOG_ERROR("failed to open {} for writing", filename)
```

<a id="sym-487384"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 9 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-487385"></a>

## PredictionReductionErrorStoppingCriterion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 12 · prototype

```
T PredictionReductionErrorStoppingCriterion()
```

Реализация для этой записи пока не установлена.

<a id="sym-487386"></a>

## L1

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 15 · function

```
T L1(const T x)
```

Возвращает результат std::abs с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает std::abs(x)
```

<a id="sym-487387"></a>

## SaturatedL1

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 18 · function

```
T SaturatedL1(const T x,const T m)
```

AST · строки 18–18

```
18 Возвращает std::tanh(m * std::abs(x)) / m
```

<a id="sym-487388"></a>

## SaturatedL1Gradient

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 21 · function

```
T SaturatedL1Gradient(const T x,const T m)
```

AST · строки 21–35

```
23 Если (x > 0)
25   Объявляет — const T h = std::tanh(m * x);
26   Объявляет — const T g = (T(1) - h * h);
27   Возвращает g
29 Иначе
31   Объявляет — const T h = std::tanh(-m * x);
32   Объявляет — const T g = -(T(1) - h * h);
33   Возвращает g
```

<a id="sym-487389"></a>

## L1CoordinateSolve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 63 · function

```
T L1CoordinateSolve(const T currX,const T b,const T JtJ,const T l1Reg)
```

AST · строки 63–85

```
65 Объявляет — T newXj = 0;
66 Объявляет — const T acc2 = b + currX * JtJ;
67 Если (acc2 > l1Reg)
70   Объявляет — const T g = l1Reg;
71   Записывает в newXj значение (acc2 - g) / JtJ
73 Иначе
73   Если (acc2 < -l1Reg)
76     Объявляет — const T g = -l1Reg;
77     Записывает в newXj значение (acc2 - g) / JtJ
79   Иначе
82     Записывает в newXj значение 0
84 Возвращает newXj
```

<a id="sym-487390"></a>

## SaturatedL1CoordinateSolve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 107 · function

```
T SaturatedL1CoordinateSolve(const T currX,const T currDx,const T b,const T JtJ,const T l1Reg,const T m)
```

AST · строки 107–129

```
109 Объявляет — T newXj = 0;
110 Объявляет — const T acc2 = b + currX * JtJ;
111 Если (acc2 > l1Reg)
114   Объявляет — const T g = (currX + currDx > 0) ? SaturatedL1Gradient<T>(currX + currDx, m) * l1Reg : l1Reg;
115   Записывает в newXj значение (acc2 - g) / JtJ
117 Иначе
117   Если (acc2 < -l1Reg)
120     Объявляет — const T g = (currX + currDx < 0) ? SaturatedL1Gradient<T>(currX + currDx, m) * l1Reg : -l1Reg;
121     Записывает в newXj значение (acc2 - g) / JtJ
123   Иначе
126     Записывает в newXj значение 0
128 Возвращает newXj
```

<a id="sym-487391"></a>

## SolveCoordinateDescent

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 147 · function

```
Vector<T> SolveCoordinateDescent(const Eigen::Matrix<T,-1,-1> & JtJ,const Eigen::VectorX<T> & Jtb,const Eigen::VectorX<T> & currX,const std::vector<Bounds<T>> & bounds,const BoundedCoordinateDescentSolverSettings<T> & settings)
```

AST · строки 147–183

```
153 Объявляет — Vector<T> dx = Vector<T>::Zero(Jtb.size());
154 Цикл — for (int gsIter = 0; gsIter < settings.coordinateDescentIterations; ++gsIter)
157   Цикл — for (int r = 0; r < int(Jtb.size()); ++r)
159     Если (JtJ(r, r) == 0)
159       Переходит к следующей итерации — continue;
160     Объявляет — const T acc = Jtb[r] - JtJ.col(r).dot(dx) + JtJ(r, r) * dx[r];
161     Если (bounds[r].valid)
164       Объявляет — const int idx = bounds[r].valueIndex;
165       Объявляет — const T newXj = settings.useSaturatedL1 ? SaturatedL1CoordinateSolve<T>(currX[idx], dx[r], acc, JtJ(r, r), settings.l1reg * bounds[r].regScaling, settings.saturatedL1_m * bounds[r].regScaling) : L1CoordinateSolve<T>(currX[idx], acc, JtJ(r, r), settings.l1reg * bounds[r].regScaling);
173       Записывает в dx[r] значение clamp<T>(newXj, bounds[r].lowerBound, bounds[r].upperBound) - currX[idx]
175     Иначе
177       Записывает в dx[r] значение acc / JtJ(r, r)
182 Возвращает dx
```

<a id="sym-487392"></a>

## EvaluateRegularization

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 186 · function

```
T EvaluateRegularization(const Eigen::VectorX<T> & x,const Eigen::VectorX<T> & dx,const std::vector<Bounds<T>> & bounds,const BoundedCoordinateDescentSolverSettings<T> & settings)
```

AST · строки 186–217

```
191 Если (settings.l1reg == 0)
191   Возвращает 0
193 Объявляет — T cost = 0;
194 Если (settings.useSaturatedL1)
196   Цикл — for (size_t i = 0; i < bounds.size(); ++i)
198     Если (bounds[i].valid)
200       Объявляет — const int idx = bounds[i].valueIndex;
201       Обновляет cost операцией += с SaturatedL1<T>((x[idx] + dx[i]) * bounds[i].regScaling, settings.saturatedL1_m * bounds[i].regScaling)
205 Иначе
207   Цикл — for (size_t i = 0; i < bounds.size(); ++i)
209     Если (bounds[i].valid)
211       Объявляет — const int idx = bounds[i].valueIndex;
212       Обновляет cost операцией += с L1<T>((x[idx] + dx[i]) * bounds[i].regScaling)
216 Возвращает settings.l1reg * cost
```

<a id="sym-487393"></a>

## EvaluateRegularization

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 220 · function

```
T EvaluateRegularization(const std::vector<BoundedVectorVariable<T> * > & boundedVectorVariables,const BoundedCoordinateDescentSolverSettings<T> & settings)
```

AST · строки 220–249

```
222 Если (settings.l1reg == 0)
222   Возвращает 0
224 Объявляет — T cost = 0;
225 Перебор — for (auto boundedVectorVariable : boundedVectorVariables)
227   Если (boundedVectorVariable)
229     Объявляет — const auto& vec = boundedVectorVariable->Value();
230     Если (settings.useSaturatedL1)
232       Цикл — for (Eigen::Index i = 0; i < vec.size(); ++i)
234         Объявляет — const T regScale = boundedVectorVariable->RegularizationScaling()[i];
235         Обновляет cost операцией += с SaturatedL1<T>(vec[i] * regScale, settings.saturatedL1_m * regScale)
238     Иначе
240       Цикл — for (Eigen::Index i = 0; i < vec.size(); ++i)
242         Объявляет — const T regScale = boundedVectorVariable->RegularizationScaling()[i];
243         Обновляет cost операцией += с L1<T>(vec[i] * regScale)
248 Возвращает settings.l1reg * cost
```

<a id="sym-487394"></a>

## UpdateBounds

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 252 · function

```
void UpdateBounds(std::vector<Bounds<T>> & bounds,const Context<T> & context,const std::vector<BoundedVectorVariable<T> * > & boundedVectorVariables)
```

AST · строки 252–290

```
254 Объявляет — const int numTotalVariables = context.UpdateSize();
255 Если (static_cast<int>(bounds.size()) != numTotalVariables)
257   Объявляет — std::vector<Bounds<T>> newBounds(numTotalVariables);
258   Цикл — for (size_t j = 0; j < boundedVectorVariables.size(); ++j)
260     Объявляет — const auto* boundedVectorVariable = boundedVectorVariables[j];
261     Если (boundedVectorVariable)
263       Объявляет — const typename Context<T>::VariableInfo& variableInfo = context.GetVariableInfo(boundedVectorVariable);
264       Если (boundedVectorVariable->BoundsAreEnforced())
267         Цикл — for (int k = 0; k < variableInfo.cols; ++k)
269           Записывает в newBounds[variableInfo.colOffset + k].valid значение true
270           Записывает в newBounds[variableInfo.colOffset + k].lowerBound значение boundedVectorVariable->Bounds()(0, k)
271           Записывает в newBounds[variableInfo.colOffset + k].upperBound значение boundedVectorVariable->Bounds()(1, k)
272           Записывает в newBounds[variableInfo.colOffset + k].valueIndex значение variableInfo.rowOffset + k
273           Записывает в newBounds[variableInfo.colOffset + k].regScaling значение boundedVectorVariable->RegularizationScaling()[k]
276       Иначе
279         Цикл — for (int k = 0; k < variableInfo.cols; ++k)
281           Записывает в newBounds[variableInfo.colOffset + k].valid значение true
282           Записывает в newBounds[variableInfo.colOffset + k].valueIndex значение variableInfo.rowOffset + k
283           Записывает в newBounds[variableInfo.colOffset + k].regScaling значение boundedVectorVariable->RegularizationScaling()[k]
288   Вызывает std::swap(bounds, newBounds)
```

<a id="sym-487395"></a>

## BoundedCoordinateDescentSolver::SolveCostFunction

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 293 · function

```
bool BoundedCoordinateDescentSolver::SolveCostFunction(const std::function<Cost<T> (Context<T> *)> & costFunction,Context<T> & context,const std::vector<BoundedVectorVariable<T> * > & boundedVectorVariables,const BoundedCoordinateDescentSolverSettings<T> & settings,TaskThreadPool * threadPool)
```

AST · строки 293–424

```
300 Объявляет — const T residualErrorStoppingCriterion = ResidualErrorStoppingCriterion<T>();
303 Объявляет — const T predictionReductionStoppingCriterion = PredictionReductionErrorStoppingCriterion<T>();
306 Объявляет — std::vector<Bounds<T>> bounds;
308 Цикл — for (int iter = 0; iter < settings.iterations; ++iter)
310   Объявляет — Cost<T> cost = costFunction(&context);
312   Если (!cost.HasJacobian())
314     Вызывает CARBON_CRITICAL("data is missing the jacobian")
318   Вызывает UpdateBounds<T>(bounds, context, boundedVectorVariables)
320   Объявляет — const Vector<T> currX = context.Value();
321   Объявляет — const Vector<T> fx = cost.Value();
322   Объявляет — const T regularizationError = EvaluateRegularization<T>(boundedVectorVariables, settings);
323   Объявляет — const T residualError = T(0.5) * cost.Value().squaredNorm() + regularizationError;
327   Если (residualError < residualErrorStoppingCriterion)
329     Возвращает true
335   Объявляет — Eigen::VectorX<T> Jtb = Eigen::VectorX<T>::Zero(cost.Cols());
337   Вызывает cost.AddJtx(Jtb, fx, T(-1))
338   Объявляет — Eigen::Matrix<T, -1, -1> JtJlower = Eigen::Matrix<T, -1, -1>::Zero(cost.Cols(), cost.Cols());
339   Вызывает cost.AddDenseJtJLower(JtJlower, T(1), threadPool)
340   Объявляет — const Eigen::Matrix<T, -1, -1> JtJ = JtJlower.template selfadjointView<Eigen::Lower>();
343   Объявляет — const Eigen::VectorX<T> dx = SolveCoordinateDescent(JtJ, Jtb, currX, bounds, settings);
345   Объявляет — const T newRegularizationError = EvaluateRegularization<T>(currX, dx, bounds, settings);
348   Объявляет — Eigen::VectorX<T> dval = fx;
349   Вызывает cost.AddJx(dval, dx, T(1))
350   Объявляет — const T predictedResidual = T(0.5) * dval.squaredNorm() + newRegularizationError;
351   Объявляет — const T predictedReduction = residualError - predictedResidual;
359   Если (predictedReduction / residualError < predictionReductionStoppingCriterion)
362     Возвращает true
365   Вызывает context.Update(dx)
368   Объявляет — T newResidualError = EvaluateCostFunction(costFunction, boundedVectorVariables, settings);
369   Объявляет — T actualReduction = residualError - newResidualError;
373   Объявляет — const T alpha = T(0.25);
374   Объявляет — T currStep = T(1.0);
375   Объявляет — int lineSearchIter = 0;
378   Цикл с условием — while (actualReduction < alpha * currStep * predictedReduction && lineSearchIter < settings.maxLineSearchIterations)
381     Операция — lineSearchIter++
389     Объявляет — const T quadraticStep = -(-predictedReduction) / (2 * (newResidualError - residualError - (-predictedReduction)));
390     Если ((quadraticStep <= 0) || (quadraticStep >= 1.0))
392       Вызывает CARBON_CRITICAL("Bounded Coordinate Descent: quadratic interpolation in line search has failed.")
395     Объявляет — const T nextStep = (quadraticStep > T(0.05)) ? quadraticStep * currStep : T(0.25) * currStep;
398     Вызывает context.Set(currX)
399     Вызывает context.Update(nextStep * dx)
401     Записывает в newResidualError значение EvaluateCostFunction(costFunction, boundedVectorVariables, settings)
402     Объявляет — const T newActualReduction = residualError - newResidualError;
405     Если (newActualReduction < actualReduction)
408       Вызывает context.Set(currX)
409       Вызывает context.Update(currStep * dx)
410       Выходит из ближайшего цикла или switch — break;
412     Записывает в actualReduction значение newActualReduction
413     Записывает в currStep значение nextStep
416   Если (actualReduction <= 0)
419     Возвращает true
423 Возвращает true
```

<a id="sym-487396"></a>

## BoundedCoordinateDescentSolver::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 427 · function

```
bool BoundedCoordinateDescentSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,Context<T> & context,const std::vector<BoundedVectorVariable<T> * > & boundedVectorVariables,const BoundedCoordinateDescentSolverSettings<T> & settings,TaskThreadPool * threadPool)
```

AST · строки 427–439

```
433 Объявляет — auto costFunction = [&](Context<T>* context) -> Cost<T> { Cost<T> cost; cost.Add(evaluationFunction(context), T(1)); return cost; };
438 Возвращает SolveCostFunction(costFunction, context, boundedVectorVariables, settings, threadPool)
```

<a id="sym-487397"></a>

## BoundedCoordinateDescentSolver::Solve::__anonb6ab11290202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 433 · function

```
Cost<T> BoundedCoordinateDescentSolver::Solve::__anonb6ab11290202(Context<T>* context)
```

Лямбда AST · строки 433–437

```
433 Захват лямбды — [&]
434 Объявляет — Cost<T> cost;
435 Вызывает cost.Add(evaluationFunction(context), T(1))
436 Возвращает cost
```

<a id="sym-487398"></a>

## BoundedCoordinateDescentSolver::EvaluateCostFunction

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 442 · function

```
T BoundedCoordinateDescentSolver::EvaluateCostFunction(const std::function<Cost<T> (Context<T> *)> & costFunction,const std::vector<BoundedVectorVariable<T> * > & boundedVectorVariables,const BoundedCoordinateDescentSolverSettings<T> & settings)
```

AST · строки 442–447

```
446 Возвращает T(0.5) * costFunction(nullptr).Value().squaredNorm() + EvaluateRegularization(boundedVectorVariables, settings)
```

<a id="sym-487399"></a>

## BoundedCoordinateDescentSolver::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 450 · function

```
T BoundedCoordinateDescentSolver::Evaluate(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,const std::vector<BoundedVectorVariable<T> * > & boundedVectorVariables,const BoundedCoordinateDescentSolverSettings<T> & settings)
```

AST · строки 450–455

```
454 Возвращает T(0.5) * evaluationFunction(nullptr).Value().squaredNorm() + EvaluateRegularization(boundedVectorVariables, settings)
```

<a id="sym-487400"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/GaussNewtonSolver.cpp, строка 22 · function

```
CARBON_DISABLE_EIGEN_WARNINGS CARBON_RENABLE_WARNINGS CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Возвращает результат float с аргументами 1e-3. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 22–24

```
24 Возвращает float(1e-3)
```

<a id="sym-487401"></a>

## DiagonalRegularization

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/GaussNewtonSolver.cpp, строка 25 · function

```
double DiagonalRegularization()
```

Возвращает результат double с аргументами 1e-7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает double(1e-7)
```

<a id="sym-487402"></a>

## ResidualErrorStoppingCriterion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/GaussNewtonSolver.cpp, строка 27 · function

```
float ResidualErrorStoppingCriterion()
```

Возвращает результат float с аргументами 1e-8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает float(1e-8)
```

<a id="sym-487403"></a>

## ResidualErrorStoppingCriterion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/GaussNewtonSolver.cpp, строка 28 · function

```
double ResidualErrorStoppingCriterion()
```

Возвращает результат double с аргументами 1e-12. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает double(1e-12)
```

<a id="sym-487404"></a>

## PredictionReductionErrorStoppingCriterion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/GaussNewtonSolver.cpp, строка 30 · function

```
float PredictionReductionErrorStoppingCriterion()
```

Возвращает результат float с аргументами 1e-6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает float(1e-6)
```

<a id="sym-487405"></a>

## PredictionReductionErrorStoppingCriterion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/GaussNewtonSolver.cpp, строка 31 · function

```
double PredictionReductionErrorStoppingCriterion()
```

Возвращает результат double с аргументами 1e-8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает double(1e-8)
```

<a id="sym-487406"></a>

## GaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/GaussNewtonSolver.cpp, строка 35 · function

```
bool GaussNewtonSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,Context<T> & context,const Settings & settings) const
```

AST · строки 35–233

```
38 Объявляет — const T residualErrorStoppingCriterion = ResidualErrorStoppingCriterion<T>();
41 Объявляет — const T predictionReductionStoppingCriterion = PredictionReductionErrorStoppingCriterion<T>();
43 Ветка препроцессора — #ifdef EIGEN_USE_MKL_ALL
44   Объявляет — Eigen::PardisoLDLT<Eigen::SparseMatrix<T, Eigen::RowMajor>> solver;
45   Ветка препроцессора — #else
47     Объявляет — PCG<Eigen::SparseMatrix<T, Eigen::RowMajor>> solver;
52 Объявляет — PatternCheck<T> jtjPatternChecker;
54 Цикл — for (int iter = 0; iter < settings.iterations; ++iter)
56   Объявляет — DiffData<T> diffData = evaluationFunction(&context);
57   Если (!diffData.HasJacobian())
59     Вызывает CARBON_CRITICAL("data is missing the jacobian")
61   Объявляет — const Vector<T> fx = diffData.Value();
62   Объявляет — const T residualError = diffData.Value().squaredNorm();
64   Объявляет — const Vector<T> currX = context.Value();
68   Если (residualError < residualErrorStoppingCriterion)
70     Возвращает true
75   Объявляет — const int numTotalVariables = context.UpdateSize();
76   Объявляет — SparseMatrix<T> Jt = diffData.Jacobian().AsSparseMatrix()->transpose();
82   Объявляет — Eigen::VectorXi mapping;
83   Вызывает DiscardEmptyInnerDimensions(Jt, mapping)
85   Объявляет — Eigen::SparseMatrix<T, Eigen::RowMajor> JtJ;
86   Если (settings.optimizeForRectangularDenseJacobian)
88     Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor> J(*diffData.Jacobian().AsSparseMatrix());
89     Объявляет — Eigen::Matrix<T, -1, -1> JtJDense = Eigen::Matrix<T, -1, -1>::Zero(J.cols(), J.cols());
91     Вызывает ParallelAtALowerAdd<T>(JtJDense, J, TaskThreadPool::GlobalInstance(true).get())
93     Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor> temp = JtJDense.template selfadjointView<Eigen::Lower>();
94     Записывает в JtJ значение Eigen::SparseMatrix<T, Eigen::RowMajor>(temp.sparseView())
96   Иначе
98     Ветка препроцессора — #ifdef EIGEN_USE_MKL_ALL
99       Вызывает mkl::ComputeAAt(Jt, JtJ)
100       Ветка препроцессора — #else
101         Записывает в JtJ значение Jt * Jt.transpose()
105   Если (settings.reg > 0)
107     Цикл — for (int i = 0; i < JtJ.cols(); i++)
111       Обновляет JtJ.coeffRef(i, i) операцией += с settings.reg
115   Объявляет — const Vector<T> Jtb = -Jt * fx;
117   Ветка препроцессора — #ifdef EIGEN_USE_MKL_ALL
118     Если (jtjPatternChecker.checkAndUpdatePattern(JtJ))
120       Вызывает solver.analyzePattern(JtJ)
123     Вызывает solver.factorize(JtJ)
125     Если (solver.info() != Eigen::Success)
127       Вызывает CARBON_CRITICAL("Gauss Newton: failed to analyze matrix - singularity?")
130     Объявляет — const Vector<T> dx = solver.solve(Jtb);
131     Ветка препроцессора — #else
132       Объявляет — const Vector<T> dx = solver.Solve(settings.cgIterations, JtJ, Jtb, Eigen::VectorX<T>());
134   Объявляет — const T normStep = dx.norm();
135   Объявляет — const T stepRegCost = normStep * normStep * settings.reg;
136   Объявляет — const T predictedReduction = Jtb.dot(dx) - stepRegCost;
144   Если (predictedReduction / residualError < predictionReductionStoppingCriterion)
147     Возвращает true
150   Объявляет — Vector<T> finalDx;
151   Если (numTotalVariables > int(dx.size()))
154     Записывает в finalDx значение Vector<T>::Zero(numTotalVariables)
155     Цикл — for (int i = 0; i < int(mapping.size()); i++)
157       Если (mapping[i] >= 0)
159         Записывает в finalDx[i] значение dx[mapping[i]]
163   Иначе
165     Записывает в finalDx значение dx
167   Вызывает context.Update(finalDx)
170   Объявляет — T newResidualError = evaluationFunction(nullptr).Value().squaredNorm() + stepRegCost;
172   Объявляет — T actualReduction = residualError - newResidualError;
175   Объявляет — const T alpha = T(0.25);
176   Объявляет — T currStep = T(1.0);
177   Объявляет — int lineSearchIter = 0;
180   Цикл с условием — while (actualReduction < alpha * currStep * predictedReduction && lineSearchIter < settings.maxLineSearchIterations)
183     Операция — lineSearchIter++
191     Объявляет — const T quadraticStep = -(-predictedReduction) / (2 * (newResidualError - residualError - (-predictedReduction)));
192     Если ((quadraticStep <= 0) || (quadraticStep >= 1.0))
194       Вызывает CARBON_CRITICAL("Gauss Newton: quadratic interpolation has failed.")
197     Объявляет — const T nextStep = (quadraticStep > T(0.05)) ? quadraticStep * currStep : T(0.25) * currStep;
200     Вызывает context.Set(currX)
201     Вызывает context.Update(nextStep * finalDx)
203     Записывает в newResidualError значение evaluationFunction(nullptr).Value().squaredNorm() + nextStep * nextStep * stepRegCost
204     Объявляет — T newActualReduction = residualError - newResidualError;
207     Если (newActualReduction < actualReduction)
210       Вызывает context.Set(currX)
211       Вызывает context.Update(currStep * finalDx)
212       Выходит из ближайшего цикла или switch — break;
214     Иначе
216       Записывает в actualReduction значение newActualReduction
217       Записывает в currStep значение nextStep
221   Если (actualReduction <= 0)
223     Если (predictedReduction / residualError > T(10) * predictionReductionStoppingCriterion)
225       Вызывает LOG_VERBOSE("Gauss Newton - last info: {} {} {}", normStep, predictedReduction / residualError, predictionReductionStoppingCriterion)
226       Вызывает LOG_INFO("Gauss Newton, iteration {}: failed to further reduce the error, despite no stopping criterion was hit.", iter)
228     Возвращает true
232 Возвращает true
```

<a id="sym-487407"></a>

## GaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/GaussNewtonSolver.cpp, строка 236 · function

```
bool GaussNewtonSolver::Solve(const std::function<Cost<T> (Context<T> *)> & evaluationFunction,Context<T> & context,const Settings & settings) const
```

AST · строки 236–386

```
238 Объявляет — const T residualErrorStoppingCriterion = ResidualErrorStoppingCriterion<T>();
239 Объявляет — const T predictionReductionStoppingCriterion = PredictionReductionErrorStoppingCriterion<T>();
241 Ветка препроцессора — #ifdef EIGEN_USE_MKL_ALL
242   Объявляет — Eigen::PardisoLDLT<Eigen::SparseMatrix<T, Eigen::RowMajor>> solver;
243   Ветка препроцессора — #else
244     Объявляет — PCG<Eigen::SparseMatrix<T, Eigen::RowMajor>> solver;
247 Объявляет — PatternCheck<T> jtjPatternChecker;
249 Цикл — for (int iter = 0; iter < settings.iterations; ++iter)
251   Объявляет — Cost<T> cost = evaluationFunction(&context);
252   Если (!cost.HasJacobian())
254     Вызывает CARBON_CRITICAL("cost terms do not contain a Jacobian")
256   Объявляет — const Vector<T> fx = cost.Value();
257   Объявляет — const T residualError = fx.squaredNorm();
259   Объявляет — const Vector<T> currX = context.Value();
261   Если (residualError < residualErrorStoppingCriterion)
263     Возвращает true
266   Объявляет — const int numTotalVariables = context.UpdateSize();
267   Объявляет — const int numCols = cost.Cols();
270   Объявляет — Vector<T> Jtb = Vector<T>::Zero(numCols);
271   Вызывает cost.AddJtx(Jtb, fx, T(-1))
273   Объявляет — Eigen::SparseMatrix<T, Eigen::RowMajor> JtJ;
274   Если (settings.useDenseJtJAccumulation)
276     Объявляет — Eigen::Matrix<T, -1, -1> JtJDense = Eigen::Matrix<T, -1, -1>::Zero(numCols, numCols);
277     Вызывает cost.AddDenseJtJLower(JtJDense, T(1), TaskThreadPool::GlobalInstance(true).get())
278     Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor> JtJFull = JtJDense.template selfadjointView<Eigen::Lower>();
279     Записывает в JtJ значение JtJFull.sparseView()
281   Иначе
284     Объявляет — std::vector<Eigen::Triplet<T>> triplets;
285     Вызывает cost.AddSparseJtJLower(triplets, T(1))
286     Объявляет — SparseMatrix<T> JtJLower(numCols, numCols);
287     Вызывает JtJLower.setFromTriplets(triplets.begin(), triplets.end())
288     Записывает в JtJ значение SparseMatrix<T>(JtJLower.template selfadjointView<Eigen::Lower>())
291   Если (settings.reg > 0)
293     Цикл — for (int i = 0; i < JtJ.cols(); i++)
295       Обновляет JtJ.coeffRef(i, i) операцией += с settings.reg
299   Ветка препроцессора — #ifdef EIGEN_USE_MKL_ALL
300     Если (jtjPatternChecker.checkAndUpdatePattern(JtJ))
302       Вызывает solver.analyzePattern(JtJ)
305     Вызывает solver.factorize(JtJ)
307     Если (solver.info() != Eigen::Success)
309       Вызывает CARBON_CRITICAL("Gauss Newton: failed to analyze matrix - singularity?")
312     Объявляет — const Vector<T> dx = solver.solve(Jtb);
313     Ветка препроцессора — #else
314       Объявляет — const Vector<T> dx = solver.Solve(settings.cgIterations, JtJ, Jtb, Eigen::VectorX<T>());
316   Объявляет — const T normStep = dx.norm();
317   Объявляет — const T stepRegCost = normStep * normStep * settings.reg;
318   Объявляет — const T predictedReduction = Jtb.dot(dx) - stepRegCost;
320   Если (predictedReduction / residualError < predictionReductionStoppingCriterion)
322     Возвращает true
325   Объявляет — Vector<T> finalDx;
326   Если (numCols < numTotalVariables)
328     Записывает в finalDx значение Vector<T>::Zero(numTotalVariables)
329     Записывает в finalDx.head(numCols) значение dx
331   Иначе
333     Записывает в finalDx значение dx
335   Вызывает context.Update(finalDx)
337   Объявляет — T newResidualError = evaluationFunction(nullptr).Value().squaredNorm() + stepRegCost;
338   Объявляет — T actualReduction = residualError - newResidualError;
340   Объявляет — const T alpha = T(0.25);
341   Объявляет — T currStep = T(1.0);
342   Объявляет — int lineSearchIter = 0;
344   Цикл с условием — while (actualReduction < alpha * currStep * predictedReduction && lineSearchIter < settings.maxLineSearchIterations)
346     Операция — lineSearchIter++
348     Объявляет — const T quadraticStep = -(-predictedReduction) / (2 * (newResidualError - residualError - (-predictedReduction)));
349     Если ((quadraticStep <= 0) || (quadraticStep >= 1.0))
351       Вызывает CARBON_CRITICAL("Gauss Newton: quadratic interpolation has failed.")
353     Объявляет — const T nextStep = (quadraticStep > T(0.05)) ? quadraticStep * currStep : T(0.25) * currStep;
355     Вызывает context.Set(currX)
356     Вызывает context.Update(nextStep * finalDx)
358     Записывает в newResidualError значение evaluationFunction(nullptr).Value().squaredNorm() + nextStep * nextStep * stepRegCost
359     Объявляет — T newActualReduction = residualError - newResidualError;
361     Если (newActualReduction < actualReduction)
363       Вызывает context.Set(currX)
364       Вызывает context.Update(currStep * finalDx)
365       Выходит из ближайшего цикла или switch — break;
367     Иначе
369       Записывает в actualReduction значение newActualReduction
370       Записывает в currStep значение nextStep
374   Если (actualReduction <= 0)
376     Если (predictedReduction / residualError > T(10) * predictionReductionStoppingCriterion)
378       Вызывает LOG_VERBOSE("Gauss Newton - last info: {} {} {}", normStep, predictedReduction / residualError, predictionReductionStoppingCriterion)
379       Вызывает LOG_INFO("Gauss Newton, iteration {}: failed to further reduce the error, despite no stopping criterion was hit.", iter)
381     Возвращает true
385 Возвращает true
```

<a id="sym-487408"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/LBFGSSolver.cpp, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–199

```
19 Если (historySize <= 0)
20   Вызывает CARBON_CRITICAL("LBFGSSolver: historySize must be positive, got {}", historySize)
22 Если (iterations <= 0)
23   Возвращает true
26 Объявляет — auto WrapIndex = [](int value, int mod) -> int { // Defensive check - should never trigger due to validation above if (mod <= 0) { CARBON_CRITICAL("WrapIndex: invalid mod value {}", mod); } const int r = value % mod; return (r < 0) ? (r + mod) : r; };
37 Объявляет — auto getEnergyAndGradient = [&]() { DiffData<T> diffData = evaluationFunction(&context); if (!diffData.HasJacobian()) { CARBON_CRITICAL("data is missing the jacobian"); } const Vector<T> fx = diffData.Value(); const T residualError = diffData.Value().squaredNorm(); // the gradient can be calculated as 2 Jt r Vector<T> g = Vector<T>::Zero(diffData.Jacobian().Cols()); diffData.Jacobian().AddJtx(g, fx, T(2)); return std::make_pair(residualError, g); };
57 Объявляет — Vector<T> x;
58 Объявляет — Vector<T> g;
59 Объявляет — Vector<T> newG;
60 Объявляет — Vector<T> dx;
61 Объявляет — Vector<T> prevX;
62 Объявляет — Vector<T> prevG;
63 Объявляет — int currentHistorySize = -1;
64 Объявляет — int currentIndex = -2;
65 Объявляет — T residualError = T(0.0);
66 Объявляет — T prevResidualError = std::numeric_limits<T>::infinity();
67 Объявляет — int smallDeltaCount = 0;
68 Объявляет — T alpha = T(1.0);
70 Цикл — for (int iter = 0; iter < iterations; ++iter)
73   Записывает в currentHistorySize значение std::min(currentHistorySize + 1, historySize)
74   Записывает в currentIndex значение WrapIndex(currentIndex + 1, historySize)
76   Записывает в std::tie(residualError, g) значение getEnergyAndGradient()
78   Записывает в x значение context.Value()
81   Если (residualError < residualErrorStoppingCriterion)
83     Возвращает true
85   Если (absDeltaStoppingCriterion > T(0) && std::isfinite(prevResidualError))
87     Объявляет — const T absDelta = std::abs(prevResidualError - residualError);
88     Если (absDelta < absDeltaStoppingCriterion)
89       Операция — ++smallDeltaCount
90       Если (smallDeltaCount >= absDeltaStoppingWindow)
91         Возвращает true
93     Иначе
94       Записывает в smallDeltaCount значение 0
97   Записывает в prevResidualError значение residualError
99   Если (currentHistorySize == 0)
102     Записывает в dx значение -g
104     Записывает в alpha значение std::min(T(0.1), T(0.1) / dx.cwiseAbs().sum())
106   Иначе
109     Записывает в s[currentIndex] значение x - prevX
110     Записывает в y[currentIndex] значение g - prevG
111     Объявляет — const auto ys = y[currentIndex].dot(s[currentIndex]);
114     Если (ys > T(1e-7))
116       Записывает в p[currentIndex] значение T(1.0) / ys
118       Объявляет — const auto yk = ys / y[currentIndex].squaredNorm();
120       Записывает в dx значение g
122       Цикл — for (int i = 0; i < currentHistorySize; ++i)
124         Объявляет — const auto index = WrapIndex(currentIndex - i, historySize);
125         Записывает в a[index] значение s[index].dot(dx) * p[index]
126         Обновляет dx операцией -= с y[index] * a[index]
129       Обновляет dx операцией *= с yk
132       Цикл — for (int i = 0; i < currentHistorySize; ++i)
134         Объявляет — const auto index = WrapIndex(currentIndex - currentHistorySize + 1 + i, historySize);
135         Объявляет — const auto b = y[index].dot(dx) * p[index];
136         Обновляет dx операцией += с s[index] * (a[index] - b)
139       Записывает в dx значение -dx
141       Записывает в alpha значение T(1.0)
143     Иначе
146       Записывает в currentHistorySize значение 0
147       Записывает в currentIndex значение -1
148       Записывает в dx значение -g
149       Записывает в alpha значение std::min(T(0.1), T(0.1) / dx.cwiseAbs().sum())
153   Записывает в prevX значение x
154   Записывает в prevG значение g
156   Объявляет — auto gtd = g.dot(dx);
158   Если (gtd >= T(0.0))
160     Записывает в currentHistorySize значение 0
161     Записывает в currentIndex значение -1
162     Записывает в dx значение -g
163     Записывает в alpha значение std::min(T(0.1), T(0.1) / dx.cwiseAbs().sum())
164     Записывает в gtd значение g.dot(dx)
167   Если (-gtd / residualError < predictionReductionStoppingCriterion)
169     Возвращает true
172   Вызывает context.Update(alpha * dx)
175   Объявляет — T newResidualError;
176   Записывает в std::tie(newResidualError, newG) значение getEnergyAndGradient()
177   Объявляет — auto newGtd = newG.dot(dx);
181   Объявляет — const auto d1 = gtd + newGtd - T(3.0) * (residualError - newResidualError) / (0.0 - alpha);
182   Объявляет — const auto d2_square = std::max(T(0.0), T(d1 * d1 - gtd * newGtd));
183   Объявляет — const auto d2 = std::sqrt(d2_square);
184   Объявляет — const auto step = alpha - alpha * ((newGtd + d2 - d1) / (newGtd - gtd + T(2.0) * d2));
185   Объявляет — const auto alpha_new = std::min(std::max(T(step), T(0.0)), T(100.0));
187   Если (alpha_new == T(0.0))
190     Возвращает true
193   Вызывает context.Update((alpha_new - alpha) * dx)
198 Возвращает true
```

<a id="sym-487409"></a>

## CARBON_NAMESPACE_BEGIN::__anon4c4416880102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/LBFGSSolver.cpp, строка 27 · function

```
int CARBON_NAMESPACE_BEGIN::__anon4c4416880102(int value, int mod)
```

Лямбда AST · строки 27–34

```
26 Захват лямбды — []
29 Если (mod <= 0)
30   Вызывает CARBON_CRITICAL("WrapIndex: invalid mod value {}", mod)
32 Объявляет — const int r = value % mod;
33 Возвращает (r < 0) ? (r + mod) : r
```

<a id="sym-487410"></a>

## CARBON_NAMESPACE_BEGIN::__anon4c4416880202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/LBFGSSolver.cpp, строка 38 · function

```
CARBON_NAMESPACE_BEGIN::__anon4c4416880202()
```

Лямбда AST · строки 38–52

```
37 Захват лямбды — [&]
39 Объявляет — DiffData<T> diffData = evaluationFunction(&context);
40 Если (!diffData.HasJacobian())
42   Вызывает CARBON_CRITICAL("data is missing the jacobian")
44 Объявляет — const Vector<T> fx = diffData.Value();
45 Объявляет — const T residualError = diffData.Value().squaredNorm();
48 Объявляет — Vector<T> g = Vector<T>::Zero(diffData.Jacobian().Cols());
49 Вызывает diffData.Jacobian().AddJtx(g, fx, T(2))
51 Возвращает std::make_pair(residualError, g)
```

<a id="sym-487411"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/LMSolver.cpp, строка 21 · function

```
CARBON_DISABLE_EIGEN_WARNINGS CARBON_RENABLE_WARNINGS CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 21–147

```
31 Объявляет — int nu = 2;
33 Ветка препроцессора — #ifdef EIGEN_USE_MKL_ALL
34   Объявляет — Eigen::PardisoLDLT<Eigen::SparseMatrix<T>> solver;
35   Ветка препроцессора — #else
37     Объявляет — Eigen::SparseLU<Eigen::SparseMatrix<T>> solver;
40 Объявляет — PatternCheck<T> jtjPatternChecker;
42 Объявляет — DiffData<T> diffData = evaluationFunction(&context);
43 Объявляет — Vector<T> fx = diffData.Value();
44 Объявляет — T residualError = fx.squaredNorm();
45 Объявляет — Vector<T> currX = context.Value();
46 Объявляет — T normCurrX = currX.norm();
47 Объявляет — Eigen::SparseMatrix<T> J = *(diffData.Jacobian().AsSparseMatrix());
48 Объявляет — int numVariables = int(J.cols());
53 Объявляет — Eigen::Matrix<int, -1, 1> mapping;
54 Вызывает DiscardEmptyInnerDimensions(J, mapping)
56 Объявляет — Eigen::SparseMatrix<T> JtJ = J.transpose() * J;
57 Объявляет — const int numVariableVariables = int(JtJ.cols());
58 Объявляет — Eigen::SparseMatrix<T> E = (Eigen::Matrix<T, Eigen::Dynamic, Eigen::Dynamic>::Identity(numVariableVariables, numVariableVariables)).sparseView();
59 Объявляет — Vector<T> Jtb = -J.transpose() * fx;
60 Объявляет — T gradNorm = Jtb.squaredNorm();
61 Объявляет — bool found = (gradNorm <= epsilon1);
62 Объявляет — int k = 0;
63 Объявляет — const T maxDiagonalCoeff = JtJ.diagonal().maxCoeff();
64 Объявляет — T mu = maxDiagonalCoeff * T(1e-3);
66 Цикл с условием — while (!found && k < iterations)
68   Обновляет k операцией += с 1
74   Объявляет — Eigen::SparseMatrix<T> LMJtJ = JtJ + mu * E;
75   Если (jtjPatternChecker.checkAndUpdatePattern(LMJtJ))
77     Вызывает solver.analyzePattern(LMJtJ)
80   Вызывает solver.factorize(LMJtJ)
82   Если (solver.info() != Eigen::Success)
85     Вызывает printf("failed to analyze matrix\n")
86     Возвращает false
88   Объявляет — const Vector<T> dx = solver.solve(Jtb);
89   Объявляет — const T normStep = dx.norm();
91   Если (normStep <= epsilon2 * (normCurrX + epsilon2))
94     Возвращает true
97   Объявляет — Vector<T> finalDx = dx;
98   Если (numVariables > int(dx.size()))
101     Записывает в finalDx значение Vector<T>::Zero(numVariables)
102     Цикл — for (int i = 0; i < int(mapping.size()); i++)
104       Если (mapping[i] >= 0)
106         Записывает в finalDx[i] значение dx[mapping[i]]
110   Вызывает context.Update(finalDx)
111   Объявляет — T newResidualError = evaluationFunction(nullptr).Value().squaredNorm();
112   Объявляет — T actualReduction = residualError - newResidualError;
113   Объявляет — T predictedReduction = 0.5 * dx.transpose() * (mu * dx + Jtb);
115   Если (actualReduction / predictedReduction > 0)
118     Записывает в diffData значение evaluationFunction(&context)
119     Записывает в currX значение context.Value()
120     Записывает в normCurrX значение currX.norm()
121     Записывает в fx значение diffData.Value()
122     Записывает в J значение *(diffData.Jacobian().AsSparseMatrix())
123     Записывает в numVariables значение int(J.cols())
124     Записывает в residualError значение fx.squaredNorm()
126     Вызывает DiscardEmptyInnerDimensions(J, mapping)
128     Записывает в JtJ значение J.transpose() * J
129     Записывает в Jtb значение -J.transpose() * fx
130     Записывает в gradNorm значение Jtb.squaredNorm()
131     Записывает в mu значение mu * T(std::max(1.0 / 3.0, 1.0 - std::pow(2.0 * actualReduction / predictedReduction - 1.0, 3)))
134     Записывает в nu значение 2
136     Записывает в found значение (gradNorm <= epsilon1)
138   Иначе
140     Записывает в mu значение mu * nu
141     Записывает в nu значение 2 * nu
142     Вызывает context.Set(currX)
146 Возвращает true
```

<a id="sym-487412"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/solver/SimpleGaussNewtonSolver.cpp, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–59

```
22 Объявляет — bool found = false;
23 Объявляет — Eigen::MatrixX<T> JtJ;
24 Объявляет — Vector<T> Jtb;
25 Объявляет — int k = 0;
26 Цикл с условием — while (!found && k < iterations)
27   Обновляет k операцией += с 1
29   Объявляет — Cost<T> cost = costFunction(&context);
30   Объявляет — Vector<T> fx = cost.Value();
31   Объявляет — Vector<T> currX = context.Value();
32   Объявляет — T normCurrX = currX.norm();
34   Если (regularization <= T(0.0))
35     Записывает в JtJ значение Eigen::MatrixX<T>::Identity(currX.rows(), currX.rows()) * fx.cwiseAbs().maxCoeff()
37   Иначе
38     Записывает в JtJ значение Eigen::MatrixX<T>::Identity(currX.rows(), currX.rows()) * regularization
40   Записывает в Jtb значение Vector<T>::Zero(currX.rows())
41   Вызывает cost.AddDenseJtJLower(JtJ, T(1), threadPool)
42   Вызывает cost.AddJtx(Jtb, fx, T(-1))
44   Объявляет — T gradNorm = Jtb.squaredNorm();
45   Записывает в found значение (gradNorm <= epsilon1)
47   Объявляет — const Vector<T> dx = JtJ.template selfadjointView<Eigen::Lower>().llt().solve(Jtb);
48   Объявляет — const T normStep = dx.norm();
50   Если (normStep <= epsilon2 * (normCurrX + epsilon2))
52     Возвращает true
55   Вызывает context.Update(dx)
58 Возвращает true
```

<a id="sym-487413"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/BilateralFilter.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 7–48

```
13 Объявляет — std::vector<Eigen::VectorXf> OutFiltered;
15 Объявляет — long long num_dimensions = 0ull;
16 Если (!InUnfiltered.empty())
18   Записывает в num_dimensions значение InUnfiltered.begin()->size()
20 Вызывает OutFiltered.assign(InUnfiltered.size(), Eigen::VectorXf(num_dimensions))
22 Объявляет — auto half_width = static_cast<long long>(std::max(std::round(2.0f * InDomainStdDev), 1.0f));
25 Объявляет — auto gaussian_filter = CreateGaussianFilter(half_width, InDomainStdDev);
27 Объявляет — long long offset = -half_width;
28 Цикл — for (size_t i = 0; i < InUnfiltered.size(); ++i, offset++)
30   Цикл — for (long long k = 0; k < num_dimensions; ++k)
32     Объявляет — float sum1 = 0.0f;
33     Объявляет — float sum2 = 0.0f;
34     Цикл — for (long long j = 0; j < static_cast<long long>(gaussian_filter.size()); ++j)
36       Объявляет — const auto index = std::min(std::max(offset + j, 0ll), static_cast<long long>(InUnfiltered.size()) - 1ll);
37       Объявляет — const auto dx = InUnfiltered[index][k] - InUnfiltered[i][k];
38       Объявляет — auto gx = std::exp(-(dx * dx) / (2.0f * InRangeStdDev * InRangeStdDev));
40       Обновляет sum1 операцией += с gx * gaussian_filter[j]
41       Обновляет sum2 операцией += с InUnfiltered[index][k] * gx * gaussian_filter[j]
43     Записывает в OutFiltered[i][k] значение sum2 / sum1
47 Возвращает OutFiltered
```

<a id="sym-487414"></a>

## BilateralFilter::CorrelatedFilter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/BilateralFilter.cpp, строка 50 · function

```
std::vector<Eigen::VectorXf> BilateralFilter::CorrelatedFilter(const std::vector<Eigen::VectorXf> & InUnfiltered,const float & InDomainStdDev,const float & InRangeStdDev)
```

AST · строки 50–86

```
54 Объявляет — std::vector<Eigen::VectorXf> OutFiltered;
56 Объявляет — long long num_dimensions = 0ull;
57 Если (!InUnfiltered.empty())
59   Записывает в num_dimensions значение InUnfiltered.begin()->size()
61 Вызывает OutFiltered.assign(InUnfiltered.size(), Eigen::VectorXf(num_dimensions))
63 Объявляет — auto half_width = static_cast<long long>(std::max(std::round(2.0f * InDomainStdDev), 1.0f));
66 Объявляет — auto gaussian_filter = CreateGaussianFilter(half_width, InDomainStdDev);
68 Объявляет — long long offset = -half_width;
69 Цикл — for (size_t i = 0; i < InUnfiltered.size(); ++i, offset++)
71   Объявляет — float sum = 0.0f;
72   Объявляет — Eigen::VectorXf dimension_sums(num_dimensions);
73   Вызывает dimension_sums.setZero()
74   Цикл — for (long long j = 0; j < static_cast<long long>(gaussian_filter.size()); ++j)
76     Объявляет — const auto index = std::min(std::max(offset + j, 0ll), static_cast<long long>(InUnfiltered.size()) - 1ll);
77     Объявляет — const auto gx = std::exp(-(InUnfiltered[index] - InUnfiltered[i]).squaredNorm() / (2.0f * InRangeStdDev * InRangeStdDev));
79     Обновляет sum операцией += с gx * gaussian_filter[j]
80     Обновляет dimension_sums операцией += с InUnfiltered[index] * gx * gaussian_filter[j]
82   Записывает в OutFiltered[i] значение dimension_sums / sum
85 Возвращает OutFiltered
```

<a id="sym-487415"></a>

## BilateralFilter::CreateGaussianFilter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/BilateralFilter.cpp, строка 88 · function

```
std::vector<float> BilateralFilter::CreateGaussianFilter(const long long & InHalfWidth,const float & InDomainStdDev)
```

AST · строки 88–103

```
90 Объявляет — std::vector<float> OutGaussianFilter(2ll * InHalfWidth + 1ll);
91 Вызывает std::iota(OutGaussianFilter.begin(), OutGaussianFilter.end(), -static_cast<float>(InHalfWidth))
92 Объявляет — float sum = 0.0;
93 Перебор — for (auto& elem : OutGaussianFilter)
95   Записывает в elem значение std::exp(-(elem * elem) / (2.0f * InDomainStdDev * InDomainStdDev))
96   Обновляет sum операцией += с elem
98 Перебор — for (auto& elem : OutGaussianFilter)
100   Обновляет elem операцией /= с sum
102 Возвращает OutGaussianFilter
```

<a id="sym-487416"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/Configuration.cpp, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–17

```
14 Вызывает std::transform(configParameters.begin(), configParameters.end(), std::back_inserter(m_paramOrder), [](const auto& pair) -> std::string { return pair.first; })
```

<a id="sym-487417"></a>

## CARBON_NAMESPACE_BEGIN::__anon26278d4d0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/Configuration.cpp, строка 14 · function

```
std::string CARBON_NAMESPACE_BEGIN::__anon26278d4d0102(const auto& pair)
```

Лямбда AST · строки 14–16

```
14 Захват лямбды — []
15 Возвращает pair.first
```

<a id="sym-487418"></a>

## Configuration::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/Configuration.cpp, строка 19 · function

```
void Configuration::Set(const Configuration & other,bool ignoreUnknownKeys)
```

AST · строки 19–50

```
21 Если (other.m_configName != m_configName)
23   Вызывает CARBON_CRITICAL("configuration names do not match: {} vs {}", m_configName, other.m_configName)
25 Перебор — for (auto&& [key, value] : other.m_configParameters)
27   Если (m_configParameters.find(key) != m_configParameters.end())
29     Записывает в m_configParameters[key] значение value
31   Иначе
33     Если (!ignoreUnknownKeys)
35       Вызывает CARBON_CRITICAL("key {} is not part of configuration {}", key, m_configName)
37     Иначе
39       Вызывает LOG_WARNING("key {} is not part of configuration {}", key, m_configName)
43 Перебор — for (auto&& [key, value] : m_configParameters)
45   Если (other.m_configParameters.find(key) == other.m_configParameters.end())
47     Вызывает LOG_WARNING("key {} is not set by input for configuration {}", key, m_configName)
```

<a id="sym-487419"></a>

## Configuration::StringConfiguration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/Configuration.cpp, строка 52 · function

```
std::map<std::string,std::string> Configuration::StringConfiguration() const
```

AST · строки 52–60

```
54 Объявляет — std::map<std::string, std::string> dict;
55 Перебор — for (auto&& [key, value] : m_configParameters)
57   Записывает в dict[key] значение value.AsString()
59 Возвращает dict
```

<a id="sym-487420"></a>

## Configuration::SetStringConfiguration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/Configuration.cpp, строка 62 · function

```
void Configuration::SetStringConfiguration(const std::map<std::string,std::string> & config,bool ignoreUnknownKeys)
```

AST · строки 62–75

```
64 Перебор — for (auto&& [key, value] : config)
66   Если (m_configParameters.find(key) != m_configParameters.end())
68     Вызывает m_configParameters[key].Set(value)
70   Иначе
70     Если (!ignoreUnknownKeys)
72       Вызывает CARBON_CRITICAL("key {} is not part of configuration {}", key, m_configName)
```

<a id="sym-487421"></a>

## Configuration::HasParameter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/Configuration.cpp, строка 77 · function

```
bool Configuration::HasParameter(const std::string & name) const
```

AST · строки 77–77

```
77 Возвращает (m_configParameters.find(name) != m_configParameters.end())
```

<a id="sym-487422"></a>

## Configuration::operator []

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/Configuration.cpp, строка 79 · function

```
const ConfigurationParameter & Configuration::operator [](const std::string & name) const
```

Границы Ctags · строки 79–87

```
81 Объявляет — auto it = m_configParameters.find(name);
82 Если (it != m_configParameters.end())
84   Возвращает it->second
86 Вызывает CARBON_CRITICAL("{} is not part of the configuration {}", name, m_configName)
```

<a id="sym-487423"></a>

## Configuration::operator []

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/Configuration.cpp, строка 89 · function

```
ConfigurationParameter & Configuration::operator [](const std::string & name)
```

Границы Ctags · строки 89–97

```
91 Объявляет — auto it = m_configParameters.find(name);
92 Если (it != m_configParameters.end())
94   Возвращает it->second
96 Вызывает CARBON_CRITICAL("{} is not part of the configuration {}", name, m_configName)
```

<a id="sym-487424"></a>

## Configuration::Parameters

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/Configuration.cpp, строка 99 · function

```
const std::map<std::string,ConfigurationParameter> & Configuration::Parameters() const
```

Границы Ctags · строки 99–99

```
99 Возвращает m_configParameters
```

<a id="sym-487425"></a>

## Configuration::Parameters

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/Configuration.cpp, строка 100 · function

```
std::map<std::string,ConfigurationParameter> & Configuration::Parameters()
```

Границы Ctags · строки 100–100

```
100 Возвращает m_configParameters
```

<a id="sym-487426"></a>

## Configuration::Name

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/Configuration.cpp, строка 102 · function

```
const std::string & Configuration::Name() const
```

Границы Ctags · строки 102–102

```
102 Возвращает m_configName
```

<a id="sym-487427"></a>

## Configuration::AddParameter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/Configuration.cpp, строка 104 · function

```
void Configuration::AddParameter(const std::string & key,ConfigurationParameter && value)
```

AST · строки 104–112

```
106 Если (HasParameter(key))
108   Вызывает CARBON_CRITICAL("config already contains a parameter with key '{}'", key)
110 Вызывает m_configParameters.emplace(key, value)
111 Вызывает m_paramOrder.emplace_back(key)
```

<a id="sym-487428"></a>

## Configuration::AddConfiguration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/Configuration.cpp, строка 114 · function

```
void Configuration::AddConfiguration(const std::string & key,const Configuration & config)
```

AST · строки 114–122

```
116 Если (HasParameter(key))
118   Вызывает CARBON_CRITICAL("config already contains a parameter with key '{}'", key)
120 Вызывает m_configParameters.emplace(key, ConfigurationParameter(config))
121 Вызывает m_paramOrder.emplace_back(key)
```

<a id="sym-487429"></a>

## Configuration::AddConfiguration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/Configuration.cpp, строка 124 · function

```
void Configuration::AddConfiguration(const Configuration & config)
```

AST · строки 124–124

```
124 Вызывает AddConfiguration(config.Name(), config)
```

<a id="sym-487430"></a>

## Configuration::AddConfigurations

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/Configuration.cpp, строка 126 · function

```
void Configuration::AddConfigurations(const std::vector<Configuration> & configs)
```

AST · строки 126–132

```
128 Перебор — for (const auto& config : configs)
130   Вызывает AddConfiguration(config)
```

<a id="sym-487431"></a>

## Configuration::ToJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/Configuration.cpp, строка 134 · function

```
JsonElement Configuration::ToJson() const
```

AST · строки 134–172

```
136 Объявляет — JsonElement json(JsonElement::JsonType::Object);
139 Объявляет — auto toJsonElement = [](const ConfigurationParameter& param) { if (param.IsType<bool>()) { return JsonElement(param.Value<bool>()); } else if (param.IsType<int>()) { return JsonElement(param.Value<int>()); } else if (param.IsType<double>()) { return JsonElement(param.Value<double>()); } else if (param.IsType<float>()) { return JsonElement(param.Value<float>()); } else if (param.IsType<Configuration>()) { return param.Value<Configuration>().ToJson(); } else { return JsonElement(param.AsString()); } };
166 Перебор — for (const auto& [paramName, param] : Parameters())
168   Вызывает json.Insert(paramName, toJsonElement(param))
171 Возвращает json
```

<a id="sym-487432"></a>

## Configuration::ToJson::__anon26278d4d0202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/Configuration.cpp, строка 139 · function

```
Configuration::ToJson::__anon26278d4d0202(const ConfigurationParameter& param)
```

Лямбда AST · строки 139–164

```
139 Захват лямбды — []
140 Если (param.IsType<bool>())
142   Возвращает JsonElement(param.Value<bool>())
144 Иначе
144   Если (param.IsType<int>())
146     Возвращает JsonElement(param.Value<int>())
148   Иначе
148     Если (param.IsType<double>())
150       Возвращает JsonElement(param.Value<double>())
152     Иначе
152       Если (param.IsType<float>())
154         Возвращает JsonElement(param.Value<float>())
156       Иначе
156         Если (param.IsType<Configuration>())
158           Возвращает param.Value<Configuration>().ToJson()
160         Иначе
162           Возвращает JsonElement(param.AsString())
```

<a id="sym-487433"></a>

## Configuration::FromJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/Configuration.cpp, строка 174 · function

```
void Configuration::FromJson(const JsonElement & json,std::vector<std::string> & unspecifiedKeys,std::vector<std::string> & unknownKeys)
```

Передаёт управление FromJson с аргументами json, unspecifiedKeys, unknownKeys, "". Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает FromJson(json, unspecifiedKeys, unknownKeys, "")
```

<a id="sym-487434"></a>

## Configuration::FromJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/src/utils/Configuration.cpp, строка 179 · function

```
void Configuration::FromJson(const JsonElement & json,std::vector<std::string> & unspecifiedKeys,std::vector<std::string> & unknownKeys,const std::string & prefix)
```

AST · строки 179–260

```
184 Перебор — for (auto&& [key, value] : json.Object())
186   Объявляет — auto it = Parameters().find(key);
187   Если (it != Parameters().end())
189     Объявляет — ConfigurationParameter& param = it->second;
190     Выбор ветви — switch (value.Type())
192       Ветка JsonElement::JsonType::True
192         Вызывает param.Set(true)
193         Выходит из ближайшего цикла или switch — break;
194       Ветка JsonElement::JsonType::False
194         Вызывает param.Set(false)
195         Выходит из ближайшего цикла или switch — break;
196       Ветка JsonElement::JsonType::String
196         Вызывает param.Set(value.String())
197         Выходит из ближайшего цикла или switch — break;
198       Ветка JsonElement::JsonType::Int
200         Если (param.IsType<double>())
202           Вызывает param.Set(value.Value<double>())
204         Иначе
204           Если (param.IsType<float>())
206             Вызывает param.Set(value.Value<float>())
208           Иначе
210             Вызывает param.Set(value.Value<int>())
212         Выходит из ближайшего цикла или switch — break;
213       Ветка JsonElement::JsonType::Double
215         Если (param.IsType<double>())
217           Вызывает param.Set(value.Value<double>())
219         Иначе
219           Если (param.IsType<float>())
221             Вызывает param.Set(value.Value<float>())
223           Иначе
225             Вызывает CARBON_CRITICAL("json double can only be assigned to float/double configuration parameters")
227         Выходит из ближайшего цикла или switch — break;
228       Ветка JsonElement::JsonType::Object
230         Если (param.IsType<Configuration>())
232           Вызывает param.Value<Configuration>().FromJson(value, unspecifiedKeys, unknownKeys, prefix + ":" + key)
234         Иначе
236           Вызывает CARBON_CRITICAL("json objects can only be assigned to configurations")
238         Выходит из ближайшего цикла или switch — break;
239       Ветка JsonElement::JsonType::Null
240       Ветка JsonElement::JsonType::Array
242         Вызывает CARBON_CRITICAL("configuration parameter does not support json type {}", value.Type())
246   Иначе
248     Вызывает unknownKeys.push_back(prefix + ":" + key)
252 Перебор — for (auto&& [key, value] : Parameters())
254   Объявляет — auto it = json.Object().find(key);
255   Если (it == json.Object().end())
257     Вызывает unspecifiedKeys.push_back(prefix + ":" + key)
```

<a id="sym-487435"></a>

## IMetaHumanFileResourceLoader::~IMetaHumanFileResourceLoader

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/IMetaHumanFileResourceLoader.h, строка 14 · prototype

```
IMetaHumanFileResourceLoader::~IMetaHumanFileResourceLoader()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487436"></a>

## IMetaHumanFileResourceLoader::Exists

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/IMetaHumanFileResourceLoader.h, строка 17 · prototype

```
bool IMetaHumanFileResourceLoader::Exists(const char * InPathUtf8) const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-487437"></a>

## IMetaHumanFileResourceLoader::ReadAllText

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/IMetaHumanFileResourceLoader.h, строка 20 · prototype

```
bool IMetaHumanFileResourceLoader::ReadAllText(const char * InPathUtf8,char * & OutData,std::size_t & OutSize) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-487438"></a>

## IMetaHumanFileResourceLoader::ReadAllBytes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/IMetaHumanFileResourceLoader.h, строка 23 · prototype

```
bool IMetaHumanFileResourceLoader::ReadAllBytes(const char * InPathUtf8,void * & OutData,std::size_t & OutSize) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-487439"></a>

## IMetaHumanFileResourceLoader::Free

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/IMetaHumanFileResourceLoader.h, строка 26 · prototype

```
void IMetaHumanFileResourceLoader::Free(const void * InPtr) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-487440"></a>

## IMetaHumanFileResourceLoader::ResolveDataLoadingPath

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/IMetaHumanFileResourceLoader.h, строка 31 · prototype

```
bool IMetaHumanFileResourceLoader::ResolveDataLoadingPath(const char * InBasePathUtf8,const std::size_t & InBaseSize,const char * InAppendPathUtf8,std::size_t & InAppendSize,char * & OutPathUtf8,std::size_t & OutSize) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-487441"></a>

## FMetaHumanFileResourceLoader::Exists

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/MetaHumanFileResourceLoader.h, строка 20 · prototype

```
bool FMetaHumanFileResourceLoader::Exists(const char * InPathUtf8) const
```

Комментарий исходника

```
IMetaHumanFileResourceLoader
```

<a id="sym-487442"></a>

## FMetaHumanFileResourceLoader::ReadAllText

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/MetaHumanFileResourceLoader.h, строка 21 · prototype

```
bool FMetaHumanFileResourceLoader::ReadAllText(const char * InPathUtf8,char * & OutData,std::size_t & OutSize) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487459)

<a id="sym-487443"></a>

## FMetaHumanFileResourceLoader::ReadAllBytes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/MetaHumanFileResourceLoader.h, строка 22 · prototype

```
bool FMetaHumanFileResourceLoader::ReadAllBytes(const char * InPathUtf8,void * & OutData,std::size_t & OutSize) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487460)

<a id="sym-487444"></a>

## FMetaHumanFileResourceLoader::Free

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/MetaHumanFileResourceLoader.h, строка 23 · prototype

```
void FMetaHumanFileResourceLoader::Free(const void * InPtr) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487461)

<a id="sym-487445"></a>

## FMetaHumanFileResourceLoader::ResolveDataLoadingPath

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/MetaHumanFileResourceLoader.h, строка 24 · prototype

```
bool FMetaHumanFileResourceLoader::ResolveDataLoadingPath(const char * InBasePathUtf8,const std::size_t & InBaseSize,const char * InAppendPathUtf8,std::size_t & InAppendSize,char * & OutPathUtf8,std::size_t & OutSize) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487462)

<a id="sym-487446"></a>

## FMetaHumanFileResourceLoader::GetJsonElementForFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/MetaHumanFileResourceLoader.h, строка 28 · prototype

```
TITAN_NAMESPACE::JsonElement FMetaHumanFileResourceLoader::GetJsonElementForFile(const std::string & InFilePath)
```

[Разбор связанной реализации](symbols-0488.md#sym-487463)

Комментарий исходника

```
Reads the json data based on static IResourceLoader implementation of ReadAllText override and returns json element
```

<a id="sym-487447"></a>

## FMetaHumanFileResourceLoader::GetResolvedPathForFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/MetaHumanFileResourceLoader.h, строка 31 · prototype

```
std::string FMetaHumanFileResourceLoader::GetResolvedPathForFile(const std::string & InBasePathUtf8,const std::string & InAppendPathUtf8)
```

[Разбор связанной реализации](symbols-0488.md#sym-487465)

Комментарий исходника

```
Appends the paths based on the corresponding implementation of static IResourceLoader
```

<a id="sym-487448"></a>

## FMetaHumanFileResourceLoader::ResourceExists

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/MetaHumanFileResourceLoader.h, строка 34 · prototype

```
bool FMetaHumanFileResourceLoader::ResourceExists(const std::string & InResourcePathUtf8)
```

[Разбор связанной реализации](symbols-0488.md#sym-487466)

Комментарий исходника

```
A convenience function that wraps around the overriden Exists function for static IResourceLoader
```

<a id="sym-487449"></a>

## FMetaHumanFileResourceLoader::BoundedDestroy::operator ()

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/MetaHumanFileResourceLoader.h, строка 42 · function

```
void FMetaHumanFileResourceLoader::BoundedDestroy::operator ()(trio::BoundedIOStream * p)
```

AST · строки 42–46

```
44 Если (p && fn)
45   Вызывает fn(p)
```

<a id="sym-487450"></a>

## FMetaHumanFileResourceLoader::GetBoundedIOStreamFromFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/MetaHumanFileResourceLoader.h, строка 53 · prototype

```
BoundedStreamPtr FMetaHumanFileResourceLoader::GetBoundedIOStreamFromFile(const std::string & InFilePath,bool bForceMemoryStream=false)
```

[Разбор связанной реализации](symbols-0488.md#sym-487469)

Комментарий исходника

```
A convenience function that returns File or Memory based IO stream for input binary file. Or nullptr if failed
```

<a id="sym-487451"></a>

## FMetaHumanFileResourceLoader::ToStdString

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/MetaHumanFileResourceLoader.h, строка 58 · prototype

```
std::string FMetaHumanFileResourceLoader::ToStdString(const char * InData,std::size_t InSize)
```

[Разбор связанной реализации](symbols-0488.md#sym-487464)

Комментарий исходника

```
Copies raw UTF-8 (InData/InSize) into std::string.
```

<a id="sym-487452"></a>

## FMetaHumanResourceLoaderHub::Install

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/MetaHumanResourceLoaderHub.h, строка 13 · prototype

```
void FMetaHumanResourceLoaderHub::Install(IMetaHumanFileResourceLoader * InResourceLoader)
```

[Разбор связанной реализации](symbols-0488.md#sym-487471)

Комментарий исходника

```
Install a process-wide loader for the singleton
```

<a id="sym-487453"></a>

## FMetaHumanResourceLoaderHub::GetResourceLoader

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/MetaHumanResourceLoaderHub.h, строка 16 · prototype

```
IMetaHumanFileResourceLoader & FMetaHumanResourceLoaderHub::GetResourceLoader()
```

[Разбор связанной реализации](symbols-0488.md#sym-487472)

Комментарий исходника

```
Access the active loader. Never null.
```

<a id="sym-487454"></a>

## FMetaHumanResourceLoaderHub::FMetaHumanResourceLoaderHub

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/MetaHumanResourceLoaderHub.h, строка 19 · prototype

```
FMetaHumanResourceLoaderHub::FMetaHumanResourceLoaderHub()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487455"></a>

## FMetaHumanResourceLoaderHub::FMetaHumanResourceLoaderHub

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/MetaHumanResourceLoaderHub.h, строка 20 · prototype

```
FMetaHumanResourceLoaderHub::FMetaHumanResourceLoaderHub(const FMetaHumanResourceLoaderHub &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-487456"></a>

## FMetaHumanResourceLoaderHub::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/MetaHumanResourceLoaderHub.h, строка 21 · prototype

```
FMetaHumanResourceLoaderHub & FMetaHumanResourceLoaderHub::operator =(const FMetaHumanResourceLoaderHub &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-487457"></a>

## FMetaHumanResourceLoaderHub::FallbackFileLoader

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/include/resourceloader/MetaHumanResourceLoaderHub.h, строка 23 · prototype

```
IMetaHumanFileResourceLoader & FMetaHumanResourceLoaderHub::FallbackFileLoader()
```

[Разбор связанной реализации](symbols-0488.md#sym-487473)

<a id="sym-487458"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/src/MetaHumanFileResourceLoader.cpp, строка 19 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 19–24

```
23 Возвращает TITAN_NAMESPACE::FileExists(std::filesystem::path(InPathUtf8).string())
```

<a id="sym-487459"></a>

## FMetaHumanFileResourceLoader::ReadAllText

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/src/MetaHumanFileResourceLoader.cpp, строка 26 · function

```
bool FMetaHumanFileResourceLoader::ReadAllText(const char * InPathUtf8,char * & OutData,std::size_t & OutSize) const
```

AST · строки 26–51

```
29 Записывает в OutData значение nullptr
30 Записывает в OutSize значение 0
32 Объявляет — const std::string TextString = TITAN_NAMESPACE::ReadFile(InPathUtf8);
35 Если (TextString.empty())
37   Возвращает true
40 Объявляет — void* Buf = std::malloc(TextString.size());
41 Если (!Buf)
43   Возвращает false
46 Вызывает std::memcpy(Buf, TextString.data(), TextString.size())
47 Записывает в OutData значение static_cast<char*>(Buf)
48 Записывает в OutSize значение TextString.size()
50 Возвращает true
```

<a id="sym-487460"></a>

## FMetaHumanFileResourceLoader::ReadAllBytes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/src/MetaHumanFileResourceLoader.cpp, строка 53 · function

```
bool FMetaHumanFileResourceLoader::ReadAllBytes(const char * InPathUtf8,void * & OutData,std::size_t & OutSize) const
```

AST · строки 53–90

```
55 Записывает в OutData значение nullptr
56 Записывает в OutSize значение 0
57 Объявляет — const std::filesystem::path Path(InPathUtf8);
59 Объявляет — std::ifstream Ifstream(Path, std::ios::binary | std::ios::ate);
60 Если (!Ifstream)
62   Возвращает false
65 Объявляет — const std::streamoff End = Ifstream.tellg();
67 Если (End < 0 || static_cast<unsigned long long>(End) > std::numeric_limits<std::size_t>::max())
69   Возвращает false
72 Объявляет — const std::size_t Size = static_cast<std::size_t>(End);
73 Вызывает Ifstream.seekg(0, std::ios::beg)
75 Объявляет — void* Buf = std::malloc(Size);
76 Если (!Buf)
78   Возвращает false
81 Вызывает Ifstream.read(static_cast<char*>(Buf), static_cast<std::streamsize>(Size))
82 Если (!Ifstream || Ifstream.gcount() != static_cast<std::streamsize>(Size))
83   Вызывает std::free(Buf)
84   Возвращает false
87 Записывает в OutData значение Buf
88 Записывает в OutSize значение Size
89 Возвращает true
```

<a id="sym-487461"></a>

## FMetaHumanFileResourceLoader::Free

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/src/MetaHumanFileResourceLoader.cpp, строка 92 · function

```
void FMetaHumanFileResourceLoader::Free(const void * InPtr) const
```

AST · строки 92–95

```
94 Вызывает std::free(const_cast<void*>(InPtr))
```

<a id="sym-487462"></a>

## FMetaHumanFileResourceLoader::ResolveDataLoadingPath

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/src/MetaHumanFileResourceLoader.cpp, строка 97 · function

```
bool FMetaHumanFileResourceLoader::ResolveDataLoadingPath(const char * InBasePathUtf8,const std::size_t & InBaseSize,const char * InAppendPathUtf8,std::size_t & InAppendSize,char * & OutPathUtf8,std::size_t & OutSize) const
```

AST · строки 97–131

```
101 Если ((!InBasePathUtf8 && InBaseSize != 0) || (!InAppendPathUtf8 && InAppendSize != 0))
102   Возвращает false
105 Объявляет — std::filesystem::path Resolved;
106 Объявляет — const std::filesystem::path BasePath(InBasePathUtf8);
107 Объявляет — const std::filesystem::path AppendPath(InAppendPathUtf8);
109 Если (AppendPath.is_relative())
111   Объявляет — const std::string DataDescriptionDirectory = std::filesystem::absolute(BasePath).string();
112   Записывает в Resolved значение DataDescriptionDirectory / AppendPath
114 Иначе
116   Записывает в Resolved значение AppendPath
119 Объявляет — const std::u8string U8 = Resolved.u8string();
120 Объявляет — const size_t payload = U8.size();
121 Записывает в OutPathUtf8 значение static_cast<char*>(std::malloc(payload))
122 Если (!OutPathUtf8)
124   Возвращает false
127 Вызывает std::memcpy(OutPathUtf8, U8.data(), payload)
129 Записывает в OutSize значение payload
130 Возвращает true
```

<a id="sym-487463"></a>

## FMetaHumanFileResourceLoader::GetJsonElementForFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/src/MetaHumanFileResourceLoader.cpp, строка 133 · function

```
TITAN_NAMESPACE::JsonElement FMetaHumanFileResourceLoader::GetJsonElementForFile(const std::string & InFilePath)
```

AST · строки 133–148

```
135 Объявляет — const IMetaHumanFileResourceLoader& ResourceLoader = FMetaHumanResourceLoaderHub::GetResourceLoader();
136 Объявляет — TITAN_NAMESPACE::JsonElement JSONElement;
137 Объявляет — char* JSONData = nullptr;
138 Объявляет — std::size_t JSONSize = 0;
139 Если (ResourceLoader.ReadAllText(InFilePath.c_str(), JSONData, JSONSize))
141   Объявляет — std::string JsonAsString = ToStdString(JSONData, JSONSize);
142   Записывает в JSONElement значение TITAN_NAMESPACE::ReadJson(JsonAsString)
145 Вызывает ResourceLoader.Free(JSONData)
147 Возвращает JSONElement
```

<a id="sym-487464"></a>

## FMetaHumanFileResourceLoader::ToStdString

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/src/MetaHumanFileResourceLoader.cpp, строка 150 · function

```
std::string FMetaHumanFileResourceLoader::ToStdString(const char * InData,std::size_t InSize)
```

AST · строки 150–159

```
152 Объявляет — std::string OutString;
153 Если (InData && InSize > 0)
155   Вызывает OutString.assign(InData, InData + InSize)
158 Возвращает OutString
```

<a id="sym-487465"></a>

## FMetaHumanFileResourceLoader::GetResolvedPathForFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/src/MetaHumanFileResourceLoader.cpp, строка 161 · function

```
std::string FMetaHumanFileResourceLoader::GetResolvedPathForFile(const std::string & InBasePathUtf8,const std::string & InAppendPathUtf8)
```

AST · строки 161–177

```
163 Объявляет — const IMetaHumanFileResourceLoader& ResourceLoader = FMetaHumanResourceLoaderHub::GetResourceLoader();
165 Объявляет — const char* BasePtr = InBasePathUtf8.data();
166 Объявляет — const std::size_t BaseSize = InBasePathUtf8.size();
167 Объявляет — const char* AppendPtr = InAppendPathUtf8.data();
168 Объявляет — std::size_t AppendSize = InAppendPathUtf8.size();
169 Объявляет — char* ResultingString = nullptr;
170 Объявляет — std::size_t ResultingSize = 0;
172 Вызывает ResourceLoader.ResolveDataLoadingPath(BasePtr, BaseSize, AppendPtr, AppendSize, ResultingString, ResultingSize)
173 Объявляет — std::string Result = ToStdString(ResultingString, ResultingSize);
174 Вызывает ResourceLoader.Free(ResultingString)
176 Возвращает Result
```

<a id="sym-487466"></a>

## FMetaHumanFileResourceLoader::ResourceExists

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/src/MetaHumanFileResourceLoader.cpp, строка 179 · function

```
bool FMetaHumanFileResourceLoader::ResourceExists(const std::string & InResourcePathUtf8)
```

AST · строки 179–184

```
181 Объявляет — const IMetaHumanFileResourceLoader& ResourceLoader = FMetaHumanResourceLoaderHub::GetResourceLoader();
183 Возвращает ResourceLoader.Exists(InResourcePathUtf8.c_str())
```

<a id="sym-487467"></a>

## __anon1e7c2ba60111::DestroyFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/src/MetaHumanFileResourceLoader.cpp, строка 188 · function

```
void __anon1e7c2ba60111::DestroyFile(::trio::BoundedIOStream * p)
```

AST · строки 188–191

```
190 Вызывает ::trio::FileStream::destroy(static_cast<::trio::FileStream*>(p))
```

<a id="sym-487468"></a>

## __anon1e7c2ba60111::DestroyMemory

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/src/MetaHumanFileResourceLoader.cpp, строка 193 · function

```
void __anon1e7c2ba60111::DestroyMemory(::trio::BoundedIOStream * p)
```

AST · строки 193–196

```
195 Вызывает ::trio::MemoryStream::destroy(static_cast<::trio::MemoryStream*>(p))
```

<a id="sym-487469"></a>

## FMetaHumanFileResourceLoader::GetBoundedIOStreamFromFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/src/MetaHumanFileResourceLoader.cpp, строка 199 · function

```
FMetaHumanFileResourceLoader::BoundedStreamPtr FMetaHumanFileResourceLoader::GetBoundedIOStreamFromFile(const std::string & InFilePath,bool bForceMemoryStream)
```

AST · строки 199–235

```
201 Если (TITAN_NAMESPACE::FileExists(std::filesystem::path(InFilePath).string()) && !bForceMemoryStream)
205   Объявляет — auto fileStream = ::trio::FileStream::create(InFilePath.c_str(), ::trio::AccessMode::Read, ::trio::OpenMode::Binary);
206   Возвращает BoundedStreamPtr { fileStream, BoundedDestroy { &DestroyFile } }
208 Иначе
210   Объявляет — const IMetaHumanFileResourceLoader& ResourceLoader = FMetaHumanResourceLoaderHub::GetResourceLoader();
211   Если (ResourceLoader.Exists(InFilePath.c_str()))
214     Объявляет — void* DataBuffer = nullptr;
215     Объявляет — std::size_t DataSize = 0;
216     Если (ResourceLoader.ReadAllBytes(InFilePath.c_str(), DataBuffer, DataSize))
218       Объявляет — auto MemoryStream = ::trio::MemoryStream::create(DataSize);
219       Если (!MemoryStream)
221         Вызывает ResourceLoader.Free(DataBuffer)
222         Возвращает nullptr
225       Вызывает MemoryStream->write(static_cast<const char*>(DataBuffer), DataSize)
226       Вызывает MemoryStream->seek(0)
227       Вызывает ResourceLoader.Free(DataBuffer)
229       Возвращает BoundedStreamPtr { MemoryStream, BoundedDestroy { &DestroyMemory } }
234 Возвращает nullptr
```

<a id="sym-487470"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/src/MetaHumanResourceLoaderHub.cpp, строка 6 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-487471"></a>

## FMetaHumanResourceLoaderHub::Install

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/src/MetaHumanResourceLoaderHub.cpp, строка 10 · function

```
void FMetaHumanResourceLoaderHub::Install(IMetaHumanFileResourceLoader * InResourceLoader)
```

Выполняет присваивание ResourceLoader из InResourceLoader. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в ResourceLoader значение InResourceLoader
```

<a id="sym-487472"></a>

## FMetaHumanResourceLoaderHub::GetResourceLoader

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/src/MetaHumanResourceLoaderHub.cpp, строка 15 · function

```
IMetaHumanFileResourceLoader & FMetaHumanResourceLoaderHub::GetResourceLoader()
```

Границы Ctags · строки 15–18

```
17 Возвращает ResourceLoader ? *ResourceLoader : FallbackFileLoader()
```

<a id="sym-487473"></a>

## FMetaHumanResourceLoaderHub::FallbackFileLoader

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/resourceloader/src/MetaHumanResourceLoaderHub.cpp, строка 20 · function

```
IMetaHumanFileResourceLoader & FMetaHumanResourceLoaderHub::FallbackFileLoader()
```

Границы Ctags · строки 20–24

```
22 Объявляет — static FMetaHumanFileResourceLoader GFallback;
23 Возвращает GFallback
```

<a id="sym-487474"></a>

## BarycentricCoordinatesForOddLods::BarycentricCoordinatesForOddLods

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BarycentricCoordinatesForOddLods.h, строка 20 · prototype

```
BarycentricCoordinatesForOddLods::BarycentricCoordinatesForOddLods()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487475"></a>

## BarycentricCoordinatesForOddLods::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BarycentricCoordinatesForOddLods.h, строка 26 · prototype

```
void BarycentricCoordinatesForOddLods::Init(const RigGeometry<T> & headRigGeometry)
```

Комментарий исходника

```
initialise the class from the supplied (head) rigGeometry.
@param[in] rigGeometry: the rig geometry for the head rig.
```

<a id="sym-487476"></a>

## BarycentricCoordinatesForOddLods::ReadJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BarycentricCoordinatesForOddLods.h, строка 29 · prototype

```
bool BarycentricCoordinatesForOddLods::ReadJson(const JsonElement & json)
```

[Разбор связанной реализации](symbols-0489.md#sym-488020)

Комментарий исходника

```
! Read data from json element
```

<a id="sym-487477"></a>

## BarycentricCoordinatesForOddLods::WriteJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BarycentricCoordinatesForOddLods.h, строка 32 · prototype

```
void BarycentricCoordinatesForOddLods::WriteJson(JsonElement & json) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488021)

Комментарий исходника

```
! Write the BarycentricCoordinatesForOddLods to Json
```

<a id="sym-487478"></a>

## BarycentricCoordinatesForOddLods::IsValidForRig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BarycentricCoordinatesForOddLods.h, строка 39 · prototype

```
bool BarycentricCoordinatesForOddLods::IsValidForRig(const RigGeometry<T> & faceRigGeometry) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488019)

Комментарий исходника

```
Check if the confifg is valid for the supplied face rig. Returns true if it is valid, false if not. Checks that a set of barycentric coordinates is
available for each odd lod, and that there are the correct number of barycentric coordinates for the current lod head mesh, and that the vertex indices for the bcs are in range
for the previous lod head mesh
```

<a id="sym-487479"></a>

## BarycentricCoordinatesForOddLods::GetBarycentricCoordinatesForOddLods

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BarycentricCoordinatesForOddLods.h, строка 46 · prototype

```
const std::map<int,std::vector<std::pair<bool,BarycentricCoordinates<T>>>> & BarycentricCoordinatesForOddLods::GetBarycentricCoordinatesForOddLods() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488022)

Комментарий исходника

```
Get the map of mesh seam snap configs for each head mesh from combined body mesh to head mesh for each lod.
Returns a map of (head) lod to a corresponding vector of pairs of boolean and BaryCentric coordinates, for each vertex in the current lod head mesh, how it maps onto
the vertices of the previous lod, with the bool set to true to indicate a valid mapping and false to indicate an invalid mapping
```

<a id="sym-487480"></a>

## BindPoseJointsCalculation::BindPoseJointsCalculation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BindPoseJointsCalculation.h, строка 15 · prototype

```
BindPoseJointsCalculation::BindPoseJointsCalculation()
```

[Разбор связанной реализации](symbols-0489.md#sym-488026)

<a id="sym-487481"></a>

## BindPoseJointsCalculation::~BindPoseJointsCalculation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BindPoseJointsCalculation.h, строка 16 · prototype

```
BindPoseJointsCalculation::~BindPoseJointsCalculation()
```

[Разбор связанной реализации](symbols-0489.md#sym-488027)

<a id="sym-487482"></a>

## BindPoseJointsCalculation::BindPoseJointsCalculation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BindPoseJointsCalculation.h, строка 17 · prototype

```
BindPoseJointsCalculation::BindPoseJointsCalculation(BindPoseJointsCalculation && o)
```

[Разбор связанной реализации](symbols-0489.md#sym-488028)

<a id="sym-487483"></a>

## BindPoseJointsCalculation::BindPoseJointsCalculation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BindPoseJointsCalculation.h, строка 18 · prototype

```
BindPoseJointsCalculation::BindPoseJointsCalculation(const BindPoseJointsCalculation & o)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-487484"></a>

## BindPoseJointsCalculation::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BindPoseJointsCalculation.h, строка 19 · prototype

```
BindPoseJointsCalculation & BindPoseJointsCalculation::operator =(BindPoseJointsCalculation && o)
```

[Разбор связанной реализации](symbols-0489.md#sym-488029)

<a id="sym-487485"></a>

## BindPoseJointsCalculation::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BindPoseJointsCalculation.h, строка 20 · prototype

```
BindPoseJointsCalculation & BindPoseJointsCalculation::operator =(const BindPoseJointsCalculation & o)
```

Явное объявление · строки 20–20

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-487486"></a>

## BindPoseJointsCalculation::LoadVolumetricConfig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BindPoseJointsCalculation.h, строка 22 · prototype

```
bool BindPoseJointsCalculation::LoadVolumetricConfig(const std::string & filepath)
```

[Разбор связанной реализации](symbols-0489.md#sym-488031)

<a id="sym-487487"></a>

## BindPoseJointsCalculation::LoadVolumetricJointsJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BindPoseJointsCalculation.h, строка 23 · prototype

```
bool BindPoseJointsCalculation::LoadVolumetricJointsJson(const JsonElement & json)
```

[Разбор связанной реализации](symbols-0489.md#sym-488030)

<a id="sym-487488"></a>

## BindPoseJointsCalculation::LoadSurfaceConfig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BindPoseJointsCalculation.h, строка 25 · prototype

```
bool BindPoseJointsCalculation::LoadSurfaceConfig(const std::string & filepath)
```

[Разбор связанной реализации](symbols-0489.md#sym-488032)

<a id="sym-487489"></a>

## BindPoseJointsCalculation::LoadSurfaceJointsMapFromJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BindPoseJointsCalculation.h, строка 26 · prototype

```
bool BindPoseJointsCalculation::LoadSurfaceJointsMapFromJson(const JsonElement & jsonData)
```

[Разбор связанной реализации](symbols-0489.md#sym-488033)

<a id="sym-487490"></a>

## BindPoseJointsCalculation::Load

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BindPoseJointsCalculation.h, строка 28 · prototype

```
bool BindPoseJointsCalculation::Load(const std::string & surfaceJointsConfig,const std::string & volumetricJointsConfig)
```

[Разбор связанной реализации](symbols-0489.md#sym-488034)

<a id="sym-487491"></a>

## BindPoseJointsCalculation::UpdateVolumetric

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BindPoseJointsCalculation.h, строка 30 · prototype

```
void BindPoseJointsCalculation::UpdateVolumetric(Eigen::Matrix<float,3,-1> & vertices,const std::map<std::string,std::pair<int,int>> & meshMapping,const std::map<std::string,int> & jointNameToId) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488040)

<a id="sym-487492"></a>

## BindPoseJointsCalculation::UpdateSurface

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BindPoseJointsCalculation.h, строка 34 · prototype

```
void BindPoseJointsCalculation::UpdateSurface(Eigen::Matrix<float,3,-1> & vertices,const int jointOffset,const std::map<std::string,int> & jointNameToId) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488039)

<a id="sym-487493"></a>

## BindPoseJointsCalculation::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BindPoseJointsCalculation.h, строка 36 · prototype

```
void BindPoseJointsCalculation::Update(Eigen::Matrix<float,3,-1> & vertices,const int jointOffset,const std::map<std::string,std::pair<int,int>> & meshMapping,const std::map<std::string,int> & jointNameToId) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488038)

<a id="sym-487494"></a>

## BindPoseJointsCalculation::VolumetricDataLoaded

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BindPoseJointsCalculation.h, строка 39 · prototype

```
bool BindPoseJointsCalculation::VolumetricDataLoaded() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488035)

<a id="sym-487495"></a>

## BindPoseJointsCalculation::SurfaceDataLoaded

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BindPoseJointsCalculation.h, строка 41 · prototype

```
bool BindPoseJointsCalculation::SurfaceDataLoaded() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488036)

<a id="sym-487496"></a>

## BindPoseJointsCalculation::SurfaceJointsList

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BindPoseJointsCalculation.h, строка 43 · prototype

```
std::vector<std::string> BindPoseJointsCalculation::SurfaceJointsList() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488037)

<a id="sym-487497"></a>

## BodyGeometry::BodyGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 26 · prototype

```
BodyGeometry::BodyGeometry(const std::shared_ptr<TaskThreadPool> & taskThreadPool)
```

[Разбор связанной реализации](symbols-0489.md#sym-488043)

<a id="sym-487498"></a>

## BodyGeometry::BodyGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 27 · prototype

```
BodyGeometry::BodyGeometry(bool useMultithreading=true)
```

[Разбор связанной реализации](symbols-0489.md#sym-488044)

<a id="sym-487499"></a>

## BodyGeometry::BodyGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 28 · prototype

```
BodyGeometry::BodyGeometry(int numLods,bool useMultithreading=true)
```

[Разбор связанной реализации](symbols-0489.md#sym-488045)

<a id="sym-487500"></a>

## BodyGeometry::~BodyGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 29 · prototype

```
BodyGeometry::~BodyGeometry()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487501"></a>

## BodyGeometry::BodyGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 30 · prototype

```
BodyGeometry::BodyGeometry(BodyGeometry &&)
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487502"></a>

## BodyGeometry::BodyGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 31 · prototype

```
BodyGeometry::BodyGeometry(BodyGeometry &)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487503"></a>

## BodyGeometry::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 32 · prototype

```
BodyGeometry & BodyGeometry::operator =(BodyGeometry &&)
```

Явное объявление · строки 32–32

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-487504"></a>

## BodyGeometry::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 33 · prototype

```
BodyGeometry & BodyGeometry::operator =(const BodyGeometry &)
```

Явное объявление · строки 33–33

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-487505"></a>

## BodyGeometry::SetThreadPool

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 35 · prototype

```
void BodyGeometry::SetThreadPool(const std::shared_ptr<TaskThreadPool> & taskThreadPool)
```

[Разбор связанной реализации](symbols-0489.md#sym-488047)

<a id="sym-487506"></a>

## BodyGeometry::Clone

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 37 · prototype

```
std::shared_ptr<BodyGeometry> BodyGeometry::Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-487507"></a>

## BodyGeometry::SetNumLODs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 39 · prototype

```
void BodyGeometry::SetNumLODs(const int l)
```

[Разбор связанной реализации](symbols-0489.md#sym-488049)

<a id="sym-487508"></a>

## BodyGeometry::GetNumLODs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 40 · prototype

```
int BodyGeometry::GetNumLODs() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488050)

<a id="sym-487509"></a>

## BodyGeometry::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 43 · prototype

```
bool BodyGeometry::Init(const dna::Reader * reader,bool computeMeshNormals=false)
```

[Разбор связанной реализации](symbols-0489.md#sym-488053)

Комментарий исходника

```
! Initializes BodyGeometry with the data from the dna::BinaryStreamReader
```

<a id="sym-487510"></a>

## BodyGeometry::ReadMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 45 · prototype

```
Mesh<T> BodyGeometry::ReadMesh(const dna::Reader * reader,int meshIndex)
```

[Разбор связанной реализации](symbols-0489.md#sym-488051)

Комментарий исходника

```
! Assembles the mesh at index @p meshIndex stored within dna::BinaryStreamReader
```

<a id="sym-487511"></a>

## BodyGeometry::EvaluateBodyGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 48 · prototype

```
State BodyGeometry::EvaluateBodyGeometry(const int lod,const DiffData<T> & diffJoints,const DiffData<T> & diffPsd) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488072)

Комментарий исходника

```
! Sets the joints and evaluates the mesh vertices for LOD @p lod and mesh indices @p meshIndices.
```

<a id="sym-487512"></a>

## BodyGeometry::EvaluateBodyGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 51 · prototype

```
State & BodyGeometry::EvaluateBodyGeometry(const int lod,const DiffData<T> & diffJoints,const DiffData<T> & diffPsd,State & state) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488069)

Комментарий исходника

```
! Sets the joints and evaluates the mesh vertices for LOD @p lod and mesh indices @p meshIndices.
```

<a id="sym-487513"></a>

## BodyGeometry::EvaluateIndexedBodyGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 52 · prototype

```
State & BodyGeometry::EvaluateIndexedBodyGeometry(const int lod,const DiffData<T> & diffJoints,const DiffData<T> & diffPsd,const std::vector<int> & indices,State & state) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488070)

<a id="sym-487514"></a>

## BodyGeometry::EvaluateBodyGeometryWithOffset

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 53 · prototype

```
State & BodyGeometry::EvaluateBodyGeometryWithOffset(const int lod,const DiffDataMatrix<T,3,-1> & offset,const DiffData<T> & diffJoints,const DiffData<T> & diffPsd,State & state) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488071)

<a id="sym-487515"></a>

## BodyGeometry::GetMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 56 · function

```
const Mesh<T> & BodyGeometry::GetMesh(const int lod) const
```

Возвращает результат индексирования mesh значением lod. Проверка допустимости индекса внутри оператора [] зависит от типа mesh.

Границы Ctags · строки 56–56

```
56 Возвращает mesh[lod]
```

<a id="sym-487516"></a>

## BodyGeometry::GetMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 57 · function

```
Mesh<T> & BodyGeometry::GetMesh(const int lod)
```

Возвращает результат индексирования mesh значением lod. Проверка допустимости индекса внутри оператора [] зависит от типа mesh.

Границы Ctags · строки 57–57

```
57 Возвращает mesh[lod]
```

<a id="sym-487517"></a>

## BodyGeometry::NumJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 60 · function

```
int BodyGeometry::NumJoints() const
```

AST · строки 60–60

```
60 Возвращает int(jointNames.size())
```

<a id="sym-487518"></a>

## BodyGeometry::NumBlendshapes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 61 · function

```
int BodyGeometry::NumBlendshapes(int lod) const
```

AST · строки 61–61

```
61 Возвращает static_cast<int>(blendshapeControlsToMeshBlendshapeControls[lod].size())
```

<a id="sym-487519"></a>

## BodyGeometry::GetJointNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 64 · function

```
const std::vector<std::string> & BodyGeometry::GetJointNames() const
```

Границы Ctags · строки 64–64

```
64 Возвращает jointNames
```

<a id="sym-487520"></a>

## BodyGeometry::GetJointNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 65 · function

```
std::vector<std::string> & BodyGeometry::GetJointNames()
```

Границы Ctags · строки 65–65

```
65 Возвращает jointNames
```

<a id="sym-487521"></a>

## BodyGeometry::GetJointIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 68 · prototype

```
int BodyGeometry::GetJointIndex(const std::string & jointName) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488052)

Комментарий исходника

```
get joint index by name
```

<a id="sym-487522"></a>

## BodyGeometry::GetBlendshapeMap

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 71 · function

```
const Eigen::VectorXi & BodyGeometry::GetBlendshapeMap(const int lod) const
```

Возвращает результат индексирования blendshapeControlsToMeshBlendshapeControls значением lod. Проверка допустимости индекса внутри оператора [] зависит от типа blendshapeControlsToMeshBlendshapeControls.

Границы Ctags · строки 71–71

```
71 Возвращает blendshapeControlsToMeshBlendshapeControls[lod]
```

<a id="sym-487523"></a>

## BodyGeometry::GetBlendshapeMap

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 72 · function

```
Eigen::VectorXi & BodyGeometry::GetBlendshapeMap(const int lod)
```

Возвращает результат индексирования blendshapeControlsToMeshBlendshapeControls значением lod. Проверка допустимости индекса внутри оператора [] зависит от типа blendshapeControlsToMeshBlendshapeControls.

Границы Ctags · строки 72–72

```
72 Возвращает blendshapeControlsToMeshBlendshapeControls[lod]
```

<a id="sym-487524"></a>

## BodyGeometry::GetBlendshapeMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 73 · function

```
const Eigen::Matrix<T,-1,-1,Eigen::RowMajor> & BodyGeometry::GetBlendshapeMatrix(const int lod) const
```

Возвращает результат индексирования blendshapeMatrixDense значением lod. Проверка допустимости индекса внутри оператора [] зависит от типа blendshapeMatrixDense.

Границы Ctags · строки 73–73

```
73 Возвращает blendshapeMatrixDense[lod]
```

<a id="sym-487525"></a>

## BodyGeometry::GetBlendshapeMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 74 · function

```
Eigen::Matrix<T,-1,-1,Eigen::RowMajor> & BodyGeometry::GetBlendshapeMatrix(const int lod)
```

Возвращает результат индексирования blendshapeMatrixDense значением lod. Проверка допустимости индекса внутри оператора [] зависит от типа blendshapeMatrixDense.

Границы Ctags · строки 74–74

```
74 Возвращает blendshapeMatrixDense[lod]
```

<a id="sym-487526"></a>

## BodyGeometry::GetJointParentIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 77 · function

```
const std::vector<int> & BodyGeometry::GetJointParentIndices() const
```

Границы Ctags · строки 77–77

```
77 Возвращает jointParentIndices
```

<a id="sym-487527"></a>

## BodyGeometry::GetJointParentIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 78 · function

```
std::vector<int> & BodyGeometry::GetJointParentIndices()
```

Границы Ctags · строки 78–78

```
78 Возвращает jointParentIndices
```

<a id="sym-487528"></a>

## BodyGeometry::GetParentIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 79 · prototype

```
int BodyGeometry::GetParentIndex(int jointIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488046)

<a id="sym-487529"></a>

## BodyGeometry::GetBindMatrices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 82 · function

```
const std::vector<Eigen::Transform<T,3,Eigen::Affine>> & BodyGeometry::GetBindMatrices() const
```

Границы Ctags · строки 82–82

```
82 Возвращает jointBindPoses
```

<a id="sym-487530"></a>

## BodyGeometry::GetJointRestPoses

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 84 · function

```
const Eigen::Matrix3X<T> & BodyGeometry::GetJointRestPoses() const
```

Границы Ctags · строки 84–84

```
84 Возвращает jointRestPose
```

<a id="sym-487531"></a>

## BodyGeometry::GetJointRestPoses

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 85 · function

```
Eigen::Matrix3X<T> & BodyGeometry::GetJointRestPoses()
```

Границы Ctags · строки 85–85

```
85 Возвращает jointRestPose
```

<a id="sym-487532"></a>

## BodyGeometry::GetJointRestOrientation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 87 · function

```
const std::vector<Eigen::Matrix<T,3,3>> & BodyGeometry::GetJointRestOrientation() const
```

Границы Ctags · строки 87–87

```
87 Возвращает jointRestOrientation
```

<a id="sym-487533"></a>

## BodyGeometry::GetJointRestOrientation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 88 · function

```
std::vector<Eigen::Matrix<T,3,3>> & BodyGeometry::GetJointRestOrientation()
```

Границы Ctags · строки 88–88

```
88 Возвращает jointRestOrientation
```

<a id="sym-487534"></a>

## BodyGeometry::GetVertexInfluenceWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 90 · function

```
const SparseMatrix<T> & BodyGeometry::GetVertexInfluenceWeights(const int lod) const
```

Возвращает результат индексирования vertexInfluenceWeights значением lod. Проверка допустимости индекса внутри оператора [] зависит от типа vertexInfluenceWeights.

Границы Ctags · строки 90–90

```
90 Возвращает vertexInfluenceWeights[lod]
```

<a id="sym-487535"></a>

## BodyGeometry::GetVertexInfluenceWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 91 · function

```
SparseMatrix<T> & BodyGeometry::GetVertexInfluenceWeights(const int lod)
```

Возвращает результат индексирования vertexInfluenceWeights значением lod. Проверка допустимости индекса внутри оператора [] зависит от типа vertexInfluenceWeights.

Границы Ctags · строки 91–91

```
91 Возвращает vertexInfluenceWeights[lod]
```

<a id="sym-487536"></a>

## BodyGeometry::UpdateBindPoses

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 93 · prototype

```
void BodyGeometry::UpdateBindPoses()
```

[Разбор связанной реализации](symbols-0489.md#sym-488054)

<a id="sym-487537"></a>

## BodyGeometry::EvaluateJointDeltas

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 96 · prototype

```
void BodyGeometry::EvaluateJointDeltas(const DiffData<T> & diffJoints,State & state,bool evaluateSkinningMatrices=true) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488057)

Комментарий исходника

```
! Evaluates the joint deltas and stores it in @p state.
```

<a id="sym-487538"></a>

## BodyGeometry::EvaluateInverseSkinning

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 98 · prototype

```
const Eigen::Matrix3X<T> BodyGeometry::EvaluateInverseSkinning(const int lod,const State & state,const Eigen::Matrix3X<T> & vertices)
```

Комментарий исходника

```
! perform inverse skinning for a given state plus optional mesh
```

<a id="sym-487539"></a>

## BodyGeometry::EvaluateJointDeltasWithoutJacobians

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 102 · prototype

```
void BodyGeometry::EvaluateJointDeltasWithoutJacobians(const DiffData<T> & diffJoints,State & state) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488062)

Комментарий исходника

```
! Evaluates the joint deltas and stores it in @p state.
```

<a id="sym-487540"></a>

## BodyGeometry::EvaluateInverseJointDeltas

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 105 · prototype

```
BodyGeometry::EvaluateInverseJointDeltas(const DiffData<T> & diffJoints,const State & state) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488063)

Комментарий исходника

```
! Get original joint rest poses from state and pose
```

<a id="sym-487541"></a>

## BodyGeometry::EvaluateBlendshapes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 114 · prototype

```
void BodyGeometry::EvaluateBlendshapes(const int lod,const DiffData<T> & diffPsd,State & state) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488064)

Комментарий исходника

```
Evaluates the mesh vertices of for LOD @p lod and mesh index @p meshIndex.
@param diffPsd          The psd coefficients. Typically the output from RigLogic::EvaluatePsd()
@param lod              The lod for which to evalute the vertices.
@param meshIndex        Which mesh to evaluate.
@return the evaluated deformed mesh vertices. The output contains Jacobians if either the internal rig has the jacobians set, or if @diffBlendshapes contains the Jacobian.
```

<a id="sym-487542"></a>

## BodyGeometry::EvaluateIndexedBlendshapes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 115 · prototype

```
void BodyGeometry::EvaluateIndexedBlendshapes(const int lod,const DiffData<T> & diffPsd,State & state,const std::vector<int> & indices) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488067)

<a id="sym-487543"></a>

## BodyGeometry::EvaluateSkinningWithoutJacobians

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 118 · prototype

```
void BodyGeometry::EvaluateSkinningWithoutJacobians(const int lod,State & state) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488075)

Комментарий исходника

```
! evaluates the skinning for geometry @p geometryName with state as input (evaluated blendshape vertices) and output (final vertices).
```

<a id="sym-487544"></a>

## BodyGeometry::EvaluateSkinningWithJacobians

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 119 · prototype

```
void BodyGeometry::EvaluateSkinningWithJacobians(const int lod,State & state) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488073)

<a id="sym-487545"></a>

## BodyGeometry::EvaluateIndexedSkinningWithoutJacobians

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 123 · prototype

```
void BodyGeometry::EvaluateIndexedSkinningWithoutJacobians(const int lod,State & state,const std::vector<int> & indices) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488079)

Комментарий исходника

```
! evaluates the skinning only for the given vertex indices for geometry @p geometryName with state as input (evaluated blendshape vertices) and output (final vertices).
```

<a id="sym-487546"></a>

## BodyGeometry::EvaluateIndexedSkinningWithJacobians

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 124 · prototype

```
void BodyGeometry::EvaluateIndexedSkinningWithJacobians(const int lod,State & state,const std::vector<int> & indices) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488077)

<a id="sym-487547"></a>

## BodyGeometry::State::State

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 157 · function

```
BodyGeometry::State::State()
```

AST · строки 157–157

```
157 Пустое тело функции.
```

<a id="sym-487548"></a>

## BodyGeometry::State::~State

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 158 · prototype

```
BodyGeometry::State::~State()
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487549"></a>

## BodyGeometry::State::State

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 159 · prototype

```
BodyGeometry::State::State(State &&)
```

Явное объявление · строки 159–159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487550"></a>

## BodyGeometry::State::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 160 · prototype

```
State & BodyGeometry::State::operator =(State &&)
```

Явное объявление · строки 160–160

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-487551"></a>

## BodyGeometry::State::State

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 161 · prototype

```
BodyGeometry::State::State(const State &)
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487552"></a>

## BodyGeometry::State::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 162 · prototype

```
State & BodyGeometry::State::operator =(const State &)
```

Явное объявление · строки 162–162

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-487553"></a>

## BodyGeometry::State::Vertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 170 · function

```
const DiffDataMatrix<T,3,-1> & BodyGeometry::State::Vertices() const
```

Границы Ctags · строки 170–170

```
170 Возвращает vertices
```

<a id="sym-487554"></a>

## BodyGeometry::State::GetWorldMatrices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 173 · function

```
const std::vector<Eigen::Transform<T,3,Eigen::Affine>> & BodyGeometry::State::GetWorldMatrices() const
```

Границы Ctags · строки 173–173

```
173 Возвращает worldMatrices
```

<a id="sym-487555"></a>

## BodyGeometry::State::GetWorldMatricesJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 175 · function

```
const Eigen::Matrix<T,-1,-1,Eigen::RowMajor> & BodyGeometry::State::GetWorldMatricesJacobian() const
```

Границы Ctags · строки 175–175

```
175 Возвращает worldMatricesJacobian
```

<a id="sym-487556"></a>

## BodyGeometry::State::GetLocalMatrices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 178 · function

```
const std::vector<Eigen::Transform<T,3,Eigen::Affine>> & BodyGeometry::State::GetLocalMatrices() const
```

Границы Ctags · строки 178–178

```
178 Возвращает localMatrices
```

<a id="sym-487557"></a>

## BodyGeometry::State::GetSkinningMatrices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 181 · function

```
const std::vector<Eigen::Transform<T,3,Eigen::Affine>> & BodyGeometry::State::GetSkinningMatrices() const
```

Границы Ctags · строки 181–181

```
181 Возвращает skinningMatrices
```

<a id="sym-487558"></a>

## BodyGeometry::State::GetBlendshapeCoefficients

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 184 · function

```
const Vector<T> & BodyGeometry::State::GetBlendshapeCoefficients() const
```

Возвращает результат diffMeshBlendshapes.Value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 184–184

```
184 Возвращает diffMeshBlendshapes.Value()
```

<a id="sym-487559"></a>

## BodyGeometry::State::GetBlendshapeVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 187 · function

```
const Eigen::Matrix3X<T> & BodyGeometry::State::GetBlendshapeVertices() const
```

Границы Ctags · строки 187–187

```
187 Возвращает blendshapeVertices
```

<a id="sym-487560"></a>

## BodyGeometry::State::GetBlendshapeJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyGeometry.h, строка 190 · function

```
const std::shared_ptr<Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> & BodyGeometry::State::GetBlendshapeJacobian() const
```

Границы Ctags · строки 190–190

```
190 Возвращает blendshapeJacobianRM
```

<a id="sym-487561"></a>

## BodyLogic::BodyLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 37 · prototype

```
BodyLogic::BodyLogic()
```

Реализация для этой записи пока не установлена.

<a id="sym-487562"></a>

## BodyLogic::BodyLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 38 · prototype

```
BodyLogic::BodyLogic(int _numLods)
```

[Разбор связанной реализации](symbols-0489.md#sym-488081)

<a id="sym-487563"></a>

## BodyLogic::~BodyLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 39 · prototype

```
BodyLogic::~BodyLogic()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487564"></a>

## BodyLogic::BodyLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 40 · prototype

```
BodyLogic::BodyLogic(BodyLogic &&)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487565"></a>

## BodyLogic::BodyLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 41 · prototype

```
BodyLogic::BodyLogic(BodyLogic &)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487566"></a>

## BodyLogic::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 42 · prototype

```
BodyLogic & BodyLogic::operator =(BodyLogic &&)
```

Явное объявление · строки 42–42

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-487567"></a>

## BodyLogic::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 43 · prototype

```
BodyLogic & BodyLogic::operator =(const BodyLogic &)
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-487568"></a>

## BodyLogic::Clone

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 45 · prototype

```
std::shared_ptr<BodyLogic> BodyLogic::Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-487569"></a>

## BodyLogic::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 48 · prototype

```
bool BodyLogic::Init(const dna::Reader * reader)
```

[Разбор связанной реализации](symbols-0489.md#sym-488083)

Комментарий исходника

```
! Initializes BodyLogic with the data from the dna::BinaryStreamReader
```

<a id="sym-487570"></a>

## BodyLogic::InitRBFJointMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 50 · prototype

```
bool BodyLogic::InitRBFJointMatrix(const dna::Reader * reader)
```

[Разбор связанной реализации](symbols-0489.md#sym-488084)

<a id="sym-487571"></a>

## BodyLogic::NumGUIControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 53 · function

```
int BodyLogic::NumGUIControls() const
```

AST · строки 53–53

```
53 Возвращает int(guiControlNames.size())
```

<a id="sym-487572"></a>

## BodyLogic::NumRawControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 56 · function

```
int BodyLogic::NumRawControls() const
```

AST · строки 56–56

```
56 Возвращает int(rawControlNames.size())
```

<a id="sym-487573"></a>

## BodyLogic::NumLODs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 59 · function

```
int BodyLogic::NumLODs() const
```

AST · строки 59–59

```
59 Возвращает numLODs
```

<a id="sym-487574"></a>

## BodyLogic::SetNumLODs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 60 · prototype

```
void BodyLogic::SetNumLODs(const int l)
```

[Разбор связанной реализации](symbols-0489.md#sym-488085)

<a id="sym-487575"></a>

## BodyLogic::EvaluateRawControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 66 · prototype

```
DiffData<T> BodyLogic::EvaluateRawControls(const DiffData<T> & guiControls) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488088)

Комментарий исходника

```
Evaluate the raw controls given the input gui controls. Throws an expection is the size is incorrect.
There is no clamping involved, any gui controls exceeding their range will extrapolate the values.
```

<a id="sym-487576"></a>

## BodyLogic::EvaluateJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 72 · prototype

```
DiffData<T> BodyLogic::EvaluateJoints(const int lod,const DiffData<T> & rawControls) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488089)

Комментарий исходника

```
Evaluate the joint values from the raw values. Throws an expection is the size is incorrect.
You would typically call it with the output from EvaluateRawControls().
```

<a id="sym-487577"></a>

## BodyLogic::EvaluateRbfJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 73 · prototype

```
DiffData<T> BodyLogic::EvaluateRbfJoints(const int lod,const DiffData<T> & rbfControls) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488090)

<a id="sym-487578"></a>

## BodyLogic::GuiControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 78 · function

```
const std::vector<std::string> & BodyLogic::GuiControlNames() const
```

Границы Ctags · строки 78–78

```
78 Возвращает guiControlNames
```

<a id="sym-487579"></a>

## BodyLogic::GuiControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 79 · function

```
std::vector<std::string> & BodyLogic::GuiControlNames()
```

Границы Ctags · строки 79–79

```
79 Возвращает guiControlNames
```

<a id="sym-487580"></a>

## BodyLogic::RawControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 84 · function

```
const std::vector<std::string> & BodyLogic::RawControlNames() const
```

Границы Ctags · строки 84–84

```
84 Возвращает rawControlNames
```

<a id="sym-487581"></a>

## BodyLogic::RawControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 85 · function

```
std::vector<std::string> & BodyLogic::RawControlNames()
```

Границы Ctags · строки 85–85

```
85 Возвращает rawControlNames
```

<a id="sym-487582"></a>

## BodyLogic::GuiToRawMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 90 · function

```
const std::vector<GuiToRawInfo> & BodyLogic::GuiToRawMapping() const
```

Границы Ctags · строки 90–90

```
90 Возвращает guiToRawMapping
```

<a id="sym-487583"></a>

## BodyLogic::GuiToRawMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 91 · function

```
std::vector<GuiToRawInfo> & BodyLogic::GuiToRawMapping()
```

Границы Ctags · строки 91–91

```
91 Возвращает guiToRawMapping
```

<a id="sym-487584"></a>

## BodyLogic::GuiControlRanges

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 96 · function

```
const Eigen::Matrix<T,2,-1> & BodyLogic::GuiControlRanges() const
```

Границы Ctags · строки 96–96

```
96 Возвращает guiControlRanges
```

<a id="sym-487585"></a>

## BodyLogic::GuiControlRanges

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 97 · function

```
Eigen::Matrix<T,2,-1> & BodyLogic::GuiControlRanges()
```

Границы Ctags · строки 97–97

```
97 Возвращает guiControlRanges
```

<a id="sym-487586"></a>

## BodyLogic::GetJointMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 102 · function

```
const SparseMatrix<T> & BodyLogic::GetJointMatrix(const int lod) const
```

Возвращает результат индексирования jointMatrix значением lod. Проверка допустимости индекса внутри оператора [] зависит от типа jointMatrix.

Границы Ctags · строки 102–102

```
102 Возвращает jointMatrix[lod]
```

<a id="sym-487587"></a>

## BodyLogic::GetJointMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 103 · function

```
SparseMatrix<T> & BodyLogic::GetJointMatrix(const int lod)
```

Возвращает результат индексирования jointMatrix значением lod. Проверка допустимости индекса внутри оператора [] зависит от типа jointMatrix.

Границы Ctags · строки 103–103

```
103 Возвращает jointMatrix[lod]
```

<a id="sym-487588"></a>

## BodyLogic::GetRbfJointMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 105 · function

```
const SparseMatrix<T> & BodyLogic::GetRbfJointMatrix(const int lod) const
```

Возвращает результат индексирования rbfJointMatrix значением lod. Проверка допустимости индекса внутри оператора [] зависит от типа rbfJointMatrix.

Границы Ctags · строки 105–105

```
105 Возвращает rbfJointMatrix[lod]
```

<a id="sym-487589"></a>

## BodyLogic::GetRbfJointMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 106 · function

```
SparseMatrix<T> & BodyLogic::GetRbfJointMatrix(const int lod)
```

Возвращает результат индексирования rbfJointMatrix значением lod. Проверка допустимости индекса внутри оператора [] зависит от типа rbfJointMatrix.

Границы Ctags · строки 106–106

```
106 Возвращает rbfJointMatrix[lod]
```

<a id="sym-487590"></a>

## BodyLogic::SortGuiControlMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/BodyLogic.h, строка 109 · prototype

```
void BodyLogic::SortGuiControlMapping()
```

[Разбор связанной реализации](symbols-0489.md#sym-488086)

<a id="sym-487591"></a>

## CombinedBodyJointLodMapping::CombinedBodyJointLodMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/CombinedBodyJointLodMapping.h, строка 24 · function

```
CombinedBodyJointLodMapping::CombinedBodyJointLodMapping()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-487592"></a>

## CombinedBodyJointLodMapping::CalculateMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/CombinedBodyJointLodMapping.h, строка 27 · prototype

```
void CombinedBodyJointLodMapping::CalculateMapping(const RigGeometry<T> & rigGeometry)
```

[Разбор связанной реализации](symbols-0489.md#sym-488100)

Комментарий исходника

```
| Calculate the joint mapping from RigGeometry as above
```

<a id="sym-487593"></a>

## CombinedBodyJointLodMapping::GetJointMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/CombinedBodyJointLodMapping.h, строка 31 · prototype

```
const std::vector<std::map<std::string,std::map<std::string,T>>> & CombinedBodyJointLodMapping::GetJointMapping() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488099)

Комментарий исходника

```
! Get the joint mapping for all Lods. For each lod, this returns a mapping for each lod which defines how to take each joint influence for that joint from lod 0 and spread it onto joint(s) in the
! current lod as a weighted sum of values from lod0
```

<a id="sym-487594"></a>

## CombinedBodyJointLodMapping::ToJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/CombinedBodyJointLodMapping.h, строка 34 · prototype

```
JsonElement CombinedBodyJointLodMapping::ToJson() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488092)

Комментарий исходника

```
! save the mapping to json
```

<a id="sym-487595"></a>

## CombinedBodyJointLodMapping::ReadJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/CombinedBodyJointLodMapping.h, строка 37 · prototype

```
bool CombinedBodyJointLodMapping::ReadJson(const JsonElement & jointPropagationMapJson)
```

Комментарий исходника

```
! read the mapping from json
```

<a id="sym-487596"></a>

## CombinedBodyJointLodMapping::UseDistanceWeightingForSiblingPropagation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/CombinedBodyJointLodMapping.h, строка 40 · prototype

```
bool CombinedBodyJointLodMapping::UseDistanceWeightingForSiblingPropagation() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488093)

Комментарий исходника

```
! get whether or not we use distance weighting for sibling propagation
```

<a id="sym-487597"></a>

## CombinedBodyJointLodMapping::SetUseDistanceWeightingForSiblingPropagation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/CombinedBodyJointLodMapping.h, строка 43 · prototype

```
void CombinedBodyJointLodMapping::SetUseDistanceWeightingForSiblingPropagation(bool bUseDistanceWeighting)
```

[Разбор связанной реализации](symbols-0489.md#sym-488094)

Комментарий исходника

```
! set whether we use distance weighting for sibling propagation
```

<a id="sym-487598"></a>

## CombinedBodyJointLodMapping::ParentWeightForSiblingPropagation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/CombinedBodyJointLodMapping.h, строка 46 · prototype

```
T CombinedBodyJointLodMapping::ParentWeightForSiblingPropagation() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488095)

Комментарий исходника

```
! get the parent weighting for sibling propagation
```

<a id="sym-487599"></a>

## CombinedBodyJointLodMapping::SetParentWeightForSiblingPropagation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/CombinedBodyJointLodMapping.h, строка 49 · prototype

```
void CombinedBodyJointLodMapping::SetParentWeightForSiblingPropagation(const T & parentWeighting)
```

[Разбор связанной реализации](symbols-0489.md#sym-488096)

Комментарий исходника

```
! set the parent weighting for sibling propagation
```

<a id="sym-487600"></a>

## CombinedBodyJointLodMapping::JointsToIncludeSiblingsInPropagation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/CombinedBodyJointLodMapping.h, строка 52 · prototype

```
const std::vector<std::string> & CombinedBodyJointLodMapping::JointsToIncludeSiblingsInPropagation() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488097)

Комментарий исходника

```
! get the list of (parent) joints to include in sibling propagation ie all child joints below this joint will use sibling propagation
```

<a id="sym-487601"></a>

## CombinedBodyJointLodMapping::SetJointsToIncludeSiblingsInPropagation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/CombinedBodyJointLodMapping.h, строка 55 · prototype

```
void CombinedBodyJointLodMapping::SetJointsToIncludeSiblingsInPropagation(const std::vector<std::string> & jointsToIncludeInSiblingPropagation)
```

[Разбор связанной реализации](symbols-0489.md#sym-488098)

Комментарий исходника

```
! set the list of (parent) joints to include in sibling propagation ie all child joints below this joint will use sibling propagation
```

<a id="sym-487602"></a>

## DriverJointControls::Mapping::Generate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/DriverJointControls.h, строка 38 · prototype

```
std::map<int,Mapping> DriverJointControls::Mapping::Generate(const dna::Reader * reader)
```

Реализация для этой записи пока не установлена.

<a id="sym-487603"></a>

## DriverJointControls::Mapping::GetEulerControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/DriverJointControls.h, строка 39 · prototype

```
std::vector<std::string> DriverJointControls::Mapping::GetEulerControlNames(const std::map<int,Mapping> & mappings)
```

Реализация для этой записи пока не установлена.

<a id="sym-487604"></a>

## DriverJointControls::Mapping::GetRawControlIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/DriverJointControls.h, строка 40 · prototype

```
std::vector<std::uint16_t> DriverJointControls::Mapping::GetRawControlIndices(const std::map<int,Mapping> & mappings)
```

Реализация для этой записи пока не установлена.

<a id="sym-487605"></a>

## DriverJointControls::DriverJointControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/DriverJointControls.h, строка 43 · prototype

```
DriverJointControls::DriverJointControls()
```

[Разбор связанной реализации](symbols-0489.md#sym-488106)

<a id="sym-487606"></a>

## DriverJointControls::~DriverJointControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/DriverJointControls.h, строка 44 · prototype

```
DriverJointControls::~DriverJointControls()
```

[Разбор связанной реализации](symbols-0489.md#sym-488101)

<a id="sym-487607"></a>

## DriverJointControls::DriverJointControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/DriverJointControls.h, строка 45 · prototype

```
DriverJointControls::DriverJointControls(DriverJointControls && other)
```

[Разбор связанной реализации](symbols-0489.md#sym-488102)

<a id="sym-487608"></a>

## DriverJointControls::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/DriverJointControls.h, строка 46 · prototype

```
DriverJointControls & DriverJointControls::operator =(DriverJointControls && other)
```

[Разбор связанной реализации](symbols-0489.md#sym-488103)

<a id="sym-487609"></a>

## DriverJointControls::DriverJointControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/DriverJointControls.h, строка 47 · prototype

```
DriverJointControls::DriverJointControls(const DriverJointControls & other)
```

[Разбор связанной реализации](symbols-0489.md#sym-488104)

<a id="sym-487610"></a>

## DriverJointControls::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/DriverJointControls.h, строка 48 · prototype

```
DriverJointControls & DriverJointControls::operator =(const DriverJointControls & other)
```

[Разбор связанной реализации](symbols-0489.md#sym-488105)

<a id="sym-487611"></a>

## DriverJointControls::EvaluateRawControlsFromEuler

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/DriverJointControls.h, строка 51 · prototype

```
DiffData<T> DriverJointControls::EvaluateRawControlsFromEuler(const DiffData<T> & eulerControls) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488110)

<a id="sym-487612"></a>

## DriverJointControls::EvaluateRawControlsFromJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/DriverJointControls.h, строка 54 · prototype

```
DiffData<T> DriverJointControls::EvaluateRawControlsFromJoints(const DiffData<T> & jointDiff) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488113)

<a id="sym-487613"></a>

## DriverJointControls::EulerControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/DriverJointControls.h, строка 57 · prototype

```
const std::vector<std::string> & DriverJointControls::EulerControlNames() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488107)

<a id="sym-487614"></a>

## DriverJointControls::RawControlIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/DriverJointControls.h, строка 58 · prototype

```
const std::vector<std::uint16_t> & DriverJointControls::RawControlIndices() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488119)

<a id="sym-487615"></a>

## DriverJointControls::Mappings

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/DriverJointControls.h, строка 60 · prototype

```
const std::map<int,Mapping> & DriverJointControls::Mappings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-487616"></a>

## DriverJointControls::JointIndexFromEulerControl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/DriverJointControls.h, строка 62 · prototype

```
int DriverJointControls::JointIndexFromEulerControl(std::uint16_t control) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488117)

<a id="sym-487617"></a>

## DriverJointControls::JointIndexFromRawControl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/DriverJointControls.h, строка 63 · prototype

```
int DriverJointControls::JointIndexFromRawControl(std::uint16_t control) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488118)

<a id="sym-487618"></a>

## DriverJointControls::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/DriverJointControls.h, строка 65 · prototype

```
void DriverJointControls::Init(const dna::Reader * reader)
```

[Разбор связанной реализации](symbols-0489.md#sym-488109)

<a id="sym-487619"></a>

## DriverJointControls::RemoveJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/DriverJointControls.h, строка 66 · prototype

```
void DriverJointControls::RemoveJoints(const std::vector<int> & newToOldJointMapping)
```

[Разбор связанной реализации](symbols-0489.md#sym-488116)

<a id="sym-487620"></a>

## EyelashConnectedVertices::InitializeEyelashMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/EyelashConnectedVertices.h, строка 27 · prototype

```
bool EyelashConnectedVertices::InitializeEyelashMapping(const Mesh<T> & headMesh,const Mesh<T> & eyelashesMesh,const std::vector<std::pair<int,T>> & eyelashRoots,std::vector<std::shared_ptr<EyelashConnectedVertices<T>>> & eyelashConnectedVertices)
```

Комментарий исходника

```
! initialize the eyelash mapping between the eyelashes mesh and head mesh, returning the mapping as a vector of eyelash connected vertices. Returns true if initialized successfully, false otherwise (eg if eyelashRoots indices are out of range)
```

<a id="sym-487621"></a>

## EyelashConnectedVertices::ApplyEyelashMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/EyelashConnectedVertices.h, строка 31 · prototype

```
void EyelashConnectedVertices::ApplyEyelashMapping(const Mesh<T> & srcHeadMesh,const Eigen::Matrix<T,3,-1> & targetHeadMeshVertices,const Mesh<T> & srcEyelashesMesh,const std::vector<std::shared_ptr<EyelashConnectedVertices<T>>> & eyelashConnectedVertices,Eigen::Matrix<T,3,-1> & updatedEyelashVertices)
```

[Разбор связанной реализации](symbols-0489.md#sym-488126)

Комментарий исходника

```
! apply the eyelash mapping using the supplied head and eyelash meshes and eyelash connected vertices, returning the results in updatedEyelashVertices. Will fail with a CARBON_CRITICAL if the head meshes do not contain a consistent number of verticesm or the
! eyelash mesh and eyelashConnectedVertices are inconsistent with each other or with the head mesh
```

<a id="sym-487622"></a>

## EyelashConnectedVertices::Reduce

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/EyelashConnectedVertices.h, строка 35 · prototype

```
void EyelashConnectedVertices::Reduce(std::vector<std::shared_ptr<EyelashConnectedVertices<T>>> & eyelashConnectedVertices)
```

[Разбор связанной реализации](symbols-0489.md#sym-488127)

Комментарий исходника

```
! reduce the number of eyelashes to segments
```

<a id="sym-487623"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/EyelashConnectedVertices.h, строка 40 · prototype

```
bool ToBinaryFile(FILE * pFile,const EyelashConnectedVertices<T> & eyelashConnectedVertices)
```

[Разбор связанной реализации](symbols-0489.md#sym-488128)

<a id="sym-487624"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/EyelashConnectedVertices.h, строка 43 · prototype

```
bool FromBinaryFile(FILE * pFile,EyelashConnectedVertices<T> & eyelashConnectedVertices)
```

[Разбор связанной реализации](symbols-0489.md#sym-488129)

<a id="sym-487625"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/EyelashConnectedVertices.h, строка 46 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,EyelashConnectedVertices<T> & eyelashConnectedVertices)
```

[Разбор связанной реализации](symbols-0489.md#sym-488130)

<a id="sym-487626"></a>

## Joint::Joint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Joint.h, строка 47 · function

```
Joint::Joint(const std::string & name="")
```

AST · строки 47–47

```
47 Инициализирует — : m_name(name), m_parent(nullptr)
47 Пустое тело функции.
```

<a id="sym-487627"></a>

## Joint::Name

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Joint.h, строка 49 · function

```
const std::string & Joint::Name() const
```

Границы Ctags · строки 49–49

```
49 Возвращает m_name
```

<a id="sym-487628"></a>

## Joint::HasParent

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Joint.h, строка 51 · function

```
bool Joint::HasParent() const
```

Возвращает результат bool с аргументами m_parent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает bool(m_parent)
```

<a id="sym-487629"></a>

## Joint::IsRoot

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Joint.h, строка 53 · function

```
bool Joint::IsRoot() const
```

AST · строки 53–53

```
53 Возвращает !HasParent()
```

<a id="sym-487630"></a>

## Joint::Parent

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Joint.h, строка 55 · function

```
const Joint * Joint::Parent() const
```

AST · строки 55–55

```
55 Возвращает m_parent
```

<a id="sym-487631"></a>

## Joint::SetParent

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Joint.h, строка 57 · function

```
bool Joint::SetParent(Joint * parent)
```

AST · строки 57–78

```
59 Если (parent == this)
59   Возвращает false
60 Если (HasChild(parent, /*recursive=*/true))
62   Возвращает false
65 Если (m_parent != parent)
67   Если (m_parent)
69     Вызывает m_parent->RemoveChild(this, /*updateChild=*/false)
71   Записывает в m_parent значение parent
72   Если (m_parent)
74     Вызывает m_parent->AddChild(this)
77 Возвращает true
```

<a id="sym-487632"></a>

## Joint::AddChild

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Joint.h, строка 80 · function

```
void Joint::AddChild(Joint * child)
```

AST · строки 80–87

```
82 Если (std::find(m_children.begin(), m_children.end(), child) == m_children.end())
84   Вызывает m_children.push_back(child)
85   Вызывает child->SetParent(this)
```

<a id="sym-487633"></a>

## Joint::RemoveChild

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Joint.h, строка 89 · function

```
void Joint::RemoveChild(Joint * child)
```

Передаёт управление RemoveChild с аргументами child, /*updateChild=*/true. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает RemoveChild(child, /*updateChild=*/true)
```

<a id="sym-487634"></a>

## Joint::NumChildren

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Joint.h, строка 94 · function

```
int Joint::NumChildren() const
```

AST · строки 94–94

```
94 Возвращает int(m_children.size())
```

<a id="sym-487635"></a>

## Joint::HasChild

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Joint.h, строка 97 · function

```
bool Joint::HasChild(Joint * j,bool recursive) const
```

AST · строки 97–115

```
99 Объявляет — auto it = std::find(m_children.begin(), m_children.end(), j);
100 Если (it != m_children.end())
102   Возвращает true
104 Если (recursive)
106   Перебор — for (const Joint* child : m_children)
108     Если (child->HasChild(j, recursive))
110       Возвращает true
114 Возвращает false
```

<a id="sym-487636"></a>

## Joint::LocalMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Joint.h, строка 117 · function

```
const AffineType & Joint::LocalMatrix()
```

Границы Ctags · строки 117–117

```
117 Возвращает m_localMatrix
```

<a id="sym-487637"></a>

## Joint::SetLocalMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Joint.h, строка 119 · function

```
void Joint::SetLocalMatrix(const AffineType & localMatrix)
```

AST · строки 119–123

```
121 Записывает в m_localMatrix значение localMatrix
122 Вызывает InvalidateWorldMatrix()
```

<a id="sym-487638"></a>

## Joint::SetLocalMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Joint.h, строка 125 · function

```
void Joint::SetLocalMatrix(AffineType && localMatrix)
```

AST · строки 125–129

```
127 Записывает в m_localMatrix значение std::move(localMatrix)
128 Вызывает InvalidateWorldMatrix()
```

<a id="sym-487639"></a>

## Joint::BindMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Joint.h, строка 131 · function

```
const Affine<T,3,3> & Joint::BindMatrix() const
```

Границы Ctags · строки 131–134

```
133 Возвращает m_bindMatrix
```

<a id="sym-487640"></a>

## Joint::SetBindMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Joint.h, строка 136 · function

```
void Joint::SetBindMatrix(const Affine<T,3,3> & bindMatrix)
```

AST · строки 136–141

```
138 Записывает в m_bindMatrix значение bindMatrix
139 Записывает в m_bindMatrixInverse значение bindMatrix.Inverse()
140 Вызывает InvalidateWorldMatrix()
```

<a id="sym-487641"></a>

## Joint::WorldMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Joint.h, строка 143 · function

```
const AffineType & Joint::WorldMatrix()
```

Границы Ctags · строки 143–157

```
145 Если (m_parent)
147   Если (!m_worldMatrix.has_value())
149     Записывает в m_worldMatrix значение m_parent->WorldMatrix() * m_localMatrix
151   Возвращает m_worldMatrix.value()
153 Иначе
155   Возвращает m_localMatrix
```

<a id="sym-487642"></a>

## Joint::SkinningMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Joint.h, строка 159 · function

```
const AffineType & Joint::SkinningMatrix()
```

Границы Ctags · строки 159–167

```
161 Если (!m_skinningMatrix.has_value())
163   Объявляет — const AffineType& worldMatrix = WorldMatrix();
164   Записывает в m_skinningMatrix значение worldMatrix * m_bindMatrixInverse
166 Возвращает m_skinningMatrix.value()
```

<a id="sym-487643"></a>

## Joint::RemoveChild

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Joint.h, строка 170 · function

```
void Joint::RemoveChild(Joint * child,bool updateChild)
```

AST · строки 170–181

```
172 Объявляет — auto it = std::find(m_children.begin(), m_children.end(), child);
173 Если (it != m_children.end())
175   Вызывает m_children.erase(it)
176   Если (updateChild)
178     Вызывает child->SetParent(nullptr)
```

<a id="sym-487644"></a>

## Joint::InvalidateWorldMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Joint.h, строка 184 · function

```
void Joint::InvalidateWorldMatrix()
```

AST · строки 184–197

```
186 Если (IsRoot() || m_worldMatrix.has_value())
190   Вызывает m_worldMatrix.reset()
191   Вызывает m_skinningMatrix.reset()
192   Перебор — for (Joint<AffineType>* child : m_children)
194     Вызывает child->InvalidateWorldMatrix()
```

<a id="sym-487645"></a>

## JointRig::JointRig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig.h, строка 35 · function

```
JointRig::JointRig()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-487646"></a>

## JointRig::~JointRig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig.h, строка 36 · prototype

```
JointRig::~JointRig()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487647"></a>

## JointRig::JointRig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig.h, строка 38 · prototype

```
JointRig::JointRig(JointRig &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-487648"></a>

## JointRig::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig.h, строка 39 · prototype

```
JointRig & JointRig::operator =(const JointRig &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-487649"></a>

## JointRig::Clear

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig.h, строка 41 · function

```
void JointRig::Clear()
```

AST · строки 41–46

```
43 Вызывает m_joints.clear()
44 Вызывает m_jointsVector.clear()
45 Вызывает m_vertexInfluenceWeights.clear()
```

<a id="sym-487650"></a>

## JointRig::AddJoint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig.h, строка 49 · function

```
void JointRig::AddJoint(const JointPtr & joint)
```

AST · строки 49–61

```
51 Если (!joint || joint->Name().empty())
53   Вызывает CARBON_CRITICAL("invalid joint")
55 Если (m_joints.find(joint->Name()) != m_joints.end())
57   Вызывает CARBON_CRITICAL("joint with name {} is already part of the rig", joint->Name())
59 Записывает в m_joints[joint->Name()] значение joint
60 Вызывает m_jointsVector.push_back(joint)
```

<a id="sym-487651"></a>

## JointRig::GetJoint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig.h, строка 63 · function

```
JointPtr JointRig::GetJoint(const std::string & name) const
```

AST · строки 63–74

```
65 Объявляет — auto it = m_joints.find(name);
66 Если (it != m_joints.end())
68   Возвращает it->second
70 Иначе
72   Возвращает JointPtr()
```

<a id="sym-487652"></a>

## JointRig::GetJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig.h, строка 76 · function

```
const std::map<std::string,JointPtr> & JointRig::GetJoints() const
```

Границы Ctags · строки 76–76

```
76 Возвращает m_joints
```

<a id="sym-487653"></a>

## JointRig::GetJointNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig.h, строка 78 · function

```
std::vector<std::string> JointRig::GetJointNames() const
```

AST · строки 78–86

```
80 Объявляет — std::vector<std::string> names;
81 Перебор — for (auto&& [name, _] : m_joints)
83   Вызывает names.push_back(name)
85 Возвращает names
```

<a id="sym-487654"></a>

## JointRig::AddInfluenceWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig.h, строка 92 · function

```
void JointRig::AddInfluenceWeights(const std::string & geometryName,const std::map<std::string,InfluenceWeights<T>> & jointInfluenceWeights,int numVertices=-1)
```

AST · строки 92–165

```
94 Если (m_vertexInfluenceWeights.find(geometryName) != m_vertexInfluenceWeights.end())
96   Вызывает CARBON_CRITICAL("influence weights for geometry \"{}\" have already been defined", geometryName)
98 Объявляет — const int numJoints = int(m_jointsVector.size());
99 Объявляет — int maxInfluenceVertex = std::max<int>(numVertices - 1, 0);
100 Перебор — for (auto&& [_, influenceWeights] : jointInfluenceWeights)
102   Записывает в maxInfluenceVertex значение std::max<int>(maxInfluenceVertex, influenceWeights.indices.maxCoeff())
106 Объявляет — std::vector<T> totalVertexInfluence(maxInfluenceVertex + 1, 0);
107 Перебор — for (const auto& [_, influenceWeights] : jointInfluenceWeights)
109   Цикл — for (int k = 0; k < influenceWeights.indices.size(); ++k)
111     Обновляет totalVertexInfluence[influenceWeights.indices[k]] операцией += с influenceWeights.weights[k]
114 Объявляет — int numVerticesNotFullyInfluenced = 0;
115 Объявляет — std::vector<int> verticesToConnectToRoot;
116 Цикл — for (int vID = 0; vID < int(totalVertexInfluence.size()); ++vID)
118   Если (totalVertexInfluence[vID] == T(0))
120     Вызывает LOG_WARNING("Vertex {} is not influenced by any rig joint. Connecting vertex to the root.", vID)
121     Вызывает verticesToConnectToRoot.push_back(vID)
123   Иначе
123     Если (fabs(totalVertexInfluence[vID] - T(1)) > T(1e-3))
125       Вызывает LOG_WARNING("Vertex {} is not fully influenced, total weight is {}.", vID, totalVertexInfluence[vID])
126       Операция — numVerticesNotFullyInfluenced++
129 Если (numVerticesNotFullyInfluenced > 0)
131   Вызывает LOG_WARNING("Geometry \"{}\" has {} out of {} vertices where the total weights of all joints do not add up to 1.0", geometryName, numVerticesNotFullyInfluenced, numVertices)
136 Если (verticesToConnectToRoot.size() > 0)
138   Вызывает LOG_WARNING("Geometry \"{}\" has {} vertices that are not influenced by any rig joint and are therefore connected to the root.", verticesToConnectToRoot.size())
142 Объявляет — SparseMatrix<T> mat(numJoints, maxInfluenceVertex + 1);
143 Цикл — for (int i = 0; i < int(m_jointsVector.size()); i++)
145   Вызывает mat.startVec(i)
146   Объявляет — auto it = jointInfluenceWeights.find(m_jointsVector[i]->Name());
147   Если (it != jointInfluenceWeights.end())
149     Цикл — for (int k = 0; k < int(it->second.indices.size()); k++)
151       Записывает в mat.insertBackByOuterInner(i, it->second.indices[k]) значение it->second.weights[k]
154   Если (m_jointsVector[i]->IsRoot())
156     Перебор — for (int vID : verticesToConnectToRoot)
158       Записывает в mat.insertBackByOuterInner(i, vID) значение T(1)
162 Вызывает mat.finalize()
164 Записывает в m_vertexInfluenceWeights[geometryName] значение mat.transpose()
```

<a id="sym-487655"></a>

## JointRig::GetInfluenceWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig.h, строка 167 · function

```
InfluenceWeights<T> JointRig::GetInfluenceWeights(const std::string & jointName,const std::string & geometryName) const
```

AST · строки 167–212

```
169 Если (m_vertexInfluenceWeights.find(geometryName) == m_vertexInfluenceWeights.end())
171   Вызывает CARBON_CRITICAL("no geometry {} is influenced by the jointrig", geometryName)
174 Объявляет — int jointIndex = -1;
175 Цикл — for (int i = 0; i < int(m_jointsVector.size()); i++)
177   Если (m_jointsVector[i]->Name() == jointName)
179     Записывает в jointIndex значение i
180     Выходит из ближайшего цикла или switch — break;
183 Если (jointIndex < 0)
185   Вызывает CARBON_CRITICAL("no joint with name {}", jointName)
189 Объявляет — std::vector<std::pair<int, T>> weights;
190 Объявляет — const SparseMatrix<T>& skinningWeights = m_vertexInfluenceWeights.find(geometryName)->second;
191 Цикл — for (int vID = 0; vID < int(skinningWeights.rows()); vID++)
193   Цикл — for (typename SparseMatrix<T>::InnerIterator it(skinningWeights, vID); it; ++it)
195     Если (jointIndex == it.col())
197       Вызывает weights.push_back(std::pair<int, T>(vID, it.value()))
202 Объявляет — InfluenceWeights<T> influenceWeights;
203 Вызывает influenceWeights.indices.resize(weights.size())
204 Вызывает influenceWeights.weights.resize(weights.size())
205 Цикл — for (int k = 0; k < int(weights.size()); k++)
207   Записывает в influenceWeights.indices[k] значение weights[k].first
208   Записывает в influenceWeights.weights[k] значение weights[k].second
211 Возвращает influenceWeights
```

<a id="sym-487656"></a>

## JointRig::GetGeometryNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig.h, строка 214 · function

```
std::vector<std::string> JointRig::GetGeometryNames() const
```

AST · строки 214–222

```
216 Объявляет — std::vector<std::string> names;
217 Перебор — for (auto&& [name, _] : m_vertexInfluenceWeights)
219   Вызывает names.push_back(name)
221 Возвращает names
```

<a id="sym-487657"></a>

## JointRig::GetState

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig.h, строка 225 · function

```
std::map<std::string,Affine<T,3,3>> JointRig::GetState() const
```

AST · строки 225–233

```
227 Объявляет — std::map<std::string, Affine<T, 3, 3>> localMattrices;
228 Перебор — for (auto&& [jointName, jointPtr] : m_joints)
230   Записывает в localMattrices[jointName] значение Affine<T, 3, 3>(jointPtr->LocalMatrix().Matrix())
232 Возвращает localMattrices
```

<a id="sym-487658"></a>

## JointRig::SetState

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig.h, строка 236 · function

```
void JointRig::SetState(const std::map<std::string,Affine<T,3,3>> & state)
```

AST · строки 236–246

```
238 Перебор — for (auto&& [jointName, aff] : state)
240   Если (m_joints.find(jointName) == m_joints.end())
242     Вызывает CARBON_CRITICAL("failed to find joint {}", jointName)
244   Вызывает m_joints[jointName]->SetLocalMatrix(aff)
```

<a id="sym-487659"></a>

## JointRig::EvaluateGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig.h, строка 253 · prototype

```
Eigen::Matrix<T,3,-1> JointRig::EvaluateGeometry(const std::string & geometryName,const Eigen::Matrix<T,3,-1> & restVertices) const
```

Комментарий исходника

```
Basic geometry evaluation. This does not calculate any Jacobian.

Instantiated for float and double versions of Affine<T, 3, 3> and DiffDataAffine<T, 3, 3>
```

<a id="sym-487660"></a>

## JointRig::EvaluateGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig.h, строка 261 · prototype

```
DiffDataMatrix<T,3,-1> JointRig::EvaluateGeometry(const std::string & geometryName,const DiffDataMatrix<T,3,-1> & restVertices) const
```

Комментарий исходника

```
Geometry evaluation with Jacobian.

Instantiated for float and double versions of DiffDataAffine<T, 3, 3>
```

<a id="sym-487661"></a>

## JointRig::EvaluateRegularization

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig.h, строка 268 · prototype

```
DiffData<T> JointRig::EvaluateRegularization(const T rotationWeight,const T translationWeight,const std::map<std::string,Affine<T,3,3>> & restStates,const bool regularizeRoot=false) const
```

Комментарий исходника

```
Calculates a regularization residual of the affine transformations of the rig against the save state

Instantiated for float and double versions of DiffDataAffine<T, 3, 3>
```

<a id="sym-487662"></a>

## JointRig::CheckValidity

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig.h, строка 275 · function

```
void JointRig::CheckValidity()
```

Передаёт управление CheckSingleRoot без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 275–275

```
275 Вызывает CheckSingleRoot()
```

<a id="sym-487663"></a>

## JointRig::CheckSingleRoot

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig.h, строка 278 · function

```
void JointRig::CheckSingleRoot()
```

AST · строки 278–296

```
280 Объявляет — int numRootJoints = 0;
281 Перебор — for (auto&& [jointName, joint] : m_joints)
283   Если (!joint)
285     Вызывает CARBON_CRITICAL("Invalid nullptr for joint {}", jointName)
287   Если (joint->IsRoot())
289     Операция — numRootJoints++
292 Если (numRootJoints != 1)
294   Вызывает CARBON_CRITICAL("The rig containts {} root joints, but only a single one is supported", numRootJoints)
```

<a id="sym-487664"></a>

## JointRig2::JointRig2

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 27 · prototype

```
JointRig2::JointRig2()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487665"></a>

## JointRig2::~JointRig2

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 28 · prototype

```
JointRig2::~JointRig2()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487666"></a>

## JointRig2::JointRig2

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 29 · prototype

```
JointRig2::JointRig2(JointRig2 &&)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487667"></a>

## JointRig2::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 30 · prototype

```
JointRig2 & JointRig2::operator =(JointRig2 &&)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-487668"></a>

## JointRig2::JointRig2

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 31 · prototype

```
JointRig2::JointRig2(JointRig2 &)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487669"></a>

## JointRig2::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 32 · prototype

```
JointRig2 & JointRig2::operator =(const JointRig2 &)
```

Явное объявление · строки 32–32

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-487670"></a>

## JointRig2::Clear

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 34 · prototype

```
void JointRig2::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-487671"></a>

## JointRig2::NumJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 36 · function

```
int JointRig2::NumJoints() const
```

AST · строки 36–39

```
38 Возвращает static_cast<int>(m_jointNames.size())
```

<a id="sym-487672"></a>

## JointRig2::AddJoint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 42 · prototype

```
void JointRig2::AddJoint(const std::string & newJointName)
```

[Разбор связанной реализации](symbols-0489.md#sym-488143)

Комментарий исходника

```
! Adds a new joint to the rig
```

<a id="sym-487673"></a>

## JointRig2::GetJointNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 44 · function

```
const std::vector<std::string> & JointRig2::GetJointNames() const
```

Границы Ctags · строки 44–47

```
46 Возвращает m_jointNames
```

<a id="sym-487674"></a>

## JointRig2::GetJointIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 49 · prototype

```
int JointRig2::GetJointIndex(const std::string & jointName) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488144)

<a id="sym-487675"></a>

## JointRig2::GetParentIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 51 · function

```
int JointRig2::GetParentIndex(int jointIndex) const
```

Возвращает результат индексирования m_jointParentIndices значением jointIndex. Проверка допустимости индекса внутри оператора [] зависит от типа m_jointParentIndices.

AST · строки 51–54

```
53 Возвращает m_jointParentIndices[jointIndex]
```

<a id="sym-487676"></a>

## JointRig2::AttachJointToParent

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 57 · prototype

```
void JointRig2::AttachJointToParent(const std::string & childJointName,const std::string & parentJointName)
```

[Разбор связанной реализации](symbols-0489.md#sym-488145)

Комментарий исходника

```
! Sets a joint to be the parent of another joint
```

<a id="sym-487677"></a>

## JointRig2::IsChildOf

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 60 · prototype

```
bool JointRig2::IsChildOf(const std::string & jointName,const std::string & parentJointName) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488146)

Комментарий исходника

```
! Checks if @p jointName is child of parentJointName
```

<a id="sym-487678"></a>

## JointRig2::HierarchyLevel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 63 · prototype

```
int JointRig2::HierarchyLevel(const std::string & jointName) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488147)

Комментарий исходника

```
! @return the hierarchy level of the joint. 0 is a root joint, 1 is a joint one below the root, ...
```

<a id="sym-487679"></a>

## JointRig2::HierarchyLevel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 64 · prototype

```
int JointRig2::HierarchyLevel(int jointIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488148)

<a id="sym-487680"></a>

## JointRig2::GetJointsPerHierarchyLevel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 67 · prototype

```
std::vector<std::vector<int>> JointRig2::GetJointsPerHierarchyLevel() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488149)

Комментарий исходника

```
! @return vector of which joints indices are at what level
```

<a id="sym-487681"></a>

## JointRig2::SetSkinningWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 73 · prototype

```
void JointRig2::SetSkinningWeights(const std::string & geometryName,const std::map<std::string,InfluenceWeights<T>> & jointInfluenceWeights,int numVertices=-1,bool normalizeWeights=true,bool allowNegativeWeights=false,ErrorInfo * errorInfo=nullptr)
```

[Разбор связанной реализации](symbols-0489.md#sym-488150)

Комментарий исходника

```
Add all joint influence weights for geometry @p geometryName.
@param[in] numVertices  If numVertices < 0 then the number of vertices are infered from the vertex indices in @p jointInfluenceWeights.
```

<a id="sym-487682"></a>

## JointRig2::GetSkinningWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 84 · prototype

```
Eigen::VectorX<T> JointRig2::GetSkinningWeights(const std::string & jointName,const std::string & geometryName,bool includingChildren=false) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488151)

Комментарий исходника

```
@returns the skinning weights for joint @p jointName on geometry @p geometryName.
If @p inclduingChildren is True, then it will add the skinning weights of child joints.
```

<a id="sym-487683"></a>

## JointRig2::GetSkinningWeightsAsStruct

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 87 · prototype

```
InfluenceWeights<T> JointRig2::GetSkinningWeightsAsStruct(const std::string & jointName,const std::string & geometryName) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488152)

Комментарий исходника

```
! Temporary method which returns JointRig API skinning weights
```

<a id="sym-487684"></a>

## JointRig2::GetGeometryNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 89 · prototype

```
std::vector<std::string> JointRig2::GetGeometryNames() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488155)

<a id="sym-487685"></a>

## JointRig2::CheckValidity

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 92 · prototype

```
void JointRig2::CheckValidity()
```

[Разбор связанной реализации](symbols-0489.md#sym-488156)

Комментарий исходника

```
! Sanity checks for the rig
```

<a id="sym-487686"></a>

## JointRig2::CheckSingleRoot

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 95 · prototype

```
void JointRig2::CheckSingleRoot()
```

[Разбор связанной реализации](symbols-0489.md#sym-488157)

Комментарий исходника

```
! JointRig only supports rigs with a single root joint
```

<a id="sym-487687"></a>

## JointRig2::GetSkinningWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 98 · prototype

```
const SparseMatrix<T> & JointRig2::GetSkinningWeights(const std::string & geometryName) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488158)

Комментарий исходника

```
! @return the skin weights matrix for geometry @p geometryName
```

<a id="sym-487688"></a>

## JointRig2::SetSkinningWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 101 · prototype

```
void JointRig2::SetSkinningWeights(const std::string & geometryName,const SparseMatrix<T> & smat)
```

[Разбор связанной реализации](symbols-0489.md#sym-488159)

Комментарий исходника

```
! Explicity set the joint matrix for geometry @p geometryName
```

<a id="sym-487689"></a>

## JointRig2::RemoveSkinningWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 104 · prototype

```
void JointRig2::RemoveSkinningWeights(const std::string & geometryName)
```

[Разбор связанной реализации](symbols-0489.md#sym-488154)

Комментарий исходника

```
! Remove skin weights for a geometry @p geometryName
```

<a id="sym-487690"></a>

## JointRig2::HasSkinningWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 107 · prototype

```
bool JointRig2::HasSkinningWeights(const std::string & geometryName) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488153)

Комментарий исходника

```
! Check if skinning weights exist for geometry @p geometryName
```

<a id="sym-487691"></a>

## JointRig2::Resample

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 112 · prototype

```
void JointRig2::Resample(const std::string & geometryName,const std::vector<int> & newToOldMap)
```

[Разбор связанной реализации](symbols-0489.md#sym-488160)

Комментарий исходника

```
! Resample the vertex influence weights for geometry @p geometryName, where influence for the new vertex i will have
the old weights of vertex
! newToOldMap[i].
```

<a id="sym-487692"></a>

## JointRig2::RemoveUnusedJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 119 · prototype

```
std::vector<int> JointRig2::RemoveUnusedJoints()
```

[Разбор связанной реализации](symbols-0489.md#sym-488161)

Комментарий исходника

```
@brief Remove all unused joints.

@return Maps new joint indices to previous joint indices.
```

<a id="sym-487693"></a>

## JointRig2::GetSymmetricJointIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRig2.h, строка 123 · prototype

```
std::vector<int> JointRig2::GetSymmetricJointIndices() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488162)

Комментарий исходника

```
! @returns vector of indices pointing to the symmetric joint. Symmetric joints are determined by looking at the joint
names and searching for _R or _L in the name.
```

<a id="sym-487694"></a>

## JointRigVariable::~JointRigVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRigVariable.h, строка 25 · prototype

```
JointRigVariable::~JointRigVariable()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487695"></a>

## JointRigVariable::Clear

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRigVariable.h, строка 27 · function

```
void JointRigVariable::Clear()
```

AST · строки 27–31

```
29 Вызывает JointRig<DiffDataAffine<T, 3, 3>>::Clear()
30 Вызывает m_variables.clear()
```

<a id="sym-487696"></a>

## JointRigVariable::CreateVariables

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRigVariable.h, строка 34 · function

```
void JointRigVariable::CreateVariables()
```

AST · строки 34–43

```
36 Вызывает m_variables.clear()
37 Перебор — for (auto&& [jointName, jointPtr] : this->GetJoints())
40   Записывает в m_variables[jointName] значение std::make_shared<AffineVariable<QuaternionVariable<T>>>()
41   Вызывает m_variables[jointName]->SetAffine(Affine<T, 3, 3>(jointPtr->LocalMatrix().Matrix()))
```

<a id="sym-487697"></a>

## JointRigVariable::EvaluateVariables

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRigVariable.h, строка 48 · function

```
void JointRigVariable::EvaluateVariables(Context<T> * context)
```

AST · строки 48–56

```
50 Перебор — for (auto&& [jointName, varPtr] : m_variables)
52   Объявляет — JointPtr jointPtr = this->GetJoint(jointName);
53   Вызывает CARBON_ASSERT(jointPtr, "joint ptr need to be valid")
54   Вызывает jointPtr->SetLocalMatrix(varPtr->EvaluateAffine(context))
```

<a id="sym-487698"></a>

## JointRigVariable::SetState

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRigVariable.h, строка 59 · function

```
void JointRigVariable::SetState(const std::map<std::string,Affine<T,3,3>> & state)
```

AST · строки 59–71

```
61 Вызывает JointRig<DiffDataAffine<T, 3, 3>>::SetState(state)
64 Перебор — for (auto&& [jointName, jointPtr] : this->GetJoints())
66   Если (m_variables.find(jointName) != m_variables.end())
68     Вызывает m_variables[jointName]->SetAffine(Affine<T, 3, 3>(jointPtr->LocalMatrix().Matrix()))
```

<a id="sym-487699"></a>

## JointRigVariable::SetDegreesOfFreedom

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/JointRigVariable.h, строка 78 · function

```
void JointRigVariable::SetDegreesOfFreedom(const std::string & jointName,bool rotation,bool translation)
```

AST · строки 78–86

```
80 Объявляет — auto iter = m_variables.find(jointName);
81 Если (iter == m_variables.end())
83   Вызывает CARBON_CRITICAL("joint rig does not contain joint " + jointName)
85 Вызывает iter->second->MakeConstant(!rotation, !translation)
```

<a id="sym-487700"></a>

## LimitConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/LimitConstraintFunction.h, строка 18 · function

```
DiffData<T> LimitConstraintFunction::Evaluate(const DiffData<T> & guiControls,const BodyLogic<T> & rig,const T weight)
```

AST · строки 18–81

```
23 Если (guiControls.Size() != rig.NumGUIControls())
24   Вызывает CARBON_CRITICAL("Size mismatch between provided control and rig control count")
27 Объявляет — const T sqrtw = std::sqrt(weight);
28 Объявляет — Vector<T> residual(guiControls.Size());
29 Объявляет — const Eigen::Matrix<T, 2, -1>& limits = rig.GuiControlRanges();
31 Объявляет — JacobianConstPtr<T> Jacobian;
32 Если (guiControls.HasJacobian())
34   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
35   Вызывает triplets.reserve(guiControls.Size())
37   Цикл — for (int i = 0; i < guiControls.Size(); i++)
38     Объявляет — const T lower = guiControls.Value()[i] - limits(0, i);
39     Объявляет — const T upper = guiControls.Value()[i] - limits(1, i);
40     Если (lower < T(0))
42       Вызывает triplets.push_back(Eigen::Triplet<T>(i, i, sqrtw))
43       Записывает в residual[i] значение lower * sqrtw
45     Иначе
45       Если (upper > T(0))
47         Вызывает triplets.push_back(Eigen::Triplet<T>(i, i, sqrtw))
48         Записывает в residual[i] значение upper * sqrtw
50       Иначе
53         Записывает в residual[i] значение T(0.0)
58   Объявляет — SparseMatrix<T> J(guiControls.Size(), guiControls.Size());
59   Вызывает J.setFromTriplets(triplets.begin(), triplets.end())
61   Записывает в Jacobian значение guiControls.Jacobian().Premultiply(J)
63 Иначе
65   Цикл — for (int i = 0; i < guiControls.Size(); i++)
66     Объявляет — const T lower = guiControls.Value()[i] - limits(0, i);
67     Объявляет — const T upper = guiControls.Value()[i] - limits(1, i);
68     Если (lower < T(0))
69       Записывает в residual[i] значение lower * sqrtw
71     Иначе
71       Если (upper > T(0))
72         Записывает в residual[i] значение upper * sqrtw
74       Иначе
75         Записывает в residual[i] значение T(0.0)
80 Возвращает DiffData<T>(std::move(residual), Jacobian)
```

<a id="sym-487701"></a>

## RBFLogic::RBFLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 33 · prototype

```
RBFLogic::RBFLogic()
```

[Разбор связанной реализации](symbols-0489.md#sym-488168)

<a id="sym-487702"></a>

## RBFLogic::~RBFLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 34 · prototype

```
RBFLogic::~RBFLogic()
```

[Разбор связанной реализации](symbols-0489.md#sym-488169)

<a id="sym-487703"></a>

## RBFLogic::RBFLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 36 · prototype

```
RBFLogic::RBFLogic(RBFLogic &&)
```

[Разбор связанной реализации](symbols-0489.md#sym-488172)

<a id="sym-487704"></a>

## RBFLogic::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 37 · prototype

```
RBFLogic & RBFLogic::operator =(RBFLogic &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-487705"></a>

## RBFLogic::RBFLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 39 · prototype

```
RBFLogic::RBFLogic(const RBFLogic &)
```

Реализация для этой записи пока не установлена.

<a id="sym-487706"></a>

## RBFLogic::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 40 · prototype

```
RBFLogic & RBFLogic::operator =(const RBFLogic &)
```

Реализация для этой записи пока не установлена.

<a id="sym-487707"></a>

## RBFLogic::EvaluatePoseControlsFromRawControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 42 · prototype

```
DiffData<T> RBFLogic::EvaluatePoseControlsFromRawControls(const DiffData<T> & rawControls) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488178)

<a id="sym-487708"></a>

## RBFLogic::EvaluatePoseControlsFromJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 43 · prototype

```
DiffData<T> RBFLogic::EvaluatePoseControlsFromJoints(const DiffData<T> & joints,bool withJointScaling=false) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488176)

<a id="sym-487709"></a>

## RBFLogic::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 45 · prototype

```
bool RBFLogic::Init(const dna::Reader * reader)
```

[Разбор связанной реализации](symbols-0489.md#sym-488174)

<a id="sym-487710"></a>

## RBFLogic::Write

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 46 · prototype

```
void RBFLogic::Write(dna::Writer * writer)
```

[Разбор связанной реализации](symbols-0489.md#sym-488175)

<a id="sym-487711"></a>

## RBFLogic::GetSolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 48 · prototype

```
const SolverPtr & RBFLogic::GetSolver(int solverIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488179)

<a id="sym-487712"></a>

## RBFLogic::RBFSolvers

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 49 · prototype

```
const std::vector<SolverPtr> & RBFLogic::RBFSolvers() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488180)

<a id="sym-487713"></a>

## RBFLogic::SolverRawControlIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 50 · prototype

```
std::vector<std::uint16_t> RBFLogic::SolverRawControlIndices(int solverIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488182)

<a id="sym-487714"></a>

## RBFLogic::SolverRawTargetValues

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 51 · prototype

```
const std::vector<float> & RBFLogic::SolverRawTargetValues(int solverIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488189)

<a id="sym-487715"></a>

## RBFLogic::SolverNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 52 · prototype

```
const std::vector<std::string> & RBFLogic::SolverNames() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488181)

<a id="sym-487716"></a>

## RBFLogic::SolverPoseIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 53 · prototype

```
const std::vector<std::uint16_t> & RBFLogic::SolverPoseIndices(int solverIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488183)

<a id="sym-487717"></a>

## RBFLogic::PoseOutputControlIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 54 · prototype

```
const std::vector<std::uint16_t> & RBFLogic::PoseOutputControlIndices(int poseIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488185)

<a id="sym-487718"></a>

## RBFLogic::PoseOutputControlName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 55 · prototype

```
const std::string & RBFLogic::PoseOutputControlName(int poseOutputControlIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488186)

<a id="sym-487719"></a>

## RBFLogic::PoseControlCount

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 56 · prototype

```
std::uint16_t RBFLogic::PoseControlCount() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488193)

<a id="sym-487720"></a>

## RBFLogic::PoseControlOffset

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 57 · prototype

```
std::uint16_t RBFLogic::PoseControlOffset() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488184)

<a id="sym-487721"></a>

## RBFLogic::PoseNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 58 · prototype

```
const std::vector<std::string> & RBFLogic::PoseNames() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488187)

<a id="sym-487722"></a>

## RBFLogic::PoseControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 59 · prototype

```
const std::vector<std::string> & RBFLogic::PoseControlNames() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488188)

<a id="sym-487723"></a>

## RBFLogic::SolverAutomaticRadius

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 60 · prototype

```
bool RBFLogic::SolverAutomaticRadius(int solverIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488190)

<a id="sym-487724"></a>

## RBFLogic::GetDriverJointControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 61 · prototype

```
const DriverJointControls & RBFLogic::GetDriverJointControls() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488191)

<a id="sym-487725"></a>

## RBFLogic::SetSolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 63 · prototype

```
void RBFLogic::SetSolver(int solverIndex,const std::string & solverName,const std::vector<std::uint16_t> & poseIndices,rbfs::RBFSolverRecipe recipe)
```

[Разбор связанной реализации](symbols-0489.md#sym-488192)

<a id="sym-487726"></a>

## RBFLogic::RemoveJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RBFLogic.h, строка 65 · prototype

```
void RBFLogic::RemoveJoints(const std::vector<int> & newToOldJointMapping)
```

[Разбор связанной реализации](symbols-0489.md#sym-488194)

<a id="sym-487727"></a>

## Rig::Rig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 20 · prototype

```
Rig::Rig()
```

Реализация для этой записи пока не установлена.

<a id="sym-487728"></a>

## Rig::~Rig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 21 · prototype

```
Rig::~Rig()
```

[Разбор связанной реализации](symbols-0489.md#sym-488197)

<a id="sym-487729"></a>

## Rig::Rig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 23 · prototype

```
Rig::Rig(const std::shared_ptr<const RigLogic<T>> & rigLogic,const std::shared_ptr<const RigGeometry<T>> & rigGeometry)
```

[Разбор связанной реализации](symbols-0489.md#sym-488201)

<a id="sym-487730"></a>

## Rig::LoadRig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 33 · prototype

```
bool Rig::LoadRig(const std::string & DNAFilename,bool withJointScaling=false,std::map<std::string,typename RigGeometry<T>::ErrorInfo> * errorInfo=nullptr)
```

[Разбор связанной реализации](symbols-0489.md#sym-488199)

Комментарий исходника

```
@brief Loads the rig from @p DNAFilename.

@param DNAFilename The name of the DNA file.
@param withJointScaling If False, then any joint scaling that is part of the DNA is discarded. Currently only pupils have scaling information.
@return true   If DNA file could be read.
@return false  If any error occurred during reading.
```

<a id="sym-487731"></a>

## Rig::LoadRig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 43 · prototype

```
bool Rig::LoadRig(const dna::Reader * DNAStream,bool withJointScaling=false,std::map<std::string,typename RigGeometry<T>::ErrorInfo> * errorInfo=nullptr)
```

[Разбор связанной реализации](symbols-0489.md#sym-488200)

Комментарий исходника

```
@brief Loads the rig from @p DNAStream.

@param DNAStream The DNA stream.
@param withJointScaling If False, then any joint scaling that is part of the DNA is discarded. Currently only pupils have scaling information.
@return true   If DNA file could be read.
@return false  If any error occurred during reading.
```

<a id="sym-487732"></a>

## Rig::VerifyTopology

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 46 · prototype

```
bool Rig::VerifyTopology(const Mesh<T> & topology) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488198)

Комментарий исходника

```
! Tests whether the rig adheres to \p topology
```

<a id="sym-487733"></a>

## Rig::GetRigLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 48 · function

```
const std::shared_ptr<const RigLogic<T>> & Rig::GetRigLogic() const
```

Границы Ctags · строки 48–48

```
48 Возвращает m_rigLogic
```

<a id="sym-487734"></a>

## Rig::GetRigGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 49 · function

```
const std::shared_ptr<const RigGeometry<T>> & Rig::GetRigGeometry() const
```

Границы Ctags · строки 49–49

```
49 Возвращает m_rigGeometry
```

<a id="sym-487735"></a>

## Rig::GetGuiControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 50 · prototype

```
const std::vector<std::string> & Rig::GetGuiControlNames() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488203)

<a id="sym-487736"></a>

## Rig::GetRawControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 51 · prototype

```
const std::vector<std::string> & Rig::GetRawControlNames() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488204)

<a id="sym-487737"></a>

## Rig::GetBaseMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 53 · function

```
const Mesh<T> & Rig::GetBaseMesh() const
```

Границы Ctags · строки 53–53

```
53 Возвращает m_baseMesh
```

<a id="sym-487738"></a>

## Rig::GetBaseMeshTriangulated

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 54 · function

```
const Mesh<T> & Rig::GetBaseMeshTriangulated() const
```

Границы Ctags · строки 54–54

```
54 Возвращает m_baseMeshTriangulated
```

<a id="sym-487739"></a>

## Rig::UpdateBaseMeshTriangulation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 57 · prototype

```
void Rig::UpdateBaseMeshTriangulation(const Mesh<T> & triangulatedMesh)
```

[Разбор связанной реализации](symbols-0489.md#sym-488202)

Комментарий исходника

```
! Update the base mesh triangulation using @p triangulatedMesh
```

<a id="sym-487740"></a>

## Rig::EvaluateVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 66 · prototype

```
std::vector<Eigen::Matrix<T,3,-1>> Rig::EvaluateVertices(const Eigen::VectorX<T> & controls,int lod,const std::vector<int> & meshIndices,ControlsType controlsType=ControlsType::GuiControls) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488206)

Комментарий исходника

```
! Evaluates the vertices of multiple meshes
```

<a id="sym-487741"></a>

## Rig::EvaluateVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 72 · prototype

```
void Rig::EvaluateVertices(const Eigen::VectorX<T> & controls,int lod,const std::vector<int> & meshIndices,typename RigGeometry<T>::State & state,ControlsType controlsType=ControlsType::GuiControls) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488205)

Комментарий исходника

```
! Evaluates the vertices of multiple meshes
```

<a id="sym-487742"></a>

## Rig::MakeBlendshapeOnly

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 79 · prototype

```
void Rig::MakeBlendshapeOnly()
```

[Разбор связанной реализации](symbols-0489.md#sym-488208)

Комментарий исходника

```
! Convert joint-based shapes into blendshape-only shapes. Does not create blendshapes for the eye geometry.
```

<a id="sym-487743"></a>

## Rig::ReduceToLOD0Only

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 82 · prototype

```
void Rig::ReduceToLOD0Only()
```

[Разбор связанной реализации](symbols-0489.md#sym-488207)

Комментарий исходника

```
! Only keep the highest resolution mesh
```

<a id="sym-487744"></a>

## Rig::ReduceToMeshes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 88 · prototype

```
void Rig::ReduceToMeshes(const std::vector<int> & meshIndices)
```

[Разбор связанной реализации](symbols-0489.md#sym-488209)

Комментарий исходника

```
@brief Reduce the rig to only contain the meshes @p meshIndices
Removes unused joints in the rig.
```

<a id="sym-487745"></a>

## Rig::RemoveBlendshapes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 91 · prototype

```
void Rig::RemoveBlendshapes(const std::vector<int> & meshIndices)
```

[Разбор связанной реализации](symbols-0489.md#sym-488210)

Комментарий исходника

```
! Remove the blendshapes for meshes @p meshIndices
```

<a id="sym-487746"></a>

## Rig::ReduceToGuiControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 94 · prototype

```
void Rig::ReduceToGuiControls(const std::vector<int> & guiControls)
```

[Разбор связанной реализации](symbols-0489.md#sym-488211)

Комментарий исходника

```
! Simplify the rig to only support @p guiControls. All other gui controls will be ignored even if the are non-zero.
```

<a id="sym-487747"></a>

## Rig::Resample

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 97 · prototype

```
void Rig::Resample(const std::map<int,std::vector<int>> & vertexIndicesMap)
```

[Разбор связанной реализации](symbols-0489.md#sym-488212)

Комментарий исходника

```
! Resample the rig such that for each mesh, a new vertex i will correspond to previous vertex vertexIndices[i].
```

<a id="sym-487748"></a>

## Rig::SetMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 100 · prototype

```
void Rig::SetMesh(int meshIndex,const Eigen::Matrix<T,3,-1> & vertices)
```

[Разбор связанной реализации](symbols-0489.md#sym-488213)

Комментарий исходника

```
! Update the @p meshIndex 'th mesh vertices
```

<a id="sym-487749"></a>

## Rig::Translate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 102 · prototype

```
void Rig::Translate(const Eigen::Vector3<T> & translation)
```

[Разбор связанной реализации](symbols-0489.md#sym-488214)

<a id="sym-487750"></a>

## Rig::Mirror

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 105 · prototype

```
void Rig::Mirror(const std::map<std::string,std::vector<int>> & symmetries,const std::map<std::string,std::vector<std::pair<int,T>>> & meshRoots)
```

[Разбор связанной реализации](symbols-0489.md#sym-488215)

Комментарий исходника

```
! Mirror the rig horizontally
```

<a id="sym-487751"></a>

## Rig::UpdateRestOrientationEuler

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 108 · prototype

```
void Rig::UpdateRestOrientationEuler(const Eigen::Matrix<T,3,-1> & restOrientationEuler)
```

[Разбор связанной реализации](symbols-0489.md#sym-488216)

Комментарий исходника

```
! Update the rest orientation and also update the joint deltas due to change of the rest orientation
```

<a id="sym-487752"></a>

## Rig::UpdateRestPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 111 · prototype

```
void Rig::UpdateRestPose(const Eigen::Matrix<T,3,-1> & restPose,CoordinateSystem coordinateSystem)
```

[Разбор связанной реализации](symbols-0489.md#sym-488217)

Комментарий исходника

```
! Update the rest pose
```

<a id="sym-487753"></a>

## Rig::CreateSubdivision

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/Rig.h, строка 114 · prototype

```
void Rig::CreateSubdivision(const Mesh<T> & subdivisionTopology,const std::vector<std::tuple<int,int,T>> & stencilWeights,int meshIndex)
```

[Разбор связанной реализации](symbols-0489.md#sym-488218)

Комментарий исходника

```
! Create a subdivision version of mesh @p meshIndex
```

<a id="sym-487754"></a>

## RigGeometry::RigGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 51 · prototype

```
RigGeometry::RigGeometry(bool useMultithreading=true)
```

[Разбор связанной реализации](symbols-0489.md#sym-488235)

<a id="sym-487755"></a>

## RigGeometry::~RigGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 52 · prototype

```
RigGeometry::~RigGeometry()
```

[Разбор связанной реализации](symbols-0489.md#sym-488236)

<a id="sym-487756"></a>

## RigGeometry::RigGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 53 · prototype

```
RigGeometry::RigGeometry(RigGeometry &&)
```

[Разбор связанной реализации](symbols-0489.md#sym-488237)

<a id="sym-487757"></a>

## RigGeometry::RigGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 54 · prototype

```
RigGeometry::RigGeometry(RigGeometry &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-487758"></a>

## RigGeometry::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 55 · prototype

```
RigGeometry & RigGeometry::operator =(RigGeometry &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-487759"></a>

## RigGeometry::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 56 · prototype

```
RigGeometry & RigGeometry::operator =(const RigGeometry &)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-487760"></a>

## RigGeometry::Clone

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 58 · prototype

```
std::shared_ptr<RigGeometry> RigGeometry::Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-487761"></a>

## RigGeometry::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 61 · prototype

```
bool RigGeometry::Init(const dna::Reader * reader,bool withJointScaling=false,std::map<std::string,ErrorInfo> * errorInfo=nullptr)
```

[Разбор связанной реализации](symbols-0489.md#sym-488268)

Комментарий исходника

```
! Initializes RigGeometry with the data from the dna::Reader
```

<a id="sym-487762"></a>

## RigGeometry::EvaluateRigGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 64 · prototype

```
State RigGeometry::EvaluateRigGeometry(const DiffDataAffine<T,3,3> & diffRigid,const DiffData<T> & diffJoints,const DiffData<T> & diffPsd,const std::vector<int> & meshIndices) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488286)

Комментарий исходника

```
! Sets the joints and evaluates the mesh vertices for LOD @p lod and mesh indices @p meshIndices.
```

<a id="sym-487763"></a>

## RigGeometry::EvaluateRigGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 68 · prototype

```
State & RigGeometry::EvaluateRigGeometry(const DiffDataAffine<T,3,3> & diffRigid,const DiffData<T> & diffJoints,const DiffData<T> & diffPsd,const std::vector<int> & meshIndices,State & state) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488285)

Комментарий исходника

```
! Sets the joints and evaluates the mesh vertices for LOD @p lod and mesh indices @p meshIndices.
```

<a id="sym-487764"></a>

## RigGeometry::EvaluateWithPerMeshBlendshapes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 72 · prototype

```
State & RigGeometry::EvaluateWithPerMeshBlendshapes(const DiffDataAffine<T,3,3> & diffRigid,const DiffData<T> & diffJoints,const std::vector<DiffDataMatrix<T,3,-1>> & diffBlendshapes,const std::vector<int> & meshIndices,const std::vector<Eigen::Ref<const Eigen::Matrix<T,3,-1>>> & meshNeutrals,State & state) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488310)

Комментарий исходника

```
! Sets the joints and evaluates the mesh vertices for LOD @p lod and mesh indices @p meshIndices.
```

<a id="sym-487765"></a>

## RigGeometry::EvaluateWithPerMeshBlendshapes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 80 · prototype

```
State & RigGeometry::EvaluateWithPerMeshBlendshapes(const DiffDataAffine<T,3,3> & diffRigid,const DiffData<T> & diffJoints,const std::vector<DiffDataMatrix<T,3,-1>> & diffBlendshapes,const std::vector<int> & meshIndices,State & state) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488311)

Комментарий исходника

```
! Sets the joints and evaluates the mesh vertices for LOD @p lod and mesh indices @p meshIndices.
```

<a id="sym-487766"></a>

## RigGeometry::EvaluateWithPerMeshBlendshapes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 87 · prototype

```
State RigGeometry::EvaluateWithPerMeshBlendshapes(const DiffDataAffine<T,3,3> & diffRigid,const DiffData<T> & diffJoints,const std::vector<DiffDataMatrix<T,3,-1>> & diffBlendshapes,const std::vector<int> & meshIndices) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488312)

Комментарий исходника

```
! Sets the joints and evaluates the mesh vertices for LOD @p lod and mesh indices @p meshIndices.
```

<a id="sym-487767"></a>

## RigGeometry::GetMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 93 · prototype

```
const Mesh<T> & RigGeometry::GetMesh(int meshIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488257)

Комментарий исходника

```
! @return the @p meshIndex 'th mesh
```

<a id="sym-487768"></a>

## RigGeometry::GetMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 96 · prototype

```
const Mesh<T> & RigGeometry::GetMesh(const std::string & meshName) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488258)

Комментарий исходника

```
! @return the mesh @p meshName
```

<a id="sym-487769"></a>

## RigGeometry::GetMeshName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 99 · prototype

```
const std::string & RigGeometry::GetMeshName(int meshIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488260)

Комментарий исходника

```
! @return the name of the @p meshIndex 'th mesh
```

<a id="sym-487770"></a>

## RigGeometry::GetMeshIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 102 · prototype

```
int RigGeometry::GetMeshIndex(const std::string & meshName) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488261)

Комментарий исходника

```
! @return the index of the mesh with name @p meshName
```

<a id="sym-487771"></a>

## RigGeometry::IsValid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 105 · prototype

```
bool RigGeometry::IsValid(int meshIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488262)

Комментарий исходника

```
! @return True if there is valid data for mesh @p meshIndex
```

<a id="sym-487772"></a>

## RigGeometry::NumMeshes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 108 · prototype

```
int RigGeometry::NumMeshes() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488263)

Комментарий исходника

```
! @return the number of meshes
```

<a id="sym-487773"></a>

## RigGeometry::GetMeshIndicesForLOD

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 111 · prototype

```
const std::vector<int> & RigGeometry::GetMeshIndicesForLOD(int lod) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488264)

Комментарий исходника

```
! @return all mesh indices that are part of @p lod
```

<a id="sym-487774"></a>

## RigGeometry::GetBlendshapeMeshIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 114 · prototype

```
const std::vector<int> & RigGeometry::GetBlendshapeMeshIndices() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488265)

Комментарий исходника

```
! @return all mesh indices that contains blendshape targets
```

<a id="sym-487775"></a>

## RigGeometry::JointIndicesForLOD

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 117 · prototype

```
const std::vector<int> & RigGeometry::JointIndicesForLOD(int lod) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488255)

Комментарий исходника

```
! @return the joint indices that are used on LOD @p lod
```

<a id="sym-487776"></a>

## RigGeometry::GetJointRig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 120 · prototype

```
const JointRig2<T> & RigGeometry::GetJointRig() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488256)

Комментарий исходника

```
! @return the underlying joint rig
```

<a id="sym-487777"></a>

## RigGeometry::GetBindMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 123 · prototype

```
Eigen::Matrix<T,4,4> RigGeometry::GetBindMatrix(int jointIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488240)

Комментарий исходника

```
! @return the current bind matrix of the joint rig.
```

<a id="sym-487778"></a>

## RigGeometry::GetRestMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 126 · prototype

```
Eigen::Matrix<T,4,4> RigGeometry::GetRestMatrix(int jointIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488241)

Комментарий исходника

```
! @return the current rest matrix of the joint rig.
```

<a id="sym-487779"></a>

## RigGeometry::GetRestOrientationEuler

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 129 · prototype

```
const Eigen::Matrix<T,3,-1> & RigGeometry::GetRestOrientationEuler() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488243)

Комментарий исходника

```
! @return the current rest orientation of all joints in euler angles.
```

<a id="sym-487780"></a>

## RigGeometry::GetRestPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 132 · prototype

```
const Eigen::Matrix<T,3,-1> & RigGeometry::GetRestPose() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488244)

Комментарий исходника

```
! @return the current rest pose of all joints in euler angles.
```

<a id="sym-487781"></a>

## RigGeometry::SetRestPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 138 · prototype

```
void RigGeometry::SetRestPose(Eigen::Matrix<T,3,-1> restPose,CoordinateSystem coordSystem=CoordinateSystem::Local)
```

[Разбор связанной реализации](symbols-0489.md#sym-488246)

Комментарий исходника

```
@brief Set the rest pose. 
@param coordSystem: the coordinate system that the rest pose is provided in. This may be Local (the default) or World
```

<a id="sym-487782"></a>

## RigGeometry::SetRestOrientationEuler

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 145 · prototype

```
void RigGeometry::SetRestOrientationEuler(Eigen::Matrix<T,3,-1> restOrientationEuler,CoordinateSystem coordSystem=CoordinateSystem::Local,bool bUpdateJointPositionsToPreviousValues=false)
```

[Разбор связанной реализации](symbols-0489.md#sym-488251)

Комментарий исходника

```
@brief Set the rest orientation (does not update joint deltas, see @p UpdateRestOrientationEuler ) 
@param coordSystem: the coordinate system that the rest orientation is provided in. This may be Local (the default) or World 
@param bUpdateJointPositionsToPreviousValues: if set to false, then the rest pose is not changed; if set to true then the rest pose is updated so that joint positions are the same as before
```

<a id="sym-487783"></a>

## RigGeometry::UpdateRestOrientationEuler

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 148 · prototype

```
void RigGeometry::UpdateRestOrientationEuler(const Eigen::Matrix<T,3,-1> & restOrientationEuler,RigLogic<T> & rigLogic)
```

[Разбор связанной реализации](symbols-0489.md#sym-488252)

Комментарий исходника

```
! Update the rest orientation and also update the joint deltas due to change of the rest orientation
```

<a id="sym-487784"></a>

## RigGeometry::MakeBlendshapeOnly

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 153 · prototype

```
void RigGeometry::MakeBlendshapeOnly(const RigLogic<T> & rigLogic)
```

[Разбор связанной реализации](symbols-0489.md#sym-488290)

Комментарий исходника

```
@brief Makes a blendshape only rig. However, it keeps the eyes as joints.
```

<a id="sym-487785"></a>

## RigGeometry::RemoveUnusedJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 156 · prototype

```
void RigGeometry::RemoveUnusedJoints(RigLogic<T> & rigLogic)
```

[Разбор связанной реализации](symbols-0489.md#sym-488292)

Комментарий исходника

```
! Removes all unused joints from both RigGeometry and RigLogic.
```

<a id="sym-487786"></a>

## RigGeometry::ReduceToLOD0Only

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 159 · prototype

```
void RigGeometry::ReduceToLOD0Only()
```

[Разбор связанной реализации](symbols-0489.md#sym-488293)

Комментарий исходника

```
! Remove all LODs besides the highest.
```

<a id="sym-487787"></a>

## RigGeometry::ReduceToMeshes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 162 · prototype

```
void RigGeometry::ReduceToMeshes(const std::vector<int> & meshIndices)
```

[Разбор связанной реализации](symbols-0489.md#sym-488294)

Комментарий исходника

```
! Only keep the mesh indices in the the rig. Keeps the removed meshes as empty meshes.
```

<a id="sym-487788"></a>

## RigGeometry::RemoveBlendshapes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 165 · prototype

```
void RigGeometry::RemoveBlendshapes(const std::vector<int> & meshIndices)
```

[Разбор связанной реализации](symbols-0489.md#sym-488295)

Комментарий исходника

```
! Remove the blendshapes for meshes @p meshIndices
```

<a id="sym-487789"></a>

## RigGeometry::SetMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 168 · prototype

```
void RigGeometry::SetMesh(int meshIndex,const Eigen::Matrix<T,3,-1> & vertices)
```

[Разбор связанной реализации](symbols-0489.md#sym-488259)

Комментарий исходника

```
! Update the @p meshIndex 'th mesh vertices
```

<a id="sym-487790"></a>

## RigGeometry::ReadMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 171 · prototype

```
Mesh<T> RigGeometry::ReadMesh(const dna::Reader * reader,int meshIndex,bool triangulate=false)
```

[Разбор связанной реализации](symbols-0489.md#sym-488266)

Комментарий исходника

```
! Assembles the mesh at index @p meshIndex stored within dna::Reader
```

<a id="sym-487791"></a>

## RigGeometry::Resample

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 174 · prototype

```
void RigGeometry::Resample(int meshIndex,const std::vector<int> & newToOldMap)
```

[Разбор связанной реализации](symbols-0489.md#sym-488296)

Комментарий исходника

```
! Resample the rig geometry such that new vertex i will correspond to previous vertex newToOldMap[i].
```

<a id="sym-487792"></a>

## RigGeometry::HeadMeshName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 177 · prototype

```
std::string RigGeometry::HeadMeshName(int lod) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488297)

Комментарий исходника

```
! @return the name of the head mesh
```

<a id="sym-487793"></a>

## RigGeometry::TeethMeshName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 180 · prototype

```
std::string RigGeometry::TeethMeshName(int lod) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488298)

Комментарий исходника

```
! @return the name of the teeth mesh
```

<a id="sym-487794"></a>

## RigGeometry::EyeLeftMeshName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 183 · prototype

```
std::string RigGeometry::EyeLeftMeshName(int lod) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488299)

Комментарий исходника

```
! @return the name of the left eye mesh
```

<a id="sym-487795"></a>

## RigGeometry::EyeRightMeshName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 186 · prototype

```
std::string RigGeometry::EyeRightMeshName(int lod) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488300)

Комментарий исходника

```
! @return the name of the right eye mesh
```

<a id="sym-487796"></a>

## RigGeometry::HeadMeshIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 189 · prototype

```
int RigGeometry::HeadMeshIndex(int lod) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488301)

Комментарий исходника

```
! @return the index of the head mesh
```

<a id="sym-487797"></a>

## RigGeometry::TeethMeshIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 192 · prototype

```
int RigGeometry::TeethMeshIndex(int lod) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488302)

Комментарий исходника

```
! @return the index of the teeth mesh
```

<a id="sym-487798"></a>

## RigGeometry::EyeLeftMeshIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 195 · prototype

```
int RigGeometry::EyeLeftMeshIndex(int lod) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488303)

Комментарий исходника

```
! @return the index of the left eye mesh
```

<a id="sym-487799"></a>

## RigGeometry::EyeRightMeshIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 198 · prototype

```
int RigGeometry::EyeRightMeshIndex(int lod) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488304)

Комментарий исходника

```
! @return the index of the right eye mesh
```

<a id="sym-487800"></a>

## RigGeometry::CorrespondingMeshIndexAtLod

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 202 · prototype

```
int RigGeometry::CorrespondingMeshIndexAtLod(int meshIndex,int lod) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488305)

Комментарий исходника

```
! @return for mesh index @p meshIndex, returns the corresponding mesh index at LOD @p lod. -1 if the mesh does not
exist.
```

<a id="sym-487801"></a>

## RigGeometry::VertexInfluenceWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 206 · prototype

```
SparseMatrix<T> RigGeometry::VertexInfluenceWeights(const std::string & meshName) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488306)

Комментарий исходника

```
! Returns vertex influence weights as a sparse matrix. Matrix is row major, rows correspond to vertices, and columns to
joints
```

<a id="sym-487802"></a>

## RigGeometry::Translate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 209 · prototype

```
void RigGeometry::Translate(const Eigen::Vector3<T> & translation)
```

[Разбор связанной реализации](symbols-0489.md#sym-488308)

Комментарий исходника

```
! Update the rig by translating all elements
```

<a id="sym-487803"></a>

## RigGeometry::EyesMidpoint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 212 · prototype

```
Eigen::Vector3<T> RigGeometry::EyesMidpoint() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488309)

Комментарий исходника

```
! @return the eye midpoint position
```

<a id="sym-487804"></a>

## RigGeometry::Mirror

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 223 · prototype

```
void RigGeometry::Mirror(const std::map<std::string,std::vector<int>> & symmetries,const std::map<std::string,std::vector<std::pair<int,T>>> & meshRoots,RigLogic<T> & rigLogic)
```

[Разбор связанной реализации](symbols-0489.md#sym-488313)

Комментарий исходника

```
@brief Mirror the rig.

@param symmetries  The symmetry mapping for meshes that are symmetric. Eyes are handled explicitly.
@param meshRoots   The roots of meshes that are used to apply an as-rigid-as-possible deformation based on the head mesh.
                   Used to mirror eyelashes as they are not symmetric, hence an acceptable deformation to the new symmetric
                   head mesh is required. Roots are defined indices with a weight above 1.
@param rigLogic    The riglogic component that also needs to be mirrored.
```

<a id="sym-487805"></a>

## RigGeometry::GetSymmetricMeshName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 228 · prototype

```
std::string RigGeometry::GetSymmetricMeshName(const std::string & meshName) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488307)

Комментарий исходника

```
! @returns the symmetric mesh for @p meshName. All meshes are self symmetric besides eyeLeft and eyeRight.
```

<a id="sym-487806"></a>

## RigGeometry::CreateSubdivision

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 231 · prototype

```
void RigGeometry::CreateSubdivision(const Mesh<T> & subdivisionTopology,const std::vector<std::tuple<int,int,T>> & stencilWeights,int meshIndex)
```

[Разбор связанной реализации](symbols-0489.md#sym-488314)

Комментарий исходника

```
! Cfreate a subdivision version of mesh @p meshIndex replacing the current version of the mesh.
```

<a id="sym-487807"></a>

## RigGeometry::Transfer

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 234 · prototype

```
void RigGeometry::Transfer(int meshIndex,const RigGeometry<T> & otherRig,int otherMeshIndex)
```

[Разбор связанной реализации](symbols-0489.md#sym-488315)

Комментарий исходника

```
! Copy the mesh of @p otherRig to mesh @p meshIndex of this rig using the blendshapes of this mesh.
```

<a id="sym-487808"></a>

## RigGeometry::SaveBindPoseToDna

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 237 · prototype

```
void RigGeometry::SaveBindPoseToDna(dna::Writer * writer) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488316)

Комментарий исходника

```
! Save the rig bind pose to the dna binary stream
```

<a id="sym-487809"></a>

## RigGeometry::SaveDna

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 240 · prototype

```
void RigGeometry::SaveDna(dna::Writer * writer,int meshIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488317)

Комментарий исходника

```
! Save a specific mesh index to the binary stream
```

<a id="sym-487810"></a>

## RigGeometry::SaveBlendshapeMappingToDna

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 243 · prototype

```
void RigGeometry::SaveBlendshapeMappingToDna(dna::Writer * writer) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488318)

Комментарий исходника

```
! Save the blendshape mapping to the dna binary stream
```

<a id="sym-487811"></a>

## RigGeometry::GetRestPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 246 · prototype

```
Eigen::Transform<T,3,Eigen::Affine> RigGeometry::GetRestPose(int jointIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488242)

Комментарий исходника

```
! Get joint rest pose
```

<a id="sym-487812"></a>

## RigGeometry::GetBlendshapeMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 248 · prototype

```
const Eigen::Matrix<T,-1,-1> & RigGeometry::GetBlendshapeMatrix(int meshIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488253)

<a id="sym-487813"></a>

## RigGeometry::GetBlendshapePsdControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 251 · prototype

```
const Eigen::VectorXi RigGeometry::GetBlendshapePsdControls(int meshIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488254)

Комментарий исходника

```
! get for each blendshape by which control it is being driven
```

<a id="sym-487814"></a>

## RigGeometry::NumLODs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 254 · prototype

```
std::uint16_t RigGeometry::NumLODs() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488267)

Комментарий исходника

```
! the number of LODs
```

<a id="sym-487815"></a>

## RigGeometry::CalculateLocalJointTransformsFromWorldTransforms

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 256 · prototype

```
void RigGeometry::CalculateLocalJointTransformsFromWorldTransforms(const std::vector<Affine<T,3,3>> & jointWorldTransforms,Eigen::Matrix<T,3,-1> & restPose,Eigen::Matrix<T,3,-1> & restOrientationEulers) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488245)

<a id="sym-487816"></a>

## RigGeometry::EvaluateJointDeltas

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 261 · prototype

```
void RigGeometry::EvaluateJointDeltas(const DiffDataAffine<T,3,3> & diffRigid,const DiffData<T> & diffJoints,State & state) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488272)

Комментарий исходника

```
! Evaluates the joint deltas and stores it in @p state.
```

<a id="sym-487817"></a>

## RigGeometry::EvaluateJointDeltasWithoutJacobians

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 264 · prototype

```
void RigGeometry::EvaluateJointDeltasWithoutJacobians(const DiffDataAffine<T,3,3> & diffRigid,const DiffData<T> & diffJoints,State & state) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488278)

Комментарий исходника

```
! Evaluates the joint deltas and stores it in @p state.
```

<a id="sym-487818"></a>

## RigGeometry::EvaluateBlendshapes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 273 · prototype

```
void RigGeometry::EvaluateBlendshapes(const DiffData<T> & diffPsd,int meshIndex,State & state) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488281)

Комментарий исходника

```
Evaluates the mesh vertices of for LOD @p lod and mesh index @p meshIndex.
@param diffPsd          The psd coefficients. Typically the output from RigLogic::EvaluatePsd()
@param meshIndex        Which mesh to evaluate.
@return the evaluated deformed mesh vertices. The output contains Jacobians if either the internal rig has the jacobians set, or if @diffBlendshapes
contains the Jacobian.
```

<a id="sym-487819"></a>

## RigGeometry::EvaluateSkinningWithoutJacobians

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 277 · prototype

```
void RigGeometry::EvaluateSkinningWithoutJacobians(int meshIndex,State & state) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488289)

Комментарий исходника

```
! evaluates the skinning for geometry @p geometryName with state as input (evaluated blendshape vertices) and output
(final vertices).
```

<a id="sym-487820"></a>

## RigGeometry::EvaluateSkinningWithJacobians

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 279 · prototype

```
void RigGeometry::EvaluateSkinningWithJacobians(int meshIndex,State & state) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488287)

<a id="sym-487821"></a>

## RigGeometry::UpdateBindPoses

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 281 · prototype

```
void RigGeometry::UpdateBindPoses()
```

[Разбор связанной реализации](symbols-0489.md#sym-488269)

<a id="sym-487822"></a>

## RigGeometry::GetPreviousBindPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 283 · prototype

```
std::vector<Eigen::Transform<T,3,Eigen::Affine>> RigGeometry::GetPreviousBindPose(const Eigen::Matrix<T,3,-1> & restOrientationEuler) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488249)

<a id="sym-487823"></a>

## RigGeometry::UpdateRestPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 285 · prototype

```
void RigGeometry::UpdateRestPose(const std::vector<Eigen::Transform<T,3,Eigen::Affine>> & prevBindPoses)
```

[Разбор связанной реализации](symbols-0489.md#sym-488250)

<a id="sym-487824"></a>

## RigGeometry::State::State

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 299 · prototype

```
RigGeometry::State::State()
```

Реализация для этой записи пока не установлена.

<a id="sym-487825"></a>

## RigGeometry::State::~State

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 300 · prototype

```
RigGeometry::State::~State()
```

[Разбор связанной реализации](symbols-0489.md#sym-488220)

<a id="sym-487826"></a>

## RigGeometry::State::State

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 301 · prototype

```
RigGeometry::State::State(State &&)
```

[Разбор связанной реализации](symbols-0489.md#sym-488221)

<a id="sym-487827"></a>

## RigGeometry::State::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 302 · prototype

```
State & RigGeometry::State::operator =(State &&)
```

[Разбор связанной реализации](symbols-0489.md#sym-488222)

<a id="sym-487828"></a>

## RigGeometry::State::State

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 303 · prototype

```
RigGeometry::State::State(const State &)
```

Явное объявление · строки 303–303

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-487829"></a>

## RigGeometry::State::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 304 · prototype

```
State & RigGeometry::State::operator =(const State &)
```

Явное объявление · строки 304–304

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-487830"></a>

## RigGeometry::State::Vertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 314 · prototype

```
const std::vector<DiffDataMatrix<T,3,-1>> & RigGeometry::State::Vertices() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488223)

Комментарий исходника

```
@return const std::vector<DiffDataMatrix<T, 3, -1>>&  the evaluated vertices. See RigGeometry<T>::EvaluateRigGeometry
@warning The returned DiffDataMatrices are only valid as long as the State has not been updated by another call to RigGeometry<T>::EvaluateRigGeometry
with
         the same state. Explanation: the dense matrix of the Jacobian is resized in RigGeometry<T>::EvaluateRigGeometry and therefore the DiffDataMatrix
Jacobian
         will map to an invalidated dense matrix.
```

<a id="sym-487831"></a>

## RigGeometry::State::BlendshapeVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 317 · prototype

```
const Eigen::Matrix<T,3,-1> & RigGeometry::State::BlendshapeVertices(int meshId) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488224)

Комментарий исходника

```
! @return blendshape deltas in bind pose space
```

<a id="sym-487832"></a>

## RigGeometry::State::MeshIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 320 · prototype

```
const std::vector<int> & RigGeometry::State::MeshIndices() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488225)

Комментарий исходника

```
! @return the mesh indices that were passed to RigGeometry<T>::EvaluateRigGeometry for evalution
```

<a id="sym-487833"></a>

## RigGeometry::State::GetWorldMatrices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 323 · function

```
const std::vector<Eigen::Transform<T,3,Eigen::Affine>> & RigGeometry::State::GetWorldMatrices() const
```

Границы Ctags · строки 323–323

```
323 Возвращает m_worldMatrices
```

<a id="sym-487834"></a>

## RigGeometry::State::GetWorldMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 326 · prototype

```
Eigen::Matrix<T,4,4> RigGeometry::State::GetWorldMatrix(int jointIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488226)

Комментарий исходника

```
! @return the current world matrix of the joint rig.
```

<a id="sym-487835"></a>

## RigGeometry::State::GetLocalMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 329 · prototype

```
Eigen::Matrix<T,4,4> RigGeometry::State::GetLocalMatrix(int jointIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488227)

Комментарий исходника

```
! @return the current local matrix of the joint rig.
```

<a id="sym-487836"></a>

## RigGeometry::State::SetLocalMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 332 · prototype

```
void RigGeometry::State::SetLocalMatrix(int jointIndex,const Eigen::Matrix<T,4,4> & jointTransform)
```

[Разбор связанной реализации](symbols-0489.md#sym-488230)

Комментарий исходника

```
! Set the current local matrix of the joint rig.
```

<a id="sym-487837"></a>

## RigGeometry::State::GetSkinningMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 335 · prototype

```
Eigen::Matrix<T,4,4> RigGeometry::State::GetSkinningMatrix(int jointIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488228)

Комментарий исходника

```
! @return the current skinning matrix of the joint rig
```

<a id="sym-487838"></a>

## RigGeometry::State::GetAllSkinningMatrices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 338 · prototype

```
std::vector<Eigen::Matrix<T,4,4>> RigGeometry::State::GetAllSkinningMatrices() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488229)

Комментарий исходника

```
! @return the current skinning matrices for all joints
```

<a id="sym-487839"></a>

## RigGeometry::State::MoveVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 341 · prototype

```
std::vector<DiffDataMatrix<T,3,-1>> RigGeometry::State::MoveVertices()
```

[Разбор связанной реализации](symbols-0489.md#sym-488231)

Комментарий исходника

```
! std::move the vertices from the state
```

<a id="sym-487840"></a>

## RigGeometry::State::SetupForMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigGeometry.h, строка 345 · prototype

```
void RigGeometry::State::SetupForMesh(int meshIndex)
```

[Разбор связанной реализации](symbols-0489.md#sym-488232)

Комментарий исходника

```
! setup the state to support adding data for mesh @p meshIndex
```

<a id="sym-487841"></a>

## RigLogic::RigLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 40 · prototype

```
RigLogic::RigLogic()
```

[Разбор связанной реализации](symbols-0489.md#sym-488319)

<a id="sym-487842"></a>

## RigLogic::~RigLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 41 · prototype

```
RigLogic::~RigLogic()
```

[Разбор связанной реализации](symbols-0489.md#sym-488320)

<a id="sym-487843"></a>

## RigLogic::RigLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 42 · prototype

```
RigLogic::RigLogic(RigLogic &&)
```

[Разбор связанной реализации](symbols-0489.md#sym-488321)

<a id="sym-487844"></a>

## RigLogic::RigLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 43 · prototype

```
RigLogic::RigLogic(RigLogic &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-487845"></a>

## RigLogic::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 44 · prototype

```
RigLogic & RigLogic::operator =(RigLogic &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-487846"></a>

## RigLogic::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 45 · prototype

```
RigLogic & RigLogic::operator =(const RigLogic &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-487847"></a>

## RigLogic::Clone

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 47 · prototype

```
std::shared_ptr<RigLogic> RigLogic::Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-487848"></a>

## RigLogic::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 50 · prototype

```
bool RigLogic::Init(const dna::Reader * reader,bool withJointScaling=false)
```

[Разбор связанной реализации](symbols-0489.md#sym-488327)

Комментарий исходника

```
! Initializes RigLogic with the data from the dna::Reader
```

<a id="sym-487849"></a>

## RigLogic::NumGUIControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 53 · prototype

```
int RigLogic::NumGUIControls() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488330)

Комментарий исходника

```
! @return the number of gui controls of the rig
```

<a id="sym-487850"></a>

## RigLogic::NumRawControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 56 · prototype

```
int RigLogic::NumRawControls() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488331)

Комментарий исходника

```
! @return the number of raw controls of the rig
```

<a id="sym-487851"></a>

## RigLogic::NumPsdControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 59 · prototype

```
int RigLogic::NumPsdControls() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488332)

Комментарий исходника

```
! @return the number of psd controls of the rig
```

<a id="sym-487852"></a>

## RigLogic::NumMLControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 62 · prototype

```
int RigLogic::NumMLControls() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488333)

Комментарий исходника

```
! @return the number of ML controls of the rig
```

<a id="sym-487853"></a>

## RigLogic::NumRBFControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 65 · prototype

```
int RigLogic::NumRBFControls() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488334)

Комментарий исходника

```
! @return the number of RBF controls of the rig
```

<a id="sym-487854"></a>

## RigLogic::NumTotalControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 68 · prototype

```
int RigLogic::NumTotalControls() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488335)

Комментарий исходника

```
! @return the number of total output controls of the rig i.e. sum of raw, psd, and ml controls, and the side of the data that is output of EvaluatePSD()
```

<a id="sym-487855"></a>

## RigLogic::NumNeuralNetworks

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 71 · prototype

```
int RigLogic::NumNeuralNetworks() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488336)

Комментарий исходника

```
! @return the number of neural networks
```

<a id="sym-487856"></a>

## RigLogic::EvaluateRawControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 77 · prototype

```
DiffData<T> RigLogic::EvaluateRawControls(const DiffData<T> & guiControls) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488346)

Комментарий исходника

```
Evaluate the raw controls given the input gui controls. Throws an expection is the size is incorrect.
There is no clamping involved, any gui controls exceeding their range will extrapolate the values.
```

<a id="sym-487857"></a>

## RigLogic::EvaluatePSD

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 87 · prototype

```
DiffData<T> RigLogic::EvaluatePSD(const DiffData<T> & rawControls,const Eigen::VectorX<T> & maskWeights=Eigen::VectorX<T> ()) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488347)

Комментарий исходника

```
Evaluates the full controls from raw controls. Throws an expection is the size is incorrect.
Full controls contains [raw_controls, psd_controls, ml_controls]
You would typically call it with the output from EvaluateRawControls().
@param rawControls  The raw control values. @see EvaluateRawControls()
@param maskWeights  Neural networks are weighted by a mask weight. An empty vector is equivalent to weight=1.
@note we may want to rename EvaluatePSD() to EvaluateControls() to be clear that it does not only refer to PSD controls.
```

<a id="sym-487858"></a>

## RigLogic::EvaluateJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 99 · prototype

```
DiffData<T> RigLogic::EvaluateJoints(const DiffData<T> & psdControls,int lod) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488348)

Комментарий исходника

```
Evaluate the joint values from the psd values. Throws an expection if the size is incorrect.
You would typically call it with the output from EvaluatePSD().
```

<a id="sym-487859"></a>

## RigLogic::EvaluateJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 106 · prototype

```
DiffData<T> RigLogic::EvaluateJoints(const DiffData<T> & psdControls,const DiffDataSparseMatrix<T> & jointMatrix) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488349)

Комментарий исходника

```
Evaluate the joint values from the psd values and additionaly a specified joint matrix.
Throws an expection if the size is incorrect.
You would typically call it with the output from EvaluatePSD().
```

<a id="sym-487860"></a>

## RigLogic::EvaluateAnimatedMaps

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 112 · prototype

```
DiffData<T> RigLogic::EvaluateAnimatedMaps(const DiffData<T> & psdControls,int lod) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488350)

Комментарий исходника

```
Evaluate the animated map coefficients from the psd values. Throws an expection is the size is incorrect.
You would typically call it with the output from EvaluatePSD().
```

<a id="sym-487861"></a>

## RigLogic::GuiControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 117 · prototype

```
const std::vector<std::string> & RigLogic::GuiControlNames() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488337)

Комментарий исходника

```
@return the names of the GUI controls.
```

<a id="sym-487862"></a>

## RigLogic::RawControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 122 · prototype

```
const std::vector<std::string> & RigLogic::RawControlNames() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488338)

Комментарий исходника

```
@return the names of the raw controls.
```

<a id="sym-487863"></a>

## RigLogic::GetDriverJointControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 127 · prototype

```
const DriverJointControls & RigLogic::GetDriverJointControls() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488339)

Комментарий исходника

```
@return DriverJointControls used for evaluating directly
```

<a id="sym-487864"></a>

## RigLogic::MLControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 132 · prototype

```
const std::vector<std::string> & RigLogic::MLControlNames() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488340)

Комментарий исходника

```
@return the names of the ML controls.
```

<a id="sym-487865"></a>

## RigLogic::RBFPoseNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 137 · prototype

```
const std::vector<std::string> & RigLogic::RBFPoseNames() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488341)

Комментарий исходника

```
@return the names of the RBF poses.
```

<a id="sym-487866"></a>

## RigLogic::RBFPoseControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 142 · prototype

```
const std::vector<std::string> & RigLogic::RBFPoseControlNames() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488342)

Комментарий исходника

```
@return the names of the RBF pose controls.
```

<a id="sym-487867"></a>

## RigLogic::MLNetworkNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 145 · prototype

```
const std::vector<std::string> & RigLogic::MLNetworkNames() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488343)

Комментарий исходника

```
! @return the name of neural networks
```

<a id="sym-487868"></a>

## RigLogic::GetAllControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 148 · prototype

```
const std::vector<std::string> & RigLogic::GetAllControlNames() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488344)

Комментарий исходника

```
! @return the name of neural networks
```

<a id="sym-487869"></a>

## RigLogic::GuiControlRanges

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 153 · prototype

```
const Eigen::Matrix<T,2,-1> & RigLogic::GuiControlRanges() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488345)

Комментарий исходника

```
@return the range of the GUI controls
```

<a id="sym-487870"></a>

## RigLogic::NumLODs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 158 · prototype

```
int RigLogic::NumLODs() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488351)

Комментарий исходника

```
@return the number of LODs in the rig.
```

<a id="sym-487871"></a>

## RigLogic::NumJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 163 · prototype

```
int RigLogic::NumJoints() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488352)

Комментарий исходника

```
@return the number of joints in the rig.
```

<a id="sym-487872"></a>

## RigLogic::PsdToRawMap

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 169 · prototype

```
const SparseMatrix<T> & RigLogic::PsdToRawMap() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488353)

Комментарий исходника

```
@return the matrix mapping psd controls to raw controls i.e psd = PsdToRawMap() * rawControls. (output size NumTotalControls())
@note the first NumRawControls() rows map raw controls to itself.
```

<a id="sym-487873"></a>

## RigLogic::JointMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 175 · prototype

```
const SparseMatrix<T> & RigLogic::JointMatrix(int lod) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488354)

Комментарий исходника

```
@return the matrix mapping psd controls to joint deltas i.e. jointDeltas = jointMatrix * psdControls
Matrix size is therefore (dofPerJoint * numJoints, totalControlCount) == (jointRowCount, jointColumnCount)
```

<a id="sym-487874"></a>

## RigLogic::SetJointMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 178 · prototype

```
void RigLogic::SetJointMatrix(int lod,const SparseMatrix<T> & mat)
```

[Разбор связанной реализации](symbols-0489.md#sym-488355)

Комментарий исходника

```
! Set the joint matrix @p mat for lod @p load.
```

<a id="sym-487875"></a>

## RigLogic::ReduceToLOD0Only

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 181 · prototype

```
void RigLogic::ReduceToLOD0Only()
```

[Разбор связанной реализации](symbols-0489.md#sym-488356)

Комментарий исходника

```
! Remove all LODs besides the highest.
```

<a id="sym-487876"></a>

## RigLogic::WithJointScaling

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 184 · prototype

```
bool RigLogic::WithJointScaling() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488324)

Комментарий исходника

```
! @return whether joint scaling is output by RigLogic
```

<a id="sym-487877"></a>

## RigLogic::GetAllExpressions

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 192 · prototype

```
std::vector<std::tuple<int,int,Eigen::VectorX<T>>> RigLogic::GetAllExpressions() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488357)

Комментарий исходника

```
The PSD values for all expressions (raw controls, and each corretive expression) of the rig sorted by the number of raw
controls that affect the expression.
@return vector with tuples containing the number of raw controls affecting the expression, the index into the PSD output (EvaluatePSD())
for the expression, and the psd control activations.
```

<a id="sym-487878"></a>

## RigLogic::RemoveJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 197 · prototype

```
void RigLogic::RemoveJoints(const std::vector<int> & newToOldJointMapping)
```

[Разбор связанной реализации](symbols-0489.md#sym-488359)

Комментарий исходника

```
@brief Remove joints from RigLogic. This is being together with simplification in RigGeometry.
```

<a id="sym-487879"></a>

## RigLogic::ReduceToGuiControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 200 · prototype

```
void RigLogic::ReduceToGuiControls(const std::vector<int> & guiControls)
```

[Разбор связанной реализации](symbols-0489.md#sym-488365)

Комментарий исходника

```
! @brief Reduce internal PSD logic to only support @p guiControls. All other gui controls will be ignored even if the are non-zero.
```

<a id="sym-487880"></a>

## RigLogic::GuiControlsFromRawControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 208 · prototype

```
Eigen::VectorX<T> RigLogic::GuiControlsFromRawControls(const Eigen::VectorX<T> & rawControls,std::vector<int> & inconsistentGuiControls) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488360)

Комментарий исходника

```
@brief Calculates the inverse of EvaluateRawControls i.e. gets the gui controls based on the raw controls.
@param[out] inconsistentGuiControls  It is possible that the raw controls lead to inconsistent gui controls. the gui controls that are not well defined
are set here.
@returns the GUI controls that map to raw controls.
```

<a id="sym-487881"></a>

## RigLogic::UnusedGuiControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 211 · prototype

```
std::vector<int> RigLogic::UnusedGuiControls() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488363)

Комментарий исходника

```
! @returns all gui controls that do not affect any raw control.
```

<a id="sym-487882"></a>

## RigLogic::UnusedRawControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 214 · prototype

```
std::vector<int> RigLogic::UnusedRawControls() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488364)

Комментарий исходника

```
! @returns all raw controls that are not affected by gui controls.
```

<a id="sym-487883"></a>

## RigLogic::UnmappedJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 217 · prototype

```
std::vector<int> RigLogic::UnmappedJoints() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488366)

Комментарий исходника

```
! @returns which joints are unmapped by riglogic
```

<a id="sym-487884"></a>

## RigLogic::GuiControlIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 220 · prototype

```
int RigLogic::GuiControlIndex(const char * name) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488367)

Комментарий исходника

```
! @returns the index for gui control @p name
```

<a id="sym-487885"></a>

## RigLogic::RawControlIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 223 · prototype

```
int RigLogic::RawControlIndex(const char * name) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488368)

Комментарий исходника

```
! @returns the index for raw control @p name
```

<a id="sym-487886"></a>

## RigLogic::MirrorJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 226 · prototype

```
void RigLogic::MirrorJoints(const std::vector<int> & symmetricJointIndices)
```

[Разбор связанной реализации](symbols-0489.md#sym-488369)

Комментарий исходника

```
! Mirror the riglogic joint activations.
```

<a id="sym-487887"></a>

## RigLogic::GetSymmetricGuiControlIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 235 · prototype

```
std::vector<std::pair<int,T>> RigLogic::GetSymmetricGuiControlIndices() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488370)

Комментарий исходника

```
Get the symmetric gui control indices. Entries point to the symmetric index.
The multiplier needs to be applied to the symmetric controls. This is
used for controls such as CTRL_jaw.tx as it has a [-1, 1] mapping as well
as the symmetric CTRL_L_eye.tx and CTRL_R_eye.tx.
```

<a id="sym-487888"></a>

## RigLogic::GetUsedRawControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 238 · prototype

```
std::vector<std::vector<int>> RigLogic::GetUsedRawControls() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488372)

Комментарий исходника

```
! Get the used raw controls for a gui control
```

<a id="sym-487889"></a>

## RigLogic::GetSymmetricRawControlIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 241 · prototype

```
std::vector<int> RigLogic::GetSymmetricRawControlIndices() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488371)

Комментарий исходника

```
! Get the symmetric raw control indices
```

<a id="sym-487890"></a>

## RigLogic::GetSymmetricPsdIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 244 · prototype

```
std::vector<int> RigLogic::GetSymmetricPsdIndices() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488373)

Комментарий исходника

```
! Get the symmetric psd indices
```

<a id="sym-487891"></a>

## RigLogic::GetJointGroupIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 247 · prototype

```
const std::vector<int> & RigLogic::GetJointGroupIndices() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488374)

Комментарий исходника

```
! Get the joint group indices per joint
```

<a id="sym-487892"></a>

## RigLogic::GetJointGroupJointIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 250 · prototype

```
const std::vector<Eigen::VectorX<std::uint16_t>> & RigLogic::GetJointGroupJointIndices() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488375)

Комментарий исходника

```
! Get the joint group joint indices
```

<a id="sym-487893"></a>

## RigLogic::GetJointGroupInputIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 253 · prototype

```
const std::vector<Eigen::VectorX<std::uint16_t>> & RigLogic::GetJointGroupInputIndices() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488376)

Комментарий исходника

```
! Get the joint group input indices
```

<a id="sym-487894"></a>

## RigLogic::GetJointGroupOutputIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 256 · prototype

```
const std::vector<Eigen::VectorX<std::uint16_t>> & RigLogic::GetJointGroupOutputIndices() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488377)

Комментарий исходника

```
! Get the joint group output indices
```

<a id="sym-487895"></a>

## RigLogic::GetJointGroupLODs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 259 · prototype

```
const std::vector<Eigen::VectorX<std::uint16_t>> & RigLogic::GetJointGroupLODs() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488378)

Комментарий исходника

```
! Get the joint group LODs
```

<a id="sym-487896"></a>

## RigLogic::SaveJointDeltas

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 262 · prototype

```
void RigLogic::SaveJointDeltas(dna::Writer * writer) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488379)

Комментарий исходника

```
! Save joint deltas to the dna binary stream
```

<a id="sym-487897"></a>

## RigLogic::SortGuiControlMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogic.h, строка 265 · prototype

```
void RigLogic::SortGuiControlMapping()
```

[Разбор связанной реализации](symbols-0489.md#sym-488328)

<a id="sym-487898"></a>

## RigLogicDNAResource::RigLogicDNAResource

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicDNAResource.h, строка 25 · prototype

```
RigLogicDNAResource::RigLogicDNAResource()
```

[Разбор связанной реализации](symbols-0489.md#sym-488381)

<a id="sym-487899"></a>

## RigLogicDNAResource::~RigLogicDNAResource

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicDNAResource.h, строка 26 · prototype

```
RigLogicDNAResource::~RigLogicDNAResource()
```

[Разбор связанной реализации](symbols-0489.md#sym-488382)

<a id="sym-487900"></a>

## RigLogicDNAResource::RigLogicDNAResource

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicDNAResource.h, строка 27 · prototype

```
RigLogicDNAResource::RigLogicDNAResource(RigLogicDNAResource &&)
```

[Разбор связанной реализации](symbols-0489.md#sym-488383)

<a id="sym-487901"></a>

## RigLogicDNAResource::RigLogicDNAResource

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicDNAResource.h, строка 28 · prototype

```
RigLogicDNAResource::RigLogicDNAResource(const RigLogicDNAResource &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-487902"></a>

## RigLogicDNAResource::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicDNAResource.h, строка 29 · prototype

```
RigLogicDNAResource & RigLogicDNAResource::operator =(RigLogicDNAResource &&)
```

[Разбор связанной реализации](symbols-0489.md#sym-488384)

<a id="sym-487903"></a>

## RigLogicDNAResource::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicDNAResource.h, строка 30 · prototype

```
RigLogicDNAResource & RigLogicDNAResource::operator =(const RigLogicDNAResource &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-487904"></a>

## RigLogicDNAResource::LoadDNA

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicDNAResource.h, строка 36 · prototype

```
std::shared_ptr<const RigLogicDNAResource> RigLogicDNAResource::LoadDNA(const std::string & dnaFile,bool retain)
```

[Разбор связанной реализации](symbols-0489.md#sym-488385)

Комментарий исходника

```
Read the DNA file from \p dnaFile.
@param [in] retain  Cache the resource in memory for subsequent accesses. Only necessary if the same DNA file is being loaded multiple times.
```

<a id="sym-487905"></a>

## RigLogicDNAResource::Stream

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicDNAResource.h, строка 41 · prototype

```
dna::Reader * RigLogicDNAResource::Stream() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488386)

Комментарий исходника

```
Returns the pointer to the underlying RL4 BinaryStreamReader. Only valid as long as the instance is alive.
```

<a id="sym-487906"></a>

## RigLogicSolveControls::RigLogicSolveControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicSolveControls.h, строка 20 · prototype

```
RigLogicSolveControls::RigLogicSolveControls()
```

[Разбор связанной реализации](symbols-0489.md#sym-488387)

<a id="sym-487907"></a>

## RigLogicSolveControls::~RigLogicSolveControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicSolveControls.h, строка 21 · prototype

```
RigLogicSolveControls::~RigLogicSolveControls()
```

[Разбор связанной реализации](symbols-0489.md#sym-488388)

<a id="sym-487908"></a>

## RigLogicSolveControls::RigLogicSolveControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicSolveControls.h, строка 22 · prototype

```
RigLogicSolveControls::RigLogicSolveControls(RigLogicSolveControls &&)
```

[Разбор связанной реализации](symbols-0489.md#sym-488389)

<a id="sym-487909"></a>

## RigLogicSolveControls::RigLogicSolveControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicSolveControls.h, строка 23 · prototype

```
RigLogicSolveControls::RigLogicSolveControls(RigLogicSolveControls &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-487910"></a>

## RigLogicSolveControls::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicSolveControls.h, строка 24 · prototype

```
RigLogicSolveControls & RigLogicSolveControls::operator =(RigLogicSolveControls &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-487911"></a>

## RigLogicSolveControls::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicSolveControls.h, строка 25 · prototype

```
RigLogicSolveControls & RigLogicSolveControls::operator =(const RigLogicSolveControls &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-487912"></a>

## RigLogicSolveControls::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicSolveControls.h, строка 28 · prototype

```
bool RigLogicSolveControls::Init(const RigLogic<T> & rigLogicReference,const JsonElement & rigLogicSolveControlJson)
```

[Разбор связанной реализации](symbols-0489.md#sym-488391)

Комментарий исходника

```
! Initializes RigLogicSolveControls with the rig logic reference and a json description of the solve controls
```

<a id="sym-487913"></a>

## RigLogicSolveControls::Name

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicSolveControls.h, строка 31 · prototype

```
const std::string & RigLogicSolveControls::Name() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488392)

Комментарий исходника

```
! @returns the name of the riglogic solve control set
```

<a id="sym-487914"></a>

## RigLogicSolveControls::NumSolveControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicSolveControls.h, строка 34 · prototype

```
int RigLogicSolveControls::NumSolveControls() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488393)

Комментарий исходника

```
! @returns the number of solve controls of the rig
```

<a id="sym-487915"></a>

## RigLogicSolveControls::EvaluateGuiControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicSolveControls.h, строка 39 · prototype

```
DiffData<T> RigLogicSolveControls::EvaluateGuiControls(const DiffData<T> & solveControls) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488396)

Комментарий исходника

```
Evaluate the GUI controls given the solve controls.
```

<a id="sym-487916"></a>

## RigLogicSolveControls::SolveControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicSolveControls.h, строка 44 · prototype

```
const std::vector<std::string> & RigLogicSolveControls::SolveControlNames() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488394)

Комментарий исходника

```
@returns the names of the Solve controls.
```

<a id="sym-487917"></a>

## RigLogicSolveControls::SolveControlRanges

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicSolveControls.h, строка 49 · prototype

```
const Eigen::Matrix<T,2,-1> & RigLogicSolveControls::SolveControlRanges() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488395)

Комментарий исходника

```
@returns the range of the Solve controls
```

<a id="sym-487918"></a>

## RigLogicSolveControls::SolveControlRegularizationScaling

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicSolveControls.h, строка 52 · prototype

```
const Eigen::VectorX<T> & RigLogicSolveControls::SolveControlRegularizationScaling() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488400)

Комментарий исходника

```
! @returns the regularization scaling of the solve controls
```

<a id="sym-487919"></a>

## RigLogicSolveControls::SolveControlsFromGuiControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicSolveControls.h, строка 58 · prototype

```
Eigen::VectorX<T> RigLogicSolveControls::SolveControlsFromGuiControls(const Eigen::VectorX<T> & guiControls,std::vector<int> & inconsistentSolveControls) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488397)

Комментарий исходника

```
Calculate solve controls from Gui Controls.
@param[out] inconsistentSolveControls  Marks all solve controls that are not consistent in the mapping.
```

<a id="sym-487920"></a>

## RigLogicSolveControls::UsedGuiControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicSolveControls.h, строка 61 · prototype

```
const std::vector<int> & RigLogicSolveControls::UsedGuiControls() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488398)

Комментарий исходника

```
! @returns all gui controls that are triggered by the solve controls
```

<a id="sym-487921"></a>

## RigLogicSolveControls::UsedGuiControlsPerSolveControl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigLogicSolveControls.h, строка 64 · prototype

```
std::vector<std::vector<int>> RigLogicSolveControls::UsedGuiControlsPerSolveControl() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488399)

Комментарий исходника

```
! @returns per solve control which gui control is affected
```

<a id="sym-487922"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigUtils.h, строка 12 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::rigutils)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-487923"></a>

## JointNameToIndexMap

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigUtils.h, строка 17 · prototype

```
std::map<std::string,int> JointNameToIndexMap(const dna::Reader * reader)
```

[Разбор связанной реализации](symbols-0489.md#sym-488402)

<a id="sym-487924"></a>

## JointWorldTransforms

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigUtils.h, строка 21 · prototype

```
std::vector<Affine<T,3,3>> JointWorldTransforms(const RigGeometry<T> & rigGeometry)
```

[Разбор связанной реализации](symbols-0489.md#sym-488407)

Комментарий исходника

```
returns per joint rotation and translation as affine transform.
```

<a id="sym-487925"></a>

## CalculateLocalJointRotationAndTranslation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigUtils.h, строка 26 · prototype

```
std::pair<Eigen::Matrix<T,3,-1>,Eigen::Matrix<T,3,-1>> CalculateLocalJointRotationAndTranslation(const RigGeometry<T> & rigGeometry,const std::vector<Affine<T,3,3>> & worldTransforms)
```

[Разбор связанной реализации](symbols-0489.md#sym-488410)

Комментарий исходника

```
returns per joint rotation and translation as separate data streams. Rotation is stored as Euler angles, and both rotation and translation are in local
space.
```

<a id="sym-487926"></a>

## WorldToLocalJointDeltas

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigUtils.h, строка 30 · prototype

```
std::vector<Affine<T,3,3>> WorldToLocalJointDeltas(const RigGeometry<T> & rigGeometry,const std::vector<Affine<T,3,3>> & worldJointDeltas)
```

[Разбор связанной реализации](symbols-0489.md#sym-488413)

<a id="sym-487927"></a>

## AddRBFLayerToDnaStream

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigUtils.h, строка 33 · prototype

```
void AddRBFLayerToDnaStream(dna::Reader * reader,dna::Reader * rbfReader,dna::Writer * writer)
```

[Разбор связанной реализации](symbols-0489.md#sym-488419)

<a id="sym-487928"></a>

## GetJointsWithVariableSkinning

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/RigUtils.h, строка 35 · prototype

```
std::vector<int> GetJointsWithVariableSkinning(const dna::Reader * reader,const std::string & regionName)
```

[Разбор связанной реализации](symbols-0489.md#sym-488406)

<a id="sym-487929"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SkinningWeightUtils.h, строка 11 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::skinningweightutils)
```

[Разбор связанной реализации](symbols-0489.md#sym-488420)

<a id="sym-487930"></a>

## GetJointChildrenRecursive

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SkinningWeightUtils.h, строка 38 · prototype

```
std::map<int,std::vector<int>> GetJointChildrenRecursive(const JointRig2<T> & jointRig,const std::string & mustContainStr={})
```

[Разбор связанной реализации](symbols-0489.md#sym-488422)

Комментарий исходника

```
For each joint in a joint rig, return a vector of all descendant joint indices. Optionally mass in a string (mustContainStr) which the joint name must contain to be considered for
recursion (for example if you just want to consider FACIAL joints).
@param[in] jointRig: the rig which we are analyzing
@param[in] mustContainStr: an optional string which allows us to only consider joints which contain the supplied string (for example if we just want to consider FACIAL joints)
@returns a map of joint index to a vector containing the joint indices of all the descendants of that joint
```

<a id="sym-487931"></a>

## CalculateBodyFaceJointMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SkinningWeightUtils.h, строка 48 · prototype

```
std::vector<std::pair<int,bool>> CalculateBodyFaceJointMapping(const JointRig2<T> & faceJointRig,const JointRig2<T> & bodyJointRig)
```

[Разбор связанной реализации](symbols-0489.md#sym-488425)

Комментарий исходника

```
Calculate the mapping for each body rig joint to corresponding face rig joint. If there is a match, result will contain the matching joint index and true; if
not, it will be - 1 and false 
@param[in]: faceJointRig the face joint rig
@param[in]: bodyJointRig the body joint rig
@returns a vector containing for each body joint index, a pair which contains either the matching face joint index and true, or -1 and false if no match
```

<a id="sym-487932"></a>

## CalculateFaceBodyJointMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SkinningWeightUtils.h, строка 58 · prototype

```
std::vector<std::pair<int,bool>> CalculateFaceBodyJointMapping(const JointRig2<T> & faceJointRig,const JointRig2<T> & bodyJointRig)
```

[Разбор связанной реализации](symbols-0489.md#sym-488428)

Комментарий исходника

```
Calculate the mapping for each face rig joint to corresponding body rig joint. If there is a match, result will contain the matching joint index and true; if
not, it will contain the facial parent joint which matches the body and false
@param[in]: faceJointRig the face joint rig
@param[in]: bodyJointRig the body joint rig
@returns a vector containing for each face joint index, a pair which contains either the matching body joint index and true, or the corresponding body rig parent joint and false
```

<a id="sym-487933"></a>

## CalculateSkinningWeightsForBarycentricCoordinates

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SkinningWeightUtils.h, строка 73 · prototype

```
void CalculateSkinningWeightsForBarycentricCoordinates(const std::vector<BarycentricCoordinates<T>> & barycentricCoordinates,const Eigen::Matrix<T,3,-1> & vertices,const SparseMatrix<T> & skinningWeights,SparseMatrix<T> & outputSkinningWeights)
```

[Разбор связанной реализации](symbols-0489.md#sym-488431)

Комментарий исходника

```
Take a vector of barycentric coordinates, a corresponding matrix of vertex positions, and skinning weights for those vertices. 
Evaluate the barycentric coordinates and return a matrix of skinning weights for each joint, for each element of the vector of barycentric coordinates.
No pruning or re-normalization is performed by this function currently, so output skinning weights will not necessarily be normalize to sum to 1 per vertex, or have the right number of influences per vertex.
@param[in] barycentricCoordinates: the barycentric coordinates for each vertex for which we want to create skinning weights; for each vertex, this is the closest point on the mesh of vertices contained in vertices (typically a lower lod)
@param[in] vertices: a 3 x n vertices matrix containing the coordinates of the vertices at the lower lod; this would typically be lod 0
@param[in] skinningWeights: a n vertices x n joints sparse matrix containing the skinning weights at the lower lod (typically lod 0)
@param[out] outputSkinningWeights: on output will contain a matrix of barycentricCoordinates.size() x skinningWeights.cols() skinning weights which are generated by calculating a weighted sum of the source 
skinningWeights for each set of barycentric coordinates. The output weights are not normalized or pruned.
@pre skinningWeights must contain the same number of rows as the number of columns in vertices
@pre barycentric coordinates indices must be consistent with the vertices ie all indices in the range 0 to vertices.cols() - 1
```

<a id="sym-487934"></a>

## PropagateSkinningWeightsToHigherLOD

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SkinningWeightUtils.h, строка 96 · prototype

```
void PropagateSkinningWeightsToHigherLOD(const std::vector<BarycentricCoordinates<T>> & higherLodBarycentricCoordinates,const Eigen::Matrix<T,3,-1> & lowerLodVertices,const SparseMatrix<T> & lowerLodSkinningWeights,const std::map<std::string,std::map<std::string,T>> & jointMappingFromLod0,const SnapConfig<T> & lowerLodSnapConfig,const R & jointRig,int maxNumWeightsForLod,SparseMatrix<T> & outputHighLodSkinningWeights)
```

[Разбор связанной реализации](symbols-0489.md#sym-488437)

Комментарий исходника

```
Take an input sparse matrix of skinning weights which have been generated, and a 'template' matrix of skinning weights for the archetype at a (higher) required lod level, plus a corresponding joint rig, and 
modify the input skinning weights so that any joint influences not present in the archetype are . Finally, sort, prune and re-normalize the weights for each vertex to the required maximum number per vertex for the lod.
This function assumes that the joints in different lods follow a simple parent child relationship ie at each level joint influences can simply be summed up and pushed up to their parents (as required).
The function is templated on the scalar type T and also on the rig type R. This is so that it can work with both a JointRig2 and and a BodyGeometry type (which supports the required functionality)
@param[in] higherLodBarycentricCoordinates: the barycentric coordinates for each vertex in the higher lod which we want to create skinning weights; for each higher lod vertex, this is the closest point on the lower lod mesh
@param[in] lowerLodVertices: a 3 x n vertices matrix containing the coordinates of the vertices at the lower lod; this would typically be lod 0
@param[in] lowerLodSkinningWeights: a n vertices x n joints sparse matrix containing the skinning weights at the lower lod (typically lod 0)
@params[in] jointMappingFromLod0: a map which for each joint in the rig used in lod0 defines how joint influences should be redistributed to joints in the higher lod
@params[in] lowerLodSnapConfig: a snap config (which may be empty) which defines any vertices for which the skinning weights should be identical to those in the lower lod (for example the neck seam)
@params[in] jointRig: the jointRig2 or BodyGeometry for which we are propagating the skinning weights (both support the required functionality)
@params[in] maxNumWeightsForLod: the maximum number of joint influences per vertex in the output skinning weights
@params[out] outputHighLodSkinningWeights: on output will contain a matrix of higherLodBarycentricCoordinates.size() x jointRig.NumJoints() skinning weights which are the skinning weights for the higher lod, normalized and 
pruned to a maximum of maxNumWeightsForLod per vertex
@pre higherLodBarycentricCoordinates coordinates indices must be consistent with the lowerLodVertices ie all indices in the range 0 to lowerLodVertices.cols() - 1
@pre lowerLodSkinningWeights.rows() must be equal to lowerLodVertices.cols()
@pre each joint name in jointMappingFromLod0 must be a valid joint name in jointRig
```

<a id="sym-487935"></a>

## SortPruneAndRenormalizeSkinningWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SkinningWeightUtils.h, строка 106 · prototype

```
void SortPruneAndRenormalizeSkinningWeights(SparseMatrix<T> & skin,int maxSkinWeights)
```

[Разбор связанной реализации](symbols-0489.md#sym-488438)

Комментарий исходника

```
sort, prune and renormalize the weights in the skinning weight matrix, limiting the influence for each vertex to maxSkinWeights joints. skin is n vertices rows x n joints columns matrix
@param[out] skin: the input skinning weight matrix (n vertices rows x n joints columns) which on output will be pruned and normalized such that the joint weights for each vertex sum to 1 and no more than maxSkinWeights are > 0
@param[in] maxSkinWeights: the maximum number of joint weights for each vertex which may have a non-zero value
```

<a id="sym-487936"></a>

## SymmetricControls::SymmetricControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SymmetricControls.h, строка 18 · prototype

```
SymmetricControls::SymmetricControls(const BodyLogic<T> & bodyLogicReference)
```

[Разбор связанной реализации](symbols-0489.md#sym-488440)

<a id="sym-487937"></a>

## SymmetricControls::~SymmetricControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SymmetricControls.h, строка 19 · prototype

```
SymmetricControls::~SymmetricControls()
```

[Разбор связанной реализации](symbols-0489.md#sym-488441)

<a id="sym-487938"></a>

## SymmetricControls::SymmetricControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SymmetricControls.h, строка 20 · prototype

```
SymmetricControls::SymmetricControls(SymmetricControls &&)
```

[Разбор связанной реализации](symbols-0489.md#sym-488442)

<a id="sym-487939"></a>

## SymmetricControls::SymmetricControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SymmetricControls.h, строка 21 · prototype

```
SymmetricControls::SymmetricControls(SymmetricControls &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-487940"></a>

## SymmetricControls::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SymmetricControls.h, строка 22 · prototype

```
SymmetricControls & SymmetricControls::operator =(SymmetricControls &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-487941"></a>

## SymmetricControls::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SymmetricControls.h, строка 23 · prototype

```
SymmetricControls & SymmetricControls::operator =(const SymmetricControls &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-487942"></a>

## SymmetricControls::NumSolveControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SymmetricControls.h, строка 26 · prototype

```
int SymmetricControls::NumSolveControls() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488444)

Комментарий исходника

```
! @returns the number of solve controls of the rig
```

<a id="sym-487943"></a>

## SymmetricControls::EvaluateSymmetricControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SymmetricControls.h, строка 31 · prototype

```
DiffData<T> SymmetricControls::EvaluateSymmetricControls(const DiffData<T> & solveControls) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488451)

Комментарий исходника

```
Evaluate the GUI controls given the solve controls.
```

<a id="sym-487944"></a>

## SymmetricControls::GuiToSymmetricControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SymmetricControls.h, строка 33 · prototype

```
const Vector<T> SymmetricControls::GuiToSymmetricControls(const Vector<T> & guiControls) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488452)

<a id="sym-487945"></a>

## SymmetricControls::SymmetricToGuiControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SymmetricControls.h, строка 34 · prototype

```
const Vector<T> SymmetricControls::SymmetricToGuiControls(const Vector<T> & symmetricControls) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488453)

<a id="sym-487946"></a>

## SymmetricControls::GetSymmetryMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SymmetricControls.h, строка 36 · prototype

```
const std::vector<int> SymmetricControls::GetSymmetryMapping() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488445)

<a id="sym-487947"></a>

## SymmetricControls::GetControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SymmetricControls.h, строка 37 · prototype

```
const std::vector<std::string> & SymmetricControls::GetControlNames() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488446)

<a id="sym-487948"></a>

## SymmetricControls::GuiIndicesToSymmetricIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SymmetricControls.h, строка 39 · prototype

```
std::vector<int> SymmetricControls::GuiIndicesToSymmetricIndices(const std::vector<int> & guiIndices) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488447)

<a id="sym-487949"></a>

## SymmetricControls::GetSymmetricGuiIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SymmetricControls.h, строка 41 · prototype

```
std::vector<int> SymmetricControls::GetSymmetricGuiIndices() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488448)

<a id="sym-487950"></a>

## SymmetricControls::GetNonSymmetricGuiIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SymmetricControls.h, строка 43 · prototype

```
std::vector<int> SymmetricControls::GetNonSymmetricGuiIndices() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488449)

<a id="sym-487951"></a>

## SymmetricControls::SymmetricToGuiControlsMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/SymmetricControls.h, строка 45 · prototype

```
const Eigen::SparseMatrix<T,Eigen::RowMajor> & SymmetricControls::SymmetricToGuiControlsMatrix() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488450)

<a id="sym-487952"></a>

## TwistSwingLogic::TwistSwingLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/TwistSwingLogic.h, строка 24 · prototype

```
TwistSwingLogic::TwistSwingLogic()
```

[Разбор связанной реализации](symbols-0489.md#sym-488459)

<a id="sym-487953"></a>

## TwistSwingLogic::~TwistSwingLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/TwistSwingLogic.h, строка 25 · prototype

```
TwistSwingLogic::~TwistSwingLogic()
```

[Разбор связанной реализации](symbols-0489.md#sym-488460)

<a id="sym-487954"></a>

## TwistSwingLogic::TwistSwingLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/TwistSwingLogic.h, строка 27 · prototype

```
TwistSwingLogic::TwistSwingLogic(TwistSwingLogic &&)
```

[Разбор связанной реализации](symbols-0489.md#sym-488461)

<a id="sym-487955"></a>

## TwistSwingLogic::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/TwistSwingLogic.h, строка 28 · prototype

```
TwistSwingLogic & TwistSwingLogic::operator =(TwistSwingLogic &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-487956"></a>

## TwistSwingLogic::TwistSwingLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/TwistSwingLogic.h, строка 30 · prototype

```
TwistSwingLogic::TwistSwingLogic(const TwistSwingLogic &)
```

[Разбор связанной реализации](symbols-0489.md#sym-488463)

<a id="sym-487957"></a>

## TwistSwingLogic::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/TwistSwingLogic.h, строка 31 · prototype

```
TwistSwingLogic & TwistSwingLogic::operator =(const TwistSwingLogic &)
```

Реализация для этой записи пока не установлена.

<a id="sym-487958"></a>

## TwistSwingLogic::EvaluateJointsFromJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/TwistSwingLogic.h, строка 33 · prototype

```
DiffData<T> TwistSwingLogic::EvaluateJointsFromJoints(const DiffData<T> & jointDiff) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488467)

<a id="sym-487959"></a>

## TwistSwingLogic::EvaluateJointsFromRawControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/TwistSwingLogic.h, строка 34 · prototype

```
DiffData<T> TwistSwingLogic::EvaluateJointsFromRawControls(const DiffData<T> & rawControls) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488470)

<a id="sym-487960"></a>

## TwistSwingLogic::RemoveJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/TwistSwingLogic.h, строка 36 · prototype

```
void TwistSwingLogic::RemoveJoints(const std::vector<int> & newToOldJointMapping)
```

[Разбор связанной реализации](symbols-0489.md#sym-488465)

<a id="sym-487961"></a>

## TwistSwingLogic::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/TwistSwingLogic.h, строка 38 · prototype

```
bool TwistSwingLogic::Init(const dna::Reader * reader,bool withJointScaling=false)
```

[Разбор связанной реализации](symbols-0489.md#sym-488471)

<a id="sym-487962"></a>

## TwistSwingLogic::Write

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/TwistSwingLogic.h, строка 39 · prototype

```
void TwistSwingLogic::Write(dna::Writer * writer)
```

[Разбор связанной реализации](symbols-0489.md#sym-488472)

<a id="sym-487963"></a>

## AdditiveRBFSolver::AdditiveRBFSolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/AdditiveRBFSolver.h, строка 12 · prototype

```
AdditiveRBFSolver::AdditiveRBFSolver(pma::MemoryResource * memRes)
```

Реализация для этой записи пока не установлена.

<a id="sym-487964"></a>

## AdditiveRBFSolver::AdditiveRBFSolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/AdditiveRBFSolver.h, строка 13 · prototype

```
AdditiveRBFSolver::AdditiveRBFSolver(const RBFSolverRecipe & recipe,pma::MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0489.md#sym-488474)

<a id="sym-487965"></a>

## AdditiveRBFSolver::AdditiveRBFSolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/AdditiveRBFSolver.h, строка 14 · prototype

```
AdditiveRBFSolver::AdditiveRBFSolver(const RBFSolverBase * other)
```

[Разбор связанной реализации](symbols-0489.md#sym-488475)

<a id="sym-487966"></a>

## AdditiveRBFSolver::getSolverType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/AdditiveRBFSolver.h, строка 17 · prototype

```
RBFSolverType AdditiveRBFSolver::getSolverType() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488476)

<a id="sym-487967"></a>

## AdditiveRBFSolver::solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/AdditiveRBFSolver.h, строка 18 · prototype

```
void AdditiveRBFSolver::solve(dna::ArrayView<float> input,dna::ArrayView<float> intermediateWeights,dna::ArrayView<float> outputWeights) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488477)

<a id="sym-487968"></a>

## InterpolativeRBFSolver::InterpolativeRBFSolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/InterpolativeRBFSolver.h, строка 12 · prototype

```
InterpolativeRBFSolver::InterpolativeRBFSolver(const RBFSolverRecipe & recipe,pma::MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0489.md#sym-488482)

<a id="sym-487969"></a>

## InterpolativeRBFSolver::InterpolativeRBFSolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/InterpolativeRBFSolver.h, строка 13 · prototype

```
InterpolativeRBFSolver::InterpolativeRBFSolver(InterpolativeRBFSolver * other)
```

[Разбор связанной реализации](symbols-0489.md#sym-488483)

<a id="sym-487970"></a>

## InterpolativeRBFSolver::InterpolativeRBFSolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/InterpolativeRBFSolver.h, строка 14 · prototype

```
InterpolativeRBFSolver::InterpolativeRBFSolver(pma::MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0489.md#sym-488481)

<a id="sym-487971"></a>

## InterpolativeRBFSolver::getSolverType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/InterpolativeRBFSolver.h, строка 17 · prototype

```
RBFSolverType InterpolativeRBFSolver::getSolverType() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488484)

<a id="sym-487972"></a>

## InterpolativeRBFSolver::solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/InterpolativeRBFSolver.h, строка 18 · prototype

```
void InterpolativeRBFSolver::solve(dna::ArrayView<float> input,dna::ArrayView<float> intermediateWeights,dna::ArrayView<float> outputWeights) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488485)

<a id="sym-487973"></a>

## InterpolativeRBFSolver::getCoefficients

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/InterpolativeRBFSolver.h, строка 20 · prototype

```
const Matrix<float> & InterpolativeRBFSolver::getCoefficients() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488487)

<a id="sym-487974"></a>

## RBFSolver::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolver.h, строка 87 · prototype

```
RBFSolver * RBFSolver::create(RBFSolverRecipe recipe,pma::MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0489.md#sym-488489)

<a id="sym-487975"></a>

## RBFSolver::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolver.h, строка 88 · prototype

```
RBFSolver * RBFSolver::create(pma::MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0489.md#sym-488490)

<a id="sym-487976"></a>

## RBFSolver::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolver.h, строка 89 · prototype

```
RBFSolver * RBFSolver::create(RBFSolver * other)
```

[Разбор связанной реализации](symbols-0489.md#sym-488491)

<a id="sym-487977"></a>

## RBFSolver::destroy

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolver.h, строка 91 · prototype

```
void RBFSolver::destroy(RBFSolver * instance)
```

[Разбор связанной реализации](symbols-0489.md#sym-488492)

<a id="sym-487978"></a>

## RBFSolver::~RBFSolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolver.h, строка 94 · prototype

```
RBFSolver::~RBFSolver()
```

Реализация для этой записи пока не установлена.

<a id="sym-487979"></a>

## RBFSolver::getSolverType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolver.h, строка 96 · prototype

```
RBFSolverType RBFSolver::getSolverType() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-487980"></a>

## RBFSolver::solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolver.h, строка 97 · prototype

```
void RBFSolver::solve(dna::ArrayView<float> input,dna::ArrayView<float> intermediateWeights,dna::ArrayView<float> outputWeights) const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-487981"></a>

## RBFSolver::getTarget

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolver.h, строка 100 · prototype

```
dna::ConstArrayView<float> RBFSolver::getTarget(std::uint16_t targetIndex) const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-487982"></a>

## RBFSolver::getTargetCount

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolver.h, строка 101 · prototype

```
std::uint16_t RBFSolver::getTargetCount() const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-487983"></a>

## RBFSolver::getTargetScales

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolver.h, строка 103 · prototype

```
dna::ConstArrayView<float> RBFSolver::getTargetScales() const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-487984"></a>

## RBFSolver::getRadius

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolver.h, строка 104 · prototype

```
float RBFSolver::getRadius() const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-487985"></a>

## RBFSolver::getWeightThreshold

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolver.h, строка 105 · prototype

```
float RBFSolver::getWeightThreshold() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-487986"></a>

## RBFSolver::getDistanceMethod

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolver.h, строка 106 · prototype

```
RBFDistanceMethod RBFSolver::getDistanceMethod() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-487987"></a>

## RBFSolver::getWeightFunction

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolver.h, строка 107 · prototype

```
RBFFunctionType RBFSolver::getWeightFunction() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-487988"></a>

## RBFSolver::getNormalizeMethod

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolver.h, строка 108 · prototype

```
RBFNormalizeMethod RBFSolver::getNormalizeMethod() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-487989"></a>

## RBFSolver::getTwistAxis

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolver.h, строка 109 · prototype

```
TwistAxis RBFSolver::getTwistAxis() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-487990"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolverBase.h, строка 23 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::rbfs)
```

[Разбор связанной реализации](symbols-0489.md#sym-488473)

<a id="sym-487991"></a>

## RBFSolverBase::RBFSolverBase

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolverBase.h, строка 45 · prototype

```
RBFSolverBase::RBFSolverBase(dna::MemoryResource * memRes)
```

Реализация для этой записи пока не установлена.

<a id="sym-487992"></a>

## RBFSolverBase::RBFSolverBase

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolverBase.h, строка 46 · prototype

```
RBFSolverBase::RBFSolverBase(const RBFSolverRecipe & recipe,dna::MemoryResource * memRes)
```

Реализация для этой записи пока не установлена.

<a id="sym-487993"></a>

## RBFSolverBase::~RBFSolverBase

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolverBase.h, строка 48 · prototype

```
RBFSolverBase::~RBFSolverBase()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-487994"></a>

## RBFSolverBase::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolverBase.h, строка 50 · prototype

```
RBFSolverBase & RBFSolverBase::operator =(const RBFSolverBase &)
```

Явное объявление · строки 50–50

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-487995"></a>

## RBFSolverBase::RBFSolverBase

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolverBase.h, строка 51 · prototype

```
RBFSolverBase::RBFSolverBase(const RBFSolverBase &)
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-487996"></a>

## RBFSolverBase::getMemoryResource

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolverBase.h, строка 54 · prototype

```
dna::MemoryResource * RBFSolverBase::getMemoryResource() const
```

Реализация для этой записи пока не установлена.

<a id="sym-487997"></a>

## RBFSolverBase::getTarget

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolverBase.h, строка 56 · prototype

```
dna::ConstArrayView<float> RBFSolverBase::getTarget(std::uint16_t targetIndex) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488523)

<a id="sym-487998"></a>

## RBFSolverBase::getTargetCount

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolverBase.h, строка 57 · prototype

```
std::uint16_t RBFSolverBase::getTargetCount() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488524)

<a id="sym-487999"></a>

## RBFSolverBase::getTargetScales

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolverBase.h, строка 59 · prototype

```
dna::ConstArrayView<float> RBFSolverBase::getTargetScales() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488525)

<a id="sym-488000"></a>

## RBFSolverBase::getRadius

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolverBase.h, строка 60 · prototype

```
float RBFSolverBase::getRadius() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488526)

