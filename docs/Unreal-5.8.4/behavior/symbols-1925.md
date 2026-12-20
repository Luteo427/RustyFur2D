# Записи 1924001–1925000

[По модулям](README.md) · [Предыдущий том](symbols-1924.md) · [Следующий том](symbols-1926.md)

<a id="sym-1924001"></a>

## llvm::ConstantInt::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 106 · function

```
const APInt & llvm::ConstantInt::getValue() const
```

Границы Ctags · строки 106–108

```
107 Возвращает Val
```

<a id="sym-1924002"></a>

## llvm::ConstantInt::getBitWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 111 · function

```
unsigned llvm::ConstantInt::getBitWidth() const
```

Возвращает результат Val.getBitWidth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает Val.getBitWidth()
```

<a id="sym-1924003"></a>

## llvm::ConstantInt::getZExtValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 117 · function

```
uint64_t llvm::ConstantInt::getZExtValue() const
```

Возвращает результат Val.getZExtValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–119

```
118 Возвращает Val.getZExtValue()
```

<a id="sym-1924004"></a>

## llvm::ConstantInt::getSExtValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 125 · function

```
int64_t llvm::ConstantInt::getSExtValue() const
```

Возвращает результат Val.getSExtValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–127

```
126 Возвращает Val.getSExtValue()
```

<a id="sym-1924005"></a>

## llvm::ConstantInt::equalsInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 133 · function

```
bool llvm::ConstantInt::equalsInt(uint64_t V) const
```

Результат определяет оператор == для левого операнда Val и правого операнда V.

AST · строки 133–135

```
134 Возвращает Val == V
```

<a id="sym-1924006"></a>

## llvm::ConstantInt::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 140 · function

```
IntegerType * llvm::ConstantInt::getType() const
```

AST · строки 140–142

```
141 Возвращает cast<IntegerType>(Value::getType())
```

<a id="sym-1924007"></a>

## llvm::ConstantInt::isValueValidForType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 153 · prototype

```
bool llvm::ConstantInt::isValueValidForType(Type * Ty,uint64_t V)
```

Комментарий исходника

```
This static method returns true if the type Ty is big enough to
represent the value V. This can be used to avoid having the get method
assert when V is larger than Ty can represent. Note that there are two
versions of this method, one for unsigned and one for signed integers.
Although ConstantInt canonicalizes everything to an unsigned integer,
the signed version avoids callers having to convert a signed quantity
to the appropriate unsigned type before calling the method.
@returns true if V is a valid value for type Ty
@brief Determine if the value is in range for the given type.
```

<a id="sym-1924008"></a>

## llvm::ConstantInt::isValueValidForType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 154 · prototype

```
bool llvm::ConstantInt::isValueValidForType(Type * Ty,int64_t V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924009"></a>

## llvm::ConstantInt::isNegative

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 156 · function

```
bool llvm::ConstantInt::isNegative() const
```

Возвращает результат Val.isNegative без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает Val.isNegative()
```

<a id="sym-1924010"></a>

## llvm::ConstantInt::isZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 161 · function

```
bool llvm::ConstantInt::isZero() const
```

Результат определяет оператор == для левого операнда Val и правого операнда 0.

AST · строки 161–163

```
162 Возвращает Val == 0
```

<a id="sym-1924011"></a>

## llvm::ConstantInt::isOne

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 169 · function

```
bool llvm::ConstantInt::isOne() const
```

Результат определяет оператор == для левого операнда Val и правого операнда 1.

AST · строки 169–171

```
170 Возвращает Val == 1
```

<a id="sym-1924012"></a>

## llvm::ConstantInt::isMinusOne

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 177 · function

```
bool llvm::ConstantInt::isMinusOne() const
```

Возвращает результат Val.isAllOnesValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–179

```
178 Возвращает Val.isAllOnesValue()
```

<a id="sym-1924013"></a>

## llvm::ConstantInt::isMaxValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 186 · function

```
bool llvm::ConstantInt::isMaxValue(bool isSigned) const
```

AST · строки 186–191

```
187 Если (isSigned)
188   Возвращает Val.isMaxSignedValue()
189 Иначе
190   Возвращает Val.isMaxValue()
```

<a id="sym-1924014"></a>

## llvm::ConstantInt::isMinValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 198 · function

```
bool llvm::ConstantInt::isMinValue(bool isSigned) const
```

AST · строки 198–203

```
199 Если (isSigned)
200   Возвращает Val.isMinSignedValue()
201 Иначе
202   Возвращает Val.isMinValue()
```

<a id="sym-1924015"></a>

## llvm::ConstantInt::uge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 210 · function

```
bool llvm::ConstantInt::uge(uint64_t Num) const
```

AST · строки 210–212

```
211 Возвращает Val.getActiveBits() > 64 || Val.getZExtValue() >= Num
```

<a id="sym-1924016"></a>

## llvm::ConstantInt::getLimitedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 219 · function

```
uint64_t llvm::ConstantInt::getLimitedValue(uint64_t Limit=~0ULL) const
```

Возвращает результат Val.getLimitedValue с аргументами Limit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–221

```
220 Возвращает Val.getLimitedValue(Limit)
```

<a id="sym-1924017"></a>

## llvm::ConstantInt::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 224 · function

```
bool llvm::ConstantInt::classof(const Value * V)
```

AST · строки 224–226

```
225 Возвращает V->getValueID() == ConstantIntVal
```

<a id="sym-1924018"></a>

## llvm::ConstantFP::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 235 · prototype

```
void llvm::ConstantFP::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1924019"></a>

## llvm::ConstantFP::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 236 · prototype

```
void * llvm::ConstantFP::operator new(size_t,unsigned)
```

Явное объявление · строки 236–236

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924020"></a>

## llvm::ConstantFP::ConstantFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 237 · prototype

```
llvm::ConstantFP::ConstantFP(const ConstantFP &)
```

Явное объявление · строки 237–237

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924021"></a>

## llvm::ConstantFP::destroyConstantImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 241 · prototype

```
void llvm::ConstantFP::destroyConstantImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1924022"></a>

## llvm::ConstantFP::handleOperandChangeImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 242 · prototype

```
Value * llvm::ConstantFP::handleOperandChangeImpl(Value * From,Value * To,Use * U)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924023"></a>

## llvm::ConstantFP::ConstantFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 245 · prototype

```
llvm::ConstantFP::ConstantFP(Type * Ty,const APFloat & V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924024"></a>

## llvm::ConstantFP::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 248 · function

```
void * llvm::ConstantFP::operator new(size_t s)
```

AST · строки 248–250

```
249 Возвращает User::operator new(s, 0)
```

<a id="sym-1924025"></a>

## llvm::ConstantFP::getZeroValueForNegation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 255 · prototype

```
Constant * llvm::ConstantFP::getZeroValueForNegation(Type * Ty)
```

Комментарий исходника

```
Floating point negation must be implemented with f(x) = -0.0 - x. This
method returns the negative zero constant for floating point or vector
floating point types; for all other types, it returns the null value.
```

<a id="sym-1924026"></a>

## llvm::ConstantFP::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 261 · prototype

```
Constant * llvm::ConstantFP::get(Type * Ty,double V)
```

Комментарий исходника

```
get() - This returns a ConstantFP, or a vector containing a splat of a
ConstantFP, for the specified value in the specified type.  This should
only be used for simple constant values like 2.0/1.0 etc, that are
known-valid both as host double and as the target format.
```

<a id="sym-1924027"></a>

## llvm::ConstantFP::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 262 · prototype

```
Constant * llvm::ConstantFP::get(Type * Ty,StringRef Str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924028"></a>

## llvm::ConstantFP::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 263 · prototype

```
ConstantFP * llvm::ConstantFP::get(LLVMContext & Context,const APFloat & V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924029"></a>

## llvm::ConstantFP::getNaN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 264 · prototype

```
Constant * llvm::ConstantFP::getNaN(Type * Ty,bool Negative=false,unsigned type=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924030"></a>

## llvm::ConstantFP::getNegativeZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 265 · prototype

```
Constant * llvm::ConstantFP::getNegativeZero(Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924031"></a>

## llvm::ConstantFP::getInfinity

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 266 · prototype

```
Constant * llvm::ConstantFP::getInfinity(Type * Ty,bool Negative=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924032"></a>

## llvm::ConstantFP::isValueValidForType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 269 · prototype

```
bool llvm::ConstantFP::isValueValidForType(Type * Ty,const APFloat & V)
```

Комментарий исходника

```
isValueValidForType - return true if Ty is big enough to represent V.
```

<a id="sym-1924033"></a>

## llvm::ConstantFP::getValueAPF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 270 · function

```
const APFloat & llvm::ConstantFP::getValueAPF() const
```

Границы Ctags · строки 270–270

```
270 Возвращает Val
```

<a id="sym-1924034"></a>

## llvm::ConstantFP::isZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 273 · function

```
bool llvm::ConstantFP::isZero() const
```

Возвращает результат Val.isZero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–273

```
273 Возвращает Val.isZero()
```

<a id="sym-1924035"></a>

## llvm::ConstantFP::isNegative

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 276 · function

```
bool llvm::ConstantFP::isNegative() const
```

Возвращает результат Val.isNegative без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–276

```
276 Возвращает Val.isNegative()
```

<a id="sym-1924036"></a>

## llvm::ConstantFP::isInfinity

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 279 · function

```
bool llvm::ConstantFP::isInfinity() const
```

Возвращает результат Val.isInfinity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–279

```
279 Возвращает Val.isInfinity()
```

<a id="sym-1924037"></a>

## llvm::ConstantFP::isNaN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 282 · function

```
bool llvm::ConstantFP::isNaN() const
```

Возвращает результат Val.isNaN без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–282

```
282 Возвращает Val.isNaN()
```

<a id="sym-1924038"></a>

## llvm::ConstantFP::isExactlyValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 290 · prototype

```
bool llvm::ConstantFP::isExactlyValue(const APFloat & V) const
```

Комментарий исходника

```
isExactlyValue - We don't rely on operator== working on double values, as
it returns true for things that are clearly not equal, like -0.0 and 0.0.
As such, this method can be used to do an exact bit-for-bit comparison of
two floating point values.  The version with a double operand is retained
because it's so convenient to write isExactlyValue(2.0), but please use
it only for simple constants.
```

<a id="sym-1924039"></a>

## llvm::ConstantFP::isExactlyValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 292 · function

```
bool llvm::ConstantFP::isExactlyValue(double V) const
```

AST · строки 292–297

```
293 Объявляет — bool ignored;
294 Объявляет — APFloat FV(V);
295 Вызывает FV.convert(Val.getSemantics(), APFloat::rmNearestTiesToEven, &ignored)
296 Возвращает isExactlyValue(FV)
```

<a id="sym-1924040"></a>

## llvm::ConstantFP::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 299 · function

```
bool llvm::ConstantFP::classof(const Value * V)
```

AST · строки 299–301

```
300 Возвращает V->getValueID() == ConstantFPVal
```

<a id="sym-1924041"></a>

## llvm::ConstantAggregateZero::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 308 · prototype

```
void * llvm::ConstantAggregateZero::operator new(size_t,unsigned)
```

Явное объявление · строки 308–308

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924042"></a>

## llvm::ConstantAggregateZero::ConstantAggregateZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 309 · prototype

```
llvm::ConstantAggregateZero::ConstantAggregateZero(const ConstantAggregateZero &)
```

Явное объявление · строки 309–309

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924043"></a>

## llvm::ConstantAggregateZero::destroyConstantImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 312 · prototype

```
void llvm::ConstantAggregateZero::destroyConstantImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1924044"></a>

## llvm::ConstantAggregateZero::handleOperandChangeImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 313 · prototype

```
Value * llvm::ConstantAggregateZero::handleOperandChangeImpl(Value * From,Value * To,Use * U)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924045"></a>

## llvm::ConstantAggregateZero::ConstantAggregateZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 316 · function

```
llvm::ConstantAggregateZero::ConstantAggregateZero(Type * ty)
```

AST · строки 316–317

```
317 Инициализирует — : Constant(ty, ConstantAggregateZeroVal, nullptr, 0)
317 Пустое тело функции.
```

<a id="sym-1924046"></a>

## llvm::ConstantAggregateZero::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 320 · function

```
void * llvm::ConstantAggregateZero::operator new(size_t s)
```

AST · строки 320–322

```
321 Возвращает User::operator new(s, 0)
```

<a id="sym-1924047"></a>

## llvm::ConstantAggregateZero::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 324 · prototype

```
ConstantAggregateZero * llvm::ConstantAggregateZero::get(Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924048"></a>

## llvm::ConstantAggregateZero::getSequentialElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 328 · prototype

```
Constant * llvm::ConstantAggregateZero::getSequentialElement() const
```

Комментарий исходника

```
getSequentialElement - If this CAZ has array or vector type, return a zero
with the right element type.
```

<a id="sym-1924049"></a>

## llvm::ConstantAggregateZero::getStructElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 332 · prototype

```
Constant * llvm::ConstantAggregateZero::getStructElement(unsigned Elt) const
```

Комментарий исходника

```
getStructElement - If this CAZ has struct type, return a zero with the
right element type for the specified element.
```

<a id="sym-1924050"></a>

## llvm::ConstantAggregateZero::getElementValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 336 · prototype

```
Constant * llvm::ConstantAggregateZero::getElementValue(Constant * C) const
```

Комментарий исходника

```
getElementValue - Return a zero of the right value for the specified GEP
index.
```

<a id="sym-1924051"></a>

## llvm::ConstantAggregateZero::getElementValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 340 · prototype

```
Constant * llvm::ConstantAggregateZero::getElementValue(unsigned Idx) const
```

Комментарий исходника

```
getElementValue - Return a zero of the right value for the specified GEP
index.
```

<a id="sym-1924052"></a>

## llvm::ConstantAggregateZero::getNumElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 343 · prototype

```
unsigned llvm::ConstantAggregateZero::getNumElements() const
```

Комментарий исходника

```
\brief Return the number of elements in the array, vector, or struct.
```

<a id="sym-1924053"></a>

## llvm::ConstantAggregateZero::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 347 · function

```
bool llvm::ConstantAggregateZero::classof(const Value * V)
```

AST · строки 347–349

```
348 Возвращает V->getValueID() == ConstantAggregateZeroVal
```

<a id="sym-1924054"></a>

## llvm::ConstantArray::ConstantArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 358 · prototype

```
llvm::ConstantArray::ConstantArray(const ConstantArray &)
```

Явное объявление · строки 358–358

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924055"></a>

## llvm::ConstantArray::destroyConstantImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 361 · prototype

```
void llvm::ConstantArray::destroyConstantImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1924056"></a>

## llvm::ConstantArray::handleOperandChangeImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 362 · prototype

```
Value * llvm::ConstantArray::handleOperandChangeImpl(Value * From,Value * To,Use * U)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924057"></a>

## llvm::ConstantArray::ConstantArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 365 · prototype

```
llvm::ConstantArray::ConstantArray(ArrayType * T,ArrayRef<Constant * > Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924058"></a>

## llvm::ConstantArray::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 368 · prototype

```
Constant * llvm::ConstantArray::get(ArrayType * T,ArrayRef<Constant * > V)
```

Комментарий исходника

```
ConstantArray accessors
```

<a id="sym-1924059"></a>

## llvm::ConstantArray::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 371 · prototype

```
Constant * llvm::ConstantArray::getImpl(ArrayType * T,ArrayRef<Constant * > V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924060"></a>

## llvm::ConstantArray::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 375 · prototype

```
llvm::ConstantArray::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Constant)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Transparently provide more efficient getOperand methods.
```

<a id="sym-1924061"></a>

## llvm::ConstantArray::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 380 · function

```
ArrayType * llvm::ConstantArray::getType() const
```

AST · строки 380–382

```
381 Возвращает cast<ArrayType>(Value::getType())
```

<a id="sym-1924062"></a>

## llvm::ConstantArray::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 385 · function

```
bool llvm::ConstantArray::classof(const Value * V)
```

AST · строки 385–387

```
386 Возвращает V->getValueID() == ConstantArrayVal
```

<a id="sym-1924063"></a>

## llvm::ConstantStruct::ConstantStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 402 · prototype

```
llvm::ConstantStruct::ConstantStruct(const ConstantStruct &)
```

Явное объявление · строки 402–402

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924064"></a>

## llvm::ConstantStruct::destroyConstantImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 405 · prototype

```
void llvm::ConstantStruct::destroyConstantImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1924065"></a>

## llvm::ConstantStruct::handleOperandChangeImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 406 · prototype

```
Value * llvm::ConstantStruct::handleOperandChangeImpl(Value * From,Value * To,Use * U)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924066"></a>

## llvm::ConstantStruct::ConstantStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 409 · prototype

```
llvm::ConstantStruct::ConstantStruct(StructType * T,ArrayRef<Constant * > Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924067"></a>

## llvm::ConstantStruct::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 412 · prototype

```
Constant * llvm::ConstantStruct::get(StructType * T,ArrayRef<Constant * > V)
```

Употребления имени в той же области · [строка 419](symbols-1925.md#sym-1924069) · [строка 423](symbols-1925.md#sym-1924070)

Комментарий исходника

```
ConstantStruct accessors
```

<a id="sym-1924068"></a>

## llvm::ConstantStruct::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 413 · prototype

```
Constant * llvm::ConstantStruct::get(StructType * T,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 419](symbols-1925.md#sym-1924069) · [строка 423](symbols-1925.md#sym-1924070)

<a id="sym-1924069"></a>

## llvm::ConstantStruct::getAnon

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 418 · function

```
Constant * llvm::ConstantStruct::getAnon(ArrayRef<Constant * > V,bool Packed=false)
```

AST · строки 418–420

```
419 Возвращает get(getTypeForElements(V, Packed), V)
```

<a id="sym-1924070"></a>

## llvm::ConstantStruct::getAnon

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 421 · function

```
Constant * llvm::ConstantStruct::getAnon(LLVMContext & Ctx,ArrayRef<Constant * > V,bool Packed=false)
```

AST · строки 421–424

```
423 Возвращает get(getTypeForElements(Ctx, V, Packed), V)
```

<a id="sym-1924071"></a>

## llvm::ConstantStruct::getTypeForElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 428 · prototype

```
StructType * llvm::ConstantStruct::getTypeForElements(ArrayRef<Constant * > V,bool Packed=false)
```

Комментарий исходника

```
getTypeForElements - Return an anonymous struct type to use for a constant
with the specified set of elements.  The list must not be empty.
```

<a id="sym-1924072"></a>

## llvm::ConstantStruct::getTypeForElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 431 · prototype

```
StructType * llvm::ConstantStruct::getTypeForElements(LLVMContext & Ctx,ArrayRef<Constant * > V,bool Packed=false)
```

Комментарий исходника

```
getTypeForElements - This version of the method allows an empty list.
```

<a id="sym-1924073"></a>

## llvm::ConstantStruct::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 436 · prototype

```
llvm::ConstantStruct::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Constant)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Transparently provide more efficient getOperand methods.
```

<a id="sym-1924074"></a>

## llvm::ConstantStruct::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 440 · function

```
StructType * llvm::ConstantStruct::getType() const
```

AST · строки 440–442

```
441 Возвращает cast<StructType>(Value::getType())
```

<a id="sym-1924075"></a>

## llvm::ConstantStruct::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 445 · function

```
bool llvm::ConstantStruct::classof(const Value * V)
```

AST · строки 445–447

```
446 Возвращает V->getValueID() == ConstantStructVal
```

<a id="sym-1924076"></a>

## llvm::ConstantVector::ConstantVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 463 · prototype

```
llvm::ConstantVector::ConstantVector(const ConstantVector &)
```

Явное объявление · строки 463–463

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924077"></a>

## llvm::ConstantVector::destroyConstantImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 466 · prototype

```
void llvm::ConstantVector::destroyConstantImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1924078"></a>

## llvm::ConstantVector::handleOperandChangeImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 467 · prototype

```
Value * llvm::ConstantVector::handleOperandChangeImpl(Value * From,Value * To,Use * U)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924079"></a>

## llvm::ConstantVector::ConstantVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 470 · prototype

```
llvm::ConstantVector::ConstantVector(VectorType * T,ArrayRef<Constant * > Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924080"></a>

## llvm::ConstantVector::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 473 · prototype

```
Constant * llvm::ConstantVector::get(ArrayRef<Constant * > V)
```

Комментарий исходника

```
ConstantVector accessors
```

<a id="sym-1924081"></a>

## llvm::ConstantVector::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 476 · prototype

```
Constant * llvm::ConstantVector::getImpl(ArrayRef<Constant * > V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924082"></a>

## llvm::ConstantVector::getSplat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 481 · prototype

```
Constant * llvm::ConstantVector::getSplat(unsigned NumElts,Constant * Elt)
```

Комментарий исходника

```
getSplat - Return a ConstantVector with the specified constant in each
element.
```

<a id="sym-1924083"></a>

## llvm::ConstantVector::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 484 · prototype

```
llvm::ConstantVector::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Constant)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Transparently provide more efficient getOperand methods.
```

<a id="sym-1924084"></a>

## llvm::ConstantVector::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 489 · function

```
VectorType * llvm::ConstantVector::getType() const
```

AST · строки 489–491

```
490 Возвращает cast<VectorType>(Value::getType())
```

<a id="sym-1924085"></a>

## llvm::ConstantVector::getSplatValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 495 · prototype

```
Constant * llvm::ConstantVector::getSplatValue() const
```

Комментарий исходника

```
getSplatValue - If this is a splat constant, meaning that all of the
elements have the same value, return that value. Otherwise return NULL.
```

<a id="sym-1924086"></a>

## llvm::ConstantVector::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 498 · function

```
bool llvm::ConstantVector::classof(const Value * V)
```

AST · строки 498–500

```
499 Возвращает V->getValueID() == ConstantVectorVal
```

<a id="sym-1924087"></a>

## llvm::ConstantPointerNull::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 514 · prototype

```
void * llvm::ConstantPointerNull::operator new(size_t,unsigned)
```

Явное объявление · строки 514–514

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924088"></a>

## llvm::ConstantPointerNull::ConstantPointerNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 515 · prototype

```
llvm::ConstantPointerNull::ConstantPointerNull(const ConstantPointerNull &)
```

Явное объявление · строки 515–515

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924089"></a>

## llvm::ConstantPointerNull::destroyConstantImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 518 · prototype

```
void llvm::ConstantPointerNull::destroyConstantImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1924090"></a>

## llvm::ConstantPointerNull::handleOperandChangeImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 519 · prototype

```
Value * llvm::ConstantPointerNull::handleOperandChangeImpl(Value * From,Value * To,Use * U)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924091"></a>

## llvm::ConstantPointerNull::ConstantPointerNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 522 · function

```
llvm::ConstantPointerNull::ConstantPointerNull(PointerType * T)
```

AST · строки 522–524

```
523 Инициализирует — : Constant(T, Value::ConstantPointerNullVal, nullptr, 0)
524 Пустое тело функции.
```

<a id="sym-1924092"></a>

## llvm::ConstantPointerNull::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 528 · function

```
void * llvm::ConstantPointerNull::operator new(size_t s)
```

AST · строки 528–530

```
529 Возвращает User::operator new(s, 0)
```

<a id="sym-1924093"></a>

## llvm::ConstantPointerNull::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 533 · prototype

```
ConstantPointerNull * llvm::ConstantPointerNull::get(PointerType * T)
```

Комментарий исходника

```
get() - Static factory methods - Return objects of the specified value
```

<a id="sym-1924094"></a>

## llvm::ConstantPointerNull::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 538 · function

```
PointerType * llvm::ConstantPointerNull::getType() const
```

AST · строки 538–540

```
539 Возвращает cast<PointerType>(Value::getType())
```

<a id="sym-1924095"></a>

## llvm::ConstantPointerNull::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 543 · function

```
bool llvm::ConstantPointerNull::classof(const Value * V)
```

AST · строки 543–545

```
544 Возвращает V->getValueID() == ConstantPointerNullVal
```

<a id="sym-1924096"></a>

## llvm::ConstantDataSequential::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 568 · prototype

```
void * llvm::ConstantDataSequential::operator new(size_t,unsigned)
```

Явное объявление · строки 568–568

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924097"></a>

## llvm::ConstantDataSequential::ConstantDataSequential

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 569 · prototype

```
llvm::ConstantDataSequential::ConstantDataSequential(const ConstantDataSequential &)
```

Явное объявление · строки 569–569

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924098"></a>

## llvm::ConstantDataSequential::destroyConstantImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 572 · prototype

```
void llvm::ConstantDataSequential::destroyConstantImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1924099"></a>

## llvm::ConstantDataSequential::handleOperandChangeImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 573 · prototype

```
Value * llvm::ConstantDataSequential::handleOperandChangeImpl(Value * From,Value * To,Use * U)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924100"></a>

## llvm::ConstantDataSequential::ConstantDataSequential

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 576 · function

```
llvm::ConstantDataSequential::ConstantDataSequential(Type * ty,ValueTy VT,const char * Data)
```

AST · строки 576–577

```
577 Инициализирует — : Constant(ty, VT, nullptr, 0), DataElements(Data), Next(nullptr)
577 Пустое тело функции.
```

<a id="sym-1924101"></a>

## llvm::ConstantDataSequential::~ConstantDataSequential

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 578 · function

```
llvm::ConstantDataSequential::~ConstantDataSequential()
```

AST · строки 578–578

```
578 Операция — delete Next
```

<a id="sym-1924102"></a>

## llvm::ConstantDataSequential::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 580 · prototype

```
Constant * llvm::ConstantDataSequential::getImpl(StringRef Bytes,Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924103"></a>

## llvm::ConstantDataSequential::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 584 · function

```
void * llvm::ConstantDataSequential::operator new(size_t s)
```

AST · строки 584–586

```
585 Возвращает User::operator new(s, 0)
```

<a id="sym-1924104"></a>

## llvm::ConstantDataSequential::isElementTypeCompatible

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 593 · prototype

```
bool llvm::ConstantDataSequential::isElementTypeCompatible(const Type * Ty)
```

Комментарий исходника

```
isElementTypeCompatible - Return true if a ConstantDataSequential can be
formed with a vector or array of the specified element type.
ConstantDataArray only works with normal float and int types that are
stored densely in memory, not with things like i42 or x86_f80.
```

<a id="sym-1924105"></a>

## llvm::ConstantDataSequential::getElementAsInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 597 · prototype

```
uint64_t llvm::ConstantDataSequential::getElementAsInteger(unsigned i) const
```

Комментарий исходника

```
getElementAsInteger - If this is a sequential container of integers (of
any size), return the specified element in the low bits of a uint64_t.
```

<a id="sym-1924106"></a>

## llvm::ConstantDataSequential::getElementAsAPFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 601 · prototype

```
APFloat llvm::ConstantDataSequential::getElementAsAPFloat(unsigned i) const
```

Комментарий исходника

```
getElementAsAPFloat - If this is a sequential container of floating point
type, return the specified element as an APFloat.
```

<a id="sym-1924107"></a>

## llvm::ConstantDataSequential::getElementAsFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 605 · prototype

```
float llvm::ConstantDataSequential::getElementAsFloat(unsigned i) const
```

Комментарий исходника

```
getElementAsFloat - If this is an sequential container of floats, return
the specified element as a float.
```

<a id="sym-1924108"></a>

## llvm::ConstantDataSequential::getElementAsDouble

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 609 · prototype

```
double llvm::ConstantDataSequential::getElementAsDouble(unsigned i) const
```

Комментарий исходника

```
getElementAsDouble - If this is an sequential container of doubles, return
the specified element as a double.
```

<a id="sym-1924109"></a>

## llvm::ConstantDataSequential::getElementAsConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 614 · prototype

```
Constant * llvm::ConstantDataSequential::getElementAsConstant(unsigned i) const
```

Комментарий исходника

```
getElementAsConstant - Return a Constant for a specified index's element.
Note that this has to compute a new constant to return, so it isn't as
efficient as getElementAsInteger/Float/Double.
```

<a id="sym-1924110"></a>

## llvm::ConstantDataSequential::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 619 · function

```
SequentialType * llvm::ConstantDataSequential::getType() const
```

AST · строки 619–621

```
620 Возвращает cast<SequentialType>(Value::getType())
```

<a id="sym-1924111"></a>

## llvm::ConstantDataSequential::getElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 624 · prototype

```
Type * llvm::ConstantDataSequential::getElementType() const
```

Комментарий исходника

```
getElementType - Return the element type of the array/vector.
```

<a id="sym-1924112"></a>

## llvm::ConstantDataSequential::getNumElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 627 · prototype

```
unsigned llvm::ConstantDataSequential::getNumElements() const
```

Комментарий исходника

```
getNumElements - Return the number of elements in the array or vector.
```

<a id="sym-1924113"></a>

## llvm::ConstantDataSequential::getElementByteSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 632 · prototype

```
uint64_t llvm::ConstantDataSequential::getElementByteSize() const
```

Комментарий исходника

```
getElementByteSize - Return the size (in bytes) of each element in the
array/vector.  The size of the elements is known to be a multiple of one
byte.
```

<a id="sym-1924114"></a>

## llvm::ConstantDataSequential::isString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 636 · prototype

```
bool llvm::ConstantDataSequential::isString() const
```

Комментарий исходника

```
isString - This method returns true if this is an array of i8.
```

<a id="sym-1924115"></a>

## llvm::ConstantDataSequential::isCString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 640 · prototype

```
bool llvm::ConstantDataSequential::isCString() const
```

Комментарий исходника

```
isCString - This method returns true if the array "isString", ends with a
nul byte, and does not contains any other nul bytes.
```

<a id="sym-1924116"></a>

## llvm::ConstantDataSequential::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 645 · function

```
StringRef llvm::ConstantDataSequential::getAsString() const
```

AST · строки 645–648

```
646 Вызывает assert(isString() && "Not a string")
647 Возвращает getRawDataValues()
```

<a id="sym-1924117"></a>

## llvm::ConstantDataSequential::getAsCString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 654 · function

```
StringRef llvm::ConstantDataSequential::getAsCString() const
```

AST · строки 654–658

```
655 Вызывает assert(isCString() && "Isn't a C string")
656 Объявляет — StringRef Str = getAsString();
657 Возвращает Str.substr(0, Str.size()-1)
```

<a id="sym-1924118"></a>

## llvm::ConstantDataSequential::getRawDataValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 663 · prototype

```
StringRef llvm::ConstantDataSequential::getRawDataValues() const
```

Комментарий исходника

```
getRawDataValues - Return the raw, underlying, bytes of this data.  Note
that this is an extremely tricky thing to work with, as it exposes the
host endianness of the data elements.
```

<a id="sym-1924119"></a>

## llvm::ConstantDataSequential::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 667 · function

```
bool llvm::ConstantDataSequential::classof(const Value * V)
```

AST · строки 667–670

```
668 Возвращает V->getValueID() == ConstantDataArrayVal || V->getValueID() == ConstantDataVectorVal
```

<a id="sym-1924120"></a>

## llvm::ConstantDataSequential::getElementPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 672 · prototype

```
const char * llvm::ConstantDataSequential::getElementPointer(unsigned Elt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1924121"></a>

## llvm::ConstantDataArray::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 682 · prototype

```
void * llvm::ConstantDataArray::operator new(size_t,unsigned)
```

Явное объявление · строки 682–682

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924122"></a>

## llvm::ConstantDataArray::ConstantDataArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 683 · prototype

```
llvm::ConstantDataArray::ConstantDataArray(const ConstantDataArray &)
```

Явное объявление · строки 683–683

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924123"></a>

## llvm::ConstantDataArray::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 684 · prototype

```
void llvm::ConstantDataArray::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1924124"></a>

## llvm::ConstantDataArray::ConstantDataArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 686 · function

```
llvm::ConstantDataArray::ConstantDataArray(Type * ty,const char * Data)
```

AST · строки 686–687

```
687 Инициализирует — : ConstantDataSequential(ty, ConstantDataArrayVal, Data)
687 Пустое тело функции.
```

<a id="sym-1924125"></a>

## llvm::ConstantDataArray::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 690 · function

```
void * llvm::ConstantDataArray::operator new(size_t s)
```

AST · строки 690–692

```
691 Возвращает User::operator new(s, 0)
```

<a id="sym-1924126"></a>

## llvm::ConstantDataArray::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 698 · prototype

```
Constant * llvm::ConstantDataArray::get(LLVMContext & Context,ArrayRef<uint8_t> Elts)
```

Комментарий исходника

```
get() constructors - Return a constant with array type with an element
count and element type matching the ArrayRef passed in.  Note that this
can return a ConstantAggregateZero object.
```

<a id="sym-1924127"></a>

## llvm::ConstantDataArray::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 699 · prototype

```
Constant * llvm::ConstantDataArray::get(LLVMContext & Context,ArrayRef<uint16_t> Elts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924128"></a>

## llvm::ConstantDataArray::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 700 · prototype

```
Constant * llvm::ConstantDataArray::get(LLVMContext & Context,ArrayRef<uint32_t> Elts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924129"></a>

## llvm::ConstantDataArray::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 701 · prototype

```
Constant * llvm::ConstantDataArray::get(LLVMContext & Context,ArrayRef<uint64_t> Elts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924130"></a>

## llvm::ConstantDataArray::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 702 · prototype

```
Constant * llvm::ConstantDataArray::get(LLVMContext & Context,ArrayRef<float> Elts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924131"></a>

## llvm::ConstantDataArray::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 703 · prototype

```
Constant * llvm::ConstantDataArray::get(LLVMContext & Context,ArrayRef<double> Elts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924132"></a>

## llvm::ConstantDataArray::getFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 710 · prototype

```
Constant * llvm::ConstantDataArray::getFP(LLVMContext & Context,ArrayRef<uint16_t> Elts)
```

Комментарий исходника

```
getFP() constructors - Return a constant with array type with an element
count and element type of float with precision matching the number of
bits in the ArrayRef passed in. (i.e. half for 16bits, float for 32bits,
double for 64bits) Note that this can return a ConstantAggregateZero
object.
```

<a id="sym-1924133"></a>

## llvm::ConstantDataArray::getFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 711 · prototype

```
Constant * llvm::ConstantDataArray::getFP(LLVMContext & Context,ArrayRef<uint32_t> Elts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924134"></a>

## llvm::ConstantDataArray::getFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 712 · prototype

```
Constant * llvm::ConstantDataArray::getFP(LLVMContext & Context,ArrayRef<uint64_t> Elts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924135"></a>

## llvm::ConstantDataArray::getString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 719 · prototype

```
Constant * llvm::ConstantDataArray::getString(LLVMContext & Context,StringRef Initializer,bool AddNull=true)
```

Комментарий исходника

```
getString - This method constructs a CDS and initializes it with a text
string. The default behavior (AddNull==true) causes a null terminator to
be placed at the end of the array (increasing the length of the string by
one more than the StringRef would normally indicate.  Pass AddNull=false
to disable this behavior.
```

<a id="sym-1924136"></a>

## llvm::ConstantDataArray::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 725 · function

```
ArrayType * llvm::ConstantDataArray::getType() const
```

AST · строки 725–727

```
726 Возвращает cast<ArrayType>(Value::getType())
```

<a id="sym-1924137"></a>

## llvm::ConstantDataArray::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 731 · function

```
bool llvm::ConstantDataArray::classof(const Value * V)
```

AST · строки 731–733

```
732 Возвращает V->getValueID() == ConstantDataArrayVal
```

<a id="sym-1924138"></a>

## llvm::ConstantDataVector::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 743 · prototype

```
void * llvm::ConstantDataVector::operator new(size_t,unsigned)
```

Явное объявление · строки 743–743

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924139"></a>

## llvm::ConstantDataVector::ConstantDataVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 744 · prototype

```
llvm::ConstantDataVector::ConstantDataVector(const ConstantDataVector &)
```

Явное объявление · строки 744–744

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924140"></a>

## llvm::ConstantDataVector::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 745 · prototype

```
void llvm::ConstantDataVector::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1924141"></a>

## llvm::ConstantDataVector::ConstantDataVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 747 · function

```
llvm::ConstantDataVector::ConstantDataVector(Type * ty,const char * Data)
```

AST · строки 747–748

```
748 Инициализирует — : ConstantDataSequential(ty, ConstantDataVectorVal, Data)
748 Пустое тело функции.
```

<a id="sym-1924142"></a>

## llvm::ConstantDataVector::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 751 · function

```
void * llvm::ConstantDataVector::operator new(size_t s)
```

AST · строки 751–753

```
752 Возвращает User::operator new(s, 0)
```

<a id="sym-1924143"></a>

## llvm::ConstantDataVector::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 759 · prototype

```
Constant * llvm::ConstantDataVector::get(LLVMContext & Context,ArrayRef<uint8_t> Elts)
```

Комментарий исходника

```
get() constructors - Return a constant with vector type with an element
count and element type matching the ArrayRef passed in.  Note that this
can return a ConstantAggregateZero object.
```

<a id="sym-1924144"></a>

## llvm::ConstantDataVector::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 760 · prototype

```
Constant * llvm::ConstantDataVector::get(LLVMContext & Context,ArrayRef<uint16_t> Elts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924145"></a>

## llvm::ConstantDataVector::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 761 · prototype

```
Constant * llvm::ConstantDataVector::get(LLVMContext & Context,ArrayRef<uint32_t> Elts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924146"></a>

## llvm::ConstantDataVector::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 762 · prototype

```
Constant * llvm::ConstantDataVector::get(LLVMContext & Context,ArrayRef<uint64_t> Elts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924147"></a>

## llvm::ConstantDataVector::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 763 · prototype

```
Constant * llvm::ConstantDataVector::get(LLVMContext & Context,ArrayRef<float> Elts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924148"></a>

## llvm::ConstantDataVector::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 764 · prototype

```
Constant * llvm::ConstantDataVector::get(LLVMContext & Context,ArrayRef<double> Elts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924149"></a>

## llvm::ConstantDataVector::getFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 771 · prototype

```
Constant * llvm::ConstantDataVector::getFP(LLVMContext & Context,ArrayRef<uint16_t> Elts)
```

Комментарий исходника

```
getFP() constructors - Return a constant with vector type with an element
count and element type of float with the precision matching the number of
bits in the ArrayRef passed in.  (i.e. half for 16bits, float for 32bits,
double for 64bits) Note that this can return a ConstantAggregateZero
object.
```

<a id="sym-1924150"></a>

## llvm::ConstantDataVector::getFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 772 · prototype

```
Constant * llvm::ConstantDataVector::getFP(LLVMContext & Context,ArrayRef<uint32_t> Elts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924151"></a>

## llvm::ConstantDataVector::getFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 773 · prototype

```
Constant * llvm::ConstantDataVector::getFP(LLVMContext & Context,ArrayRef<uint64_t> Elts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924152"></a>

## llvm::ConstantDataVector::getSplat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 778 · prototype

```
Constant * llvm::ConstantDataVector::getSplat(unsigned NumElts,Constant * Elt)
```

Комментарий исходника

```
getSplat - Return a ConstantVector with the specified constant in each
element.  The specified constant has to be a of a compatible type (i8/i16/
i32/i64/float/double) and must be a ConstantFP or ConstantInt.
```

<a id="sym-1924153"></a>

## llvm::ConstantDataVector::getSplatValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 782 · prototype

```
Constant * llvm::ConstantDataVector::getSplatValue() const
```

Комментарий исходника

```
getSplatValue - If this is a splat constant, meaning that all of the
elements have the same value, return that value. Otherwise return NULL.
```

<a id="sym-1924154"></a>

## llvm::ConstantDataVector::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 787 · function

```
VectorType * llvm::ConstantDataVector::getType() const
```

AST · строки 787–789

```
788 Возвращает cast<VectorType>(Value::getType())
```

<a id="sym-1924155"></a>

## llvm::ConstantDataVector::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 793 · function

```
bool llvm::ConstantDataVector::classof(const Value * V)
```

AST · строки 793–795

```
794 Возвращает V->getValueID() == ConstantDataVectorVal
```

<a id="sym-1924156"></a>

## llvm::BlockAddress::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 803 · prototype

```
void * llvm::BlockAddress::operator new(size_t,unsigned)
```

Явное объявление · строки 803–803

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924157"></a>

## llvm::BlockAddress::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 804 · function

```
void * llvm::BlockAddress::operator new(size_t s)
```

AST · строки 804–804

```
804 Возвращает User::operator new(s, 2)
```

<a id="sym-1924158"></a>

## llvm::BlockAddress::BlockAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 805 · prototype

```
llvm::BlockAddress::BlockAddress(Function * F,BasicBlock * BB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924159"></a>

## llvm::BlockAddress::destroyConstantImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 808 · prototype

```
void llvm::BlockAddress::destroyConstantImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1924160"></a>

## llvm::BlockAddress::handleOperandChangeImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 809 · prototype

```
Value * llvm::BlockAddress::handleOperandChangeImpl(Value * From,Value * To,Use * U)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924161"></a>

## llvm::BlockAddress::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 813 · prototype

```
BlockAddress * llvm::BlockAddress::get(Function * F,BasicBlock * BB)
```

Комментарий исходника

```
get - Return a BlockAddress for the specified function and basic block.
```

<a id="sym-1924162"></a>

## llvm::BlockAddress::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 817 · prototype

```
BlockAddress * llvm::BlockAddress::get(BasicBlock * BB)
```

Комментарий исходника

```
get - Return a BlockAddress for the specified basic block.  The basic
block must be embedded into a function.
```

<a id="sym-1924163"></a>

## llvm::BlockAddress::lookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 823 · prototype

```
BlockAddress * llvm::BlockAddress::lookup(const BasicBlock * BB)
```

Комментарий исходника

```
\brief Lookup an existing \c BlockAddress constant for the given
BasicBlock.

\returns 0 if \c !BB->hasAddressTaken(), otherwise the \c BlockAddress.
```

<a id="sym-1924164"></a>

## llvm::BlockAddress::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 826 · prototype

```
llvm::BlockAddress::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Transparently provide more efficient getOperand methods.
```

<a id="sym-1924165"></a>

## llvm::BlockAddress::getFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 828 · function

```
Function * llvm::BlockAddress::getFunction() const
```

AST · строки 828–828

```
828 Возвращает (Function*)Op<0>().get()
```

<a id="sym-1924166"></a>

## llvm::BlockAddress::getBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 829 · function

```
BasicBlock * llvm::BlockAddress::getBasicBlock() const
```

AST · строки 829–829

```
829 Возвращает (BasicBlock*)Op<1>().get()
```

<a id="sym-1924167"></a>

## llvm::BlockAddress::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 832 · function

```
bool llvm::BlockAddress::classof(const Value * V)
```

AST · строки 832–834

```
833 Возвращает V->getValueID() == BlockAddressVal
```

<a id="sym-1924168"></a>

## llvm::ConstantExpr::destroyConstantImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 856 · prototype

```
void llvm::ConstantExpr::destroyConstantImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1924169"></a>

## llvm::ConstantExpr::handleOperandChangeImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 857 · prototype

```
Value * llvm::ConstantExpr::handleOperandChangeImpl(Value * From,Value * To,Use * U)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924170"></a>

## llvm::ConstantExpr::ConstantExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 860 · function

```
llvm::ConstantExpr::ConstantExpr(Type * ty,unsigned Opcode,Use * Ops,unsigned NumOps)
```

AST · строки 860–864

```
861 Инициализирует — : Constant(ty, ConstantExprVal, Ops, NumOps)
863 Вызывает setValueSubclassData(Opcode)
```

<a id="sym-1924171"></a>

## llvm::ConstantExpr::getAlignOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 874 · prototype

```
Constant * llvm::ConstantExpr::getAlignOf(Type * Ty)
```

Комментарий исходника

```
getAlignOf constant expr - computes the alignment of a type in a target
independent way (Note: the return type is an i64).
```

<a id="sym-1924172"></a>

## llvm::ConstantExpr::getSizeOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 880 · prototype

```
Constant * llvm::ConstantExpr::getSizeOf(Type * Ty)
```

Комментарий исходника

```
getSizeOf constant expr - computes the (alloc) size of a type (in
address-units, not bits) in a target independent way (Note: the return
type is an i64).
```

<a id="sym-1924173"></a>

## llvm::ConstantExpr::getOffsetOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 885 · prototype

```
Constant * llvm::ConstantExpr::getOffsetOf(StructType * STy,unsigned FieldNo)
```

Комментарий исходника

```
getOffsetOf constant expr - computes the offset of a struct field in a
target independent way (Note: the return type is an i64).
```

<a id="sym-1924174"></a>

## llvm::ConstantExpr::getOffsetOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 890 · prototype

```
Constant * llvm::ConstantExpr::getOffsetOf(Type * Ty,Constant * FieldNo)
```

Комментарий исходника

```
getOffsetOf constant expr - This is a generalized form of getOffsetOf,
which supports any aggregate type, and any Constant index.
```

<a id="sym-1924175"></a>

## llvm::ConstantExpr::getNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 892 · prototype

```
Constant * llvm::ConstantExpr::getNeg(Constant * C,bool HasNUW=false,bool HasNSW=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 937](symbols-1925.md#sym-1924209) · [строка 938](symbols-1925.md#sym-1924210)

<a id="sym-1924176"></a>

## llvm::ConstantExpr::getFNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 893 · prototype

```
Constant * llvm::ConstantExpr::getFNeg(Constant * C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924177"></a>

## llvm::ConstantExpr::getNot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 894 · prototype

```
Constant * llvm::ConstantExpr::getNot(Constant * C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924178"></a>

## llvm::ConstantExpr::getAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 895 · prototype

```
Constant * llvm::ConstantExpr::getAdd(Constant * C1,Constant * C2,bool HasNUW=false,bool HasNSW=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 940](symbols-1925.md#sym-1924211) · [строка 943](symbols-1925.md#sym-1924212)

<a id="sym-1924179"></a>

## llvm::ConstantExpr::getFAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 897 · prototype

```
Constant * llvm::ConstantExpr::getFAdd(Constant * C1,Constant * C2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924180"></a>

## llvm::ConstantExpr::getSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 898 · prototype

```
Constant * llvm::ConstantExpr::getSub(Constant * C1,Constant * C2,bool HasNUW=false,bool HasNSW=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 946](symbols-1925.md#sym-1924213) · [строка 949](symbols-1925.md#sym-1924214)

<a id="sym-1924181"></a>

## llvm::ConstantExpr::getFSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 900 · prototype

```
Constant * llvm::ConstantExpr::getFSub(Constant * C1,Constant * C2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924182"></a>

## llvm::ConstantExpr::getMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 901 · prototype

```
Constant * llvm::ConstantExpr::getMul(Constant * C1,Constant * C2,bool HasNUW=false,bool HasNSW=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 952](symbols-1925.md#sym-1924215) · [строка 955](symbols-1925.md#sym-1924216)

<a id="sym-1924183"></a>

## llvm::ConstantExpr::getFMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 903 · prototype

```
Constant * llvm::ConstantExpr::getFMul(Constant * C1,Constant * C2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924184"></a>

## llvm::ConstantExpr::getUDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 904 · prototype

```
Constant * llvm::ConstantExpr::getUDiv(Constant * C1,Constant * C2,bool isExact=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 967](symbols-1925.md#sym-1924220)

<a id="sym-1924185"></a>

## llvm::ConstantExpr::getSDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 905 · prototype

```
Constant * llvm::ConstantExpr::getSDiv(Constant * C1,Constant * C2,bool isExact=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 964](symbols-1925.md#sym-1924219)

<a id="sym-1924186"></a>

## llvm::ConstantExpr::getFDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 906 · prototype

```
Constant * llvm::ConstantExpr::getFDiv(Constant * C1,Constant * C2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924187"></a>

## llvm::ConstantExpr::getURem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 907 · prototype

```
Constant * llvm::ConstantExpr::getURem(Constant * C1,Constant * C2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924188"></a>

## llvm::ConstantExpr::getSRem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 908 · prototype

```
Constant * llvm::ConstantExpr::getSRem(Constant * C1,Constant * C2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924189"></a>

## llvm::ConstantExpr::getFRem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 909 · prototype

```
Constant * llvm::ConstantExpr::getFRem(Constant * C1,Constant * C2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924190"></a>

## llvm::ConstantExpr::getAnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 910 · prototype

```
Constant * llvm::ConstantExpr::getAnd(Constant * C1,Constant * C2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924191"></a>

## llvm::ConstantExpr::getOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 911 · prototype

```
Constant * llvm::ConstantExpr::getOr(Constant * C1,Constant * C2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924192"></a>

## llvm::ConstantExpr::getXor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 912 · prototype

```
Constant * llvm::ConstantExpr::getXor(Constant * C1,Constant * C2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924193"></a>

## llvm::ConstantExpr::getShl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 913 · prototype

```
Constant * llvm::ConstantExpr::getShl(Constant * C1,Constant * C2,bool HasNUW=false,bool HasNSW=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 958](symbols-1925.md#sym-1924217) · [строка 961](symbols-1925.md#sym-1924218)

<a id="sym-1924194"></a>

## llvm::ConstantExpr::getLShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 915 · prototype

```
Constant * llvm::ConstantExpr::getLShr(Constant * C1,Constant * C2,bool isExact=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 973](symbols-1925.md#sym-1924222)

<a id="sym-1924195"></a>

## llvm::ConstantExpr::getAShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 916 · prototype

```
Constant * llvm::ConstantExpr::getAShr(Constant * C1,Constant * C2,bool isExact=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 970](symbols-1925.md#sym-1924221)

<a id="sym-1924196"></a>

## llvm::ConstantExpr::getTrunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 917 · prototype

```
Constant * llvm::ConstantExpr::getTrunc(Constant * C,Type * Ty,bool OnlyIfReduced=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924197"></a>

## llvm::ConstantExpr::getSExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 918 · prototype

```
Constant * llvm::ConstantExpr::getSExt(Constant * C,Type * Ty,bool OnlyIfReduced=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924198"></a>

## llvm::ConstantExpr::getZExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 919 · prototype

```
Constant * llvm::ConstantExpr::getZExt(Constant * C,Type * Ty,bool OnlyIfReduced=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924199"></a>

## llvm::ConstantExpr::getFPTrunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 920 · prototype

```
Constant * llvm::ConstantExpr::getFPTrunc(Constant * C,Type * Ty,bool OnlyIfReduced=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924200"></a>

## llvm::ConstantExpr::getFPExtend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 922 · prototype

```
Constant * llvm::ConstantExpr::getFPExtend(Constant * C,Type * Ty,bool OnlyIfReduced=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924201"></a>

## llvm::ConstantExpr::getUIToFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 924 · prototype

```
Constant * llvm::ConstantExpr::getUIToFP(Constant * C,Type * Ty,bool OnlyIfReduced=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924202"></a>

## llvm::ConstantExpr::getSIToFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 925 · prototype

```
Constant * llvm::ConstantExpr::getSIToFP(Constant * C,Type * Ty,bool OnlyIfReduced=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924203"></a>

## llvm::ConstantExpr::getFPToUI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 926 · prototype

```
Constant * llvm::ConstantExpr::getFPToUI(Constant * C,Type * Ty,bool OnlyIfReduced=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924204"></a>

## llvm::ConstantExpr::getFPToSI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 927 · prototype

```
Constant * llvm::ConstantExpr::getFPToSI(Constant * C,Type * Ty,bool OnlyIfReduced=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924205"></a>

## llvm::ConstantExpr::getPtrToInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 928 · prototype

```
Constant * llvm::ConstantExpr::getPtrToInt(Constant * C,Type * Ty,bool OnlyIfReduced=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924206"></a>

## llvm::ConstantExpr::getIntToPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 930 · prototype

```
Constant * llvm::ConstantExpr::getIntToPtr(Constant * C,Type * Ty,bool OnlyIfReduced=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924207"></a>

## llvm::ConstantExpr::getBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 932 · prototype

```
Constant * llvm::ConstantExpr::getBitCast(Constant * C,Type * Ty,bool OnlyIfReduced=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924208"></a>

## llvm::ConstantExpr::getAddrSpaceCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 934 · prototype

```
Constant * llvm::ConstantExpr::getAddrSpaceCast(Constant * C,Type * Ty,bool OnlyIfReduced=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924209"></a>

## llvm::ConstantExpr::getNSWNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 937 · function

```
Constant * llvm::ConstantExpr::getNSWNeg(Constant * C)
```

Возвращает результат getNeg с аргументами C, false, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 937–937

```
937 Возвращает getNeg(C, false, true)
```

<a id="sym-1924210"></a>

## llvm::ConstantExpr::getNUWNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 938 · function

```
Constant * llvm::ConstantExpr::getNUWNeg(Constant * C)
```

Возвращает результат getNeg с аргументами C, true, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 938–938

```
938 Возвращает getNeg(C, true, false)
```

<a id="sym-1924211"></a>

## llvm::ConstantExpr::getNSWAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 939 · function

```
Constant * llvm::ConstantExpr::getNSWAdd(Constant * C1,Constant * C2)
```

Возвращает результат getAdd с аргументами C1, C2, false, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 939–941

```
940 Возвращает getAdd(C1, C2, false, true)
```

<a id="sym-1924212"></a>

## llvm::ConstantExpr::getNUWAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 942 · function

```
Constant * llvm::ConstantExpr::getNUWAdd(Constant * C1,Constant * C2)
```

Возвращает результат getAdd с аргументами C1, C2, true, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 942–944

```
943 Возвращает getAdd(C1, C2, true, false)
```

<a id="sym-1924213"></a>

## llvm::ConstantExpr::getNSWSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 945 · function

```
Constant * llvm::ConstantExpr::getNSWSub(Constant * C1,Constant * C2)
```

Возвращает результат getSub с аргументами C1, C2, false, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 945–947

```
946 Возвращает getSub(C1, C2, false, true)
```

<a id="sym-1924214"></a>

## llvm::ConstantExpr::getNUWSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 948 · function

```
Constant * llvm::ConstantExpr::getNUWSub(Constant * C1,Constant * C2)
```

Возвращает результат getSub с аргументами C1, C2, true, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 948–950

```
949 Возвращает getSub(C1, C2, true, false)
```

<a id="sym-1924215"></a>

## llvm::ConstantExpr::getNSWMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 951 · function

```
Constant * llvm::ConstantExpr::getNSWMul(Constant * C1,Constant * C2)
```

Возвращает результат getMul с аргументами C1, C2, false, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 951–953

```
952 Возвращает getMul(C1, C2, false, true)
```

<a id="sym-1924216"></a>

## llvm::ConstantExpr::getNUWMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 954 · function

```
Constant * llvm::ConstantExpr::getNUWMul(Constant * C1,Constant * C2)
```

Возвращает результат getMul с аргументами C1, C2, true, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 954–956

```
955 Возвращает getMul(C1, C2, true, false)
```

<a id="sym-1924217"></a>

## llvm::ConstantExpr::getNSWShl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 957 · function

```
Constant * llvm::ConstantExpr::getNSWShl(Constant * C1,Constant * C2)
```

Возвращает результат getShl с аргументами C1, C2, false, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 957–959

```
958 Возвращает getShl(C1, C2, false, true)
```

<a id="sym-1924218"></a>

## llvm::ConstantExpr::getNUWShl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 960 · function

```
Constant * llvm::ConstantExpr::getNUWShl(Constant * C1,Constant * C2)
```

Возвращает результат getShl с аргументами C1, C2, true, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 960–962

```
961 Возвращает getShl(C1, C2, true, false)
```

<a id="sym-1924219"></a>

## llvm::ConstantExpr::getExactSDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 963 · function

```
Constant * llvm::ConstantExpr::getExactSDiv(Constant * C1,Constant * C2)
```

Возвращает результат getSDiv с аргументами C1, C2, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 963–965

```
964 Возвращает getSDiv(C1, C2, true)
```

<a id="sym-1924220"></a>

## llvm::ConstantExpr::getExactUDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 966 · function

```
Constant * llvm::ConstantExpr::getExactUDiv(Constant * C1,Constant * C2)
```

Возвращает результат getUDiv с аргументами C1, C2, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 966–968

```
967 Возвращает getUDiv(C1, C2, true)
```

<a id="sym-1924221"></a>

## llvm::ConstantExpr::getExactAShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 969 · function

```
Constant * llvm::ConstantExpr::getExactAShr(Constant * C1,Constant * C2)
```

Возвращает результат getAShr с аргументами C1, C2, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 969–971

```
970 Возвращает getAShr(C1, C2, true)
```

<a id="sym-1924222"></a>

## llvm::ConstantExpr::getExactLShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 972 · function

```
Constant * llvm::ConstantExpr::getExactLShr(Constant * C1,Constant * C2)
```

Возвращает результат getLShr с аргументами C1, C2, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 972–974

```
973 Возвращает getLShr(C1, C2, true)
```

<a id="sym-1924223"></a>

## llvm::ConstantExpr::getBinOpIdentity

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 979 · prototype

```
Constant * llvm::ConstantExpr::getBinOpIdentity(unsigned Opcode,Type * Ty)
```

Комментарий исходника

```
getBinOpIdentity - Return the identity for the given binary operation,
i.e. a constant C such that X op C = X and C op X = X for every X.  It
returns null if the operator doesn't have an identity.
```

<a id="sym-1924224"></a>

## llvm::ConstantExpr::getBinOpAbsorber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 985 · prototype

```
Constant * llvm::ConstantExpr::getBinOpAbsorber(unsigned Opcode,Type * Ty)
```

Комментарий исходника

```
getBinOpAbsorber - Return the absorbing element for the given binary
operation, i.e. a constant C such that X op C = C and C op X = C for
every X.  For example, this returns zero for integer multiplication.
It returns null if the operator doesn't have an absorbing element.
```

<a id="sym-1924225"></a>

## llvm::ConstantExpr::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 988 · prototype

```
llvm::ConstantExpr::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Constant)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Transparently provide more efficient getOperand methods.
```

<a id="sym-1924226"></a>

## llvm::ConstantExpr::getCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 996 · prototype

```
Constant * llvm::ConstantExpr::getCast(unsigned ops,Constant * C,Type * Ty,bool OnlyIfReduced=false)
```

Комментарий исходника

```
\brief Convenience function for getting a Cast operation.

\param ops The opcode for the conversion
\param C  The constant to be converted
\param Ty The type to which the constant is converted
\param OnlyIfReduced see \a getWithOperands() docs.
```

<a id="sym-1924227"></a>

## llvm::ConstantExpr::getZExtOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1000 · prototype

```
Constant * llvm::ConstantExpr::getZExtOrBitCast(Constant * C,Type * Ty)
```

Комментарий исходника

```
@brief Create a ZExt or BitCast cast constant expression
```

<a id="sym-1924228"></a>

## llvm::ConstantExpr::getSExtOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1006 · prototype

```
Constant * llvm::ConstantExpr::getSExtOrBitCast(Constant * C,Type * Ty)
```

Комментарий исходника

```
@brief Create a SExt or BitCast cast constant expression
```

<a id="sym-1924229"></a>

## llvm::ConstantExpr::getTruncOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1012 · prototype

```
Constant * llvm::ConstantExpr::getTruncOrBitCast(Constant * C,Type * Ty)
```

Комментарий исходника

```
@brief Create a Trunc or BitCast cast constant expression
```

<a id="sym-1924230"></a>

## llvm::ConstantExpr::getPointerCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1019 · prototype

```
Constant * llvm::ConstantExpr::getPointerCast(Constant * C,Type * Ty)
```

Комментарий исходника

```
@brief Create a BitCast, AddrSpaceCast, or a PtrToInt cast constant
expression.
```

<a id="sym-1924231"></a>

## llvm::ConstantExpr::getPointerBitCastOrAddrSpaceCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1026 · prototype

```
Constant * llvm::ConstantExpr::getPointerBitCastOrAddrSpaceCast(Constant * C,Type * Ty)
```

Комментарий исходника

```
@brief Create a BitCast or AddrSpaceCast for a pointer type depending on
the address space.
```

<a id="sym-1924232"></a>

## llvm::ConstantExpr::getIntegerCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1032 · prototype

```
Constant * llvm::ConstantExpr::getIntegerCast(Constant * C,Type * Ty,bool isSigned)
```

Комментарий исходника

```
@brief Create a ZExt, Bitcast or Trunc for integer -> integer casts
```

<a id="sym-1924233"></a>

## llvm::ConstantExpr::getFPCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1039 · prototype

```
Constant * llvm::ConstantExpr::getFPCast(Constant * C,Type * Ty)
```

Комментарий исходника

```
@brief Create a FPExt, Bitcast or FPTrunc for fp -> fp casts
```

<a id="sym-1924234"></a>

## llvm::ConstantExpr::isCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1045 · prototype

```
bool llvm::ConstantExpr::isCast() const
```

Комментарий исходника

```
@brief Return true if this is a convert constant expression
```

<a id="sym-1924235"></a>

## llvm::ConstantExpr::isCompare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1048 · prototype

```
bool llvm::ConstantExpr::isCompare() const
```

Комментарий исходника

```
@brief Return true if this is a compare constant expression
```

<a id="sym-1924236"></a>

## llvm::ConstantExpr::hasIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1052 · prototype

```
bool llvm::ConstantExpr::hasIndices() const
```

Комментарий исходника

```
@brief Return true if this is an insertvalue or extractvalue expression,
and the getIndices() method may be used.
```

<a id="sym-1924237"></a>

## llvm::ConstantExpr::isGEPWithNoNotionalOverIndexing

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1059 · prototype

```
bool llvm::ConstantExpr::isGEPWithNoNotionalOverIndexing() const
```

Комментарий исходника

```
@brief Return true if this is a getelementptr expression and all
the index operands are compile-time known integers within the
corresponding notional static array extents. Note that this is
not equivalant to, a subset of, or a superset of the "inbounds"
property.
```

<a id="sym-1924238"></a>

## llvm::ConstantExpr::getSelect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1064 · prototype

```
Constant * llvm::ConstantExpr::getSelect(Constant * C,Constant * V1,Constant * V2,Type * OnlyIfReducedTy=nullptr)
```

Комментарий исходника

```
Select constant expr

\param OnlyIfReducedTy see \a getWithOperands() docs.
```

<a id="sym-1924239"></a>

## llvm::ConstantExpr::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1071 · prototype

```
Constant * llvm::ConstantExpr::get(unsigned Opcode,Constant * C1,Constant * C2,unsigned Flags=0,Type * OnlyIfReducedTy=nullptr)
```

Комментарий исходника

```
get - Return a binary or shift operator constant expression,
folding if possible.

\param OnlyIfReducedTy see \a getWithOperands() docs.
```

<a id="sym-1924240"></a>

## llvm::ConstantExpr::getCompare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1077 · prototype

```
Constant * llvm::ConstantExpr::getCompare(unsigned short pred,Constant * C1,Constant * C2,bool OnlyIfReduced=false)
```

Комментарий исходника

```
\brief Return an ICmp or FCmp comparison operator constant expression.

\param OnlyIfReduced see \a getWithOperands() docs.
```

<a id="sym-1924241"></a>

## llvm::ConstantExpr::getICmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1083 · prototype

```
Constant * llvm::ConstantExpr::getICmp(unsigned short pred,Constant * LHS,Constant * RHS,bool OnlyIfReduced=false)
```

Комментарий исходника

```
get* - Return some common constants without having to
specify the full Instruction::OPCODE identifier.
```

<a id="sym-1924242"></a>

## llvm::ConstantExpr::getFCmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1085 · prototype

```
Constant * llvm::ConstantExpr::getFCmp(unsigned short pred,Constant * LHS,Constant * RHS,bool OnlyIfReduced=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924243"></a>

## llvm::ConstantExpr::getGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1092 · function

```
Constant * llvm::ConstantExpr::getGetElementPtr(Type * Ty,Constant * C,ArrayRef<Constant * > IdxList,bool InBounds=false,Type * OnlyIfReducedTy=nullptr)
```

AST · строки 1092–1099

```
1096 Возвращает getGetElementPtr( Ty, C, makeArrayRef((Value * const *)IdxList.data(), IdxList.size()), InBounds, OnlyIfReducedTy)
```

<a id="sym-1924244"></a>

## llvm::ConstantExpr::getGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1100 · function

```
Constant * llvm::ConstantExpr::getGetElementPtr(Type * Ty,Constant * C,Constant * Idx,bool InBounds=false,Type * OnlyIfReducedTy=nullptr)
```

AST · строки 1100–1107

```
1106 Возвращает getGetElementPtr(Ty, C, cast<Value>(Idx), InBounds, OnlyIfReducedTy)
```

<a id="sym-1924245"></a>

## llvm::ConstantExpr::getGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1108 · prototype

```
Constant * llvm::ConstantExpr::getGetElementPtr(Type * Ty,Constant * C,ArrayRef<Value * > IdxList,bool InBounds=false,Type * OnlyIfReducedTy=nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1117](symbols-1925.md#sym-1924246) · [строка 1124](symbols-1925.md#sym-1924247) · [строка 1128](symbols-1925.md#sym-1924248)

<a id="sym-1924246"></a>

## llvm::ConstantExpr::getInBoundsGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1115 · function

```
Constant * llvm::ConstantExpr::getInBoundsGetElementPtr(Type * Ty,Constant * C,ArrayRef<Constant * > IdxList)
```

Возвращает результат getGetElementPtr с аргументами Ty, C, IdxList, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1115–1118

```
1117 Возвращает getGetElementPtr(Ty, C, IdxList, true)
```

<a id="sym-1924247"></a>

## llvm::ConstantExpr::getInBoundsGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1119 · function

```
Constant * llvm::ConstantExpr::getInBoundsGetElementPtr(Type * Ty,Constant * C,Constant * Idx)
```

Возвращает результат getGetElementPtr с аргументами Ty, C, Idx, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1119–1125

```
1124 Возвращает getGetElementPtr(Ty, C, Idx, true)
```

<a id="sym-1924248"></a>

## llvm::ConstantExpr::getInBoundsGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1126 · function

```
Constant * llvm::ConstantExpr::getInBoundsGetElementPtr(Type * Ty,Constant * C,ArrayRef<Value * > IdxList)
```

Возвращает результат getGetElementPtr с аргументами Ty, C, IdxList, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1126–1129

```
1128 Возвращает getGetElementPtr(Ty, C, IdxList, true)
```

<a id="sym-1924249"></a>

## llvm::ConstantExpr::getExtractElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1131 · prototype

```
Constant * llvm::ConstantExpr::getExtractElement(Constant * Vec,Constant * Idx,Type * OnlyIfReducedTy=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924250"></a>

## llvm::ConstantExpr::getInsertElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1133 · prototype

```
Constant * llvm::ConstantExpr::getInsertElement(Constant * Vec,Constant * Elt,Constant * Idx,Type * OnlyIfReducedTy=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924251"></a>

## llvm::ConstantExpr::getShuffleVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1135 · prototype

```
Constant * llvm::ConstantExpr::getShuffleVector(Constant * V1,Constant * V2,Constant * Mask,Type * OnlyIfReducedTy=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924252"></a>

## llvm::ConstantExpr::getExtractValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1137 · prototype

```
Constant * llvm::ConstantExpr::getExtractValue(Constant * Agg,ArrayRef<unsigned> Idxs,Type * OnlyIfReducedTy=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924253"></a>

## llvm::ConstantExpr::getInsertValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1139 · prototype

```
Constant * llvm::ConstantExpr::getInsertValue(Constant * Agg,Constant * Val,ArrayRef<unsigned> Idxs,Type * OnlyIfReducedTy=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924254"></a>

## llvm::ConstantExpr::getOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1144 · function

```
unsigned llvm::ConstantExpr::getOpcode() const
```

Возвращает результат getSubclassDataFromValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1144–1144

```
1144 Возвращает getSubclassDataFromValue()
```

<a id="sym-1924255"></a>

## llvm::ConstantExpr::getPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1148 · prototype

```
unsigned llvm::ConstantExpr::getPredicate() const
```

Комментарий исходника

```
getPredicate - Return the ICMP or FCMP predicate value. Assert if this is
not an ICMP or FCMP constant expression.
```

<a id="sym-1924256"></a>

## llvm::ConstantExpr::getIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1152 · prototype

```
ArrayRef<unsigned> llvm::ConstantExpr::getIndices() const
```

Комментарий исходника

```
getIndices - Assert that this is an insertvalue or exactvalue
expression and return the list of indices.
```

<a id="sym-1924257"></a>

## llvm::ConstantExpr::getOpcodeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1155 · prototype

```
const char * llvm::ConstantExpr::getOpcodeName() const
```

Комментарий исходника

```
getOpcodeName - Return a string representation for an opcode.
```

<a id="sym-1924258"></a>

## llvm::ConstantExpr::getWithOperandReplaced

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1159 · prototype

```
Constant * llvm::ConstantExpr::getWithOperandReplaced(unsigned OpNo,Constant * Op) const
```

Комментарий исходника

```
getWithOperandReplaced - Return a constant expression identical to this
one, but with the specified operand set to the specified value.
```

<a id="sym-1924259"></a>

## llvm::ConstantExpr::getWithOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1164 · function

```
Constant * llvm::ConstantExpr::getWithOperands(ArrayRef<Constant * > Ops) const
```

AST · строки 1164–1166

```
1165 Возвращает getWithOperands(Ops, getType())
```

<a id="sym-1924260"></a>

## llvm::ConstantExpr::getWithOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1177 · prototype

```
Constant * llvm::ConstantExpr::getWithOperands(ArrayRef<Constant * > Ops,Type * Ty,bool OnlyIfReduced=false) const
```

Комментарий исходника

```
\brief Get the current expression with the operands replaced.

Return the current constant expression with the operands replaced with \c
Ops and the type with \c Ty.  The new operands must have the same number
as the current ones.

If \c OnlyIfReduced is \c true, nullptr will be returned unless something
gets constant-folded, the type changes, or the expression is otherwise
canonicalized.  This parameter should almost always be \c false.
```

<a id="sym-1924261"></a>

## llvm::ConstantExpr::getAsInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1188 · prototype

```
Instruction * llvm::ConstantExpr::getAsInstruction()
```

Комментарий исходника

```
getAsInstruction - Returns an Instruction which implements the same
operation as this ConstantExpr. The instruction is not linked to any basic
block.

A better approach to this could be to have a constructor for Instruction
which would take a ConstantExpr parameter, but that would have spread
implementation details of ConstantExpr outside of Constants.cpp, which
would make it harder to remove ConstantExprs altogether.
```

<a id="sym-1924262"></a>

## llvm::ConstantExpr::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1191 · function

```
bool llvm::ConstantExpr::classof(const Value * V)
```

AST · строки 1191–1193

```
1192 Возвращает V->getValueID() == ConstantExprVal
```

<a id="sym-1924263"></a>

## llvm::ConstantExpr::setValueSubclassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1198 · function

```
void llvm::ConstantExpr::setValueSubclassData(unsigned short D)
```

Передаёт управление Value::setValueSubclassData с аргументами D. Сам вызов записан как отдельная инструкция.

AST · строки 1198–1200

```
1199 Вызывает Value::setValueSubclassData(D)
```

<a id="sym-1924264"></a>

## llvm::UndefValue::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1221 · prototype

```
void * llvm::UndefValue::operator new(size_t,unsigned)
```

Явное объявление · строки 1221–1221

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924265"></a>

## llvm::UndefValue::UndefValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1222 · prototype

```
llvm::UndefValue::UndefValue(const UndefValue &)
```

Явное объявление · строки 1222–1222

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924266"></a>

## llvm::UndefValue::destroyConstantImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1225 · prototype

```
void llvm::UndefValue::destroyConstantImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1924267"></a>

## llvm::UndefValue::handleOperandChangeImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1226 · prototype

```
Value * llvm::UndefValue::handleOperandChangeImpl(Value * From,Value * To,Use * U)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924268"></a>

## llvm::UndefValue::UndefValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1229 · function

```
llvm::UndefValue::UndefValue(Type * T)
```

AST · строки 1229–1229

```
1229 Инициализирует — : Constant(T, UndefValueVal, nullptr, 0)
1229 Пустое тело функции.
```

<a id="sym-1924269"></a>

## llvm::UndefValue::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1232 · function

```
void * llvm::UndefValue::operator new(size_t s)
```

AST · строки 1232–1234

```
1233 Возвращает User::operator new(s, 0)
```

<a id="sym-1924270"></a>

## llvm::UndefValue::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1239 · prototype

```
UndefValue * llvm::UndefValue::get(Type * T)
```

Комментарий исходника

```
get() - Static factory methods - Return an 'undef' object of the specified
type.
```

<a id="sym-1924271"></a>

## llvm::UndefValue::getSequentialElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1243 · prototype

```
UndefValue * llvm::UndefValue::getSequentialElement() const
```

Комментарий исходника

```
getSequentialElement - If this Undef has array or vector type, return a
undef with the right element type.
```

<a id="sym-1924272"></a>

## llvm::UndefValue::getStructElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1247 · prototype

```
UndefValue * llvm::UndefValue::getStructElement(unsigned Elt) const
```

Комментарий исходника

```
getStructElement - If this undef has struct type, return a undef with the
right element type for the specified element.
```

<a id="sym-1924273"></a>

## llvm::UndefValue::getElementValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1251 · prototype

```
UndefValue * llvm::UndefValue::getElementValue(Constant * C) const
```

Комментарий исходника

```
getElementValue - Return an undef of the right value for the specified GEP
index.
```

<a id="sym-1924274"></a>

## llvm::UndefValue::getElementValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1255 · prototype

```
UndefValue * llvm::UndefValue::getElementValue(unsigned Idx) const
```

Комментарий исходника

```
getElementValue - Return an undef of the right value for the specified GEP
index.
```

<a id="sym-1924275"></a>

## llvm::UndefValue::getNumElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1258 · prototype

```
unsigned llvm::UndefValue::getNumElements() const
```

Комментарий исходника

```
\brief Return the number of elements in the array, vector, or struct.
```

<a id="sym-1924276"></a>

## llvm::UndefValue::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 1261 · function

```
bool llvm::UndefValue::classof(const Value * V)
```

AST · строки 1261–1263

```
1262 Возвращает V->getValueID() == UndefValueVal
```

<a id="sym-1924277"></a>

## llvm::DIBuilder::DIBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 57 · prototype

```
llvm::DIBuilder::DIBuilder(const DIBuilder &)
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924278"></a>

## llvm::DIBuilder::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 58 · prototype

```
void llvm::DIBuilder::operator =(const DIBuilder &)
```

Явное объявление · строки 58–58

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1924279"></a>

## llvm::DIBuilder::trackIfUnresolved

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 63 · prototype

```
void llvm::DIBuilder::trackIfUnresolved(MDNode * N)
```

Комментарий исходника

```
Create a temporary.

Create an \a temporary node and track it in \a UnresolvedNodes.
```

<a id="sym-1924280"></a>

## llvm::DIBuilder::DIBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 70 · prototype

```
llvm::DIBuilder::DIBuilder(Module & M,bool AllowUnresolved=true)
```

Комментарий исходника

```
Construct a builder for a module.

If \c AllowUnresolved, collect unresolved nodes attached to the module
in order to resolve cycles during \a finalize().
```

<a id="sym-1924281"></a>

## llvm::DIBuilder::finalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 74 · prototype

```
void llvm::DIBuilder::finalize()
```

Комментарий исходника

```
Construct any deferred debug info descriptors.
```

<a id="sym-1924282"></a>

## llvm::DIBuilder::createCompileUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 107 · prototype

```
DICompileUnit * llvm::DIBuilder::createCompileUnit(unsigned Lang,StringRef File,StringRef Dir,StringRef Producer,bool isOptimized,StringRef Flags,unsigned RV,StringRef SplitName=StringRef (),DebugEmissionKind Kind=FullDebug,uint64_t DWOId=0,bool EmitDebugInfo=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924283"></a>

## llvm::DIBuilder::createFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 115 · prototype

```
DIFile * llvm::DIBuilder::createFile(StringRef Filename,StringRef Directory)
```

Комментарий исходника

```
Create a file descriptor to hold debugging information
for a file.
```

<a id="sym-1924284"></a>

## llvm::DIBuilder::createEnumerator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 118 · prototype

```
DIEnumerator * llvm::DIBuilder::createEnumerator(StringRef Name,int64_t Val)
```

Комментарий исходника

```
Create a single enumerator value.
```

<a id="sym-1924285"></a>

## llvm::DIBuilder::createUnspecifiedType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 121 · prototype

```
DIBasicType * llvm::DIBuilder::createUnspecifiedType(StringRef Name)
```

Комментарий исходника

```
Create a DWARF unspecified type.
```

<a id="sym-1924286"></a>

## llvm::DIBuilder::createNullPtrType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 124 · prototype

```
DIBasicType * llvm::DIBuilder::createNullPtrType()
```

Комментарий исходника

```
Create C++11 nullptr type.
```

<a id="sym-1924287"></a>

## llvm::DIBuilder::createBasicType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 132 · prototype

```
DIBasicType * llvm::DIBuilder::createBasicType(StringRef Name,uint64_t SizeInBits,uint64_t AlignInBits,unsigned Encoding)
```

Комментарий исходника

```
Create debugging information entry for a basic
type.
\param Name        Type name.
\param SizeInBits  Size of the type.
\param AlignInBits Type alignment.
\param Encoding    DWARF encoding code, e.g. dwarf::DW_ATE_float.
```

<a id="sym-1924288"></a>

## llvm::DIBuilder::createQualifiedType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 139 · prototype

```
DIDerivedType * llvm::DIBuilder::createQualifiedType(unsigned Tag,DIType * FromTy)
```

Комментарий исходника

```
Create debugging information entry for a qualified
type, e.g. 'const int'.
\param Tag         Tag identifing type, e.g. dwarf::TAG_volatile_type
\param FromTy      Base Type.
```

<a id="sym-1924289"></a>

## llvm::DIBuilder::createPointerType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 146 · prototype

```
DIDerivedType * llvm::DIBuilder::createPointerType(DIType * PointeeTy,uint64_t SizeInBits,uint64_t AlignInBits=0,StringRef Name="")
```

Комментарий исходника

```
Create debugging information entry for a pointer.
\param PointeeTy   Type pointed by this pointer.
\param SizeInBits  Size.
\param AlignInBits Alignment. (optional)
\param Name        Pointer type name. (optional)
```

<a id="sym-1924290"></a>

## llvm::DIBuilder::createMemberPointerType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 155 · prototype

```
DIDerivedType * llvm::DIBuilder::createMemberPointerType(DIType * PointeeTy,DIType * Class,uint64_t SizeInBits,uint64_t AlignInBits=0)
```

Комментарий исходника

```
Create debugging information entry for a pointer to member.
\param PointeeTy Type pointed to by this pointer.
\param SizeInBits  Size.
\param AlignInBits Alignment. (optional)
\param Class Type for which this pointer points to members of.
```

<a id="sym-1924291"></a>

## llvm::DIBuilder::createReferenceType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 161 · prototype

```
DIDerivedType * llvm::DIBuilder::createReferenceType(unsigned Tag,DIType * RTy)
```

Комментарий исходника

```
Create debugging information entry for a c++
style reference or rvalue reference type.
```

<a id="sym-1924292"></a>

## llvm::DIBuilder::createTypedef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 169 · prototype

```
DIDerivedType * llvm::DIBuilder::createTypedef(DIType * Ty,StringRef Name,DIFile * File,unsigned LineNo,DIScope * Context)
```

Комментарий исходника

```
Create debugging information entry for a typedef.
\param Ty          Original type.
\param Name        Typedef name.
\param File        File where this type is defined.
\param LineNo      Line number.
\param Context     The surrounding context for the typedef.
```

<a id="sym-1924293"></a>

## llvm::DIBuilder::createFriend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 173 · prototype

```
DIDerivedType * llvm::DIBuilder::createFriend(DIType * Ty,DIType * FriendTy)
```

Комментарий исходника

```
Create debugging information entry for a 'friend'.
```

<a id="sym-1924294"></a>

## llvm::DIBuilder::createInheritance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 182 · prototype

```
DIDerivedType * llvm::DIBuilder::createInheritance(DIType * Ty,DIType * BaseTy,uint64_t BaseOffset,unsigned Flags)
```

Комментарий исходника

```
Create debugging information entry to establish
inheritance relationship between two types.
\param Ty           Original type.
\param BaseTy       Base type. Ty is inherits from base.
\param BaseOffset   Base offset.
\param Flags        Flags to describe inheritance attribute,
e.g. private
```

<a id="sym-1924295"></a>

## llvm::DIBuilder::createMemberType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 195 · prototype

```
DIDerivedType * llvm::DIBuilder::createMemberType(DIScope * Scope,StringRef Name,DIFile * File,unsigned LineNo,uint64_t SizeInBits,uint64_t AlignInBits,uint64_t OffsetInBits,unsigned Flags,DIType * Ty)
```

Комментарий исходника

```
Create debugging information entry for a member.
\param Scope        Member scope.
\param Name         Member name.
\param File         File where this member is defined.
\param LineNo       Line number.
\param SizeInBits   Member size.
\param AlignInBits  Member alignment.
\param OffsetInBits Member offset.
\param Flags        Flags to encode member attribute, e.g. private
\param Ty           Parent type.
```

<a id="sym-1924296"></a>

## llvm::DIBuilder::createStaticMemberType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 210 · prototype

```
DIDerivedType * llvm::DIBuilder::createStaticMemberType(DIScope * Scope,StringRef Name,DIFile * File,unsigned LineNo,DIType * Ty,unsigned Flags,llvm::Constant * Val)
```

Комментарий исходника

```
Create debugging information entry for a
C++ static data member.
\param Scope      Member scope.
\param Name       Member name.
\param File       File where this member is declared.
\param LineNo     Line number.
\param Ty         Type of the static member.
\param Flags      Flags to encode member attribute, e.g. private.
\param Val        Const initializer of the member.
```

<a id="sym-1924297"></a>

## llvm::DIBuilder::createObjCIVar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 226 · prototype

```
DIDerivedType * llvm::DIBuilder::createObjCIVar(StringRef Name,DIFile * File,unsigned LineNo,uint64_t SizeInBits,uint64_t AlignInBits,uint64_t OffsetInBits,unsigned Flags,DIType * Ty,MDNode * PropertyNode)
```

Комментарий исходника

```
Create debugging information entry for Objective-C
instance variable.
\param Name         Member name.
\param File         File where this member is defined.
\param LineNo       Line number.
\param SizeInBits   Member size.
\param AlignInBits  Member alignment.
\param OffsetInBits Member offset.
\param Flags        Flags to encode member attribute, e.g. private
\param Ty           Parent type.
\param PropertyNode Property associated with this ivar.
```

<a id="sym-1924298"></a>

## llvm::DIBuilder::createObjCProperty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 240 · prototype

```
DIObjCProperty * llvm::DIBuilder::createObjCProperty(StringRef Name,DIFile * File,unsigned LineNumber,StringRef GetterName,StringRef SetterName,unsigned PropertyAttributes,DIType * Ty)
```

Комментарий исходника

```
Create debugging information entry for Objective-C
property.
\param Name         Property name.
\param File         File where this property is defined.
\param LineNumber   Line number.
\param GetterName   Name of the Objective C property getter selector.
\param SetterName   Name of the Objective C property setter selector.
\param PropertyAttributes Objective C property attributes.
\param Ty           Type.
```

<a id="sym-1924299"></a>

## llvm::DIBuilder::createClassType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 262 · prototype

```
DICompositeType * llvm::DIBuilder::createClassType(DIScope * Scope,StringRef Name,DIFile * File,unsigned LineNumber,uint64_t SizeInBits,uint64_t AlignInBits,uint64_t OffsetInBits,unsigned Flags,DIType * DerivedFrom,DINodeArray Elements,DIType * VTableHolder=nullptr,MDNode * TemplateParms=nullptr,StringRef UniqueIdentifier="")
```

Комментарий исходника

```
Create debugging information entry for a class.
\param Scope        Scope in which this class is defined.
\param Name         class name.
\param File         File where this member is defined.
\param LineNumber   Line number.
\param SizeInBits   Member size.
\param AlignInBits  Member alignment.
\param OffsetInBits Member offset.
\param Flags        Flags to encode member attribute, e.g. private
\param Elements     class members.
\param VTableHolder Debug info of the base class that contains vtable
for this type. This is used in
DW_AT_containing_type. See DWARF documentation
for more info.
\param TemplateParms Template type parameters.
\param UniqueIdentifier A unique identifier for the class.
```

<a id="sym-1924300"></a>

## llvm::DIBuilder::createStructType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 282 · prototype

```
DICompositeType * llvm::DIBuilder::createStructType(DIScope * Scope,StringRef Name,DIFile * File,unsigned LineNumber,uint64_t SizeInBits,uint64_t AlignInBits,unsigned Flags,DIType * DerivedFrom,DINodeArray Elements,unsigned RunTimeLang=0,DIType * VTableHolder=nullptr,StringRef UniqueIdentifier="")
```

Комментарий исходника

```
Create debugging information entry for a struct.
\param Scope        Scope in which this struct is defined.
\param Name         Struct name.
\param File         File where this member is defined.
\param LineNumber   Line number.
\param SizeInBits   Member size.
\param AlignInBits  Member alignment.
\param Flags        Flags to encode member attribute, e.g. private
\param Elements     Struct elements.
\param RunTimeLang  Optional parameter, Objective-C runtime version.
\param UniqueIdentifier A unique identifier for the struct.
```

<a id="sym-1924301"></a>

## llvm::DIBuilder::createUnionType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 299 · prototype

```
DICompositeType * llvm::DIBuilder::createUnionType(DIScope * Scope,StringRef Name,DIFile * File,unsigned LineNumber,uint64_t SizeInBits,uint64_t AlignInBits,unsigned Flags,DINodeArray Elements,unsigned RunTimeLang=0,StringRef UniqueIdentifier="")
```

Комментарий исходника

```
Create debugging information entry for an union.
\param Scope        Scope in which this union is defined.
\param Name         Union name.
\param File         File where this member is defined.
\param LineNumber   Line number.
\param SizeInBits   Member size.
\param AlignInBits  Member alignment.
\param Flags        Flags to encode member attribute, e.g. private
\param Elements     Union elements.
\param RunTimeLang  Optional parameter, Objective-C runtime version.
\param UniqueIdentifier A unique identifier for the union.
```

<a id="sym-1924302"></a>

## llvm::DIBuilder::createTemplateTypeParameter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 312 · prototype

```
DITemplateTypeParameter * llvm::DIBuilder::createTemplateTypeParameter(DIScope * Scope,StringRef Name,DIType * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924303"></a>

## llvm::DIBuilder::createTemplateValueParameter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 320 · prototype

```
DITemplateValueParameter * llvm::DIBuilder::createTemplateValueParameter(DIScope * Scope,StringRef Name,DIType * Ty,Constant * Val)
```

Комментарий исходника

```
Create debugging information for template
value parameter.
\param Scope        Scope in which this type is defined.
\param Name         Value parameter name.
\param Ty           Parameter type.
\param Val          Constant parameter value.
```

<a id="sym-1924304"></a>

## llvm::DIBuilder::createTemplateTemplateParameter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 330 · prototype

```
DITemplateValueParameter * llvm::DIBuilder::createTemplateTemplateParameter(DIScope * Scope,StringRef Name,DIType * Ty,StringRef Val)
```

Комментарий исходника

```
Create debugging information for a template template parameter.
\param Scope        Scope in which this type is defined.
\param Name         Value parameter name.
\param Ty           Parameter type.
\param Val          The fully qualified name of the template.
```

<a id="sym-1924305"></a>

## llvm::DIBuilder::createTemplateParameterPack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 340 · prototype

```
DITemplateValueParameter * llvm::DIBuilder::createTemplateParameterPack(DIScope * Scope,StringRef Name,DIType * Ty,DINodeArray Val)
```

Комментарий исходника

```
Create debugging information for a template parameter pack.
\param Scope        Scope in which this type is defined.
\param Name         Value parameter name.
\param Ty           Parameter type.
\param Val          An array of types in the pack.
```

<a id="sym-1924306"></a>

## llvm::DIBuilder::createArrayType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 350 · prototype

```
DICompositeType * llvm::DIBuilder::createArrayType(uint64_t Size,uint64_t AlignInBits,DIType * Ty,DINodeArray Subscripts)
```

Комментарий исходника

```
Create debugging information entry for an array.
\param Size         Array size.
\param AlignInBits  Alignment.
\param Ty           Element type.
\param Subscripts   Subscripts.
```

<a id="sym-1924307"></a>

## llvm::DIBuilder::createVectorType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 358 · prototype

```
DICompositeType * llvm::DIBuilder::createVectorType(uint64_t Size,uint64_t AlignInBits,DIType * Ty,DINodeArray Subscripts)
```

Комментарий исходника

```
Create debugging information entry for a vector type.
\param Size         Array size.
\param AlignInBits  Alignment.
\param Ty           Element type.
\param Subscripts   Subscripts.
```

<a id="sym-1924308"></a>

## llvm::DIBuilder::createEnumerationType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 372 · prototype

```
DICompositeType * llvm::DIBuilder::createEnumerationType(DIScope * Scope,StringRef Name,DIFile * File,unsigned LineNumber,uint64_t SizeInBits,uint64_t AlignInBits,DINodeArray Elements,DIType * UnderlyingType,StringRef UniqueIdentifier="")
```

Комментарий исходника

```
Create debugging information entry for an
enumeration.
\param Scope          Scope in which this enumeration is defined.
\param Name           Union name.
\param File           File where this member is defined.
\param LineNumber     Line number.
\param SizeInBits     Member size.
\param AlignInBits    Member alignment.
\param Elements       Enumeration elements.
\param UnderlyingType Underlying type of a C++11/ObjC fixed enum.
\param UniqueIdentifier A unique identifier for the enum.
```

<a id="sym-1924309"></a>

## llvm::DIBuilder::createSubroutineType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 383 · prototype

```
DISubroutineType * llvm::DIBuilder::createSubroutineType(DIFile * File,DITypeRefArray ParameterTypes,unsigned Flags=0)
```

Комментарий исходника

```
Create subroutine type.
\param File            File in which this subroutine is defined.
\param ParameterTypes  An array of subroutine parameter types. This
includes return type at 0th index.
\param Flags           E.g.: LValueReference.
These flags are used to emit dwarf attributes.
```

<a id="sym-1924310"></a>

## llvm::DIBuilder::createArtificialType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 388 · prototype

```
DIType * llvm::DIBuilder::createArtificialType(DIType * Ty)
```

Комментарий исходника

```
Create a new DIType* with "artificial" flag set.
```

<a id="sym-1924311"></a>

## llvm::DIBuilder::createObjectPointerType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 392 · prototype

```
DIType * llvm::DIBuilder::createObjectPointerType(DIType * Ty)
```

Комментарий исходника

```
Create a new DIType* with the "object pointer"
flag set.
```

<a id="sym-1924312"></a>

## llvm::DIBuilder::createForwardDecl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 395 · prototype

```
DICompositeType * llvm::DIBuilder::createForwardDecl(unsigned Tag,StringRef Name,DIScope * Scope,DIFile * F,unsigned Line,unsigned RuntimeLang=0,uint64_t SizeInBits=0,uint64_t AlignInBits=0,StringRef UniqueIdentifier="")
```

Комментарий исходника

```
Create a permanent forward-declared type.
```

<a id="sym-1924313"></a>

## llvm::DIBuilder::createReplaceableCompositeType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 403 · prototype

```
DICompositeType * llvm::DIBuilder::createReplaceableCompositeType(unsigned Tag,StringRef Name,DIScope * Scope,DIFile * F,unsigned Line,unsigned RuntimeLang=0,uint64_t SizeInBits=0,uint64_t AlignInBits=0,unsigned Flags=DINode::FlagFwdDecl,StringRef UniqueIdentifier="")
```

Комментарий исходника

```
Create a temporary forward-declared type.
```

<a id="sym-1924314"></a>

## llvm::DIBuilder::retainType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 411 · prototype

```
void llvm::DIBuilder::retainType(DIType * T)
```

Комментарий исходника

```
Retain DIType* in a module even if it is not referenced
through debug info anchors.
```

<a id="sym-1924315"></a>

## llvm::DIBuilder::createUnspecifiedParameter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 415 · prototype

```
DIBasicType * llvm::DIBuilder::createUnspecifiedParameter()
```

Комментарий исходника

```
Create unspecified parameter type
for a subroutine type.
```

<a id="sym-1924316"></a>

## llvm::DIBuilder::getOrCreateArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 418 · prototype

```
DINodeArray llvm::DIBuilder::getOrCreateArray(ArrayRef<Metadata * > Elements)
```

Комментарий исходника

```
Get a DINodeArray, create one if required.
```

<a id="sym-1924317"></a>

## llvm::DIBuilder::getOrCreateTypeArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 421 · prototype

```
DITypeRefArray llvm::DIBuilder::getOrCreateTypeArray(ArrayRef<Metadata * > Elements)
```

Комментарий исходника

```
Get a DITypeRefArray, create one if required.
```

<a id="sym-1924318"></a>

## llvm::DIBuilder::getOrCreateSubrange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 425 · prototype

```
DISubrange * llvm::DIBuilder::getOrCreateSubrange(int64_t Lo,int64_t Count)
```

Комментарий исходника

```
Create a descriptor for a value range.  This
implicitly uniques the values returned.
```

<a id="sym-1924319"></a>

## llvm::DIBuilder::createGlobalVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 439 · prototype

```
DIGlobalVariable * llvm::DIBuilder::createGlobalVariable(DIScope * Context,StringRef Name,StringRef LinkageName,DIFile * File,unsigned LineNo,DIType * Ty,bool isLocalToUnit,llvm::Constant * Val,MDNode * Decl=nullptr)
```

Комментарий исходника

```
Create a new descriptor for the specified
variable.
\param Context     Variable scope.
\param Name        Name of the variable.
\param LinkageName Mangled  name of the variable.
\param File        File where this variable is defined.
\param LineNo      Line number.
\param Ty          Variable Type.
\param isLocalToUnit Boolean flag indicate whether this variable is
externally visible or not.
\param Val         llvm::Value of the variable.
\param Decl        Reference to the corresponding declaration.
```

<a id="sym-1924320"></a>

## llvm::DIBuilder::createTempGlobalVariableFwdDecl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 448 · prototype

```
DIGlobalVariable * llvm::DIBuilder::createTempGlobalVariableFwdDecl(DIScope * Context,StringRef Name,StringRef LinkageName,DIFile * File,unsigned LineNo,DIType * Ty,bool isLocalToUnit,llvm::Constant * Val,MDNode * Decl=nullptr)
```

Комментарий исходника

```
Identical to createGlobalVariable
except that the resulting DbgNode is temporary and meant to be RAUWed.
```

<a id="sym-1924321"></a>

## llvm::DIBuilder::createLocalVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 467 · prototype

```
DILocalVariable * llvm::DIBuilder::createLocalVariable(unsigned Tag,DIScope * Scope,StringRef Name,DIFile * File,unsigned LineNo,DIType * Ty,bool AlwaysPreserve=false,unsigned Flags=0,unsigned ArgNo=0)
```

Комментарий исходника

```
Create a new descriptor for the specified
local variable.
\param Tag         Dwarf TAG. Usually DW_TAG_auto_variable or
DW_TAG_arg_variable.
\param Scope       Variable scope.
\param Name        Variable name.
\param File        File where this variable is defined.
\param LineNo      Line number.
\param Ty          Variable Type
\param AlwaysPreserve Boolean. Set to true if debug info for this
variable should be preserved in optimized build.
\param Flags       Flags, e.g. artificial variable.
\param ArgNo       If this variable is an argument then this argument's
number. 1 indicates 1st argument.
```

<a id="sym-1924322"></a>

## llvm::DIBuilder::createExpression

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 477 · prototype

```
DIExpression * llvm::DIBuilder::createExpression(ArrayRef<uint64_t> Addr=None)
```

Комментарий исходника

```
Create a new descriptor for the specified
variable which has a complex address expression for its address.
\param Addr        An array of complex address operations.
```

<a id="sym-1924323"></a>

## llvm::DIBuilder::createExpression

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 478 · prototype

```
DIExpression * llvm::DIBuilder::createExpression(ArrayRef<int64_t> Addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924324"></a>

## llvm::DIBuilder::createBitPieceExpression

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 485 · prototype

```
DIExpression * llvm::DIBuilder::createBitPieceExpression(unsigned OffsetInBits,unsigned SizeInBits)
```

Комментарий исходника

```
Create a descriptor to describe one part
of aggregate variable that is fragmented across multiple Values.

\param OffsetInBits Offset of the piece in bits.
\param SizeInBits   Size of the piece in bits.
```

<a id="sym-1924325"></a>

## llvm::DIBuilder::createFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 505 · prototype

```
DISubprogram * llvm::DIBuilder::createFunction(DIScope * Scope,StringRef Name,StringRef LinkageName,DIFile * File,unsigned LineNo,DISubroutineType * Ty,bool isLocalToUnit,bool isDefinition,unsigned ScopeLine,unsigned Flags=0,bool isOptimized=false,Function * Fn=nullptr,MDNode * TParam=nullptr,MDNode * Decl=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924326"></a>

## llvm::DIBuilder::createTempFunctionFwdDecl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 514 · prototype

```
DISubprogram * llvm::DIBuilder::createTempFunctionFwdDecl(DIScope * Scope,StringRef Name,StringRef LinkageName,DIFile * File,unsigned LineNo,DISubroutineType * Ty,bool isLocalToUnit,bool isDefinition,unsigned ScopeLine,unsigned Flags=0,bool isOptimized=false,Function * Fn=nullptr,MDNode * TParam=nullptr,MDNode * Decl=nullptr)
```

Комментарий исходника

```
Identical to createFunction,
except that the resulting DbgNode is meant to be RAUWed.
```

<a id="sym-1924327"></a>

## llvm::DIBuilder::createFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 524 · prototype

```
DISubprogram * llvm::DIBuilder::createFunction(DIScopeRef Scope,StringRef Name,StringRef LinkageName,DIFile * File,unsigned LineNo,DISubroutineType * Ty,bool isLocalToUnit,bool isDefinition,unsigned ScopeLine,unsigned Flags=0,bool isOptimized=false,Function * Fn=nullptr,MDNode * TParam=nullptr,MDNode * Decl=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924328"></a>

## llvm::DIBuilder::createMethod

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 551 · prototype

```
DISubprogram * llvm::DIBuilder::createMethod(DIScope * Scope,StringRef Name,StringRef LinkageName,DIFile * File,unsigned LineNo,DISubroutineType * Ty,bool isLocalToUnit,bool isDefinition,unsigned Virtuality=0,unsigned VTableIndex=0,DIType * VTableHolder=nullptr,unsigned Flags=0,bool isOptimized=false,Function * Fn=nullptr,MDNode * TParam=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924329"></a>

## llvm::DIBuilder::createNameSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 564 · prototype

```
DINamespace * llvm::DIBuilder::createNameSpace(DIScope * Scope,StringRef Name,DIFile * File,unsigned LineNo)
```

Комментарий исходника

```
This creates new descriptor for a namespace with the specified
parent scope.
\param Scope       Namespace scope
\param Name        Name of this namespace
\param File        Source file
\param LineNo      Line number
```

<a id="sym-1924330"></a>

## llvm::DIBuilder::createModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 576 · prototype

```
DIModule * llvm::DIBuilder::createModule(DIScope * Scope,StringRef Name,StringRef ConfigurationMacros,StringRef IncludePath,StringRef ISysRoot)
```

Комментарий исходника

```
This creates new descriptor for a module with the specified
parent scope.
\param Scope       Parent scope
\param Name        Name of this module
\param ConfigurationMacros
A space-separated shell-quoted list of -D macro
definitions as they would appear on a command line.
\param IncludePath The path to the module map file.
\param ISysRoot    The clang system root (value of -isysroot).
```

<a id="sym-1924331"></a>

## llvm::DIBuilder::createLexicalBlockFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 587 · prototype

```
DILexicalBlockFile * llvm::DIBuilder::createLexicalBlockFile(DIScope * Scope,DIFile * File,unsigned Discriminator=0)
```

Комментарий исходника

```
This creates a descriptor for a lexical block with a new file
attached. This merely extends the existing
lexical block as it crosses a file.
\param Scope       Lexical block.
\param File        Source file.
\param Discriminator DWARF path discriminator value.
```

<a id="sym-1924332"></a>

## llvm::DIBuilder::createLexicalBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 596 · prototype

```
DILexicalBlock * llvm::DIBuilder::createLexicalBlock(DIScope * Scope,DIFile * File,unsigned Line,unsigned Col)
```

Комментарий исходника

```
This creates a descriptor for a lexical block with the
specified parent context.
\param Scope         Parent lexical scope.
\param File          Source file.
\param Line          Line number.
\param Col           Column number.
```

<a id="sym-1924333"></a>

## llvm::DIBuilder::createImportedModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 603 · prototype

```
DIImportedEntity * llvm::DIBuilder::createImportedModule(DIScope * Context,DINamespace * NS,unsigned Line)
```

Комментарий исходника

```
Create a descriptor for an imported module.
\param Context The scope this module is imported into
\param NS The namespace being imported here
\param Line Line number
```

<a id="sym-1924334"></a>

## llvm::DIBuilder::createImportedModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 610 · prototype

```
DIImportedEntity * llvm::DIBuilder::createImportedModule(DIScope * Context,DIImportedEntity * NS,unsigned Line)
```

Комментарий исходника

```
Create a descriptor for an imported module.
\param Context The scope this module is imported into
\param NS An aliased namespace
\param Line Line number
```

<a id="sym-1924335"></a>

## llvm::DIBuilder::createImportedModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 617 · prototype

```
DIImportedEntity * llvm::DIBuilder::createImportedModule(DIScope * Context,DIModule * M,unsigned Line)
```

Комментарий исходника

```
Create a descriptor for an imported module.
\param Context The scope this module is imported into
\param M The module being imported here
\param Line Line number
```

<a id="sym-1924336"></a>

## llvm::DIBuilder::createImportedDeclaration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 625 · prototype

```
DIImportedEntity * llvm::DIBuilder::createImportedDeclaration(DIScope * Context,DINode * Decl,unsigned Line,StringRef Name="")
```

Комментарий исходника

```
Create a descriptor for an imported function.
\param Context The scope this module is imported into
\param Decl The declaration (or definition) of a function, type, or
variable
\param Line Line number
```

<a id="sym-1924337"></a>

## llvm::DIBuilder::insertDeclare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 635 · prototype

```
Instruction * llvm::DIBuilder::insertDeclare(llvm::Value * Storage,DILocalVariable * VarInfo,DIExpression * Expr,const DILocation * DL,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
Insert a new llvm.dbg.declare intrinsic call.
\param Storage     llvm::Value of the variable
\param VarInfo     Variable's debug info descriptor.
\param Expr        A complex location expression.
\param DL          Debug info location.
\param InsertAtEnd Location for the new intrinsic.
```

<a id="sym-1924338"></a>

## llvm::DIBuilder::insertDeclare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 645 · prototype

```
Instruction * llvm::DIBuilder::insertDeclare(llvm::Value * Storage,DILocalVariable * VarInfo,DIExpression * Expr,const DILocation * DL,Instruction * InsertBefore)
```

Комментарий исходника

```
Insert a new llvm.dbg.declare intrinsic call.
\param Storage      llvm::Value of the variable
\param VarInfo      Variable's debug info descriptor.
\param Expr         A complex location expression.
\param DL           Debug info location.
\param InsertBefore Location for the new intrinsic.
```

<a id="sym-1924339"></a>

## llvm::DIBuilder::insertDbgValueIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 656 · prototype

```
Instruction * llvm::DIBuilder::insertDbgValueIntrinsic(llvm::Value * Val,uint64_t Offset,DILocalVariable * VarInfo,DIExpression * Expr,const DILocation * DL,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
Insert a new llvm.dbg.value intrinsic call.
\param Val          llvm::Value of the variable
\param Offset       Offset
\param VarInfo      Variable's debug info descriptor.
\param Expr         A complex location expression.
\param DL           Debug info location.
\param InsertAtEnd Location for the new intrinsic.
```

<a id="sym-1924340"></a>

## llvm::DIBuilder::insertDbgValueIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 669 · prototype

```
Instruction * llvm::DIBuilder::insertDbgValueIntrinsic(llvm::Value * Val,uint64_t Offset,DILocalVariable * VarInfo,DIExpression * Expr,const DILocation * DL,Instruction * InsertBefore)
```

Комментарий исходника

```
Insert a new llvm.dbg.value intrinsic call.
\param Val          llvm::Value of the variable
\param Offset       Offset
\param VarInfo      Variable's debug info descriptor.
\param Expr         A complex location expression.
\param DL           Debug info location.
\param InsertBefore Location for the new intrinsic.
```

<a id="sym-1924341"></a>

## llvm::DIBuilder::replaceVTableHolder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 679 · prototype

```
void llvm::DIBuilder::replaceVTableHolder(DICompositeType * & T,DICompositeType * VTableHolder)
```

Комментарий исходника

```
Replace the vtable holder in the given composite type.

If this creates a self reference, it may orphan some unresolved cycles
in the operands of \c T, so \a DIBuilder needs to track that.
```

<a id="sym-1924342"></a>

## llvm::DIBuilder::replaceArrays

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 687 · prototype

```
void llvm::DIBuilder::replaceArrays(DICompositeType * & T,DINodeArray Elements,DINodeArray TParems=DINodeArray ())
```

Комментарий исходника

```
Replace arrays on a composite type.

If \c T is resolved, but the arrays aren't -- which can happen if \c T
has a self-reference -- \a DIBuilder needs to track the array to
resolve cycles.
```

<a id="sym-1924343"></a>

## llvm::DIBuilder::replaceTemporary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DIBuilder.h, строка 699 · function

```
NodeTy * llvm::DIBuilder::replaceTemporary(TempMDNode && N,NodeTy * Replacement)
```

AST · строки 699–705

```
700 Если (N.get() == Replacement)
701   Возвращает cast<NodeTy>(MDNode::replaceWithUniqued(std::move(N)))
703 Вызывает N->replaceAllUsesWith(Replacement)
704 Возвращает Replacement
```

<a id="sym-1924344"></a>

## llvm::LayoutAlignElem::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 75 · prototype

```
LayoutAlignElem llvm::LayoutAlignElem::get(AlignTypeEnum align_type,unsigned abi_align,unsigned pref_align,uint32_t bit_width)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924345"></a>

## llvm::LayoutAlignElem::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 77 · prototype

```
bool llvm::LayoutAlignElem::operator ==(const LayoutAlignElem & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1924346"></a>

## llvm::PointerAlignElem::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 93 · prototype

```
PointerAlignElem llvm::PointerAlignElem::get(uint32_t AddressSpace,unsigned ABIAlign,unsigned PrefAlign,uint32_t TypeByteWidth)
```

Комментарий исходника

```
Initializer
```

<a id="sym-1924347"></a>

## llvm::PointerAlignElem::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 95 · prototype

```
bool llvm::PointerAlignElem::operator ==(const PointerAlignElem & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1924348"></a>

## llvm::DataLayout::findPointerLowerBound

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 133 · function

```
PointersTy::const_iterator llvm::DataLayout::findPointerLowerBound(uint32_t AddressSpace) const
```

AST · строки 133–135

```
134 Возвращает const_cast<DataLayout *>(this)->findPointerLowerBound(AddressSpace)
```

<a id="sym-1924349"></a>

## llvm::DataLayout::findPointerLowerBound

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 137 · prototype

```
PointersTy::iterator llvm::DataLayout::findPointerLowerBound(uint32_t AddressSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924350"></a>

## llvm::DataLayout::setAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 150 · prototype

```
void llvm::DataLayout::setAlignment(AlignTypeEnum align_type,unsigned abi_align,unsigned pref_align,uint32_t bit_width)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924351"></a>

## llvm::DataLayout::getAlignmentInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 152 · prototype

```
unsigned llvm::DataLayout::getAlignmentInfo(AlignTypeEnum align_type,uint32_t bit_width,bool ABIAlign,Type * Ty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1924352"></a>

## llvm::DataLayout::setPointerAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 154 · prototype

```
void llvm::DataLayout::setPointerAlignment(uint32_t AddrSpace,unsigned ABIAlign,unsigned PrefAlign,uint32_t TypeByteWidth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924353"></a>

## llvm::DataLayout::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 158 · prototype

```
unsigned llvm::DataLayout::getAlignment(Type * Ty,bool abi_or_pref) const
```

Комментарий исходника

```
Internal helper method that returns requested alignment for type.
```

<a id="sym-1924354"></a>

## llvm::DataLayout::validAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 164 · function

```
bool llvm::DataLayout::validAlignment(const LayoutAlignElem & align) const
```

AST · строки 164–166

```
165 Возвращает &align != &InvalidAlignmentElem
```

<a id="sym-1924355"></a>

## llvm::DataLayout::validPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 172 · function

```
bool llvm::DataLayout::validPointer(const PointerAlignElem & align) const
```

AST · строки 172–174

```
173 Возвращает &align != &InvalidPointerElem
```

<a id="sym-1924356"></a>

## llvm::DataLayout::parseSpecifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 178 · prototype

```
void llvm::DataLayout::parseSpecifier(StringRef LayoutDescription)
```

Комментарий исходника

```
Parses a target data specification string. Assert if the string is
malformed.
```

<a id="sym-1924357"></a>

## llvm::DataLayout::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 181 · prototype

```
void llvm::DataLayout::clear()
```

Комментарий исходника

```
Free all internal data structures.
```

<a id="sym-1924358"></a>

## llvm::DataLayout::DataLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 185 · function

```
llvm::DataLayout::DataLayout(StringRef LayoutDescription)
```

AST · строки 185–187

```
185 Инициализирует — : LayoutMap(nullptr)
186 Вызывает reset(LayoutDescription)
```

<a id="sym-1924359"></a>

## llvm::DataLayout::DataLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 190 · prototype

```
llvm::DataLayout::DataLayout(const Module * M)
```

Комментарий исходника

```
Initialize target data from properties stored in the module.
```

<a id="sym-1924360"></a>

## llvm::DataLayout::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 192 · prototype

```
void llvm::DataLayout::init(const Module * M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924361"></a>

## llvm::DataLayout::DataLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 194 · function

```
llvm::DataLayout::DataLayout(const DataLayout & DL)
```

AST · строки 194–194

```
194 Инициализирует — : LayoutMap(nullptr)
194 Записывает в *this значение DL
```

<a id="sym-1924362"></a>

## llvm::DataLayout::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 196 · function

```
DataLayout & llvm::DataLayout::operator =(const DataLayout & DL)
```

Границы Ctags · строки 196–206

```
197 Вызывает clear()
198 Записывает в StringRepresentation значение DL.StringRepresentation
199 Записывает в BigEndian значение DL.isBigEndian()
200 Записывает в StackNaturalAlign значение DL.StackNaturalAlign
201 Записывает в ManglingMode значение DL.ManglingMode
202 Записывает в LegalIntWidths значение DL.LegalIntWidths
203 Записывает в Alignments значение DL.Alignments
204 Записывает в Pointers значение DL.Pointers
205 Возвращает *this
```

<a id="sym-1924363"></a>

## llvm::DataLayout::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 208 · prototype

```
bool llvm::DataLayout::operator ==(const DataLayout & Other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1924364"></a>

## llvm::DataLayout::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 209 · function

```
bool llvm::DataLayout::operator !=(const DataLayout & Other) const
```

AST · строки 209–209

```
209 Возвращает !(*this == Other)
```

<a id="sym-1924365"></a>

## llvm::DataLayout::~DataLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 211 · prototype

```
llvm::DataLayout::~DataLayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-1924366"></a>

## llvm::DataLayout::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 214 · prototype

```
void llvm::DataLayout::reset(StringRef LayoutDescription)
```

Комментарий исходника

```
Parse a data layout string (with fallback to default values).
```

<a id="sym-1924367"></a>

## llvm::DataLayout::isLittleEndian

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 217 · function

```
bool llvm::DataLayout::isLittleEndian() const
```

Возвращает результат применения оператора ! к BigEndian.

AST · строки 217–217

```
217 Возвращает !BigEndian
```

<a id="sym-1924368"></a>

## llvm::DataLayout::isBigEndian

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 218 · function

```
bool llvm::DataLayout::isBigEndian() const
```

AST · строки 218–218

```
218 Возвращает BigEndian
```

<a id="sym-1924369"></a>

## llvm::DataLayout::getStringRepresentation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 225 · function

```
const std::string & llvm::DataLayout::getStringRepresentation() const
```

Границы Ctags · строки 225–227

```
226 Возвращает StringRepresentation
```

<a id="sym-1924370"></a>

## llvm::DataLayout::isDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 230 · function

```
bool llvm::DataLayout::isDefault() const
```

Возвращает результат StringRepresentation.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает StringRepresentation.empty()
```

<a id="sym-1924371"></a>

## llvm::DataLayout::isLegalInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 239 · function

```
bool llvm::DataLayout::isLegalInteger(unsigned Width) const
```

AST · строки 239–244

```
240 Перебор — for (unsigned LegalIntWidth : LegalIntWidths)
241   Если (LegalIntWidth == Width)
242     Возвращает true
243 Возвращает false
```

<a id="sym-1924372"></a>

## llvm::DataLayout::isIllegalInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 246 · function

```
bool llvm::DataLayout::isIllegalInteger(unsigned Width) const
```

AST · строки 246–246

```
246 Возвращает !isLegalInteger(Width)
```

<a id="sym-1924373"></a>

## llvm::DataLayout::exceedsNaturalStackAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 249 · function

```
bool llvm::DataLayout::exceedsNaturalStackAlignment(unsigned Align) const
```

AST · строки 249–251

```
250 Возвращает (StackNaturalAlign != 0) && (Align > StackNaturalAlign)
```

<a id="sym-1924374"></a>

## llvm::DataLayout::getStackAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 253 · function

```
unsigned llvm::DataLayout::getStackAlignment() const
```

AST · строки 253–253

```
253 Возвращает StackNaturalAlign
```

<a id="sym-1924375"></a>

## llvm::DataLayout::hasMicrosoftFastStdCallMangling

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 255 · function

```
bool llvm::DataLayout::hasMicrosoftFastStdCallMangling() const
```

Результат определяет оператор == для левого операнда ManglingMode и правого операнда MM_WinCOFFX86.

AST · строки 255–257

```
256 Возвращает ManglingMode == MM_WinCOFFX86
```

<a id="sym-1924376"></a>

## llvm::DataLayout::hasLinkerPrivateGlobalPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 259 · function

```
bool llvm::DataLayout::hasLinkerPrivateGlobalPrefix() const
```

Результат определяет оператор == для левого операнда ManglingMode и правого операнда MM_MachO.

AST · строки 259–259

```
259 Возвращает ManglingMode == MM_MachO
```

<a id="sym-1924377"></a>

## llvm::DataLayout::getLinkerPrivateGlobalPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 261 · function

```
const char * llvm::DataLayout::getLinkerPrivateGlobalPrefix() const
```

AST · строки 261–265

```
262 Если (ManglingMode == MM_MachO)
263   Возвращает "l"
264 Возвращает ""
```

<a id="sym-1924378"></a>

## llvm::DataLayout::getGlobalPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 267 · function

```
char llvm::DataLayout::getGlobalPrefix() const
```

AST · строки 267–279

```
268 Выбор ветви — switch (ManglingMode)
269   Ветка MM_None
270   Ветка MM_ELF
271   Ветка MM_Mips
272   Ветка MM_WinCOFF
273     Возвращает '\0'
274   Ветка MM_MachO
275   Ветка MM_WinCOFFX86
276     Возвращает '_'
278 Вызывает llvm_unreachable("invalid mangling mode")
```

<a id="sym-1924379"></a>

## llvm::DataLayout::getPrivateGlobalPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 281 · function

```
const char * llvm::DataLayout::getPrivateGlobalPrefix() const
```

AST · строки 281–295

```
282 Выбор ветви — switch (ManglingMode)
283   Ветка MM_None
284     Возвращает ""
285   Ветка MM_ELF
286     Возвращает ".L"
287   Ветка MM_Mips
288     Возвращает "$"
289   Ветка MM_MachO
290   Ветка MM_WinCOFF
291   Ветка MM_WinCOFFX86
292     Возвращает "L"
294 Вызывает llvm_unreachable("invalid mangling mode")
```

<a id="sym-1924380"></a>

## llvm::DataLayout::getManglingComponent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 297 · prototype

```
const char * llvm::DataLayout::getManglingComponent(const Triple & T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924381"></a>

## llvm::DataLayout::fitsInLegalInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 304 · function

```
bool llvm::DataLayout::fitsInLegalInteger(unsigned Width) const
```

AST · строки 304–309

```
305 Перебор — for (unsigned LegalIntWidth : LegalIntWidths)
306   Если (Width <= LegalIntWidth)
307     Возвращает true
308 Возвращает false
```

<a id="sym-1924382"></a>

## llvm::DataLayout::getPointerABIAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 314 · prototype

```
unsigned llvm::DataLayout::getPointerABIAlignment(unsigned AS=0) const
```

Комментарий исходника

```
Layout pointer alignment
FIXME: The defaults need to be removed once all of
the backends/clients are updated.
```

<a id="sym-1924383"></a>

## llvm::DataLayout::getPointerPrefAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 319 · prototype

```
unsigned llvm::DataLayout::getPointerPrefAlignment(unsigned AS=0) const
```

Комментарий исходника

```
Return target's alignment for stack-based pointers
FIXME: The defaults need to be removed once all of
the backends/clients are updated.
```

<a id="sym-1924384"></a>

## llvm::DataLayout::getPointerSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 324 · prototype

```
unsigned llvm::DataLayout::getPointerSize(unsigned AS=0) const
```

Комментарий исходника

```
Layout pointer size
FIXME: The defaults need to be removed once all of
the backends/clients are updated.
```

<a id="sym-1924385"></a>

## llvm::DataLayout::getPointerSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 329 · function

```
unsigned llvm::DataLayout::getPointerSizeInBits(unsigned AS=0) const
```

AST · строки 329–331

```
330 Возвращает getPointerSize(AS) * 8
```

<a id="sym-1924386"></a>

## llvm::DataLayout::getPointerTypeSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 338 · prototype

```
unsigned llvm::DataLayout::getPointerTypeSizeInBits(Type *) const
```

Комментарий исходника

```
Layout pointer size, in bits, based on the type.  If this function is
called with a pointer type, then the type size of the pointer is returned.
If this function is called with a vector of pointers, then the type size
of the pointer is returned.  This should only be called with a pointer or
vector of pointers.
```

<a id="sym-1924387"></a>

## llvm::DataLayout::getPointerTypeSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 340 · function

```
unsigned llvm::DataLayout::getPointerTypeSize(Type * Ty) const
```

AST · строки 340–342

```
341 Возвращает getPointerTypeSizeInBits(Ty) / 8
```

<a id="sym-1924388"></a>

## llvm::DataLayout::getTypeSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 365 · prototype

```
uint64_t llvm::DataLayout::getTypeSizeInBits(Type * Ty) const
```

[Разбор связанной реализации](symbols-1925.md#sym-1924415)

Комментарий исходника

```
\brief Returns the number of bits necessary to hold the specified type.

For example, returns 36 for i36 and 80 for x86_fp80. The type passed must
have a size (Type::isSized() must return true).
```

<a id="sym-1924389"></a>

## llvm::DataLayout::getTypeStoreSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 371 · function

```
uint64_t llvm::DataLayout::getTypeStoreSize(Type * Ty) const
```

AST · строки 371–373

```
372 Возвращает (getTypeSizeInBits(Ty) + 7) / 8
```

<a id="sym-1924390"></a>

## llvm::DataLayout::getTypeStoreSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 379 · function

```
uint64_t llvm::DataLayout::getTypeStoreSizeInBits(Type * Ty) const
```

AST · строки 379–381

```
380 Возвращает 8 * getTypeStoreSize(Ty)
```

<a id="sym-1924391"></a>

## llvm::DataLayout::getTypeAllocSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 388 · function

```
uint64_t llvm::DataLayout::getTypeAllocSize(Type * Ty) const
```

AST · строки 388–391

```
390 Возвращает RoundUpToAlignment(getTypeStoreSize(Ty), getABITypeAlignment(Ty))
```

<a id="sym-1924392"></a>

## llvm::DataLayout::getTypeAllocSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 398 · function

```
uint64_t llvm::DataLayout::getTypeAllocSizeInBits(Type * Ty) const
```

AST · строки 398–400

```
399 Возвращает 8 * getTypeAllocSize(Ty)
```

<a id="sym-1924393"></a>

## llvm::DataLayout::getABITypeAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 403 · prototype

```
unsigned llvm::DataLayout::getABITypeAlignment(Type * Ty) const
```

Комментарий исходника

```
\brief Returns the minimum ABI-required alignment for the specified type.
```

<a id="sym-1924394"></a>

## llvm::DataLayout::getABIIntegerTypeAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 407 · prototype

```
unsigned llvm::DataLayout::getABIIntegerTypeAlignment(unsigned BitWidth) const
```

Комментарий исходника

```
\brief Returns the minimum ABI-required alignment for an integer type of
the specified bitwidth.
```

<a id="sym-1924395"></a>

## llvm::DataLayout::getPrefTypeAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 413 · prototype

```
unsigned llvm::DataLayout::getPrefTypeAlignment(Type * Ty) const
```

Комментарий исходника

```
\brief Returns the preferred stack/global alignment for the specified
type.

This is always at least as good as the ABI alignment.
```

<a id="sym-1924396"></a>

## llvm::DataLayout::getPreferredTypeAlignmentShift

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 417 · prototype

```
unsigned llvm::DataLayout::getPreferredTypeAlignmentShift(Type * Ty) const
```

Комментарий исходника

```
\brief Returns the preferred alignment for the specified type, returned as
log2 of the value (a shift amount).
```

<a id="sym-1924397"></a>

## llvm::DataLayout::getIntPtrType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 421 · prototype

```
IntegerType * llvm::DataLayout::getIntPtrType(LLVMContext & C,unsigned AddressSpace=0) const
```

Комментарий исходника

```
\brief Returns an integer type with size at least as big as that of a
pointer in the given address space.
```

<a id="sym-1924398"></a>

## llvm::DataLayout::getIntPtrType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 425 · prototype

```
Type * llvm::DataLayout::getIntPtrType(Type *) const
```

Комментарий исходника

```
\brief Returns an integer (vector of integer) type with size at least as
big as that of a pointer of the given pointer (vector of pointer) type.
```

<a id="sym-1924399"></a>

## llvm::DataLayout::getSmallestLegalIntType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 429 · prototype

```
Type * llvm::DataLayout::getSmallestLegalIntType(LLVMContext & C,unsigned Width=0) const
```

Комментарий исходника

```
\brief Returns the smallest integer type with size at least as big as
Width bits.
```

<a id="sym-1924400"></a>

## llvm::DataLayout::getLargestLegalIntType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 432 · function

```
Type * llvm::DataLayout::getLargestLegalIntType(LLVMContext & C) const
```

AST · строки 432–435

```
433 Объявляет — unsigned LargestSize = getLargestLegalIntTypeSize();
434 Возвращает (LargestSize == 0) ? nullptr : Type::getIntNTy(C, LargestSize)
```

<a id="sym-1924401"></a>

## llvm::DataLayout::getLargestLegalIntTypeSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 439 · prototype

```
unsigned llvm::DataLayout::getLargestLegalIntTypeSize() const
```

Комментарий исходника

```
\brief Returns the size of largest legal integer type size, or 0 if none
are set.
```

<a id="sym-1924402"></a>

## llvm::DataLayout::getIndexedOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 445 · prototype

```
uint64_t llvm::DataLayout::getIndexedOffset(Type * Ty,ArrayRef<Value * > Indices) const
```

Комментарий исходника

```
\brief Returns the offset from the beginning of the type for the specified
indices.

This is used to implement getelementptr.
```

<a id="sym-1924403"></a>

## llvm::DataLayout::getStructLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 451 · prototype

```
const StructLayout * llvm::DataLayout::getStructLayout(StructType * Ty) const
```

Комментарий исходника

```
\brief Returns a StructLayout object, indicating the alignment of the
struct, its size, and the offsets of its fields.

Note that this information is lazily cached.
```

<a id="sym-1924404"></a>

## llvm::DataLayout::getPreferredAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 456 · prototype

```
unsigned llvm::DataLayout::getPreferredAlignment(const GlobalVariable * GV) const
```

Комментарий исходника

```
\brief Returns the preferred alignment of the specified global.

This includes an explicitly requested alignment (if the global has one).
```

<a id="sym-1924405"></a>

## llvm::DataLayout::getPreferredAlignmentLog

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 462 · prototype

```
unsigned llvm::DataLayout::getPreferredAlignmentLog(const GlobalVariable * GV) const
```

Комментарий исходника

```
\brief Returns the preferred alignment of the specified global, returned
in log form.

This includes an explicitly requested alignment (if the global has one).
```

<a id="sym-1924406"></a>

## llvm::unwrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 465 · function

```
DataLayout * llvm::unwrap(LLVMTargetDataRef P)
```

AST · строки 465–467

```
466 Возвращает reinterpret_cast<DataLayout *>(P)
```

<a id="sym-1924407"></a>

## llvm::wrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 469 · function

```
LLVMTargetDataRef llvm::wrap(const DataLayout * P)
```

AST · строки 469–471

```
470 Возвращает reinterpret_cast<LLVMTargetDataRef>(const_cast<DataLayout *>(P))
```

<a id="sym-1924408"></a>

## llvm::StructLayout::getSizeInBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 481 · function

```
uint64_t llvm::StructLayout::getSizeInBytes() const
```

AST · строки 481–481

```
481 Возвращает StructSize
```

<a id="sym-1924409"></a>

## llvm::StructLayout::getSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 483 · function

```
uint64_t llvm::StructLayout::getSizeInBits() const
```

AST · строки 483–483

```
483 Возвращает 8 * StructSize
```

<a id="sym-1924410"></a>

## llvm::StructLayout::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 485 · function

```
unsigned llvm::StructLayout::getAlignment() const
```

AST · строки 485–485

```
485 Возвращает StructAlignment
```

<a id="sym-1924411"></a>

## llvm::StructLayout::getElementContainingOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 489 · prototype

```
unsigned llvm::StructLayout::getElementContainingOffset(uint64_t Offset) const
```

Комментарий исходника

```
\brief Given a valid byte offset into the structure, returns the structure
index that contains it.
```

<a id="sym-1924412"></a>

## llvm::StructLayout::getElementOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 491 · function

```
uint64_t llvm::StructLayout::getElementOffset(unsigned Idx) const
```

AST · строки 491–494

```
492 Вызывает assert(Idx < NumElements && "Invalid element idx!")
493 Возвращает MemberOffsets[Idx]
```

<a id="sym-1924413"></a>

## llvm::StructLayout::getElementOffsetInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 496 · function

```
uint64_t llvm::StructLayout::getElementOffsetInBits(unsigned Idx) const
```

AST · строки 496–498

```
497 Возвращает getElementOffset(Idx) * 8
```

<a id="sym-1924414"></a>

## llvm::StructLayout::StructLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 502 · prototype

```
llvm::StructLayout::StructLayout(StructType * ST,const DataLayout & DL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924415"></a>

## llvm::DataLayout::getTypeSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DataLayout.h, строка 507 · function

```
uint64_t llvm::DataLayout::getTypeSizeInBits(Type * Ty) const
```

AST · строки 507–548

```
508 Вызывает assert(Ty->isSized() && "Cannot getTypeInfo() on a type that is unsized!")
509 Выбор ветви — switch (Ty->getTypeID())
510   Ветка Type::LabelTyID
511     Возвращает getPointerSizeInBits(0)
512   Ветка Type::PointerTyID
513     Возвращает getPointerSizeInBits(Ty->getPointerAddressSpace())
514   Ветка Type::ArrayTyID
515     Объявляет — ArrayType *ATy = cast<ArrayType>(Ty);
516     Возвращает ATy->getNumElements() * getTypeAllocSizeInBits(ATy->getElementType())
519   Ветка Type::StructTyID
521     Возвращает getStructLayout(cast<StructType>(Ty))->getSizeInBits()
522   Ветка Type::IntegerTyID
523     Возвращает Ty->getIntegerBitWidth()
524   Ветка Type::HalfTyID
525     Возвращает 16
526   Ветка Type::FloatTyID
527     Возвращает 32
528   Ветка Type::DoubleTyID
529   Ветка Type::X86_MMXTyID
530     Возвращает 64
531   Ветка Type::PPC_FP128TyID
532   Ветка Type::FP128TyID
533     Возвращает 128
536   Ветка Type::X86_FP80TyID
537     Возвращает 80
538   Ветка Type::VectorTyID
539     Объявляет — VectorType *VTy = cast<VectorType>(Ty);
542     Возвращает VTy->getNumElements() * getTypeAllocSizeInBits(VTy->getElementType())
545   Ветка default
546     Вызывает llvm_unreachable("DataLayout::getTypeSizeInBits(): Unsupported type")
```

<a id="sym-1924416"></a>

## llvm::getDISubprogram

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 40 · prototype

```
DISubprogram * llvm::getDISubprogram(const MDNode * Scope)
```

Комментарий исходника

```
\brief Find subprogram that is enclosing this scope.
```

<a id="sym-1924417"></a>

## llvm::getDISubprogram

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 45 · prototype

```
DISubprogram * llvm::getDISubprogram(const Function * F)
```

Комментарий исходника

```
\brief Find debug info for a given function.

\returns a valid subprogram, if found. Otherwise, return \c nullptr.
```

<a id="sym-1924418"></a>

## llvm::getDICompositeType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 48 · prototype

```
DICompositeTypeBase * llvm::getDICompositeType(DIType * T)
```

Комментарий исходника

```
\brief Find underlying composite type.
```

<a id="sym-1924419"></a>

## llvm::generateDITypeIdentifierMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 51 · prototype

```
DITypeIdentifierMap llvm::generateDITypeIdentifierMap(const NamedMDNode * CU_Nodes)
```

Комментарий исходника

```
\brief Generate map by visiting all retained types.
```

<a id="sym-1924420"></a>

## llvm::StripDebugInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 58 · prototype

```
bool llvm::StripDebugInfo(Module & M)
```

Комментарий исходника

```
\brief Strip debug info in the module if it exists.

To do this, we remove all calls to the debugger intrinsics and any named
metadata for debugging. We also remove debug locations for instructions.
Return true if module is modified.
```

<a id="sym-1924421"></a>

## llvm::stripDebugInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 59 · prototype

```
bool llvm::stripDebugInfo(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924422"></a>

## llvm::getDebugMetadataVersionFromModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 62 · prototype

```
unsigned llvm::getDebugMetadataVersionFromModule(const Module & M)
```

Комментарий исходника

```
\brief Return Debug Info Metadata Version by checking module flags.
```

<a id="sym-1924423"></a>

## llvm::hasDebugInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 63 · prototype

```
bool llvm::hasDebugInfo(const Module & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924424"></a>

## llvm::DebugInfoFinder::DebugInfoFinder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 75 · function

```
llvm::DebugInfoFinder::DebugInfoFinder()
```

AST · строки 75–75

```
75 Инициализирует — : TypeMapInitialized(false)
75 Пустое тело функции.
```

<a id="sym-1924425"></a>

## llvm::DebugInfoFinder::processModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 78 · prototype

```
void llvm::DebugInfoFinder::processModule(const Module & M)
```

Комментарий исходника

```
\brief Process entire module and collect debug info anchors.
```

<a id="sym-1924426"></a>

## llvm::DebugInfoFinder::processDeclare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 81 · prototype

```
void llvm::DebugInfoFinder::processDeclare(const Module & M,const DbgDeclareInst * DDI)
```

Комментарий исходника

```
\brief Process DbgDeclareInst.
```

<a id="sym-1924427"></a>

## llvm::DebugInfoFinder::processValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 83 · prototype

```
void llvm::DebugInfoFinder::processValue(const Module & M,const DbgValueInst * DVI)
```

Комментарий исходника

```
\brief Process DbgValueInst.
```

<a id="sym-1924428"></a>

## llvm::DebugInfoFinder::processLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 85 · prototype

```
void llvm::DebugInfoFinder::processLocation(const Module & M,const DILocation * Loc)
```

Комментарий исходника

```
\brief Process debug info location.
```

<a id="sym-1924429"></a>

## llvm::DebugInfoFinder::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 88 · prototype

```
void llvm::DebugInfoFinder::reset()
```

Комментарий исходника

```
\brief Clear all lists.
```

<a id="sym-1924430"></a>

## llvm::DebugInfoFinder::appendGlobalVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 92 · prototype

```
bool llvm::DebugInfoFinder::appendGlobalVariable(DIGlobalVariable * DIG)
```

Комментарий исходника

```
HLSL Change Begins.
\brief Append new global variable.
```

<a id="sym-1924431"></a>

## llvm::DebugInfoFinder::InitializeTypeMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 95 · prototype

```
void llvm::DebugInfoFinder::InitializeTypeMap(const Module & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924432"></a>

## llvm::DebugInfoFinder::processType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 97 · prototype

```
void llvm::DebugInfoFinder::processType(DIType * DT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924433"></a>

## llvm::DebugInfoFinder::processSubprogram

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 98 · prototype

```
void llvm::DebugInfoFinder::processSubprogram(DISubprogram * SP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924434"></a>

## llvm::DebugInfoFinder::processScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 99 · prototype

```
void llvm::DebugInfoFinder::processScope(DIScope * Scope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924435"></a>

## llvm::DebugInfoFinder::addCompileUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 100 · prototype

```
bool llvm::DebugInfoFinder::addCompileUnit(DICompileUnit * CU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924436"></a>

## llvm::DebugInfoFinder::addGlobalVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 101 · prototype

```
bool llvm::DebugInfoFinder::addGlobalVariable(DIGlobalVariable * DIG)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924437"></a>

## llvm::DebugInfoFinder::addSubprogram

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 102 · prototype

```
bool llvm::DebugInfoFinder::addSubprogram(DISubprogram * SP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924438"></a>

## llvm::DebugInfoFinder::addType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 103 · prototype

```
bool llvm::DebugInfoFinder::addType(DIType * DT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924439"></a>

## llvm::DebugInfoFinder::addScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 104 · prototype

```
bool llvm::DebugInfoFinder::addScope(DIScope * Scope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924440"></a>

## llvm::DebugInfoFinder::compile_units

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 115 · function

```
iterator_range<compile_unit_iterator> llvm::DebugInfoFinder::compile_units() const
```

AST · строки 115–117

```
116 Возвращает iterator_range<compile_unit_iterator>(CUs.begin(), CUs.end())
```

<a id="sym-1924441"></a>

## llvm::DebugInfoFinder::subprograms

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 119 · function

```
iterator_range<subprogram_iterator> llvm::DebugInfoFinder::subprograms() const
```

AST · строки 119–121

```
120 Возвращает iterator_range<subprogram_iterator>(SPs.begin(), SPs.end())
```

<a id="sym-1924442"></a>

## llvm::DebugInfoFinder::global_variables

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 123 · function

```
iterator_range<global_variable_iterator> llvm::DebugInfoFinder::global_variables() const
```

AST · строки 123–125

```
124 Возвращает iterator_range<global_variable_iterator>(GVs.begin(), GVs.end())
```

<a id="sym-1924443"></a>

## llvm::DebugInfoFinder::types

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 127 · function

```
iterator_range<type_iterator> llvm::DebugInfoFinder::types() const
```

AST · строки 127–129

```
128 Возвращает iterator_range<type_iterator>(TYs.begin(), TYs.end())
```

<a id="sym-1924444"></a>

## llvm::DebugInfoFinder::scopes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 131 · function

```
iterator_range<scope_iterator> llvm::DebugInfoFinder::scopes() const
```

AST · строки 131–133

```
132 Возвращает iterator_range<scope_iterator>(Scopes.begin(), Scopes.end())
```

<a id="sym-1924445"></a>

## llvm::DebugInfoFinder::compile_unit_count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 135 · function

```
unsigned llvm::DebugInfoFinder::compile_unit_count() const
```

Возвращает результат CUs.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает CUs.size()
```

<a id="sym-1924446"></a>

## llvm::DebugInfoFinder::global_variable_count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 136 · function

```
unsigned llvm::DebugInfoFinder::global_variable_count() const
```

Возвращает результат GVs.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает GVs.size()
```

<a id="sym-1924447"></a>

## llvm::DebugInfoFinder::subprogram_count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 137 · function

```
unsigned llvm::DebugInfoFinder::subprogram_count() const
```

Возвращает результат SPs.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает SPs.size()
```

<a id="sym-1924448"></a>

## llvm::DebugInfoFinder::type_count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 138 · function

```
unsigned llvm::DebugInfoFinder::type_count() const
```

Возвращает результат TYs.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает TYs.size()
```

<a id="sym-1924449"></a>

## llvm::DebugInfoFinder::scope_count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 139 · function

```
unsigned llvm::DebugInfoFinder::scope_count() const
```

Возвращает результат Scopes.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает Scopes.size()
```

<a id="sym-1924450"></a>

## llvm::makeSubprogramMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfo.h, строка 154 · prototype

```
DenseMap<const Function *,DISubprogram * > llvm::makeSubprogramMap(const Module & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924451"></a>

## llvm::TypedDINodeRef::TypedDINodeRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 53 · prototype

```
llvm::TypedDINodeRef::TypedDINodeRef()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924452"></a>

## llvm::TypedDINodeRef::TypedDINodeRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 54 · function

```
llvm::TypedDINodeRef::TypedDINodeRef(std::nullptr_t)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1924453"></a>

## llvm::TypedDINodeRef::TypedDINodeRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 57 · function

```
llvm::TypedDINodeRef::TypedDINodeRef(const Metadata * MD)
```

AST · строки 57–59

```
57 Инициализирует — : MD(MD)
58 Вызывает assert((!MD || isa<MDString>(MD) || isa<T>(MD)) && "Expected valid ref")
```

<a id="sym-1924454"></a>

## llvm::TypedDINodeRef::TypedDINodeRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 62 · function

```
llvm::TypedDINodeRef::TypedDINodeRef(const TypedDINodeRef<U> & X,typename std::enable_if<std::is_convertible<U *,T * >::value>::type * =nullptr)
```

AST · строки 62–66

```
66 Инициализирует — : MD(X)
66 Пустое тело функции.
```

<a id="sym-1924455"></a>

## llvm::TypedDINodeRef::operator Metadata*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 68 · function

```
llvm::TypedDINodeRef::operator Metadata*() const
```

Границы Ctags · строки 68–68

```
68 Возвращает const_cast<Metadata *>(MD)
```

<a id="sym-1924456"></a>

## llvm::TypedDINodeRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 70 · function

```
bool llvm::TypedDINodeRef::operator ==(const TypedDINodeRef<T> & X) const
```

Результат определяет оператор == для левого операнда MD и правого операнда X.MD.

AST · строки 70–70

```
70 Возвращает MD == X.MD
```

<a id="sym-1924457"></a>

## llvm::TypedDINodeRef::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 71 · function

```
bool llvm::TypedDINodeRef::operator !=(const TypedDINodeRef<T> & X) const
```

Результат определяет оператор != для левого операнда MD и правого операнда X.MD.

AST · строки 71–71

```
71 Возвращает MD != X.MD
```

<a id="sym-1924458"></a>

## llvm::TypedDINodeRef::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 76 · prototype

```
TypedDINodeRef llvm::TypedDINodeRef::get(const T * N)
```

Комментарий исходника

```
\brief Create a reference.

Get a reference to \c N, using an \a MDString reference if available.
```

<a id="sym-1924459"></a>

## llvm::TypedDINodeRef::resolve

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 78 · function

```
T * llvm::TypedDINodeRef::resolve(const MapTy & Map) const
```

AST · строки 78–89

```
79 Если (!MD)
80   Возвращает nullptr
82 Если (auto *Typed = dyn_cast<T>(MD))
83   Возвращает const_cast<T *>(Typed)
85 Объявляет — auto *S = cast<MDString>(MD);
86 Объявляет — auto I = Map.find(S);
87 Вызывает assert(I != Map.end() && "Missing identifier in type map")
88 Возвращает cast<T>(I->second)
```

<a id="sym-1924460"></a>

## llvm::DITypeRefArray::DITypeRefArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 100 · function

```
llvm::DITypeRefArray::DITypeRefArray(const MDTuple * N)
```

AST · строки 100–100

```
100 Инициализирует — : N(N)
100 Пустое тело функции.
```

<a id="sym-1924461"></a>

## llvm::DITypeRefArray::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 102 · function

```
llvm::DITypeRefArray::operator bool() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 102–102

```
102 Возвращает get()
```

<a id="sym-1924462"></a>

## llvm::DITypeRefArray::operator MDTuple*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 103 · function

```
llvm::DITypeRefArray::operator MDTuple*() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 103–103

```
103 Возвращает get()
```

<a id="sym-1924463"></a>

## llvm::DITypeRefArray::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 105 · function

```
MDTuple * llvm::DITypeRefArray::get() const
```

AST · строки 105–105

```
105 Возвращает const_cast<MDTuple *>(N)
```

<a id="sym-1924464"></a>

## llvm::DITypeRefArray::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 106 · function

```
MDTuple * llvm::DITypeRefArray::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает get()
```

<a id="sym-1924465"></a>

## llvm::DITypeRefArray::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 107 · function

```
MDTuple & llvm::DITypeRefArray::operator *() const
```

Границы Ctags · строки 107–107

```
107 Возвращает *get()
```

<a id="sym-1924466"></a>

## llvm::DITypeRefArray::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 110 · function

```
unsigned llvm::DITypeRefArray::size() const
```

AST · строки 110–110

```
110 Возвращает N ? N->getNumOperands() : 0u
```

<a id="sym-1924467"></a>

## llvm::DITypeRefArray::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 111 · function

```
DITypeRef llvm::DITypeRefArray::operator [](unsigned I) const
```

AST · строки 111–111

```
111 Возвращает DITypeRef(N->getOperand(I))
```

<a id="sym-1924468"></a>

## llvm::DITypeRefArray::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 123 · prototype

```
llvm::DITypeRefArray::iterator::iterator()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924469"></a>

## llvm::DITypeRefArray::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 124 · function

```
llvm::DITypeRefArray::iterator::iterator(MDNode::op_iterator I)
```

AST · строки 124–124

```
124 Инициализирует — : I(I)
124 Пустое тело функции.
```

<a id="sym-1924470"></a>

## llvm::DITypeRefArray::iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 125 · function

```
DITypeRef llvm::DITypeRefArray::iterator::operator *() const
```

Возвращает результат DITypeRef с аргументами *I. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает DITypeRef(*I)
```

<a id="sym-1924471"></a>

## llvm::DITypeRefArray::iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 126 · function

```
iterator & llvm::DITypeRefArray::iterator::operator ++()
```

Границы Ctags · строки 126–129

```
127 Операция — ++I
128 Возвращает *this
```

<a id="sym-1924472"></a>

## llvm::DITypeRefArray::iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 130 · function

```
iterator llvm::DITypeRefArray::iterator::operator ++(int)
```

AST · строки 130–134

```
131 Объявляет — iterator Temp(*this);
132 Операция — ++I
133 Возвращает Temp
```

<a id="sym-1924473"></a>

## llvm::DITypeRefArray::iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 135 · function

```
bool llvm::DITypeRefArray::iterator::operator ==(const iterator & X) const
```

Результат определяет оператор == для левого операнда I и правого операнда X.I.

AST · строки 135–135

```
135 Возвращает I == X.I
```

<a id="sym-1924474"></a>

## llvm::DITypeRefArray::iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 136 · function

```
bool llvm::DITypeRefArray::iterator::operator !=(const iterator & X) const
```

Результат определяет оператор != для левого операнда I и правого операнда X.I.

AST · строки 136–136

```
136 Возвращает I != X.I
```

<a id="sym-1924475"></a>

## llvm::DITypeRefArray::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 140 · function

```
iterator llvm::DITypeRefArray::begin() const
```

AST · строки 140–140

```
140 Возвращает N ? iterator(N->op_begin()) : iterator()
```

<a id="sym-1924476"></a>

## llvm::DITypeRefArray::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 141 · function

```
iterator llvm::DITypeRefArray::end() const
```

AST · строки 141–141

```
141 Возвращает N ? iterator(N->op_end()) : iterator()
```

<a id="sym-1924477"></a>

## llvm::DINode::DINode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 154 · function

```
llvm::DINode::DINode(LLVMContext & C,unsigned ID,StorageType Storage,unsigned Tag,ArrayRef<Metadata * > Ops1,ArrayRef<Metadata * > Ops2=None)
```

AST · строки 154–159

```
156 Инициализирует — : MDNode(C, ID, Storage, Ops1, Ops2)
157 Вызывает assert(Tag < 1u << 16)
158 Записывает в SubclassData16 значение Tag
```

<a id="sym-1924478"></a>

## llvm::DINode::~DINode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 160 · prototype

```
llvm::DINode::~DINode()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924479"></a>

## llvm::DINode::getOperandAs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 162 · function

```
Ty * llvm::DINode::getOperandAs(unsigned I) const
```

AST · строки 162–164

```
163 Возвращает cast_or_null<Ty>(getOperand(I))
```

<a id="sym-1924480"></a>

## llvm::DINode::getStringOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 166 · function

```
StringRef llvm::DINode::getStringOperand(unsigned I) const
```

AST · строки 166–170

```
167 Если (auto *S = getOperandAs<MDString>(I))
168   Возвращает S->getString()
169 Возвращает StringRef()
```

<a id="sym-1924481"></a>

## llvm::DINode::getCanonicalMDString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 172 · function

```
MDString * llvm::DINode::getCanonicalMDString(LLVMContext & Context,StringRef S)
```

AST · строки 172–176

```
173 Если (S.empty())
174   Возвращает nullptr
175 Возвращает MDString::get(Context, S)
```

<a id="sym-1924482"></a>

## llvm::DINode::getTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 179 · function

```
unsigned llvm::DINode::getTag() const
```

AST · строки 179–179

```
179 Возвращает SubclassData16
```

<a id="sym-1924483"></a>

## llvm::DINode::getFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 191 · prototype

```
unsigned llvm::DINode::getFlag(StringRef Flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924484"></a>

## llvm::DINode::getFlagString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 192 · prototype

```
const char * llvm::DINode::getFlagString(unsigned Flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924485"></a>

## llvm::DINode::splitFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 198 · prototype

```
unsigned llvm::DINode::splitFlags(unsigned Flags,SmallVectorImpl<unsigned> & SplitFlags)
```

Комментарий исходника

```
\brief Split up a flags bitfield.

Split \c Flags into \c SplitFlags, a vector of its components.  Returns
any remaining (unrecognized) bits.
```

<a id="sym-1924486"></a>

## llvm::DINode::getRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 201 · function

```
DINodeRef llvm::DINode::getRef() const
```

Возвращает результат DINodeRef::get с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает DINodeRef::get(this)
```

<a id="sym-1924487"></a>

## llvm::DINode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 203 · function

```
bool llvm::DINode::classof(const Metadata * MD)
```

AST · строки 203–229

```
204 Выбор ветви — switch (MD->getMetadataID())
205   Ветка default
206     Возвращает false
207   Ветка GenericDINodeKind
208   Ветка DISubrangeKind
209   Ветка DIEnumeratorKind
210   Ветка DIBasicTypeKind
211   Ветка DIDerivedTypeKind
212   Ветка DICompositeTypeKind
213   Ветка DISubroutineTypeKind
214   Ветка DIFileKind
215   Ветка DICompileUnitKind
216   Ветка DISubprogramKind
217   Ветка DILexicalBlockKind
218   Ветка DILexicalBlockFileKind
219   Ветка DINamespaceKind
220   Ветка DITemplateTypeParameterKind
221   Ветка DITemplateValueParameterKind
222   Ветка DIGlobalVariableKind
223   Ветка DILocalVariableKind
224   Ветка DIObjCPropertyKind
225   Ветка DIImportedEntityKind
226   Ветка DIModuleKind
227     Возвращает true
```

<a id="sym-1924488"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 234 · function

```
SimpleType llvm::simplify_type::getSimplifiedValue(const TypedDINodeRef<T> & MD)
```

AST · строки 234–236

```
235 Возвращает MD
```

<a id="sym-1924489"></a>

## llvm::GenericDINode::GenericDINode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 253 · function

```
llvm::GenericDINode::GenericDINode(LLVMContext & C,StorageType Storage,unsigned Hash,unsigned Tag,ArrayRef<Metadata * > Ops1,ArrayRef<Metadata * > Ops2)
```

AST · строки 253–258

```
256 Инициализирует — : DINode(C, GenericDINodeKind, Storage, Tag, Ops1, Ops2)
257 Вызывает setHash(Hash)
```

<a id="sym-1924490"></a>

## llvm::GenericDINode::~GenericDINode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 259 · function

```
llvm::GenericDINode::~GenericDINode()
```

Передаёт управление dropAllReferences без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 259–259

```
259 Вызывает dropAllReferences()
```

<a id="sym-1924491"></a>

## llvm::GenericDINode::setHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 261 · function

```
void llvm::GenericDINode::setHash(unsigned Hash)
```

Выполняет присваивание SubclassData32 из Hash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 261–261

```
261 Записывает в SubclassData32 значение Hash
```

<a id="sym-1924492"></a>

## llvm::GenericDINode::recalculateHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 262 · prototype

```
void llvm::GenericDINode::recalculateHash()
```

Реализация для этой записи пока не установлена.

<a id="sym-1924493"></a>

## llvm::GenericDINode::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 264 · function

```
GenericDINode * llvm::GenericDINode::getImpl(LLVMContext & Context,unsigned Tag,StringRef Header,ArrayRef<Metadata * > DwarfOps,StorageType Storage,bool ShouldCreate=true)
```

AST · строки 264–269

```
267 Возвращает getImpl(Context, Tag, getCanonicalMDString(Context, Header), DwarfOps, Storage, ShouldCreate)
```

<a id="sym-1924494"></a>

## llvm::GenericDINode::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 271 · prototype

```
GenericDINode * llvm::GenericDINode::getImpl(LLVMContext & Context,unsigned Tag,MDString * Header,ArrayRef<Metadata * > DwarfOps,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924495"></a>

## llvm::GenericDINode::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 275 · function

```
TempGenericDINode llvm::GenericDINode::cloneImpl() const
```

AST · строки 275–279

```
276 Возвращает getTemporary( getContext(), getTag(), getHeader(), SmallVector<Metadata *, 4>(dwarf_op_begin(), dwarf_op_end()))
```

<a id="sym-1924496"></a>

## llvm::GenericDINode::getHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 282 · function

```
unsigned llvm::GenericDINode::getHash() const
```

AST · строки 282–282

```
282 Возвращает SubclassData32
```

<a id="sym-1924497"></a>

## llvm::GenericDINode::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 292 · function

```
llvm::GenericDINode::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–292

```
292 Возвращает cloneImpl()
```

<a id="sym-1924498"></a>

## llvm::GenericDINode::getTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 294 · function

```
unsigned llvm::GenericDINode::getTag() const
```

AST · строки 294–294

```
294 Возвращает SubclassData16
```

<a id="sym-1924499"></a>

## llvm::GenericDINode::getHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 295 · function

```
StringRef llvm::GenericDINode::getHeader() const
```

Возвращает результат getStringOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–295

```
295 Возвращает getStringOperand(0)
```

<a id="sym-1924500"></a>

## llvm::GenericDINode::dwarf_op_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 297 · function

```
op_iterator llvm::GenericDINode::dwarf_op_begin() const
```

AST · строки 297–297

```
297 Возвращает op_begin() + 1
```

<a id="sym-1924501"></a>

## llvm::GenericDINode::dwarf_op_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 298 · function

```
op_iterator llvm::GenericDINode::dwarf_op_end() const
```

Возвращает результат op_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–298

```
298 Возвращает op_end()
```

<a id="sym-1924502"></a>

## llvm::GenericDINode::dwarf_operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 299 · function

```
op_range llvm::GenericDINode::dwarf_operands() const
```

AST · строки 299–301

```
300 Возвращает op_range(dwarf_op_begin(), dwarf_op_end())
```

<a id="sym-1924503"></a>

## llvm::GenericDINode::getNumDwarfOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 303 · function

```
unsigned llvm::GenericDINode::getNumDwarfOperands() const
```

AST · строки 303–303

```
303 Возвращает getNumOperands() - 1
```

<a id="sym-1924504"></a>

## llvm::GenericDINode::getDwarfOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 304 · function

```
const MDOperand & llvm::GenericDINode::getDwarfOperand(unsigned I) const
```

Возвращает результат getOperand с аргументами I + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 304–306

```
305 Возвращает getOperand(I + 1)
```

<a id="sym-1924505"></a>

## llvm::GenericDINode::replaceDwarfOperandWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 307 · function

```
void llvm::GenericDINode::replaceDwarfOperandWith(unsigned I,Metadata * New)
```

Передаёт управление replaceOperandWith с аргументами I + 1, New. Сам вызов записан как отдельная инструкция.

AST · строки 307–309

```
308 Вызывает replaceOperandWith(I + 1, New)
```

<a id="sym-1924506"></a>

## llvm::GenericDINode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 311 · function

```
bool llvm::GenericDINode::classof(const Metadata * MD)
```

AST · строки 311–313

```
312 Возвращает MD->getMetadataID() == GenericDINodeKind
```

<a id="sym-1924507"></a>

## llvm::DISubrange::DISubrange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 327 · function

```
llvm::DISubrange::DISubrange(LLVMContext & C,StorageType Storage,int64_t Count,int64_t LowerBound)
```

AST · строки 327–330

```
329 Инициализирует — : DINode(C, DISubrangeKind, Storage, dwarf::DW_TAG_subrange_type, None), Count(Count), LowerBound(LowerBound)
330 Пустое тело функции.
```

<a id="sym-1924508"></a>

## llvm::DISubrange::~DISubrange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 331 · prototype

```
llvm::DISubrange::~DISubrange()
```

Явное объявление · строки 331–331

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924509"></a>

## llvm::DISubrange::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 333 · prototype

```
DISubrange * llvm::DISubrange::getImpl(LLVMContext & Context,int64_t Count,int64_t LowerBound,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924510"></a>

## llvm::DISubrange::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 337 · function

```
TempDISubrange llvm::DISubrange::cloneImpl() const
```

AST · строки 337–339

```
338 Возвращает getTemporary(getContext(), getCount(), getLowerBound())
```

<a id="sym-1924511"></a>

## llvm::DISubrange::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 345 · function

```
llvm::DISubrange::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–345

```
345 Возвращает cloneImpl()
```

<a id="sym-1924512"></a>

## llvm::DISubrange::getLowerBound

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 347 · function

```
int64_t llvm::DISubrange::getLowerBound() const
```

AST · строки 347–347

```
347 Возвращает LowerBound
```

<a id="sym-1924513"></a>

## llvm::DISubrange::getCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 348 · function

```
int64_t llvm::DISubrange::getCount() const
```

AST · строки 348–348

```
348 Возвращает Count
```

<a id="sym-1924514"></a>

## llvm::DISubrange::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 350 · function

```
bool llvm::DISubrange::classof(const Metadata * MD)
```

AST · строки 350–352

```
351 Возвращает MD->getMetadataID() == DISubrangeKind
```

<a id="sym-1924515"></a>

## llvm::DIEnumerator::DIEnumerator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 365 · function

```
llvm::DIEnumerator::DIEnumerator(LLVMContext & C,StorageType Storage,int64_t Value,ArrayRef<Metadata * > Ops)
```

AST · строки 365–368

```
367 Инициализирует — : DINode(C, DIEnumeratorKind, Storage, dwarf::DW_TAG_enumerator, Ops), Value(Value)
368 Пустое тело функции.
```

<a id="sym-1924516"></a>

## llvm::DIEnumerator::~DIEnumerator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 369 · prototype

```
llvm::DIEnumerator::~DIEnumerator()
```

Явное объявление · строки 369–369

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924517"></a>

## llvm::DIEnumerator::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 371 · function

```
DIEnumerator * llvm::DIEnumerator::getImpl(LLVMContext & Context,int64_t Value,StringRef Name,StorageType Storage,bool ShouldCreate=true)
```

AST · строки 371–376

```
374 Возвращает getImpl(Context, Value, getCanonicalMDString(Context, Name), Storage, ShouldCreate)
```

<a id="sym-1924518"></a>

## llvm::DIEnumerator::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 377 · prototype

```
DIEnumerator * llvm::DIEnumerator::getImpl(LLVMContext & Context,int64_t Value,MDString * Name,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924519"></a>

## llvm::DIEnumerator::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 381 · function

```
TempDIEnumerator llvm::DIEnumerator::cloneImpl() const
```

AST · строки 381–383

```
382 Возвращает getTemporary(getContext(), getValue(), getName())
```

<a id="sym-1924520"></a>

## llvm::DIEnumerator::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 391 · function

```
llvm::DIEnumerator::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–391

```
391 Возвращает cloneImpl()
```

<a id="sym-1924521"></a>

## llvm::DIEnumerator::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 393 · function

```
int64_t llvm::DIEnumerator::getValue() const
```

AST · строки 393–393

```
393 Возвращает Value
```

<a id="sym-1924522"></a>

## llvm::DIEnumerator::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 394 · function

```
StringRef llvm::DIEnumerator::getName() const
```

Возвращает результат getStringOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–394

```
394 Возвращает getStringOperand(0)
```

<a id="sym-1924523"></a>

## llvm::DIEnumerator::getRawName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 396 · function

```
MDString * llvm::DIEnumerator::getRawName() const
```

AST · строки 396–396

```
396 Возвращает getOperandAs<MDString>(0)
```

<a id="sym-1924524"></a>

## llvm::DIEnumerator::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 398 · function

```
bool llvm::DIEnumerator::classof(const Metadata * MD)
```

AST · строки 398–400

```
399 Возвращает MD->getMetadataID() == DIEnumeratorKind
```

<a id="sym-1924525"></a>

## llvm::DIScope::DIScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 411 · function

```
llvm::DIScope::DIScope(LLVMContext & C,unsigned ID,StorageType Storage,unsigned Tag,ArrayRef<Metadata * > Ops)
```

AST · строки 411–413

```
413 Инициализирует — : DINode(C, ID, Storage, Tag, Ops)
413 Пустое тело функции.
```

<a id="sym-1924526"></a>

## llvm::DIScope::~DIScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 414 · prototype

```
llvm::DIScope::~DIScope()
```

Явное объявление · строки 414–414

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924527"></a>

## llvm::DIScope::getFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 417 · function

```
DIFile * llvm::DIScope::getFile() const
```

AST · строки 417–417

```
417 Возвращает cast_or_null<DIFile>(getRawFile())
```

<a id="sym-1924528"></a>

## llvm::DIScope::getFilename

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 419 · prototype

```
StringRef llvm::DIScope::getFilename() const
```

[Разбор связанной реализации](symbols-1925.md#sym-1924546)

<a id="sym-1924529"></a>

## llvm::DIScope::getDirectory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 420 · prototype

```
StringRef llvm::DIScope::getDirectory() const
```

[Разбор связанной реализации](symbols-1925.md#sym-1924547)

<a id="sym-1924530"></a>

## llvm::DIScope::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 422 · prototype

```
StringRef llvm::DIScope::getName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1924531"></a>

## llvm::DIScope::getScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 423 · prototype

```
DIScopeRef llvm::DIScope::getScope() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1924532"></a>

## llvm::DIScope::getRawFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 431 · function

```
Metadata * llvm::DIScope::getRawFile() const
```

AST · строки 431–434

```
432 Возвращает isa<DIFile>(this) ? const_cast<DIScope *>(this) : static_cast<Metadata *>(getOperand(0))
```

<a id="sym-1924533"></a>

## llvm::DIScope::getRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 436 · function

```
DIScopeRef llvm::DIScope::getRef() const
```

Возвращает результат DIScopeRef::get с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–436

```
436 Возвращает DIScopeRef::get(this)
```

<a id="sym-1924534"></a>

## llvm::DIScope::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 438 · function

```
bool llvm::DIScope::classof(const Metadata * MD)
```

AST · строки 438–455

```
439 Выбор ветви — switch (MD->getMetadataID())
440   Ветка default
441     Возвращает false
442   Ветка DIBasicTypeKind
443   Ветка DIDerivedTypeKind
444   Ветка DICompositeTypeKind
445   Ветка DISubroutineTypeKind
446   Ветка DIFileKind
447   Ветка DICompileUnitKind
448   Ветка DISubprogramKind
449   Ветка DILexicalBlockKind
450   Ветка DILexicalBlockFileKind
451   Ветка DINamespaceKind
452   Ветка DIModuleKind
453     Возвращает true
```

<a id="sym-1924535"></a>

## llvm::DIFile::DIFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 466 · function

```
llvm::DIFile::DIFile(LLVMContext & C,StorageType Storage,ArrayRef<Metadata * > Ops)
```

AST · строки 466–467

```
467 Инициализирует — : DIScope(C, DIFileKind, Storage, dwarf::DW_TAG_file_type, Ops)
467 Пустое тело функции.
```

<a id="sym-1924536"></a>

## llvm::DIFile::~DIFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 468 · prototype

```
llvm::DIFile::~DIFile()
```

Явное объявление · строки 468–468

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924537"></a>

## llvm::DIFile::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 470 · function

```
DIFile * llvm::DIFile::getImpl(LLVMContext & Context,StringRef Filename,StringRef Directory,StorageType Storage,bool ShouldCreate=true)
```

AST · строки 470–476

```
473 Возвращает getImpl(Context, getCanonicalMDString(Context, Filename), getCanonicalMDString(Context, Directory), Storage, ShouldCreate)
```

<a id="sym-1924538"></a>

## llvm::DIFile::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 477 · prototype

```
DIFile * llvm::DIFile::getImpl(LLVMContext & Context,MDString * Filename,MDString * Directory,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924539"></a>

## llvm::DIFile::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 481 · function

```
TempDIFile llvm::DIFile::cloneImpl() const
```

AST · строки 481–483

```
482 Возвращает getTemporary(getContext(), getFilename(), getDirectory())
```

<a id="sym-1924540"></a>

## llvm::DIFile::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 491 · function

```
llvm::DIFile::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 491–491

```
491 Возвращает cloneImpl()
```

<a id="sym-1924541"></a>

## llvm::DIFile::getFilename

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 493 · function

```
StringRef llvm::DIFile::getFilename() const
```

Возвращает результат getStringOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–493

```
493 Возвращает getStringOperand(0)
```

<a id="sym-1924542"></a>

## llvm::DIFile::getDirectory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 494 · function

```
StringRef llvm::DIFile::getDirectory() const
```

Возвращает результат getStringOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 494–494

```
494 Возвращает getStringOperand(1)
```

<a id="sym-1924543"></a>

## llvm::DIFile::getRawFilename

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 496 · function

```
MDString * llvm::DIFile::getRawFilename() const
```

AST · строки 496–496

```
496 Возвращает getOperandAs<MDString>(0)
```

<a id="sym-1924544"></a>

## llvm::DIFile::getRawDirectory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 497 · function

```
MDString * llvm::DIFile::getRawDirectory() const
```

AST · строки 497–497

```
497 Возвращает getOperandAs<MDString>(1)
```

<a id="sym-1924545"></a>

## llvm::DIFile::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 499 · function

```
bool llvm::DIFile::classof(const Metadata * MD)
```

AST · строки 499–501

```
500 Возвращает MD->getMetadataID() == DIFileKind
```

<a id="sym-1924546"></a>

## llvm::DIScope::getFilename

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 504 · function

```
StringRef llvm::DIScope::getFilename() const
```

AST · строки 504–508

```
505 Если (auto *F = getFile())
506   Возвращает F->getFilename()
507 Возвращает ""
```

<a id="sym-1924547"></a>

## llvm::DIScope::getDirectory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 510 · function

```
StringRef llvm::DIScope::getDirectory() const
```

AST · строки 510–514

```
511 Если (auto *F = getFile())
512   Возвращает F->getDirectory()
513 Возвращает ""
```

<a id="sym-1924548"></a>

## llvm::DIType::DIType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 529 · function

```
llvm::DIType::DIType(LLVMContext & C,unsigned ID,StorageType Storage,unsigned Tag,unsigned Line,uint64_t SizeInBits,uint64_t AlignInBits,uint64_t OffsetInBits,unsigned Flags,ArrayRef<Metadata * > Ops)
```

AST · строки 529–534

```
532 Инициализирует — : DIScope(C, ID, Storage, Tag, Ops), Line(Line), Flags(Flags), SizeInBits(SizeInBits), AlignInBits(AlignInBits), OffsetInBits(OffsetInBits)
534 Пустое тело функции.
```

<a id="sym-1924549"></a>

## llvm::DIType::~DIType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 535 · prototype

```
llvm::DIType::~DIType()
```

Явное объявление · строки 535–535

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924550"></a>

## llvm::DIType::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 538 · function

```
TempDIType llvm::DIType::clone() const
```

AST · строки 538–540

```
539 Возвращает TempDIType(cast<DIType>(MDNode::clone().release()))
```

<a id="sym-1924551"></a>

## llvm::DIType::getLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 542 · function

```
unsigned llvm::DIType::getLine() const
```

AST · строки 542–542

```
542 Возвращает Line
```

<a id="sym-1924552"></a>

## llvm::DIType::getSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 543 · function

```
uint64_t llvm::DIType::getSizeInBits() const
```

AST · строки 543–543

```
543 Возвращает SizeInBits
```

<a id="sym-1924553"></a>

## llvm::DIType::getAlignInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 544 · function

```
uint64_t llvm::DIType::getAlignInBits() const
```

AST · строки 544–544

```
544 Возвращает AlignInBits
```

<a id="sym-1924554"></a>

## llvm::DIType::getOffsetInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 545 · function

```
uint64_t llvm::DIType::getOffsetInBits() const
```

AST · строки 545–545

```
545 Возвращает OffsetInBits
```

<a id="sym-1924555"></a>

## llvm::DIType::getFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 546 · function

```
unsigned llvm::DIType::getFlags() const
```

AST · строки 546–546

```
546 Возвращает Flags
```

<a id="sym-1924556"></a>

## llvm::DIType::getScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 548 · function

```
DIScopeRef llvm::DIType::getScope() const
```

AST · строки 548–548

```
548 Возвращает DIScopeRef(getRawScope())
```

<a id="sym-1924557"></a>

## llvm::DIType::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 549 · function

```
StringRef llvm::DIType::getName() const
```

Возвращает результат getStringOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–549

```
549 Возвращает getStringOperand(2)
```

<a id="sym-1924558"></a>

## llvm::DIType::getRawScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 552 · function

```
Metadata * llvm::DIType::getRawScope() const
```

Возвращает результат getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–552

```
552 Возвращает getOperand(1)
```

<a id="sym-1924559"></a>

## llvm::DIType::setScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 553 · function

```
void llvm::DIType::setScope(Metadata * scope)
```

Передаёт управление setOperand с аргументами 1, scope. Сам вызов записан как отдельная инструкция.

AST · строки 553–553

```
553 Вызывает setOperand(1, scope)
```

<a id="sym-1924560"></a>

## llvm::DIType::getRawName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 554 · function

```
MDString * llvm::DIType::getRawName() const
```

AST · строки 554–554

```
554 Возвращает getOperandAs<MDString>(2)
```

<a id="sym-1924561"></a>

## llvm::DIType::setFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 556 · function

```
void llvm::DIType::setFlags(unsigned NewFlags)
```

AST · строки 556–559

```
557 Вызывает assert(!isUniqued() && "Cannot set flags on uniqued nodes")
558 Записывает в Flags значение NewFlags
```

<a id="sym-1924562"></a>

## llvm::DIType::isPrivate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 561 · function

```
bool llvm::DIType::isPrivate() const
```

AST · строки 561–563

```
562 Возвращает (getFlags() & FlagAccessibility) == FlagPrivate
```

<a id="sym-1924563"></a>

## llvm::DIType::isProtected

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 564 · function

```
bool llvm::DIType::isProtected() const
```

AST · строки 564–566

```
565 Возвращает (getFlags() & FlagAccessibility) == FlagProtected
```

<a id="sym-1924564"></a>

## llvm::DIType::isPublic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 567 · function

```
bool llvm::DIType::isPublic() const
```

AST · строки 567–569

```
568 Возвращает (getFlags() & FlagAccessibility) == FlagPublic
```

<a id="sym-1924565"></a>

## llvm::DIType::isForwardDecl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 570 · function

```
bool llvm::DIType::isForwardDecl() const
```

AST · строки 570–570

```
570 Возвращает getFlags() & FlagFwdDecl
```

<a id="sym-1924566"></a>

## llvm::DIType::isAppleBlockExtension

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 571 · function

```
bool llvm::DIType::isAppleBlockExtension() const
```

AST · строки 571–571

```
571 Возвращает getFlags() & FlagAppleBlock
```

<a id="sym-1924567"></a>

## llvm::DIType::isBlockByrefStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 572 · function

```
bool llvm::DIType::isBlockByrefStruct() const
```

AST · строки 572–572

```
572 Возвращает getFlags() & FlagBlockByrefStruct
```

<a id="sym-1924568"></a>

## llvm::DIType::isVirtual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 573 · function

```
bool llvm::DIType::isVirtual() const
```

AST · строки 573–573

```
573 Возвращает getFlags() & FlagVirtual
```

<a id="sym-1924569"></a>

## llvm::DIType::isArtificial

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 574 · function

```
bool llvm::DIType::isArtificial() const
```

AST · строки 574–574

```
574 Возвращает getFlags() & FlagArtificial
```

<a id="sym-1924570"></a>

## llvm::DIType::isObjectPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 575 · function

```
bool llvm::DIType::isObjectPointer() const
```

AST · строки 575–575

```
575 Возвращает getFlags() & FlagObjectPointer
```

<a id="sym-1924571"></a>

## llvm::DIType::isObjcClassComplete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 576 · function

```
bool llvm::DIType::isObjcClassComplete() const
```

AST · строки 576–578

```
577 Возвращает getFlags() & FlagObjcClassComplete
```

<a id="sym-1924572"></a>

## llvm::DIType::isVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 579 · function

```
bool llvm::DIType::isVector() const
```

AST · строки 579–579

```
579 Возвращает getFlags() & FlagVector
```

<a id="sym-1924573"></a>

## llvm::DIType::isStaticMember

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 580 · function

```
bool llvm::DIType::isStaticMember() const
```

AST · строки 580–580

```
580 Возвращает getFlags() & FlagStaticMember
```

<a id="sym-1924574"></a>

## llvm::DIType::isLValueReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 581 · function

```
bool llvm::DIType::isLValueReference() const
```

AST · строки 581–581

```
581 Возвращает getFlags() & FlagLValueReference
```

<a id="sym-1924575"></a>

## llvm::DIType::isRValueReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 582 · function

```
bool llvm::DIType::isRValueReference() const
```

AST · строки 582–582

```
582 Возвращает getFlags() & FlagRValueReference
```

<a id="sym-1924576"></a>

## llvm::DIType::getRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 584 · function

```
DITypeRef llvm::DIType::getRef() const
```

Возвращает результат DITypeRef::get с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 584–584

```
584 Возвращает DITypeRef::get(this)
```

<a id="sym-1924577"></a>

## llvm::DIType::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 586 · function

```
bool llvm::DIType::classof(const Metadata * MD)
```

AST · строки 586–596

```
587 Выбор ветви — switch (MD->getMetadataID())
588   Ветка default
589     Возвращает false
590   Ветка DIBasicTypeKind
591   Ветка DIDerivedTypeKind
592   Ветка DICompositeTypeKind
593   Ветка DISubroutineTypeKind
594     Возвращает true
```

<a id="sym-1924578"></a>

## llvm::DIBasicType::DIBasicType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 609 · function

```
llvm::DIBasicType::DIBasicType(LLVMContext & C,StorageType Storage,unsigned Tag,uint64_t SizeInBits,uint64_t AlignInBits,unsigned Encoding,ArrayRef<Metadata * > Ops)
```

AST · строки 609–614

```
612 Инициализирует — : DIType(C, DIBasicTypeKind, Storage, Tag, 0, SizeInBits, AlignInBits, 0, 0, Ops), Encoding(Encoding)
614 Пустое тело функции.
```

<a id="sym-1924579"></a>

## llvm::DIBasicType::~DIBasicType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 615 · prototype

```
llvm::DIBasicType::~DIBasicType()
```

Явное объявление · строки 615–615

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924580"></a>

## llvm::DIBasicType::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 617 · function

```
DIBasicType * llvm::DIBasicType::getImpl(LLVMContext & Context,unsigned Tag,StringRef Name,uint64_t SizeInBits,uint64_t AlignInBits,unsigned Encoding,StorageType Storage,bool ShouldCreate=true)
```

AST · строки 617–623

```
621 Возвращает getImpl(Context, Tag, getCanonicalMDString(Context, Name), SizeInBits, AlignInBits, Encoding, Storage, ShouldCreate)
```

<a id="sym-1924581"></a>

## llvm::DIBasicType::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 624 · prototype

```
DIBasicType * llvm::DIBasicType::getImpl(LLVMContext & Context,unsigned Tag,MDString * Name,uint64_t SizeInBits,uint64_t AlignInBits,unsigned Encoding,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924582"></a>

## llvm::DIBasicType::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 629 · function

```
TempDIBasicType llvm::DIBasicType::cloneImpl() const
```

AST · строки 629–632

```
630 Возвращает getTemporary(getContext(), getTag(), getName(), getSizeInBits(), getAlignInBits(), getEncoding())
```

<a id="sym-1924583"></a>

## llvm::DIBasicType::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 646 · function

```
llvm::DIBasicType::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–646

```
646 Возвращает cloneImpl()
```

<a id="sym-1924584"></a>

## llvm::DIBasicType::getEncoding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 648 · function

```
unsigned llvm::DIBasicType::getEncoding() const
```

AST · строки 648–648

```
648 Возвращает Encoding
```

<a id="sym-1924585"></a>

## llvm::DIBasicType::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 650 · function

```
bool llvm::DIBasicType::classof(const Metadata * MD)
```

AST · строки 650–652

```
651 Возвращает MD->getMetadataID() == DIBasicTypeKind
```

<a id="sym-1924586"></a>

## llvm::DIDerivedTypeBase::DIDerivedTypeBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 660 · function

```
llvm::DIDerivedTypeBase::DIDerivedTypeBase(LLVMContext & C,unsigned ID,StorageType Storage,unsigned Tag,unsigned Line,uint64_t SizeInBits,uint64_t AlignInBits,uint64_t OffsetInBits,unsigned Flags,ArrayRef<Metadata * > Ops)
```

AST · строки 660–665

```
664 Инициализирует — : DIType(C, ID, Storage, Tag, Line, SizeInBits, AlignInBits, OffsetInBits, Flags, Ops)
665 Пустое тело функции.
```

<a id="sym-1924587"></a>

## llvm::DIDerivedTypeBase::~DIDerivedTypeBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 666 · prototype

```
llvm::DIDerivedTypeBase::~DIDerivedTypeBase()
```

Явное объявление · строки 666–666

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924588"></a>

## llvm::DIDerivedTypeBase::getBaseType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 669 · function

```
DITypeRef llvm::DIDerivedTypeBase::getBaseType() const
```

AST · строки 669–669

```
669 Возвращает DITypeRef(getRawBaseType())
```

<a id="sym-1924589"></a>

## llvm::DIDerivedTypeBase::getRawBaseType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 670 · function

```
Metadata * llvm::DIDerivedTypeBase::getRawBaseType() const
```

Возвращает результат getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 670–670

```
670 Возвращает getOperand(3)
```

<a id="sym-1924590"></a>

## llvm::DIDerivedTypeBase::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 672 · function

```
bool llvm::DIDerivedTypeBase::classof(const Metadata * MD)
```

AST · строки 672–676

```
673 Возвращает MD->getMetadataID() == DIDerivedTypeKind || MD->getMetadataID() == DICompositeTypeKind || MD->getMetadataID() == DISubroutineTypeKind
```

<a id="sym-1924591"></a>

## llvm::DIDerivedType::DIDerivedType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 689 · function

```
llvm::DIDerivedType::DIDerivedType(LLVMContext & C,StorageType Storage,unsigned Tag,unsigned Line,uint64_t SizeInBits,uint64_t AlignInBits,uint64_t OffsetInBits,unsigned Flags,ArrayRef<Metadata * > Ops)
```

AST · строки 689–693

```
692 Инициализирует — : DIDerivedTypeBase(C, DIDerivedTypeKind, Storage, Tag, Line, SizeInBits, AlignInBits, OffsetInBits, Flags, Ops)
693 Пустое тело функции.
```

<a id="sym-1924592"></a>

## llvm::DIDerivedType::~DIDerivedType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 694 · prototype

```
llvm::DIDerivedType::~DIDerivedType()
```

Явное объявление · строки 694–694

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924593"></a>

## llvm::DIDerivedType::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 696 · function

```
DIDerivedType * llvm::DIDerivedType::getImpl(LLVMContext & Context,unsigned Tag,StringRef Name,DIFile * File,unsigned Line,DIScopeRef Scope,DITypeRef BaseType,uint64_t SizeInBits,uint64_t AlignInBits,uint64_t OffsetInBits,unsigned Flags,Metadata * ExtraData,StorageType Storage,bool ShouldCreate=true)
```

AST · строки 696–706

```
703 Возвращает getImpl(Context, Tag, getCanonicalMDString(Context, Name), File, Line, Scope, BaseType, SizeInBits, AlignInBits, OffsetInBits, Flags, ExtraData, Storage, ShouldCreate)
```

<a id="sym-1924594"></a>

## llvm::DIDerivedType::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 707 · prototype

```
DIDerivedType * llvm::DIDerivedType::getImpl(LLVMContext & Context,unsigned Tag,MDString * Name,Metadata * File,unsigned Line,Metadata * Scope,Metadata * BaseType,uint64_t SizeInBits,uint64_t AlignInBits,uint64_t OffsetInBits,unsigned Flags,Metadata * ExtraData,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924595"></a>

## llvm::DIDerivedType::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 715 · function

```
TempDIDerivedType llvm::DIDerivedType::cloneImpl() const
```

AST · строки 715–720

```
716 Возвращает getTemporary(getContext(), getTag(), getName(), getFile(), getLine(), getScope(), getBaseType(), getSizeInBits(), getAlignInBits(), getOffsetInBits(), getFlags(), getExtraData())
```

<a id="sym-1924596"></a>

## llvm::DIDerivedType::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 739 · function

```
llvm::DIDerivedType::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–739

```
739 Возвращает cloneImpl()
```

<a id="sym-1924597"></a>

## llvm::DIDerivedType::getExtraData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 748 · function

```
Metadata * llvm::DIDerivedType::getExtraData() const
```

Возвращает результат getRawExtraData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 748–748

```
748 Возвращает getRawExtraData()
```

<a id="sym-1924598"></a>

## llvm::DIDerivedType::getRawExtraData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 749 · function

```
Metadata * llvm::DIDerivedType::getRawExtraData() const
```

Возвращает результат getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 749–749

```
749 Возвращает getOperand(4)
```

<a id="sym-1924599"></a>

## llvm::DIDerivedType::getClassType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 753 · function

```
DITypeRef llvm::DIDerivedType::getClassType() const
```

AST · строки 753–756

```
754 Вызывает assert(getTag() == dwarf::DW_TAG_ptr_to_member_type)
755 Возвращает DITypeRef(getExtraData())
```

<a id="sym-1924600"></a>

## llvm::DIDerivedType::getObjCProperty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 757 · function

```
DIObjCProperty * llvm::DIDerivedType::getObjCProperty() const
```

AST · строки 757–759

```
758 Возвращает dyn_cast_or_null<DIObjCProperty>(getExtraData())
```

<a id="sym-1924601"></a>

## llvm::DIDerivedType::getConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 760 · function

```
Constant * llvm::DIDerivedType::getConstant() const
```

AST · строки 760–765

```
761 Вызывает assert(getTag() == dwarf::DW_TAG_member && isStaticMember())
762 Если (auto *C = cast_or_null<ConstantAsMetadata>(getExtraData()))
763   Возвращает C->getValue()
764 Возвращает nullptr
```

<a id="sym-1924602"></a>

## llvm::DIDerivedType::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 768 · function

```
bool llvm::DIDerivedType::classof(const Metadata * MD)
```

AST · строки 768–770

```
769 Возвращает MD->getMetadataID() == DIDerivedTypeKind
```

<a id="sym-1924603"></a>

## llvm::DICompositeTypeBase::DICompositeTypeBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 780 · function

```
llvm::DICompositeTypeBase::DICompositeTypeBase(LLVMContext & C,unsigned ID,StorageType Storage,unsigned Tag,unsigned Line,unsigned RuntimeLang,uint64_t SizeInBits,uint64_t AlignInBits,uint64_t OffsetInBits,unsigned Flags,ArrayRef<Metadata * > Ops)
```

AST · строки 780–787

```
785 Инициализирует — : DIDerivedTypeBase(C, ID, Storage, Tag, Line, SizeInBits, AlignInBits, OffsetInBits, Flags, Ops), RuntimeLang(RuntimeLang)
787 Пустое тело функции.
```

<a id="sym-1924604"></a>

## llvm::DICompositeTypeBase::~DICompositeTypeBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 788 · prototype

```
llvm::DICompositeTypeBase::~DICompositeTypeBase()
```

Явное объявление · строки 788–788

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924605"></a>

## llvm::DICompositeTypeBase::getElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 796 · function

```
DINodeArray llvm::DICompositeTypeBase::getElements() const
```

AST · строки 796–799

```
797 Вызывает assert(!isa<DISubroutineType>(this) && "no elements for DISubroutineType")
798 Возвращает cast_or_null<MDTuple>(getRawElements())
```

<a id="sym-1924606"></a>

## llvm::DICompositeTypeBase::getVTableHolder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 800 · function

```
DITypeRef llvm::DICompositeTypeBase::getVTableHolder() const
```

AST · строки 800–800

```
800 Возвращает DITypeRef(getRawVTableHolder())
```

<a id="sym-1924607"></a>

## llvm::DICompositeTypeBase::getTemplateParams

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 801 · function

```
DITemplateParameterArray llvm::DICompositeTypeBase::getTemplateParams() const
```

AST · строки 801–803

```
802 Возвращает cast_or_null<MDTuple>(getRawTemplateParams())
```

<a id="sym-1924608"></a>

## llvm::DICompositeTypeBase::getIdentifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 804 · function

```
StringRef llvm::DICompositeTypeBase::getIdentifier() const
```

Возвращает результат getStringOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 804–804

```
804 Возвращает getStringOperand(7)
```

<a id="sym-1924609"></a>

## llvm::DICompositeTypeBase::getRuntimeLang

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 805 · function

```
unsigned llvm::DICompositeTypeBase::getRuntimeLang() const
```

AST · строки 805–805

```
805 Возвращает RuntimeLang
```

<a id="sym-1924610"></a>

## llvm::DICompositeTypeBase::getRawElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 807 · function

```
Metadata * llvm::DICompositeTypeBase::getRawElements() const
```

Возвращает результат getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 807–807

```
807 Возвращает getOperand(4)
```

<a id="sym-1924611"></a>

## llvm::DICompositeTypeBase::getRawVTableHolder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 808 · function

```
Metadata * llvm::DICompositeTypeBase::getRawVTableHolder() const
```

Возвращает результат getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 808–808

```
808 Возвращает getOperand(5)
```

<a id="sym-1924612"></a>

## llvm::DICompositeTypeBase::getRawTemplateParams

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 809 · function

```
Metadata * llvm::DICompositeTypeBase::getRawTemplateParams() const
```

Возвращает результат getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 809–809

```
809 Возвращает getOperand(6)
```

<a id="sym-1924613"></a>

## llvm::DICompositeTypeBase::getRawIdentifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 810 · function

```
MDString * llvm::DICompositeTypeBase::getRawIdentifier() const
```

AST · строки 810–810

```
810 Возвращает getOperandAs<MDString>(7)
```

<a id="sym-1924614"></a>

## llvm::DICompositeTypeBase::replaceElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 818 · function

```
void llvm::DICompositeTypeBase::replaceElements(DINodeArray Elements)
```

AST · строки 818–825

```
819 Ветка препроцессора — #ifndef NDEBUG
820   Перебор — for (DINode *Op : getElements())
821     Вызывает assert(std::find(Elements->op_begin(), Elements->op_end(), Op) && "Lost a member during member list replacement")
824 Вызывает replaceOperandWith(4, Elements.get())
```

<a id="sym-1924615"></a>

## llvm::DICompositeTypeBase::replaceVTableHolder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 826 · function

```
void llvm::DICompositeTypeBase::replaceVTableHolder(DITypeRef VTableHolder)
```

Передаёт управление replaceOperandWith с аргументами 5, VTableHolder. Сам вызов записан как отдельная инструкция.

AST · строки 826–828

```
827 Вызывает replaceOperandWith(5, VTableHolder)
```

<a id="sym-1924616"></a>

## llvm::DICompositeTypeBase::replaceTemplateParams

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 829 · function

```
void llvm::DICompositeTypeBase::replaceTemplateParams(DITemplateParameterArray TemplateParams)
```

AST · строки 829–831

```
830 Вызывает replaceOperandWith(6, TemplateParams.get())
```

<a id="sym-1924617"></a>

## llvm::DICompositeTypeBase::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 834 · function

```
bool llvm::DICompositeTypeBase::classof(const Metadata * MD)
```

AST · строки 834–837

```
835 Возвращает MD->getMetadataID() == DICompositeTypeKind || MD->getMetadataID() == DISubroutineTypeKind
```

<a id="sym-1924618"></a>

## llvm::DICompositeType::DICompositeType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 848 · function

```
llvm::DICompositeType::DICompositeType(LLVMContext & C,StorageType Storage,unsigned Tag,unsigned Line,unsigned RuntimeLang,uint64_t SizeInBits,uint64_t AlignInBits,uint64_t OffsetInBits,unsigned Flags,ArrayRef<Metadata * > Ops)
```

AST · строки 848–854

```
852 Инициализирует — : DICompositeTypeBase(C, DICompositeTypeKind, Storage, Tag, Line, RuntimeLang, SizeInBits, AlignInBits, OffsetInBits, Flags, Ops)
854 Пустое тело функции.
```

<a id="sym-1924619"></a>

## llvm::DICompositeType::~DICompositeType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 855 · prototype

```
llvm::DICompositeType::~DICompositeType()
```

Явное объявление · строки 855–855

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924620"></a>

## llvm::DICompositeType::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 858 · function

```
DICompositeType * llvm::DICompositeType::getImpl(LLVMContext & Context,unsigned Tag,StringRef Name,Metadata * File,unsigned Line,DIScopeRef Scope,DITypeRef BaseType,uint64_t SizeInBits,uint64_t AlignInBits,uint64_t OffsetInBits,uint64_t Flags,DINodeArray Elements,unsigned RuntimeLang,DITypeRef VTableHolder,DITemplateParameterArray TemplateParams,StringRef Identifier,StorageType Storage,bool ShouldCreate=true)
```

AST · строки 858–869

```
864 Возвращает getImpl( Context, Tag, getCanonicalMDString(Context, Name), File, Line, Scope, BaseType, SizeInBits, AlignInBits, OffsetInBits, Flags, Elements.get(), RuntimeLang, VTableHolder, TemplateParams.get(), getCanonicalMDString(Context, Identifier), Storage, ShouldCreate)
```

<a id="sym-1924621"></a>

## llvm::DICompositeType::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 871 · prototype

```
DICompositeType * llvm::DICompositeType::getImpl(LLVMContext & Context,unsigned Tag,MDString * Name,Metadata * File,unsigned Line,Metadata * Scope,Metadata * BaseType,uint64_t SizeInBits,uint64_t AlignInBits,uint64_t OffsetInBits,unsigned Flags,Metadata * Elements,unsigned RuntimeLang,Metadata * VTableHolder,Metadata * TemplateParams,MDString * Identifier,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924622"></a>

## llvm::DICompositeType::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 878 · function

```
TempDICompositeType llvm::DICompositeType::cloneImpl() const
```

AST · строки 878–884

```
879 Возвращает getTemporary(getContext(), getTag(), getName(), getFile(), getLine(), getScope(), getBaseType(), getSizeInBits(), getAlignInBits(), getOffsetInBits(), getFlags(), getElements(), getRuntimeLang(), getVTableHolder(), getTemplateParams(), getIdentifier())
```

<a id="sym-1924623"></a>

## llvm::DICompositeType::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 910 · function

```
llvm::DICompositeType::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 910–910

```
910 Возвращает cloneImpl()
```

<a id="sym-1924624"></a>

## llvm::DICompositeType::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 912 · function

```
bool llvm::DICompositeType::classof(const Metadata * MD)
```

AST · строки 912–914

```
913 Возвращает MD->getMetadataID() == DICompositeTypeKind
```

<a id="sym-1924625"></a>

## llvm::TypedDINodeRef::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 917 · function

```
TypedDINodeRef<T> llvm::TypedDINodeRef::get(const T * N)
```

AST · строки 917–923

```
918 Если (N)
919   Если (auto *Composite = dyn_cast<DICompositeType>(N))
920     Если (auto *S = Composite->getRawIdentifier())
921       Возвращает TypedDINodeRef<T>(S)
922 Возвращает TypedDINodeRef<T>(N)
```

<a id="sym-1924626"></a>

## llvm::DISubroutineType::DISubroutineType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 933 · function

```
llvm::DISubroutineType::DISubroutineType(LLVMContext & C,StorageType Storage,unsigned Flags,ArrayRef<Metadata * > Ops)
```

AST · строки 933–937

```
935 Инициализирует — : DICompositeTypeBase(C, DISubroutineTypeKind, Storage, dwarf::DW_TAG_subroutine_type, 0, 0, 0, 0, 0, Flags, Ops)
937 Пустое тело функции.
```

<a id="sym-1924627"></a>

## llvm::DISubroutineType::~DISubroutineType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 938 · prototype

```
llvm::DISubroutineType::~DISubroutineType()
```

Явное объявление · строки 938–938

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924628"></a>

## llvm::DISubroutineType::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 940 · function

```
DISubroutineType * llvm::DISubroutineType::getImpl(LLVMContext & Context,unsigned Flags,DITypeRefArray TypeArray,StorageType Storage,bool ShouldCreate=true)
```

AST · строки 940–945

```
944 Возвращает getImpl(Context, Flags, TypeArray.get(), Storage, ShouldCreate)
```

<a id="sym-1924629"></a>

## llvm::DISubroutineType::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 946 · prototype

```
DISubroutineType * llvm::DISubroutineType::getImpl(LLVMContext & Context,unsigned Flags,Metadata * TypeArray,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924630"></a>

## llvm::DISubroutineType::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 950 · function

```
TempDISubroutineType llvm::DISubroutineType::cloneImpl() const
```

AST · строки 950–952

```
951 Возвращает getTemporary(getContext(), getFlags(), getTypeArray())
```

<a id="sym-1924631"></a>

## llvm::DISubroutineType::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 961 · function

```
llvm::DISubroutineType::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 961–961

```
961 Возвращает cloneImpl()
```

<a id="sym-1924632"></a>

## llvm::DISubroutineType::getTypeArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 963 · function

```
DITypeRefArray llvm::DISubroutineType::getTypeArray() const
```

AST · строки 963–965

```
964 Возвращает cast_or_null<MDTuple>(getRawTypeArray())
```

<a id="sym-1924633"></a>

## llvm::DISubroutineType::getRawTypeArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 966 · function

```
Metadata * llvm::DISubroutineType::getRawTypeArray() const
```

Возвращает результат getRawElements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 966–966

```
966 Возвращает getRawElements()
```

<a id="sym-1924634"></a>

## llvm::DISubroutineType::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 968 · function

```
bool llvm::DISubroutineType::classof(const Metadata * MD)
```

AST · строки 968–970

```
969 Возвращает MD->getMetadataID() == DISubroutineTypeKind
```

<a id="sym-1924635"></a>

## llvm::DICompileUnit::DICompileUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 984 · function

```
llvm::DICompileUnit::DICompileUnit(LLVMContext & C,StorageType Storage,unsigned SourceLanguage,bool IsOptimized,unsigned RuntimeVersion,unsigned EmissionKind,uint64_t DWOId,ArrayRef<Metadata * > Ops)
```

AST · строки 984–990

```
987 Инициализирует — : DIScope(C, DICompileUnitKind, Storage, dwarf::DW_TAG_compile_unit, Ops), SourceLanguage(SourceLanguage), IsOptimized(IsOptimized), RuntimeVersion(RuntimeVersion), EmissionKind(EmissionKind), DWOId(DWOId)
990 Пустое тело функции.
```

<a id="sym-1924636"></a>

## llvm::DICompileUnit::~DICompileUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 991 · prototype

```
llvm::DICompileUnit::~DICompileUnit()
```

Явное объявление · строки 991–991

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924637"></a>

## llvm::DICompileUnit::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 994 · function

```
DICompileUnit * llvm::DICompileUnit::getImpl(LLVMContext & Context,unsigned SourceLanguage,DIFile * File,StringRef Producer,bool IsOptimized,StringRef Flags,unsigned RuntimeVersion,StringRef SplitDebugFilename,unsigned EmissionKind,DICompositeTypeArray EnumTypes,DITypeArray RetainedTypes,DISubprogramArray Subprograms,DIGlobalVariableArray GlobalVariables,DIImportedEntityArray ImportedEntities,uint64_t DWOId,StorageType Storage,bool ShouldCreate=true)
```

AST · строки 994–1009

```
1002 Возвращает getImpl(Context, SourceLanguage, File, getCanonicalMDString(Context, Producer), IsOptimized, getCanonicalMDString(Context, Flags), RuntimeVersion, getCanonicalMDString(Context, SplitDebugFilename), EmissionKind, EnumTypes.get(), RetainedTypes.get(), Subprograms.get(), GlobalVariables.get(), ImportedEntities.get(), DWOId, Storage, ShouldCreate)
```

<a id="sym-1924638"></a>

## llvm::DICompileUnit::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1011 · prototype

```
DICompileUnit * llvm::DICompileUnit::getImpl(LLVMContext & Context,unsigned SourceLanguage,Metadata * File,MDString * Producer,bool IsOptimized,MDString * Flags,unsigned RuntimeVersion,MDString * SplitDebugFilename,unsigned EmissionKind,Metadata * EnumTypes,Metadata * RetainedTypes,Metadata * Subprograms,Metadata * GlobalVariables,Metadata * ImportedEntities,uint64_t DWOId,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924639"></a>

## llvm::DICompileUnit::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1019 · function

```
TempDICompileUnit llvm::DICompileUnit::cloneImpl() const
```

AST · строки 1019–1025

```
1020 Возвращает getTemporary( getContext(), getSourceLanguage(), getFile(), getProducer(), isOptimized(), getFlags(), getRuntimeVersion(), getSplitDebugFilename(), getEmissionKind(), getEnumTypes(), getRetainedTypes(), getSubprograms(), getGlobalVariables(), getImportedEntities(), DWOId)
```

<a id="sym-1924640"></a>

## llvm::DICompileUnit::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1051 · function

```
llvm::DICompileUnit::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1051–1051

```
1051 Возвращает cloneImpl()
```

<a id="sym-1924641"></a>

## llvm::DICompileUnit::getSourceLanguage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1053 · function

```
unsigned llvm::DICompileUnit::getSourceLanguage() const
```

AST · строки 1053–1053

```
1053 Возвращает SourceLanguage
```

<a id="sym-1924642"></a>

## llvm::DICompileUnit::isOptimized

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1054 · function

```
bool llvm::DICompileUnit::isOptimized() const
```

AST · строки 1054–1054

```
1054 Возвращает IsOptimized
```

<a id="sym-1924643"></a>

## llvm::DICompileUnit::getRuntimeVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1055 · function

```
unsigned llvm::DICompileUnit::getRuntimeVersion() const
```

AST · строки 1055–1055

```
1055 Возвращает RuntimeVersion
```

<a id="sym-1924644"></a>

## llvm::DICompileUnit::getEmissionKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1056 · function

```
unsigned llvm::DICompileUnit::getEmissionKind() const
```

AST · строки 1056–1056

```
1056 Возвращает EmissionKind
```

<a id="sym-1924645"></a>

## llvm::DICompileUnit::getProducer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1057 · function

```
StringRef llvm::DICompileUnit::getProducer() const
```

Возвращает результат getStringOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1057–1057

```
1057 Возвращает getStringOperand(1)
```

<a id="sym-1924646"></a>

## llvm::DICompileUnit::getFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1058 · function

```
StringRef llvm::DICompileUnit::getFlags() const
```

Возвращает результат getStringOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1058–1058

```
1058 Возвращает getStringOperand(2)
```

<a id="sym-1924647"></a>

## llvm::DICompileUnit::getSplitDebugFilename

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1059 · function

```
StringRef llvm::DICompileUnit::getSplitDebugFilename() const
```

Возвращает результат getStringOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1059–1059

```
1059 Возвращает getStringOperand(3)
```

<a id="sym-1924648"></a>

## llvm::DICompileUnit::getEnumTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1060 · function

```
DICompositeTypeArray llvm::DICompileUnit::getEnumTypes() const
```

AST · строки 1060–1062

```
1061 Возвращает cast_or_null<MDTuple>(getRawEnumTypes())
```

<a id="sym-1924649"></a>

## llvm::DICompileUnit::getRetainedTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1063 · function

```
DITypeArray llvm::DICompileUnit::getRetainedTypes() const
```

AST · строки 1063–1065

```
1064 Возвращает cast_or_null<MDTuple>(getRawRetainedTypes())
```

<a id="sym-1924650"></a>

## llvm::DICompileUnit::getSubprograms

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1066 · function

```
DISubprogramArray llvm::DICompileUnit::getSubprograms() const
```

AST · строки 1066–1068

```
1067 Возвращает cast_or_null<MDTuple>(getRawSubprograms())
```

<a id="sym-1924651"></a>

## llvm::DICompileUnit::getGlobalVariables

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1069 · function

```
DIGlobalVariableArray llvm::DICompileUnit::getGlobalVariables() const
```

AST · строки 1069–1071

```
1070 Возвращает cast_or_null<MDTuple>(getRawGlobalVariables())
```

<a id="sym-1924652"></a>

## llvm::DICompileUnit::getImportedEntities

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1072 · function

```
DIImportedEntityArray llvm::DICompileUnit::getImportedEntities() const
```

AST · строки 1072–1074

```
1073 Возвращает cast_or_null<MDTuple>(getRawImportedEntities())
```

<a id="sym-1924653"></a>

## llvm::DICompileUnit::getDWOId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1075 · function

```
unsigned llvm::DICompileUnit::getDWOId() const
```

AST · строки 1075–1075

```
1075 Возвращает DWOId
```

<a id="sym-1924654"></a>

## llvm::DICompileUnit::getRawProducer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1077 · function

```
MDString * llvm::DICompileUnit::getRawProducer() const
```

AST · строки 1077–1077

```
1077 Возвращает getOperandAs<MDString>(1)
```

<a id="sym-1924655"></a>

## llvm::DICompileUnit::getRawFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1078 · function

```
MDString * llvm::DICompileUnit::getRawFlags() const
```

AST · строки 1078–1078

```
1078 Возвращает getOperandAs<MDString>(2)
```

<a id="sym-1924656"></a>

## llvm::DICompileUnit::getRawSplitDebugFilename

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1079 · function

```
MDString * llvm::DICompileUnit::getRawSplitDebugFilename() const
```

AST · строки 1079–1081

```
1080 Возвращает getOperandAs<MDString>(3)
```

<a id="sym-1924657"></a>

## llvm::DICompileUnit::getRawEnumTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1082 · function

```
Metadata * llvm::DICompileUnit::getRawEnumTypes() const
```

Возвращает результат getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1082–1082

```
1082 Возвращает getOperand(4)
```

<a id="sym-1924658"></a>

## llvm::DICompileUnit::getRawRetainedTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1083 · function

```
Metadata * llvm::DICompileUnit::getRawRetainedTypes() const
```

Возвращает результат getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1083–1083

```
1083 Возвращает getOperand(5)
```

<a id="sym-1924659"></a>

## llvm::DICompileUnit::getRawSubprograms

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1084 · function

```
Metadata * llvm::DICompileUnit::getRawSubprograms() const
```

Возвращает результат getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1084–1084

```
1084 Возвращает getOperand(6)
```

<a id="sym-1924660"></a>

## llvm::DICompileUnit::getRawGlobalVariables

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1085 · function

```
Metadata * llvm::DICompileUnit::getRawGlobalVariables() const
```

Возвращает результат getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1085–1085

```
1085 Возвращает getOperand(7)
```

<a id="sym-1924661"></a>

## llvm::DICompileUnit::getRawImportedEntities

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1086 · function

```
Metadata * llvm::DICompileUnit::getRawImportedEntities() const
```

Возвращает результат getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1086–1086

```
1086 Возвращает getOperand(8)
```

<a id="sym-1924662"></a>

## llvm::DICompileUnit::replaceEnumTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1094 · function

```
void llvm::DICompileUnit::replaceEnumTypes(DICompositeTypeArray N)
```

AST · строки 1094–1096

```
1095 Вызывает replaceOperandWith(4, N.get())
```

<a id="sym-1924663"></a>

## llvm::DICompileUnit::replaceRetainedTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1097 · function

```
void llvm::DICompileUnit::replaceRetainedTypes(DITypeArray N)
```

AST · строки 1097–1099

```
1098 Вызывает replaceOperandWith(5, N.get())
```

<a id="sym-1924664"></a>

## llvm::DICompileUnit::replaceSubprograms

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1100 · function

```
void llvm::DICompileUnit::replaceSubprograms(DISubprogramArray N)
```

AST · строки 1100–1102

```
1101 Вызывает replaceOperandWith(6, N.get())
```

<a id="sym-1924665"></a>

## llvm::DICompileUnit::replaceGlobalVariables

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1103 · function

```
void llvm::DICompileUnit::replaceGlobalVariables(DIGlobalVariableArray N)
```

AST · строки 1103–1105

```
1104 Вызывает replaceOperandWith(7, N.get())
```

<a id="sym-1924666"></a>

## llvm::DICompileUnit::replaceImportedEntities

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1106 · function

```
void llvm::DICompileUnit::replaceImportedEntities(DIImportedEntityArray N)
```

AST · строки 1106–1108

```
1107 Вызывает replaceOperandWith(8, N.get())
```

<a id="sym-1924667"></a>

## llvm::DICompileUnit::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1111 · function

```
bool llvm::DICompileUnit::classof(const Metadata * MD)
```

AST · строки 1111–1113

```
1112 Возвращает MD->getMetadataID() == DICompileUnitKind
```

<a id="sym-1924668"></a>

## llvm::DILocalScope::DILocalScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1123 · function

```
llvm::DILocalScope::DILocalScope(LLVMContext & C,unsigned ID,StorageType Storage,unsigned Tag,ArrayRef<Metadata * > Ops)
```

AST · строки 1123–1125

```
1125 Инициализирует — : DIScope(C, ID, Storage, Tag, Ops)
1125 Пустое тело функции.
```

<a id="sym-1924669"></a>

## llvm::DILocalScope::~DILocalScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1126 · prototype

```
llvm::DILocalScope::~DILocalScope()
```

Явное объявление · строки 1126–1126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924670"></a>

## llvm::DILocalScope::getSubprogram

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1133 · prototype

```
DISubprogram * llvm::DILocalScope::getSubprogram() const
```

Комментарий исходника

```
\brief Get the subprogram for this scope.

Return this if it's an \a DISubprogram; otherwise, look up the scope
chain.
```

<a id="sym-1924671"></a>

## llvm::DILocalScope::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1135 · function

```
bool llvm::DILocalScope::classof(const Metadata * MD)
```

AST · строки 1135–1139

```
1136 Возвращает MD->getMetadataID() == DISubprogramKind || MD->getMetadataID() == DILexicalBlockKind || MD->getMetadataID() == DILexicalBlockFileKind
```

<a id="sym-1924672"></a>

## llvm::DILocation::DILocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1152 · prototype

```
llvm::DILocation::DILocation(LLVMContext & C,StorageType Storage,unsigned Line,unsigned Column,ArrayRef<Metadata * > MDs,unsigned Hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924673"></a>

## llvm::DILocation::~DILocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1155 · function

```
llvm::DILocation::~DILocation()
```

Передаёт управление dropAllReferences без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1155–1155

```
1155 Вызывает dropAllReferences()
```

<a id="sym-1924674"></a>

## llvm::DILocation::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1157 · prototype

```
DILocation * llvm::DILocation::getImpl(LLVMContext & Context,unsigned Line,unsigned Column,Metadata * Scope,Metadata * InlinedAt,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924675"></a>

## llvm::DILocation::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1161 · function

```
DILocation * llvm::DILocation::getImpl(LLVMContext & Context,unsigned Line,unsigned Column,DILocalScope * Scope,DILocation * InlinedAt,StorageType Storage,bool ShouldCreate=true)
```

AST · строки 1161–1167

```
1165 Возвращает getImpl(Context, Line, Column, static_cast<Metadata *>(Scope), static_cast<Metadata *>(InlinedAt), Storage, ShouldCreate)
```

<a id="sym-1924676"></a>

## llvm::DILocation::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1169 · function

```
TempDILocation llvm::DILocation::cloneImpl() const
```

AST · строки 1169–1172

```
1170 Возвращает getTemporary(getContext(), getLine(), getColumn(), getScope(), getInlinedAt())
```

<a id="sym-1924677"></a>

## llvm::DILocation::replaceOperandWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1175 · prototype

```
void llvm::DILocation::replaceOperandWith(unsigned I,Metadata * New)
```

Явное объявление · строки 1175–1175

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924678"></a>

## llvm::DILocation::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1188 · function

```
llvm::DILocation::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1188–1188

```
1188 Возвращает cloneImpl()
```

<a id="sym-1924679"></a>

## llvm::DILocation::getLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1190 · function

```
unsigned llvm::DILocation::getLine() const
```

AST · строки 1190–1190

```
1190 Возвращает SubclassData32
```

<a id="sym-1924680"></a>

## llvm::DILocation::getColumn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1191 · function

```
unsigned llvm::DILocation::getColumn() const
```

AST · строки 1191–1191

```
1191 Возвращает SubclassData16
```

<a id="sym-1924681"></a>

## llvm::DILocation::getScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1192 · function

```
DILocalScope * llvm::DILocation::getScope() const
```

AST · строки 1192–1192

```
1192 Возвращает cast<DILocalScope>(getRawScope())
```

<a id="sym-1924682"></a>

## llvm::DILocation::getInlinedAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1193 · function

```
DILocation * llvm::DILocation::getInlinedAt() const
```

AST · строки 1193–1195

```
1194 Возвращает cast_or_null<DILocation>(getRawInlinedAt())
```

<a id="sym-1924683"></a>

## llvm::DILocation::getFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1197 · function

```
DIFile * llvm::DILocation::getFile() const
```

AST · строки 1197–1197

```
1197 Возвращает getScope()->getFile()
```

<a id="sym-1924684"></a>

## llvm::DILocation::getFilename

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1198 · function

```
StringRef llvm::DILocation::getFilename() const
```

AST · строки 1198–1198

```
1198 Возвращает getScope()->getFilename()
```

<a id="sym-1924685"></a>

## llvm::DILocation::getDirectory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1199 · function

```
StringRef llvm::DILocation::getDirectory() const
```

AST · строки 1199–1199

```
1199 Возвращает getScope()->getDirectory()
```

<a id="sym-1924686"></a>

## llvm::DILocation::getInlinedAtScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1205 · function

```
DILocalScope * llvm::DILocation::getInlinedAtScope() const
```

AST · строки 1205–1209

```
1206 Если (auto *IA = getInlinedAt())
1207   Возвращает IA->getInlinedAtScope()
1208 Возвращает getScope()
```

<a id="sym-1924687"></a>

## llvm::DILocation::canDiscriminate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1224 · function

```
bool llvm::DILocation::canDiscriminate(const DILocation & RHS) const
```

AST · строки 1224–1226

```
1225 Возвращает getFilename() != RHS.getFilename() || getLine() != RHS.getLine()
```

<a id="sym-1924688"></a>

## llvm::DILocation::getDiscriminator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1232 · prototype

```
unsigned llvm::DILocation::getDiscriminator() const
```

[Разбор связанной реализации](symbols-1925.md#sym-1924769)

Комментарий исходника

```
\brief Get the DWARF discriminator.

DWARF discriminators distinguish identical file locations between
instructions that are on different basic blocks.
```

<a id="sym-1924689"></a>

## llvm::DILocation::computeNewDiscriminator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1241 · prototype

```
unsigned llvm::DILocation::computeNewDiscriminator() const
```

Комментарий исходника

```
\brief Compute new discriminator in the given context.

This modifies the \a LLVMContext that \c this is in to increment the next
discriminator for \c this's line/filename combination.

FIXME: Delete this.  See comments in implementation and at the only call
site in \a AddDiscriminators::runOnFunction().
```

<a id="sym-1924690"></a>

## llvm::DILocation::getRawScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1243 · function

```
Metadata * llvm::DILocation::getRawScope() const
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1243–1243

```
1243 Возвращает getOperand(0)
```

<a id="sym-1924691"></a>

## llvm::DILocation::getRawInlinedAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1244 · function

```
Metadata * llvm::DILocation::getRawInlinedAt() const
```

AST · строки 1244–1248

```
1245 Если (getNumOperands() == 2)
1246   Возвращает getOperand(1)
1247 Возвращает nullptr
```

<a id="sym-1924692"></a>

## llvm::DILocation::getHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1251 · function

```
unsigned llvm::DILocation::getHash() const
```

AST · строки 1251–1251

```
1251 Возвращает Hash
```

<a id="sym-1924693"></a>

## llvm::DILocation::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1254 · function

```
bool llvm::DILocation::classof(const Metadata * MD)
```

AST · строки 1254–1256

```
1255 Возвращает MD->getMetadataID() == DILocationKind
```

<a id="sym-1924694"></a>

## llvm::DISubprogram::DISubprogram

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1276 · function

```
llvm::DISubprogram::DISubprogram(LLVMContext & C,StorageType Storage,unsigned Line,unsigned ScopeLine,unsigned Virtuality,unsigned VirtualIndex,unsigned Flags,bool IsLocalToUnit,bool IsDefinition,bool IsOptimized,ArrayRef<Metadata * > Ops)
```

AST · строки 1276–1284

```
1280 Инициализирует — : DILocalScope(C, DISubprogramKind, Storage, dwarf::DW_TAG_subprogram, Ops), Line(Line), ScopeLine(ScopeLine), Virtuality(Virtuality), VirtualIndex(VirtualIndex), Flags(Flags), IsLocalToUnit(IsLocalToUnit), IsDefinition(IsDefinition), IsOptimized(IsOptimized)
1284 Пустое тело функции.
```

<a id="sym-1924695"></a>

## llvm::DISubprogram::~DISubprogram

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1285 · prototype

```
llvm::DISubprogram::~DISubprogram()
```

Явное объявление · строки 1285–1285

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924696"></a>

## llvm::DISubprogram::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1288 · function

```
DISubprogram * llvm::DISubprogram::getImpl(LLVMContext & Context,DIScopeRef Scope,StringRef Name,StringRef LinkageName,DIFile * File,unsigned Line,DISubroutineType * Type,bool IsLocalToUnit,bool IsDefinition,unsigned ScopeLine,DITypeRef ContainingType,unsigned Virtuality,unsigned VirtualIndex,unsigned Flags,bool IsOptimized,Constant * Function,DITemplateParameterArray TemplateParams,DISubprogram * Declaration,DILocalVariableArray Variables,StorageType Storage,bool ShouldCreate=true)
```

AST · строки 1288–1303

```
1296 Возвращает getImpl(Context, Scope, getCanonicalMDString(Context, Name), getCanonicalMDString(Context, LinkageName), File, Line, Type, IsLocalToUnit, IsDefinition, ScopeLine, ContainingType, Virtuality, VirtualIndex, Flags, IsOptimized, Function ? ConstantAsMetadata::get(Function) : nullptr, TemplateParams.get(), Declaration, Variables.get(), Storage, ShouldCreate)
```

<a id="sym-1924697"></a>

## llvm::DISubprogram::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1305 · prototype

```
DISubprogram * llvm::DISubprogram::getImpl(LLVMContext & Context,Metadata * Scope,MDString * Name,MDString * LinkageName,Metadata * File,unsigned Line,Metadata * Type,bool IsLocalToUnit,bool IsDefinition,unsigned ScopeLine,Metadata * ContainingType,unsigned Virtuality,unsigned VirtualIndex,unsigned Flags,bool IsOptimized,Metadata * Function,Metadata * TemplateParams,Metadata * Declaration,Metadata * Variables,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924698"></a>

## llvm::DISubprogram::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1313 · function

```
TempDISubprogram llvm::DISubprogram::cloneImpl() const
```

AST · строки 1313–1320

```
1314 Возвращает getTemporary(getContext(), getScope(), getName(), getLinkageName(), getFile(), getLine(), getType(), isLocalToUnit(), isDefinition(), getScopeLine(), getContainingType(), getVirtuality(), getVirtualIndex(), getFlags(), isOptimized(), getFunctionConstant(), getTemplateParams(), getDeclaration(), getVariables())
```

<a id="sym-1924699"></a>

## llvm::DISubprogram::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1349 · function

```
llvm::DISubprogram::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1349–1349

```
1349 Возвращает cloneImpl()
```

<a id="sym-1924700"></a>

## llvm::DISubprogram::getLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1352 · function

```
unsigned llvm::DISubprogram::getLine() const
```

AST · строки 1352–1352

```
1352 Возвращает Line
```

<a id="sym-1924701"></a>

## llvm::DISubprogram::getVirtuality

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1353 · function

```
unsigned llvm::DISubprogram::getVirtuality() const
```

AST · строки 1353–1353

```
1353 Возвращает Virtuality
```

<a id="sym-1924702"></a>

## llvm::DISubprogram::getVirtualIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1354 · function

```
unsigned llvm::DISubprogram::getVirtualIndex() const
```

AST · строки 1354–1354

```
1354 Возвращает VirtualIndex
```

<a id="sym-1924703"></a>

## llvm::DISubprogram::getScopeLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1355 · function

```
unsigned llvm::DISubprogram::getScopeLine() const
```

AST · строки 1355–1355

```
1355 Возвращает ScopeLine
```

<a id="sym-1924704"></a>

## llvm::DISubprogram::getFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1356 · function

```
unsigned llvm::DISubprogram::getFlags() const
```

AST · строки 1356–1356

```
1356 Возвращает Flags
```

<a id="sym-1924705"></a>

## llvm::DISubprogram::isLocalToUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1357 · function

```
bool llvm::DISubprogram::isLocalToUnit() const
```

AST · строки 1357–1357

```
1357 Возвращает IsLocalToUnit
```

<a id="sym-1924706"></a>

## llvm::DISubprogram::isDefinition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1358 · function

```
bool llvm::DISubprogram::isDefinition() const
```

AST · строки 1358–1358

```
1358 Возвращает IsDefinition
```

<a id="sym-1924707"></a>

## llvm::DISubprogram::isOptimized

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1359 · function

```
bool llvm::DISubprogram::isOptimized() const
```

AST · строки 1359–1359

```
1359 Возвращает IsOptimized
```

<a id="sym-1924708"></a>

## llvm::DISubprogram::isArtificial

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1361 · function

```
unsigned llvm::DISubprogram::isArtificial() const
```

AST · строки 1361–1361

```
1361 Возвращает getFlags() & FlagArtificial
```

<a id="sym-1924709"></a>

## llvm::DISubprogram::isPrivate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1362 · function

```
bool llvm::DISubprogram::isPrivate() const
```

AST · строки 1362–1364

```
1363 Возвращает (getFlags() & FlagAccessibility) == FlagPrivate
```

<a id="sym-1924710"></a>

## llvm::DISubprogram::isProtected

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1365 · function

```
bool llvm::DISubprogram::isProtected() const
```

AST · строки 1365–1367

```
1366 Возвращает (getFlags() & FlagAccessibility) == FlagProtected
```

<a id="sym-1924711"></a>

## llvm::DISubprogram::isPublic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1368 · function

```
bool llvm::DISubprogram::isPublic() const
```

AST · строки 1368–1370

```
1369 Возвращает (getFlags() & FlagAccessibility) == FlagPublic
```

<a id="sym-1924712"></a>

## llvm::DISubprogram::isExplicit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1371 · function

```
bool llvm::DISubprogram::isExplicit() const
```

AST · строки 1371–1371

```
1371 Возвращает getFlags() & FlagExplicit
```

<a id="sym-1924713"></a>

## llvm::DISubprogram::isPrototyped

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1372 · function

```
bool llvm::DISubprogram::isPrototyped() const
```

AST · строки 1372–1372

```
1372 Возвращает getFlags() & FlagPrototyped
```

<a id="sym-1924714"></a>

## llvm::DISubprogram::isLValueReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1378 · function

```
unsigned llvm::DISubprogram::isLValueReference() const
```

AST · строки 1378–1380

```
1379 Возвращает getFlags() & FlagLValueReference
```

<a id="sym-1924715"></a>

## llvm::DISubprogram::isRValueReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1386 · function

```
unsigned llvm::DISubprogram::isRValueReference() const
```

AST · строки 1386–1388

```
1387 Возвращает getFlags() & FlagRValueReference
```

<a id="sym-1924716"></a>

## llvm::DISubprogram::getScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1390 · function

```
DIScopeRef llvm::DISubprogram::getScope() const
```

AST · строки 1390–1390

```
1390 Возвращает DIScopeRef(getRawScope())
```

<a id="sym-1924717"></a>

## llvm::DISubprogram::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1392 · function

```
StringRef llvm::DISubprogram::getName() const
```

Возвращает результат getStringOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1392–1392

```
1392 Возвращает getStringOperand(2)
```

<a id="sym-1924718"></a>

## llvm::DISubprogram::getDisplayName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1393 · function

```
StringRef llvm::DISubprogram::getDisplayName() const
```

Возвращает результат getStringOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1393–1393

```
1393 Возвращает getStringOperand(3)
```

<a id="sym-1924719"></a>

## llvm::DISubprogram::getLinkageName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1394 · function

```
StringRef llvm::DISubprogram::getLinkageName() const
```

Возвращает результат getStringOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1394–1394

```
1394 Возвращает getStringOperand(4)
```

<a id="sym-1924720"></a>

## llvm::DISubprogram::getRawName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1396 · function

```
MDString * llvm::DISubprogram::getRawName() const
```

AST · строки 1396–1396

```
1396 Возвращает getOperandAs<MDString>(2)
```

<a id="sym-1924721"></a>

## llvm::DISubprogram::getRawLinkageName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1397 · function

```
MDString * llvm::DISubprogram::getRawLinkageName() const
```

AST · строки 1397–1397

```
1397 Возвращает getOperandAs<MDString>(4)
```

<a id="sym-1924722"></a>

## llvm::DISubprogram::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1399 · function

```
DISubroutineType * llvm::DISubprogram::getType() const
```

AST · строки 1399–1401

```
1400 Возвращает cast_or_null<DISubroutineType>(getRawType())
```

<a id="sym-1924723"></a>

## llvm::DISubprogram::getContainingType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1402 · function

```
DITypeRef llvm::DISubprogram::getContainingType() const
```

AST · строки 1402–1404

```
1403 Возвращает DITypeRef(getRawContainingType())
```

<a id="sym-1924724"></a>

## llvm::DISubprogram::getFunctionConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1406 · function

```
Constant * llvm::DISubprogram::getFunctionConstant() const
```

AST · строки 1406–1410

```
1407 Если (auto *C = cast_or_null<ConstantAsMetadata>(getRawFunction()))
1408   Возвращает C->getValue()
1409 Возвращает nullptr
```

<a id="sym-1924725"></a>

## llvm::DISubprogram::getTemplateParams

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1411 · function

```
DITemplateParameterArray llvm::DISubprogram::getTemplateParams() const
```

AST · строки 1411–1413

```
1412 Возвращает cast_or_null<MDTuple>(getRawTemplateParams())
```

<a id="sym-1924726"></a>

## llvm::DISubprogram::getDeclaration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1414 · function

```
DISubprogram * llvm::DISubprogram::getDeclaration() const
```

AST · строки 1414–1416

```
1415 Возвращает cast_or_null<DISubprogram>(getRawDeclaration())
```

<a id="sym-1924727"></a>

## llvm::DISubprogram::getVariables

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1417 · function

```
DILocalVariableArray llvm::DISubprogram::getVariables() const
```

AST · строки 1417–1419

```
1418 Возвращает cast_or_null<MDTuple>(getRawVariables())
```

<a id="sym-1924728"></a>

## llvm::DISubprogram::getRawScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1421 · function

```
Metadata * llvm::DISubprogram::getRawScope() const
```

Возвращает результат getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1421–1421

```
1421 Возвращает getOperand(1)
```

<a id="sym-1924729"></a>

## llvm::DISubprogram::getRawType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1422 · function

```
Metadata * llvm::DISubprogram::getRawType() const
```

Возвращает результат getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1422–1422

```
1422 Возвращает getOperand(5)
```

<a id="sym-1924730"></a>

## llvm::DISubprogram::getRawContainingType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1423 · function

```
Metadata * llvm::DISubprogram::getRawContainingType() const
```

Возвращает результат getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1423–1423

```
1423 Возвращает getOperand(6)
```

<a id="sym-1924731"></a>

## llvm::DISubprogram::getRawFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1424 · function

```
Metadata * llvm::DISubprogram::getRawFunction() const
```

Возвращает результат getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1424–1424

```
1424 Возвращает getOperand(7)
```

<a id="sym-1924732"></a>

## llvm::DISubprogram::getRawTemplateParams

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1425 · function

```
Metadata * llvm::DISubprogram::getRawTemplateParams() const
```

Возвращает результат getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1425–1425

```
1425 Возвращает getOperand(8)
```

<a id="sym-1924733"></a>

## llvm::DISubprogram::getRawDeclaration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1426 · function

```
Metadata * llvm::DISubprogram::getRawDeclaration() const
```

Возвращает результат getOperand с аргументами 9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1426–1426

```
1426 Возвращает getOperand(9)
```

<a id="sym-1924734"></a>

## llvm::DISubprogram::getRawVariables

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1427 · function

```
Metadata * llvm::DISubprogram::getRawVariables() const
```

Возвращает результат getOperand с аргументами 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1427–1427

```
1427 Возвращает getOperand(10)
```

<a id="sym-1924735"></a>

## llvm::DISubprogram::getFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1434 · prototype

```
Function * llvm::DISubprogram::getFunction() const
```

Комментарий исходника

```
\brief Get a pointer to the function this subprogram describes.

This dyn_casts \a getFunctionConstant() to \a Function.

FIXME: Should this be looking through bitcasts?
```

<a id="sym-1924736"></a>

## llvm::DISubprogram::replaceFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1442 · prototype

```
void llvm::DISubprogram::replaceFunction(Function * F)
```

Комментарий исходника

```
\brief Replace the function.

If \a isUniqued() and not \a isResolved(), this could node will be
RAUW'ed and deleted out from under the caller.  Use a \a TrackingMDRef if
that's a problem.
@{
```

<a id="sym-1924737"></a>

## llvm::DISubprogram::replaceFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1443 · function

```
void llvm::DISubprogram::replaceFunction(ConstantAsMetadata * MD)
```

Передаёт управление replaceOperandWith с аргументами 7, MD. Сам вызов записан как отдельная инструкция.

AST · строки 1443–1443

```
1443 Вызывает replaceOperandWith(7, MD)
```

<a id="sym-1924738"></a>

## llvm::DISubprogram::replaceFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1444 · function

```
void llvm::DISubprogram::replaceFunction(std::nullptr_t)
```

Передаёт управление replaceOperandWith с аргументами 7, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 1444–1444

```
1444 Вызывает replaceOperandWith(7, nullptr)
```

<a id="sym-1924739"></a>

## llvm::DISubprogram::describes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1450 · prototype

```
bool llvm::DISubprogram::describes(const Function * F) const
```

Комментарий исходника

```
\brief Check if this subprogram decribes the given function.

FIXME: Should this be looking through bitcasts?
```

<a id="sym-1924740"></a>

## llvm::DISubprogram::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1452 · function

```
bool llvm::DISubprogram::classof(const Metadata * MD)
```

AST · строки 1452–1454

```
1453 Возвращает MD->getMetadataID() == DISubprogramKind
```

<a id="sym-1924741"></a>

## llvm::DILexicalBlockBase::DILexicalBlockBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1459 · function

```
llvm::DILexicalBlockBase::DILexicalBlockBase(LLVMContext & C,unsigned ID,StorageType Storage,ArrayRef<Metadata * > Ops)
```

AST · строки 1459–1461

```
1461 Инициализирует — : DILocalScope(C, ID, Storage, dwarf::DW_TAG_lexical_block, Ops)
1461 Пустое тело функции.
```

<a id="sym-1924742"></a>

## llvm::DILexicalBlockBase::~DILexicalBlockBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1462 · prototype

```
llvm::DILexicalBlockBase::~DILexicalBlockBase()
```

Явное объявление · строки 1462–1462

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924743"></a>

## llvm::DILexicalBlockBase::getScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1465 · function

```
DILocalScope * llvm::DILexicalBlockBase::getScope() const
```

AST · строки 1465–1465

```
1465 Возвращает cast<DILocalScope>(getRawScope())
```

<a id="sym-1924744"></a>

## llvm::DILexicalBlockBase::getRawScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1467 · function

```
Metadata * llvm::DILexicalBlockBase::getRawScope() const
```

Возвращает результат getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1467–1467

```
1467 Возвращает getOperand(1)
```

<a id="sym-1924745"></a>

## llvm::DILexicalBlockBase::getLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1473 · prototype

```
unsigned llvm::DILexicalBlockBase::getLine() const
```

[Разбор связанной реализации](symbols-1925.md#sym-1924757)

Комментарий исходника

```
\brief Forwarding accessors to LexicalBlock.

TODO: Remove these and update code to use \a DILexicalBlock directly.
@{
```

<a id="sym-1924746"></a>

## llvm::DILexicalBlockBase::getColumn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1474 · prototype

```
unsigned llvm::DILexicalBlockBase::getColumn() const
```

[Разбор связанной реализации](symbols-1925.md#sym-1924758)

<a id="sym-1924747"></a>

## llvm::DILexicalBlockBase::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1476 · function

```
bool llvm::DILexicalBlockBase::classof(const Metadata * MD)
```

AST · строки 1476–1479

```
1477 Возвращает MD->getMetadataID() == DILexicalBlockKind || MD->getMetadataID() == DILexicalBlockFileKind
```

<a id="sym-1924748"></a>

## llvm::DILexicalBlock::DILexicalBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1489 · function

```
llvm::DILexicalBlock::DILexicalBlock(LLVMContext & C,StorageType Storage,unsigned Line,unsigned Column,ArrayRef<Metadata * > Ops)
```

AST · строки 1489–1492

```
1491 Инициализирует — : DILexicalBlockBase(C, DILexicalBlockKind, Storage, Ops), Line(Line), Column(Column)
1492 Пустое тело функции.
```

<a id="sym-1924749"></a>

## llvm::DILexicalBlock::~DILexicalBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1493 · prototype

```
llvm::DILexicalBlock::~DILexicalBlock()
```

Явное объявление · строки 1493–1493

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924750"></a>

## llvm::DILexicalBlock::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1495 · function

```
DILexicalBlock * llvm::DILexicalBlock::getImpl(LLVMContext & Context,DILocalScope * Scope,DIFile * File,unsigned Line,unsigned Column,StorageType Storage,bool ShouldCreate=true)
```

AST · строки 1495–1502

```
1499 Возвращает getImpl(Context, static_cast<Metadata *>(Scope), static_cast<Metadata *>(File), Line, Column, Storage, ShouldCreate)
```

<a id="sym-1924751"></a>

## llvm::DILexicalBlock::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1504 · prototype

```
DILexicalBlock * llvm::DILexicalBlock::getImpl(LLVMContext & Context,Metadata * Scope,Metadata * File,unsigned Line,unsigned Column,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924752"></a>

## llvm::DILexicalBlock::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1508 · function

```
TempDILexicalBlock llvm::DILexicalBlock::cloneImpl() const
```

AST · строки 1508–1511

```
1509 Возвращает getTemporary(getContext(), getScope(), getFile(), getLine(), getColumn())
```

<a id="sym-1924753"></a>

## llvm::DILexicalBlock::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1521 · function

```
llvm::DILexicalBlock::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1521–1521

```
1521 Возвращает cloneImpl()
```

<a id="sym-1924754"></a>

## llvm::DILexicalBlock::getLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1523 · function

```
unsigned llvm::DILexicalBlock::getLine() const
```

AST · строки 1523–1523

```
1523 Возвращает Line
```

<a id="sym-1924755"></a>

## llvm::DILexicalBlock::getColumn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1524 · function

```
unsigned llvm::DILexicalBlock::getColumn() const
```

AST · строки 1524–1524

```
1524 Возвращает Column
```

<a id="sym-1924756"></a>

## llvm::DILexicalBlock::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1526 · function

```
bool llvm::DILexicalBlock::classof(const Metadata * MD)
```

AST · строки 1526–1528

```
1527 Возвращает MD->getMetadataID() == DILexicalBlockKind
```

<a id="sym-1924757"></a>

## llvm::DILexicalBlockBase::getLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1531 · function

```
unsigned llvm::DILexicalBlockBase::getLine() const
```

AST · строки 1531–1535

```
1532 Если (auto *N = dyn_cast<DILexicalBlock>(this))
1533   Возвращает N->getLine()
1534 Возвращает 0
```

<a id="sym-1924758"></a>

## llvm::DILexicalBlockBase::getColumn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1537 · function

```
unsigned llvm::DILexicalBlockBase::getColumn() const
```

AST · строки 1537–1541

```
1538 Если (auto *N = dyn_cast<DILexicalBlock>(this))
1539   Возвращает N->getColumn()
1540 Возвращает 0
```

<a id="sym-1924759"></a>

## llvm::DILexicalBlockFile::DILexicalBlockFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1549 · function

```
llvm::DILexicalBlockFile::DILexicalBlockFile(LLVMContext & C,StorageType Storage,unsigned Discriminator,ArrayRef<Metadata * > Ops)
```

AST · строки 1549–1552

```
1551 Инициализирует — : DILexicalBlockBase(C, DILexicalBlockFileKind, Storage, Ops), Discriminator(Discriminator)
1552 Пустое тело функции.
```

<a id="sym-1924760"></a>

## llvm::DILexicalBlockFile::~DILexicalBlockFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1553 · prototype

```
llvm::DILexicalBlockFile::~DILexicalBlockFile()
```

Явное объявление · строки 1553–1553

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924761"></a>

## llvm::DILexicalBlockFile::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1555 · function

```
DILexicalBlockFile * llvm::DILexicalBlockFile::getImpl(LLVMContext & Context,DILocalScope * Scope,DIFile * File,unsigned Discriminator,StorageType Storage,bool ShouldCreate=true)
```

AST · строки 1555–1562

```
1559 Возвращает getImpl(Context, static_cast<Metadata *>(Scope), static_cast<Metadata *>(File), Discriminator, Storage, ShouldCreate)
```

<a id="sym-1924762"></a>

## llvm::DILexicalBlockFile::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1564 · prototype

```
DILexicalBlockFile * llvm::DILexicalBlockFile::getImpl(LLVMContext & Context,Metadata * Scope,Metadata * File,unsigned Discriminator,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924763"></a>

## llvm::DILexicalBlockFile::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1569 · function

```
TempDILexicalBlockFile llvm::DILexicalBlockFile::cloneImpl() const
```

AST · строки 1569–1572

```
1570 Возвращает getTemporary(getContext(), getScope(), getFile(), getDiscriminator())
```

<a id="sym-1924764"></a>

## llvm::DILexicalBlockFile::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1582 · function

```
llvm::DILexicalBlockFile::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1582–1582

```
1582 Возвращает cloneImpl()
```

<a id="sym-1924765"></a>

## llvm::DILexicalBlockFile::getLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1585 · prototype

```
unsigned llvm::DILexicalBlockFile::getLine() const
```

Явное объявление · строки 1585–1585

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924766"></a>

## llvm::DILexicalBlockFile::getColumn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1586 · prototype

```
unsigned llvm::DILexicalBlockFile::getColumn() const
```

Явное объявление · строки 1586–1586

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924767"></a>

## llvm::DILexicalBlockFile::getDiscriminator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1588 · function

```
unsigned llvm::DILexicalBlockFile::getDiscriminator() const
```

AST · строки 1588–1588

```
1588 Возвращает Discriminator
```

<a id="sym-1924768"></a>

## llvm::DILexicalBlockFile::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1590 · function

```
bool llvm::DILexicalBlockFile::classof(const Metadata * MD)
```

AST · строки 1590–1592

```
1591 Возвращает MD->getMetadataID() == DILexicalBlockFileKind
```

<a id="sym-1924769"></a>

## llvm::DILocation::getDiscriminator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1595 · function

```
unsigned llvm::DILocation::getDiscriminator() const
```

AST · строки 1595–1599

```
1596 Если (auto *F = dyn_cast<DILexicalBlockFile>(getScope()))
1597   Возвращает F->getDiscriminator()
1598 Возвращает 0
```

<a id="sym-1924770"></a>

## llvm::DINamespace::DINamespace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1607 · function

```
llvm::DINamespace::DINamespace(LLVMContext & Context,StorageType Storage,unsigned Line,ArrayRef<Metadata * > Ops)
```

AST · строки 1607–1611

```
1609 Инициализирует — : DIScope(Context, DINamespaceKind, Storage, dwarf::DW_TAG_namespace, Ops), Line(Line)
1611 Пустое тело функции.
```

<a id="sym-1924771"></a>

## llvm::DINamespace::~DINamespace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1612 · prototype

```
llvm::DINamespace::~DINamespace()
```

Явное объявление · строки 1612–1612

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924772"></a>

## llvm::DINamespace::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1614 · function

```
DINamespace * llvm::DINamespace::getImpl(LLVMContext & Context,DIScope * Scope,DIFile * File,StringRef Name,unsigned Line,StorageType Storage,bool ShouldCreate=true)
```

AST · строки 1614–1619

```
1617 Возвращает getImpl(Context, Scope, File, getCanonicalMDString(Context, Name), Line, Storage, ShouldCreate)
```

<a id="sym-1924773"></a>

## llvm::DINamespace::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1620 · prototype

```
DINamespace * llvm::DINamespace::getImpl(LLVMContext & Context,Metadata * Scope,Metadata * File,MDString * Name,unsigned Line,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924774"></a>

## llvm::DINamespace::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1624 · function

```
TempDINamespace llvm::DINamespace::cloneImpl() const
```

AST · строки 1624–1627

```
1625 Возвращает getTemporary(getContext(), getScope(), getFile(), getName(), getLine())
```

<a id="sym-1924775"></a>

## llvm::DINamespace::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1637 · function

```
llvm::DINamespace::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1637–1637

```
1637 Возвращает cloneImpl()
```

<a id="sym-1924776"></a>

## llvm::DINamespace::getLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1639 · function

```
unsigned llvm::DINamespace::getLine() const
```

AST · строки 1639–1639

```
1639 Возвращает Line
```

<a id="sym-1924777"></a>

## llvm::DINamespace::getScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1640 · function

```
DIScope * llvm::DINamespace::getScope() const
```

AST · строки 1640–1640

```
1640 Возвращает cast_or_null<DIScope>(getRawScope())
```

<a id="sym-1924778"></a>

## llvm::DINamespace::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1641 · function

```
StringRef llvm::DINamespace::getName() const
```

Возвращает результат getStringOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1641–1641

```
1641 Возвращает getStringOperand(2)
```

<a id="sym-1924779"></a>

## llvm::DINamespace::getRawScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1643 · function

```
Metadata * llvm::DINamespace::getRawScope() const
```

Возвращает результат getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1643–1643

```
1643 Возвращает getOperand(1)
```

<a id="sym-1924780"></a>

## llvm::DINamespace::getRawName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1644 · function

```
MDString * llvm::DINamespace::getRawName() const
```

AST · строки 1644–1644

```
1644 Возвращает getOperandAs<MDString>(2)
```

<a id="sym-1924781"></a>

## llvm::DINamespace::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1646 · function

```
bool llvm::DINamespace::classof(const Metadata * MD)
```

AST · строки 1646–1648

```
1647 Возвращает MD->getMetadataID() == DINamespaceKind
```

<a id="sym-1924782"></a>

## llvm::DIModule::DIModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1657 · function

```
llvm::DIModule::DIModule(LLVMContext & Context,StorageType Storage,ArrayRef<Metadata * > Ops)
```

AST · строки 1657–1658

```
1658 Инициализирует — : DIScope(Context, DIModuleKind, Storage, dwarf::DW_TAG_module, Ops)
1658 Пустое тело функции.
```

<a id="sym-1924783"></a>

## llvm::DIModule::~DIModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1659 · function

```
llvm::DIModule::~DIModule()
```

AST · строки 1659–1659

```
1659 Пустое тело функции.
```

<a id="sym-1924784"></a>

## llvm::DIModule::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1661 · function

```
DIModule * llvm::DIModule::getImpl(LLVMContext & Context,DIScope * Scope,StringRef Name,StringRef ConfigurationMacros,StringRef IncludePath,StringRef ISysRoot,StorageType Storage,bool ShouldCreate=true)
```

AST · строки 1661–1670

```
1665 Возвращает getImpl(Context, Scope, getCanonicalMDString(Context, Name), getCanonicalMDString(Context, ConfigurationMacros), getCanonicalMDString(Context, IncludePath), getCanonicalMDString(Context, ISysRoot), Storage, ShouldCreate)
```

<a id="sym-1924785"></a>

## llvm::DIModule::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1671 · prototype

```
DIModule * llvm::DIModule::getImpl(LLVMContext & Context,Metadata * Scope,MDString * Name,MDString * ConfigurationMacros,MDString * IncludePath,MDString * ISysRoot,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924786"></a>

## llvm::DIModule::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1676 · function

```
TempDIModule llvm::DIModule::cloneImpl() const
```

AST · строки 1676–1680

```
1677 Возвращает getTemporary(getContext(), getScope(), getName(), getConfigurationMacros(), getIncludePath(), getISysRoot())
```

<a id="sym-1924787"></a>

## llvm::DIModule::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1692 · function

```
llvm::DIModule::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1692–1692

```
1692 Возвращает cloneImpl()
```

<a id="sym-1924788"></a>

## llvm::DIModule::getScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1694 · function

```
DIScope * llvm::DIModule::getScope() const
```

AST · строки 1694–1694

```
1694 Возвращает cast_or_null<DIScope>(getRawScope())
```

<a id="sym-1924789"></a>

## llvm::DIModule::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1695 · function

```
StringRef llvm::DIModule::getName() const
```

Возвращает результат getStringOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1695–1695

```
1695 Возвращает getStringOperand(1)
```

<a id="sym-1924790"></a>

## llvm::DIModule::getConfigurationMacros

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1696 · function

```
StringRef llvm::DIModule::getConfigurationMacros() const
```

Возвращает результат getStringOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1696–1696

```
1696 Возвращает getStringOperand(2)
```

<a id="sym-1924791"></a>

## llvm::DIModule::getIncludePath

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1697 · function

```
StringRef llvm::DIModule::getIncludePath() const
```

Возвращает результат getStringOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1697–1697

```
1697 Возвращает getStringOperand(3)
```

<a id="sym-1924792"></a>

## llvm::DIModule::getISysRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1698 · function

```
StringRef llvm::DIModule::getISysRoot() const
```

Возвращает результат getStringOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1698–1698

```
1698 Возвращает getStringOperand(4)
```

<a id="sym-1924793"></a>

## llvm::DIModule::getRawScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1700 · function

```
Metadata * llvm::DIModule::getRawScope() const
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1700–1700

```
1700 Возвращает getOperand(0)
```

<a id="sym-1924794"></a>

## llvm::DIModule::getRawName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1701 · function

```
MDString * llvm::DIModule::getRawName() const
```

AST · строки 1701–1701

```
1701 Возвращает getOperandAs<MDString>(1)
```

<a id="sym-1924795"></a>

## llvm::DIModule::getRawConfigurationMacros

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1702 · function

```
MDString * llvm::DIModule::getRawConfigurationMacros() const
```

AST · строки 1702–1702

```
1702 Возвращает getOperandAs<MDString>(2)
```

<a id="sym-1924796"></a>

## llvm::DIModule::getRawIncludePath

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1703 · function

```
MDString * llvm::DIModule::getRawIncludePath() const
```

AST · строки 1703–1703

```
1703 Возвращает getOperandAs<MDString>(3)
```

<a id="sym-1924797"></a>

## llvm::DIModule::getRawISysRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1704 · function

```
MDString * llvm::DIModule::getRawISysRoot() const
```

AST · строки 1704–1704

```
1704 Возвращает getOperandAs<MDString>(4)
```

<a id="sym-1924798"></a>

## llvm::DIModule::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1706 · function

```
bool llvm::DIModule::classof(const Metadata * MD)
```

AST · строки 1706–1708

```
1707 Возвращает MD->getMetadataID() == DIModuleKind
```

<a id="sym-1924799"></a>

## llvm::DITemplateParameter::DITemplateParameter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1714 · function

```
llvm::DITemplateParameter::DITemplateParameter(LLVMContext & Context,unsigned ID,StorageType Storage,unsigned Tag,ArrayRef<Metadata * > Ops)
```

AST · строки 1714–1716

```
1716 Инициализирует — : DINode(Context, ID, Storage, Tag, Ops)
1716 Пустое тело функции.
```

<a id="sym-1924800"></a>

## llvm::DITemplateParameter::~DITemplateParameter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1717 · prototype

```
llvm::DITemplateParameter::~DITemplateParameter()
```

Явное объявление · строки 1717–1717

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924801"></a>

## llvm::DITemplateParameter::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1720 · function

```
StringRef llvm::DITemplateParameter::getName() const
```

Возвращает результат getStringOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1720–1720

```
1720 Возвращает getStringOperand(0)
```

<a id="sym-1924802"></a>

## llvm::DITemplateParameter::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1721 · function

```
DITypeRef llvm::DITemplateParameter::getType() const
```

AST · строки 1721–1721

```
1721 Возвращает DITypeRef(getRawType())
```

<a id="sym-1924803"></a>

## llvm::DITemplateParameter::getRawName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1723 · function

```
MDString * llvm::DITemplateParameter::getRawName() const
```

AST · строки 1723–1723

```
1723 Возвращает getOperandAs<MDString>(0)
```

<a id="sym-1924804"></a>

## llvm::DITemplateParameter::getRawType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1724 · function

```
Metadata * llvm::DITemplateParameter::getRawType() const
```

Возвращает результат getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1724–1724

```
1724 Возвращает getOperand(1)
```

<a id="sym-1924805"></a>

## llvm::DITemplateParameter::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1726 · function

```
bool llvm::DITemplateParameter::classof(const Metadata * MD)
```

AST · строки 1726–1729

```
1727 Возвращает MD->getMetadataID() == DITemplateTypeParameterKind || MD->getMetadataID() == DITemplateValueParameterKind
```

<a id="sym-1924806"></a>

## llvm::DITemplateTypeParameter::DITemplateTypeParameter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1736 · function

```
llvm::DITemplateTypeParameter::DITemplateTypeParameter(LLVMContext & Context,StorageType Storage,ArrayRef<Metadata * > Ops)
```

AST · строки 1736–1739

```
1738 Инициализирует — : DITemplateParameter(Context, DITemplateTypeParameterKind, Storage, dwarf::DW_TAG_template_type_parameter, Ops)
1739 Пустое тело функции.
```

<a id="sym-1924807"></a>

## llvm::DITemplateTypeParameter::~DITemplateTypeParameter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1740 · prototype

```
llvm::DITemplateTypeParameter::~DITemplateTypeParameter()
```

Явное объявление · строки 1740–1740

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924808"></a>

## llvm::DITemplateTypeParameter::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1742 · function

```
DITemplateTypeParameter * llvm::DITemplateTypeParameter::getImpl(LLVMContext & Context,StringRef Name,DITypeRef Type,StorageType Storage,bool ShouldCreate=true)
```

AST · строки 1742–1747

```
1745 Возвращает getImpl(Context, getCanonicalMDString(Context, Name), Type, Storage, ShouldCreate)
```

<a id="sym-1924809"></a>

## llvm::DITemplateTypeParameter::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1748 · prototype

```
DITemplateTypeParameter * llvm::DITemplateTypeParameter::getImpl(LLVMContext & Context,MDString * Name,Metadata * Type,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924810"></a>

## llvm::DITemplateTypeParameter::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1752 · function

```
TempDITemplateTypeParameter llvm::DITemplateTypeParameter::cloneImpl() const
```

AST · строки 1752–1754

```
1753 Возвращает getTemporary(getContext(), getName(), getType())
```

<a id="sym-1924811"></a>

## llvm::DITemplateTypeParameter::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1762 · function

```
llvm::DITemplateTypeParameter::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1762–1762

```
1762 Возвращает cloneImpl()
```

<a id="sym-1924812"></a>

## llvm::DITemplateTypeParameter::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1764 · function

```
bool llvm::DITemplateTypeParameter::classof(const Metadata * MD)
```

AST · строки 1764–1766

```
1765 Возвращает MD->getMetadataID() == DITemplateTypeParameterKind
```

<a id="sym-1924813"></a>

## llvm::DITemplateValueParameter::DITemplateValueParameter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1773 · function

```
llvm::DITemplateValueParameter::DITemplateValueParameter(LLVMContext & Context,StorageType Storage,unsigned Tag,ArrayRef<Metadata * > Ops)
```

AST · строки 1773–1776

```
1775 Инициализирует — : DITemplateParameter(Context, DITemplateValueParameterKind, Storage, Tag, Ops)
1776 Пустое тело функции.
```

<a id="sym-1924814"></a>

## llvm::DITemplateValueParameter::~DITemplateValueParameter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1777 · prototype

```
llvm::DITemplateValueParameter::~DITemplateValueParameter()
```

Явное объявление · строки 1777–1777

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924815"></a>

## llvm::DITemplateValueParameter::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1779 · function

```
DITemplateValueParameter * llvm::DITemplateValueParameter::getImpl(LLVMContext & Context,unsigned Tag,StringRef Name,DITypeRef Type,Metadata * Value,StorageType Storage,bool ShouldCreate=true)
```

AST · строки 1779–1785

```
1783 Возвращает getImpl(Context, Tag, getCanonicalMDString(Context, Name), Type, Value, Storage, ShouldCreate)
```

<a id="sym-1924816"></a>

## llvm::DITemplateValueParameter::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1786 · prototype

```
DITemplateValueParameter * llvm::DITemplateValueParameter::getImpl(LLVMContext & Context,unsigned Tag,MDString * Name,Metadata * Type,Metadata * Value,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924817"></a>

## llvm::DITemplateValueParameter::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1791 · function

```
TempDITemplateValueParameter llvm::DITemplateValueParameter::cloneImpl() const
```

AST · строки 1791–1794

```
1792 Возвращает getTemporary(getContext(), getTag(), getName(), getType(), getValue())
```

<a id="sym-1924818"></a>

## llvm::DITemplateValueParameter::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1804 · function

```
llvm::DITemplateValueParameter::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1804–1804

```
1804 Возвращает cloneImpl()
```

<a id="sym-1924819"></a>

## llvm::DITemplateValueParameter::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1806 · function

```
Metadata * llvm::DITemplateValueParameter::getValue() const
```

Возвращает результат getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1806–1806

```
1806 Возвращает getOperand(2)
```

<a id="sym-1924820"></a>

## llvm::DITemplateValueParameter::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1808 · function

```
bool llvm::DITemplateValueParameter::classof(const Metadata * MD)
```

AST · строки 1808–1810

```
1809 Возвращает MD->getMetadataID() == DITemplateValueParameterKind
```

<a id="sym-1924821"></a>

## llvm::DIVariable::DIVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1820 · function

```
llvm::DIVariable::DIVariable(LLVMContext & C,unsigned ID,StorageType Storage,unsigned Tag,unsigned Line,ArrayRef<Metadata * > Ops)
```

AST · строки 1820–1822

```
1822 Инициализирует — : DINode(C, ID, Storage, Tag, Ops), Line(Line)
1822 Пустое тело функции.
```

<a id="sym-1924822"></a>

## llvm::DIVariable::~DIVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1823 · prototype

```
llvm::DIVariable::~DIVariable()
```

Явное объявление · строки 1823–1823

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924823"></a>

## llvm::DIVariable::getLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1826 · function

```
unsigned llvm::DIVariable::getLine() const
```

AST · строки 1826–1826

```
1826 Возвращает Line
```

<a id="sym-1924824"></a>

## llvm::DIVariable::getScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1827 · function

```
DIScope * llvm::DIVariable::getScope() const
```

AST · строки 1827–1827

```
1827 Возвращает cast_or_null<DIScope>(getRawScope())
```

<a id="sym-1924825"></a>

## llvm::DIVariable::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1828 · function

```
StringRef llvm::DIVariable::getName() const
```

Возвращает результат getStringOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1828–1828

```
1828 Возвращает getStringOperand(1)
```

<a id="sym-1924826"></a>

## llvm::DIVariable::getFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1829 · function

```
DIFile * llvm::DIVariable::getFile() const
```

AST · строки 1829–1829

```
1829 Возвращает cast_or_null<DIFile>(getRawFile())
```

<a id="sym-1924827"></a>

## llvm::DIVariable::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1830 · function

```
DITypeRef llvm::DIVariable::getType() const
```

AST · строки 1830–1830

```
1830 Возвращает DITypeRef(getRawType())
```

<a id="sym-1924828"></a>

## llvm::DIVariable::getFilename

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1832 · function

```
StringRef llvm::DIVariable::getFilename() const
```

AST · строки 1832–1836

```
1833 Если (auto *F = getFile())
1834   Возвращает F->getFilename()
1835 Возвращает ""
```

<a id="sym-1924829"></a>

## llvm::DIVariable::getDirectory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1837 · function

```
StringRef llvm::DIVariable::getDirectory() const
```

AST · строки 1837–1841

```
1838 Если (auto *F = getFile())
1839   Возвращает F->getDirectory()
1840 Возвращает ""
```

<a id="sym-1924830"></a>

## llvm::DIVariable::setScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1843 · function

```
void llvm::DIVariable::setScope(DIScope * scope)
```

Передаёт управление setOperand с аргументами 0, scope. Сам вызов записан как отдельная инструкция.

AST · строки 1843–1843

```
1843 Вызывает setOperand(0, scope)
```

<a id="sym-1924831"></a>

## llvm::DIVariable::getRawScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1844 · function

```
Metadata * llvm::DIVariable::getRawScope() const
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1844–1844

```
1844 Возвращает getOperand(0)
```

<a id="sym-1924832"></a>

## llvm::DIVariable::getRawName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1845 · function

```
MDString * llvm::DIVariable::getRawName() const
```

AST · строки 1845–1845

```
1845 Возвращает getOperandAs<MDString>(1)
```

<a id="sym-1924833"></a>

## llvm::DIVariable::getRawFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1846 · function

```
Metadata * llvm::DIVariable::getRawFile() const
```

Возвращает результат getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1846–1846

```
1846 Возвращает getOperand(2)
```

<a id="sym-1924834"></a>

## llvm::DIVariable::getRawType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1847 · function

```
Metadata * llvm::DIVariable::getRawType() const
```

Возвращает результат getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1847–1847

```
1847 Возвращает getOperand(3)
```

<a id="sym-1924835"></a>

## llvm::DIVariable::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1849 · function

```
bool llvm::DIVariable::classof(const Metadata * MD)
```

AST · строки 1849–1852

```
1850 Возвращает MD->getMetadataID() == DILocalVariableKind || MD->getMetadataID() == DIGlobalVariableKind
```

<a id="sym-1924836"></a>

## llvm::DIGlobalVariable::DIGlobalVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1865 · function

```
llvm::DIGlobalVariable::DIGlobalVariable(LLVMContext & C,StorageType Storage,unsigned Line,bool IsLocalToUnit,bool IsDefinition,ArrayRef<Metadata * > Ops)
```

AST · строки 1865–1870

```
1868 Инициализирует — : DIVariable(C, DIGlobalVariableKind, Storage, dwarf::DW_TAG_variable, Line, Ops), IsLocalToUnit(IsLocalToUnit), IsDefinition(IsDefinition)
1870 Пустое тело функции.
```

<a id="sym-1924837"></a>

## llvm::DIGlobalVariable::~DIGlobalVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1871 · prototype

```
llvm::DIGlobalVariable::~DIGlobalVariable()
```

Явное объявление · строки 1871–1871

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924838"></a>

## llvm::DIGlobalVariable::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1874 · function

```
DIGlobalVariable * llvm::DIGlobalVariable::getImpl(LLVMContext & Context,DIScope * Scope,StringRef Name,StringRef LinkageName,DIFile * File,unsigned Line,DITypeRef Type,bool IsLocalToUnit,bool IsDefinition,Constant * Variable,DIDerivedType * StaticDataMemberDeclaration,StorageType Storage,bool ShouldCreate=true)
```

AST · строки 1874–1884

```
1879 Возвращает getImpl(Context, Scope, getCanonicalMDString(Context, Name), getCanonicalMDString(Context, LinkageName), File, Line, Type, IsLocalToUnit, IsDefinition, Variable ? ConstantAsMetadata::get(Variable) : nullptr, StaticDataMemberDeclaration, Storage, ShouldCreate)
```

<a id="sym-1924839"></a>

## llvm::DIGlobalVariable::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1886 · prototype

```
DIGlobalVariable * llvm::DIGlobalVariable::getImpl(LLVMContext & Context,Metadata * Scope,MDString * Name,MDString * LinkageName,Metadata * File,unsigned Line,Metadata * Type,bool IsLocalToUnit,bool IsDefinition,Metadata * Variable,Metadata * StaticDataMemberDeclaration,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924840"></a>

## llvm::DIGlobalVariable::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1892 · function

```
TempDIGlobalVariable llvm::DIGlobalVariable::cloneImpl() const
```

AST · строки 1892–1897

```
1893 Возвращает getTemporary(getContext(), getScope(), getName(), getLinkageName(), getFile(), getLine(), getType(), isLocalToUnit(), isDefinition(), getVariable(), getStaticDataMemberDeclaration())
```

<a id="sym-1924841"></a>

## llvm::DIGlobalVariable::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1915 · function

```
llvm::DIGlobalVariable::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1915–1915

```
1915 Возвращает cloneImpl()
```

<a id="sym-1924842"></a>

## llvm::DIGlobalVariable::isLocalToUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1917 · function

```
bool llvm::DIGlobalVariable::isLocalToUnit() const
```

AST · строки 1917–1917

```
1917 Возвращает IsLocalToUnit
```

<a id="sym-1924843"></a>

## llvm::DIGlobalVariable::isDefinition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1918 · function

```
bool llvm::DIGlobalVariable::isDefinition() const
```

AST · строки 1918–1918

```
1918 Возвращает IsDefinition
```

<a id="sym-1924844"></a>

## llvm::DIGlobalVariable::getDisplayName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1919 · function

```
StringRef llvm::DIGlobalVariable::getDisplayName() const
```

Возвращает результат getStringOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1919–1919

```
1919 Возвращает getStringOperand(4)
```

<a id="sym-1924845"></a>

## llvm::DIGlobalVariable::getLinkageName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1920 · function

```
StringRef llvm::DIGlobalVariable::getLinkageName() const
```

Возвращает результат getStringOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1920–1920

```
1920 Возвращает getStringOperand(5)
```

<a id="sym-1924846"></a>

## llvm::DIGlobalVariable::getVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1921 · function

```
Constant * llvm::DIGlobalVariable::getVariable() const
```

AST · строки 1921–1925

```
1922 Если (auto *C = cast_or_null<ConstantAsMetadata>(getRawVariable()))
1923   Возвращает dyn_cast<Constant>(C->getValue())
1924 Возвращает nullptr
```

<a id="sym-1924847"></a>

## llvm::DIGlobalVariable::getStaticDataMemberDeclaration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1926 · function

```
DIDerivedType * llvm::DIGlobalVariable::getStaticDataMemberDeclaration() const
```

AST · строки 1926–1928

```
1927 Возвращает cast_or_null<DIDerivedType>(getRawStaticDataMemberDeclaration())
```

<a id="sym-1924848"></a>

## llvm::DIGlobalVariable::getRawLinkageName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1930 · function

```
MDString * llvm::DIGlobalVariable::getRawLinkageName() const
```

AST · строки 1930–1930

```
1930 Возвращает getOperandAs<MDString>(5)
```

<a id="sym-1924849"></a>

## llvm::DIGlobalVariable::getRawVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1931 · function

```
Metadata * llvm::DIGlobalVariable::getRawVariable() const
```

Возвращает результат getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1931–1931

```
1931 Возвращает getOperand(6)
```

<a id="sym-1924850"></a>

## llvm::DIGlobalVariable::getRawStaticDataMemberDeclaration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1932 · function

```
Metadata * llvm::DIGlobalVariable::getRawStaticDataMemberDeclaration() const
```

Возвращает результат getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1932–1932

```
1932 Возвращает getOperand(7)
```

<a id="sym-1924851"></a>

## llvm::DIGlobalVariable::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1934 · function

```
bool llvm::DIGlobalVariable::classof(const Metadata * MD)
```

AST · строки 1934–1936

```
1935 Возвращает MD->getMetadataID() == DIGlobalVariableKind
```

<a id="sym-1924852"></a>

## llvm::DILocalVariable::DILocalVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1951 · function

```
llvm::DILocalVariable::DILocalVariable(LLVMContext & C,StorageType Storage,unsigned Tag,unsigned Line,unsigned Arg,unsigned Flags,ArrayRef<Metadata * > Ops)
```

AST · строки 1951–1955

```
1954 Инициализирует — : DIVariable(C, DILocalVariableKind, Storage, Tag, Line, Ops), Arg(Arg), Flags(Flags)
1955 Пустое тело функции.
```

<a id="sym-1924853"></a>

## llvm::DILocalVariable::~DILocalVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1956 · prototype

```
llvm::DILocalVariable::~DILocalVariable()
```

Явное объявление · строки 1956–1956

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924854"></a>

## llvm::DILocalVariable::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1958 · function

```
DILocalVariable * llvm::DILocalVariable::getImpl(LLVMContext & Context,unsigned Tag,DIScope * Scope,StringRef Name,DIFile * File,unsigned Line,DITypeRef Type,unsigned Arg,unsigned Flags,StorageType Storage,bool ShouldCreate=true)
```

AST · строки 1958–1965

```
1963 Возвращает getImpl(Context, Tag, Scope, getCanonicalMDString(Context, Name), File, Line, Type, Arg, Flags, Storage, ShouldCreate)
```

<a id="sym-1924855"></a>

## llvm::DILocalVariable::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1967 · prototype

```
DILocalVariable * llvm::DILocalVariable::getImpl(LLVMContext & Context,unsigned Tag,Metadata * Scope,MDString * Name,Metadata * File,unsigned Line,Metadata * Type,unsigned Arg,unsigned Flags,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924856"></a>

## llvm::DILocalVariable::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1971 · function

```
TempDILocalVariable llvm::DILocalVariable::cloneImpl() const
```

AST · строки 1971–1974

```
1972 Возвращает getTemporary(getContext(), getTag(), getScope(), getName(), getFile(), getLine(), getType(), getArg(), getFlags())
```

<a id="sym-1924857"></a>

## llvm::DILocalVariable::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1988 · function

```
llvm::DILocalVariable::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1988–1988

```
1988 Возвращает cloneImpl()
```

<a id="sym-1924858"></a>

## llvm::DILocalVariable::getScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1993 · function

```
DILocalScope * llvm::DILocalVariable::getScope() const
```

AST · строки 1993–1995

```
1994 Возвращает cast<DILocalScope>(DIVariable::getScope())
```

<a id="sym-1924859"></a>

## llvm::DILocalVariable::getArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1997 · function

```
unsigned llvm::DILocalVariable::getArg() const
```

AST · строки 1997–1997

```
1997 Возвращает Arg
```

<a id="sym-1924860"></a>

## llvm::DILocalVariable::getFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 1998 · function

```
unsigned llvm::DILocalVariable::getFlags() const
```

AST · строки 1998–1998

```
1998 Возвращает Flags
```

<a id="sym-1924861"></a>

## llvm::DILocalVariable::isArtificial

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2000 · function

```
bool llvm::DILocalVariable::isArtificial() const
```

AST · строки 2000–2000

```
2000 Возвращает getFlags() & FlagArtificial
```

<a id="sym-1924862"></a>

## llvm::DILocalVariable::isObjectPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2001 · function

```
bool llvm::DILocalVariable::isObjectPointer() const
```

AST · строки 2001–2001

```
2001 Возвращает getFlags() & FlagObjectPointer
```

<a id="sym-1924863"></a>

## llvm::DILocalVariable::isValidLocationForIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2008 · function

```
bool llvm::DILocalVariable::isValidLocationForIntrinsic(const DILocation * DL) const
```

AST · строки 2008–2010

```
2009 Возвращает DL && getScope()->getSubprogram() == DL->getScope()->getSubprogram()
```

<a id="sym-1924864"></a>

## llvm::DILocalVariable::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2012 · function

```
bool llvm::DILocalVariable::classof(const Metadata * MD)
```

AST · строки 2012–2014

```
2013 Возвращает MD->getMetadataID() == DILocalVariableKind
```

<a id="sym-1924865"></a>

## llvm::DIExpression::DIExpression

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2034 · function

```
llvm::DIExpression::DIExpression(LLVMContext & C,StorageType Storage,ArrayRef<uint64_t> Elements)
```

AST · строки 2034–2036

```
2035 Инициализирует — : MDNode(C, DIExpressionKind, Storage, None), Elements(Elements.begin(), Elements.end())
2036 Пустое тело функции.
```

<a id="sym-1924866"></a>

## llvm::DIExpression::~DIExpression

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2037 · prototype

```
llvm::DIExpression::~DIExpression()
```

Явное объявление · строки 2037–2037

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924867"></a>

## llvm::DIExpression::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2039 · prototype

```
DIExpression * llvm::DIExpression::getImpl(LLVMContext & Context,ArrayRef<uint64_t> Elements,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924868"></a>

## llvm::DIExpression::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2043 · function

```
TempDIExpression llvm::DIExpression::cloneImpl() const
```

AST · строки 2043–2045

```
2044 Возвращает getTemporary(getContext(), getElements())
```

<a id="sym-1924869"></a>

## llvm::DIExpression::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2050 · function

```
llvm::DIExpression::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2050–2050

```
2050 Возвращает cloneImpl()
```

<a id="sym-1924870"></a>

## llvm::DIExpression::getElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2052 · function

```
ArrayRef<uint64_t> llvm::DIExpression::getElements() const
```

AST · строки 2052–2052

```
2052 Возвращает Elements
```

<a id="sym-1924871"></a>

## llvm::DIExpression::getNumElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2054 · function

```
unsigned llvm::DIExpression::getNumElements() const
```

Возвращает результат Elements.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2054–2054

```
2054 Возвращает Elements.size()
```

<a id="sym-1924872"></a>

## llvm::DIExpression::getElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2055 · function

```
uint64_t llvm::DIExpression::getElement(unsigned I) const
```

AST · строки 2055–2058

```
2056 Вызывает assert(I < Elements.size() && "Index out of range")
2057 Возвращает Elements[I]
```

<a id="sym-1924873"></a>

## llvm::DIExpression::isBitPiece

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2061 · prototype

```
bool llvm::DIExpression::isBitPiece() const
```

Комментарий исходника

```
\brief Return whether this is a piece of an aggregate variable.
```

<a id="sym-1924874"></a>

## llvm::DIExpression::getBitPieceOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2064 · prototype

```
uint64_t llvm::DIExpression::getBitPieceOffset() const
```

Комментарий исходника

```
\brief Return the offset of this piece in bits.
```

<a id="sym-1924875"></a>

## llvm::DIExpression::getBitPieceSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2067 · prototype

```
uint64_t llvm::DIExpression::getBitPieceSize() const
```

Комментарий исходника

```
\brief Return the size of this piece in bits.
```

<a id="sym-1924876"></a>

## llvm::DIExpression::elements_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2070 · function

```
element_iterator llvm::DIExpression::elements_begin() const
```

AST · строки 2070–2070

```
2070 Возвращает getElements().begin()
```

<a id="sym-1924877"></a>

## llvm::DIExpression::elements_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2071 · function

```
element_iterator llvm::DIExpression::elements_end() const
```

AST · строки 2071–2071

```
2071 Возвращает getElements().end()
```

<a id="sym-1924878"></a>

## llvm::DIExpression::ExprOperand::ExprOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2081 · function

```
llvm::DIExpression::ExprOperand::ExprOperand(const uint64_t * Op)
```

AST · строки 2081–2081

```
2081 Инициализирует — : Op(Op)
2081 Пустое тело функции.
```

<a id="sym-1924879"></a>

## llvm::DIExpression::ExprOperand::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2083 · function

```
const uint64_t * llvm::DIExpression::ExprOperand::get() const
```

AST · строки 2083–2083

```
2083 Возвращает Op
```

<a id="sym-1924880"></a>

## llvm::DIExpression::ExprOperand::getOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2086 · function

```
uint64_t llvm::DIExpression::ExprOperand::getOp() const
```

AST · строки 2086–2086

```
2086 Возвращает *Op
```

<a id="sym-1924881"></a>

## llvm::DIExpression::ExprOperand::getArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2091 · function

```
uint64_t llvm::DIExpression::ExprOperand::getArg(unsigned I) const
```

AST · строки 2091–2091

```
2091 Возвращает Op[I + 1]
```

<a id="sym-1924882"></a>

## llvm::DIExpression::ExprOperand::getNumArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2093 · function

```
unsigned llvm::DIExpression::ExprOperand::getNumArgs() const
```

AST · строки 2093–2093

```
2093 Возвращает getSize() - 1
```

<a id="sym-1924883"></a>

## llvm::DIExpression::ExprOperand::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2098 · prototype

```
unsigned llvm::DIExpression::ExprOperand::getSize() const
```

Комментарий исходника

```
\brief Return the size of the operand.

Return the number of elements in the operand (1 + args).
```

<a id="sym-1924884"></a>

## llvm::DIExpression::expr_op_iterator::expr_op_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2112 · function

```
llvm::DIExpression::expr_op_iterator::expr_op_iterator(element_iterator I)
```

AST · строки 2112–2112

```
2112 Инициализирует — : Op(I)
2112 Пустое тело функции.
```

<a id="sym-1924885"></a>

## llvm::DIExpression::expr_op_iterator::getBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2114 · function

```
element_iterator llvm::DIExpression::expr_op_iterator::getBase() const
```

Возвращает результат Op.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2114–2114

```
2114 Возвращает Op.get()
```

<a id="sym-1924886"></a>

## llvm::DIExpression::expr_op_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2115 · function

```
const ExprOperand & llvm::DIExpression::expr_op_iterator::operator *() const
```

Границы Ctags · строки 2115–2115

```
2115 Возвращает Op
```

<a id="sym-1924887"></a>

## llvm::DIExpression::expr_op_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2116 · function

```
const ExprOperand * llvm::DIExpression::expr_op_iterator::operator ->() const
```

Применяет унарный оператор & к Op и возвращает результат.

AST · строки 2116–2116

```
2116 Возвращает &Op
```

<a id="sym-1924888"></a>

## llvm::DIExpression::expr_op_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2118 · function

```
expr_op_iterator & llvm::DIExpression::expr_op_iterator::operator ++()
```

Границы Ctags · строки 2118–2121

```
2119 Вызывает increment()
2120 Возвращает *this
```

<a id="sym-1924889"></a>

## llvm::DIExpression::expr_op_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2122 · function

```
expr_op_iterator llvm::DIExpression::expr_op_iterator::operator ++(int)
```

AST · строки 2122–2126

```
2123 Объявляет — expr_op_iterator T(*this);
2124 Вызывает increment()
2125 Возвращает T
```

<a id="sym-1924890"></a>

## llvm::DIExpression::expr_op_iterator::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2133 · function

```
expr_op_iterator llvm::DIExpression::expr_op_iterator::getNext() const
```

AST · строки 2133–2133

```
2133 Возвращает ++expr_op_iterator(*this)
```

<a id="sym-1924891"></a>

## llvm::DIExpression::expr_op_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2135 · function

```
bool llvm::DIExpression::expr_op_iterator::operator ==(const expr_op_iterator & X) const
```

AST · строки 2135–2137

```
2136 Возвращает getBase() == X.getBase()
```

<a id="sym-1924892"></a>

## llvm::DIExpression::expr_op_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2138 · function

```
bool llvm::DIExpression::expr_op_iterator::operator !=(const expr_op_iterator & X) const
```

AST · строки 2138–2140

```
2139 Возвращает getBase() != X.getBase()
```

<a id="sym-1924893"></a>

## llvm::DIExpression::expr_op_iterator::increment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2143 · function

```
void llvm::DIExpression::expr_op_iterator::increment()
```

AST · строки 2143–2143

```
2143 Записывает в Op значение ExprOperand(getBase() + Op.getSize())
```

<a id="sym-1924894"></a>

## llvm::DIExpression::expr_op_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2154 · function

```
expr_op_iterator llvm::DIExpression::expr_op_begin() const
```

AST · строки 2154–2156

```
2155 Возвращает expr_op_iterator(elements_begin())
```

<a id="sym-1924895"></a>

## llvm::DIExpression::expr_op_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2157 · function

```
expr_op_iterator llvm::DIExpression::expr_op_end() const
```

AST · строки 2157–2159

```
2158 Возвращает expr_op_iterator(elements_end())
```

<a id="sym-1924896"></a>

## llvm::DIExpression::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2162 · prototype

```
bool llvm::DIExpression::isValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1924897"></a>

## llvm::DIExpression::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2164 · function

```
bool llvm::DIExpression::classof(const Metadata * MD)
```

AST · строки 2164–2166

```
2165 Возвращает MD->getMetadataID() == DIExpressionKind
```

<a id="sym-1924898"></a>

## llvm::DIObjCProperty::DIObjCProperty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2176 · function

```
llvm::DIObjCProperty::DIObjCProperty(LLVMContext & C,StorageType Storage,unsigned Line,unsigned Attributes,ArrayRef<Metadata * > Ops)
```

AST · строки 2176–2180

```
2178 Инициализирует — : DINode(C, DIObjCPropertyKind, Storage, dwarf::DW_TAG_APPLE_property, Ops), Line(Line), Attributes(Attributes)
2180 Пустое тело функции.
```

<a id="sym-1924899"></a>

## llvm::DIObjCProperty::~DIObjCProperty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2181 · prototype

```
llvm::DIObjCProperty::~DIObjCProperty()
```

Явное объявление · строки 2181–2181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924900"></a>

## llvm::DIObjCProperty::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2184 · function

```
DIObjCProperty * llvm::DIObjCProperty::getImpl(LLVMContext & Context,StringRef Name,DIFile * File,unsigned Line,StringRef GetterName,StringRef SetterName,unsigned Attributes,DITypeRef Type,StorageType Storage,bool ShouldCreate=true)
```

AST · строки 2184–2191

```
2187 Возвращает getImpl(Context, getCanonicalMDString(Context, Name), File, Line, getCanonicalMDString(Context, GetterName), getCanonicalMDString(Context, SetterName), Attributes, Type, Storage, ShouldCreate)
```

<a id="sym-1924901"></a>

## llvm::DIObjCProperty::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2192 · prototype

```
DIObjCProperty * llvm::DIObjCProperty::getImpl(LLVMContext & Context,MDString * Name,Metadata * File,unsigned Line,MDString * GetterName,MDString * SetterName,unsigned Attributes,Metadata * Type,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924902"></a>

## llvm::DIObjCProperty::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2198 · function

```
TempDIObjCProperty llvm::DIObjCProperty::cloneImpl() const
```

AST · строки 2198–2202

```
2199 Возвращает getTemporary(getContext(), getName(), getFile(), getLine(), getGetterName(), getSetterName(), getAttributes(), getType())
```

<a id="sym-1924903"></a>

## llvm::DIObjCProperty::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2218 · function

```
llvm::DIObjCProperty::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2218–2218

```
2218 Возвращает cloneImpl()
```

<a id="sym-1924904"></a>

## llvm::DIObjCProperty::getLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2220 · function

```
unsigned llvm::DIObjCProperty::getLine() const
```

AST · строки 2220–2220

```
2220 Возвращает Line
```

<a id="sym-1924905"></a>

## llvm::DIObjCProperty::getAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2221 · function

```
unsigned llvm::DIObjCProperty::getAttributes() const
```

AST · строки 2221–2221

```
2221 Возвращает Attributes
```

<a id="sym-1924906"></a>

## llvm::DIObjCProperty::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2222 · function

```
StringRef llvm::DIObjCProperty::getName() const
```

Возвращает результат getStringOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2222–2222

```
2222 Возвращает getStringOperand(0)
```

<a id="sym-1924907"></a>

## llvm::DIObjCProperty::getFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2223 · function

```
DIFile * llvm::DIObjCProperty::getFile() const
```

AST · строки 2223–2223

```
2223 Возвращает cast_or_null<DIFile>(getRawFile())
```

<a id="sym-1924908"></a>

## llvm::DIObjCProperty::getGetterName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2224 · function

```
StringRef llvm::DIObjCProperty::getGetterName() const
```

Возвращает результат getStringOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2224–2224

```
2224 Возвращает getStringOperand(2)
```

<a id="sym-1924909"></a>

## llvm::DIObjCProperty::getSetterName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2225 · function

```
StringRef llvm::DIObjCProperty::getSetterName() const
```

Возвращает результат getStringOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2225–2225

```
2225 Возвращает getStringOperand(3)
```

<a id="sym-1924910"></a>

## llvm::DIObjCProperty::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2226 · function

```
DITypeRef llvm::DIObjCProperty::getType() const
```

AST · строки 2226–2226

```
2226 Возвращает DITypeRef(getRawType())
```

<a id="sym-1924911"></a>

## llvm::DIObjCProperty::getFilename

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2228 · function

```
StringRef llvm::DIObjCProperty::getFilename() const
```

AST · строки 2228–2232

```
2229 Если (auto *F = getFile())
2230   Возвращает F->getFilename()
2231 Возвращает ""
```

<a id="sym-1924912"></a>

## llvm::DIObjCProperty::getDirectory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2233 · function

```
StringRef llvm::DIObjCProperty::getDirectory() const
```

AST · строки 2233–2237

```
2234 Если (auto *F = getFile())
2235   Возвращает F->getDirectory()
2236 Возвращает ""
```

<a id="sym-1924913"></a>

## llvm::DIObjCProperty::getRawName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2239 · function

```
MDString * llvm::DIObjCProperty::getRawName() const
```

AST · строки 2239–2239

```
2239 Возвращает getOperandAs<MDString>(0)
```

<a id="sym-1924914"></a>

## llvm::DIObjCProperty::getRawFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2240 · function

```
Metadata * llvm::DIObjCProperty::getRawFile() const
```

Возвращает результат getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2240–2240

```
2240 Возвращает getOperand(1)
```

<a id="sym-1924915"></a>

## llvm::DIObjCProperty::getRawGetterName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2241 · function

```
MDString * llvm::DIObjCProperty::getRawGetterName() const
```

AST · строки 2241–2241

```
2241 Возвращает getOperandAs<MDString>(2)
```

<a id="sym-1924916"></a>

## llvm::DIObjCProperty::getRawSetterName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2242 · function

```
MDString * llvm::DIObjCProperty::getRawSetterName() const
```

AST · строки 2242–2242

```
2242 Возвращает getOperandAs<MDString>(3)
```

<a id="sym-1924917"></a>

## llvm::DIObjCProperty::getRawType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2243 · function

```
Metadata * llvm::DIObjCProperty::getRawType() const
```

Возвращает результат getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2243–2243

```
2243 Возвращает getOperand(4)
```

<a id="sym-1924918"></a>

## llvm::DIObjCProperty::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2245 · function

```
bool llvm::DIObjCProperty::classof(const Metadata * MD)
```

AST · строки 2245–2247

```
2246 Возвращает MD->getMetadataID() == DIObjCPropertyKind
```

<a id="sym-1924919"></a>

## llvm::DIImportedEntity::DIImportedEntity

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2257 · function

```
llvm::DIImportedEntity::DIImportedEntity(LLVMContext & C,StorageType Storage,unsigned Tag,unsigned Line,ArrayRef<Metadata * > Ops)
```

AST · строки 2257–2259

```
2259 Инициализирует — : DINode(C, DIImportedEntityKind, Storage, Tag, Ops), Line(Line)
2259 Пустое тело функции.
```

<a id="sym-1924920"></a>

## llvm::DIImportedEntity::~DIImportedEntity

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2260 · prototype

```
llvm::DIImportedEntity::~DIImportedEntity()
```

Явное объявление · строки 2260–2260

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1924921"></a>

## llvm::DIImportedEntity::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2262 · function

```
DIImportedEntity * llvm::DIImportedEntity::getImpl(LLVMContext & Context,unsigned Tag,DIScope * Scope,DINodeRef Entity,unsigned Line,StringRef Name,StorageType Storage,bool ShouldCreate=true)
```

AST · строки 2262–2269

```
2267 Возвращает getImpl(Context, Tag, Scope, Entity, Line, getCanonicalMDString(Context, Name), Storage, ShouldCreate)
```

<a id="sym-1924922"></a>

## llvm::DIImportedEntity::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2270 · prototype

```
DIImportedEntity * llvm::DIImportedEntity::getImpl(LLVMContext & Context,unsigned Tag,Metadata * Scope,Metadata * Entity,unsigned Line,MDString * Name,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924923"></a>

## llvm::DIImportedEntity::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2276 · function

```
TempDIImportedEntity llvm::DIImportedEntity::cloneImpl() const
```

AST · строки 2276–2279

```
2277 Возвращает getTemporary(getContext(), getTag(), getScope(), getEntity(), getLine(), getName())
```

<a id="sym-1924924"></a>

## llvm::DIImportedEntity::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2291 · function

```
llvm::DIImportedEntity::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2291–2291

```
2291 Возвращает cloneImpl()
```

<a id="sym-1924925"></a>

## llvm::DIImportedEntity::getLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2293 · function

```
unsigned llvm::DIImportedEntity::getLine() const
```

AST · строки 2293–2293

```
2293 Возвращает Line
```

<a id="sym-1924926"></a>

## llvm::DIImportedEntity::getScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2294 · function

```
DIScope * llvm::DIImportedEntity::getScope() const
```

AST · строки 2294–2294

```
2294 Возвращает cast_or_null<DIScope>(getRawScope())
```

<a id="sym-1924927"></a>

## llvm::DIImportedEntity::getEntity

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2295 · function

```
DINodeRef llvm::DIImportedEntity::getEntity() const
```

AST · строки 2295–2295

```
2295 Возвращает DINodeRef(getRawEntity())
```

<a id="sym-1924928"></a>

## llvm::DIImportedEntity::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2296 · function

```
StringRef llvm::DIImportedEntity::getName() const
```

Возвращает результат getStringOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2296–2296

```
2296 Возвращает getStringOperand(2)
```

<a id="sym-1924929"></a>

## llvm::DIImportedEntity::getRawScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2298 · function

```
Metadata * llvm::DIImportedEntity::getRawScope() const
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2298–2298

```
2298 Возвращает getOperand(0)
```

<a id="sym-1924930"></a>

## llvm::DIImportedEntity::getRawEntity

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2299 · function

```
Metadata * llvm::DIImportedEntity::getRawEntity() const
```

Возвращает результат getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2299–2299

```
2299 Возвращает getOperand(1)
```

<a id="sym-1924931"></a>

## llvm::DIImportedEntity::getRawName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2300 · function

```
MDString * llvm::DIImportedEntity::getRawName() const
```

AST · строки 2300–2300

```
2300 Возвращает getOperandAs<MDString>(2)
```

<a id="sym-1924932"></a>

## llvm::DIImportedEntity::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugInfoMetadata.h, строка 2302 · function

```
bool llvm::DIImportedEntity::classof(const Metadata * MD)
```

AST · строки 2302–2304

```
2303 Возвращает MD->getMetadataID() == DIImportedEntityKind
```

<a id="sym-1924933"></a>

## llvm::DebugLoc::DebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 38 · function

```
llvm::DebugLoc::DebugLoc()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1924934"></a>

## llvm::DebugLoc::DebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 39 · function

```
llvm::DebugLoc::DebugLoc(DebugLoc && X)
```

AST · строки 39–39

```
39 Инициализирует — : Loc(std::move(X.Loc))
39 Пустое тело функции.
```

<a id="sym-1924935"></a>

## llvm::DebugLoc::DebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 40 · function

```
llvm::DebugLoc::DebugLoc(const DebugLoc & X)
```

AST · строки 40–40

```
40 Инициализирует — : Loc(X.Loc)
40 Пустое тело функции.
```

<a id="sym-1924936"></a>

## llvm::DebugLoc::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 41 · function

```
DebugLoc & llvm::DebugLoc::operator =(DebugLoc && X)
```

Границы Ctags · строки 41–44

```
42 Записывает в Loc значение std::move(X.Loc)
43 Возвращает *this
```

<a id="sym-1924937"></a>

## llvm::DebugLoc::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 45 · function

```
DebugLoc & llvm::DebugLoc::operator =(const DebugLoc & X)
```

Границы Ctags · строки 45–48

```
46 Записывает в Loc значение X.Loc
47 Возвращает *this
```

<a id="sym-1924938"></a>

## llvm::DebugLoc::DebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 51 · prototype

```
llvm::DebugLoc::DebugLoc(const DILocation * L)
```

Комментарий исходника

```
\brief Construct from an \a DILocation.
```

<a id="sym-1924939"></a>

## llvm::DebugLoc::DebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 59 · prototype

```
llvm::DebugLoc::DebugLoc(const MDNode * N)
```

Комментарий исходника

```
\brief Construct from an \a MDNode.

Note: if \c N is not an \a DILocation, a verifier check will fail, and
accessors will crash.  However, construction from other nodes is
supported in order to handle forward references when reading textual
IR.
```

<a id="sym-1924940"></a>

## llvm::DebugLoc::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 65 · prototype

```
DILocation * llvm::DebugLoc::get() const
```

Комментарий исходника

```
\brief Get the underlying \a DILocation.

\pre !*this or \c isa<DILocation>(getAsMDNode()).
@{
```

<a id="sym-1924941"></a>

## llvm::DebugLoc::operator DILocation*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 66 · function

```
llvm::DebugLoc::operator DILocation*() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 66–66

```
66 Возвращает get()
```

<a id="sym-1924942"></a>

## llvm::DebugLoc::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 67 · function

```
DILocation * llvm::DebugLoc::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает get()
```

<a id="sym-1924943"></a>

## llvm::DebugLoc::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 68 · function

```
DILocation & llvm::DebugLoc::operator *() const
```

Границы Ctags · строки 68–68

```
68 Возвращает *get()
```

<a id="sym-1924944"></a>

## llvm::DebugLoc::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 77 · function

```
llvm::DebugLoc::operator bool() const
```

Границы Ctags · строки 77–77

```
77 Возвращает Loc
```

<a id="sym-1924945"></a>

## llvm::DebugLoc::hasTrivialDestructor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 80 · function

```
bool llvm::DebugLoc::hasTrivialDestructor() const
```

Возвращает результат Loc.hasTrivialDestructor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает Loc.hasTrivialDestructor()
```

<a id="sym-1924946"></a>

## llvm::DebugLoc::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 90 · prototype

```
DebugLoc llvm::DebugLoc::get(unsigned Line,unsigned Col,const MDNode * Scope,const MDNode * InlinedAt=nullptr)
```

Комментарий исходника

```
\brief Create a new DebugLoc.

Create a new DebugLoc at the specified line/col and scope/inline.  This
forwards to \a DILocation::get().

If \c !Scope, returns a default-constructed \a DebugLoc.

FIXME: Remove this.  Users should use DILocation::get().
```

<a id="sym-1924947"></a>

## llvm::DebugLoc::getLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 93 · prototype

```
unsigned llvm::DebugLoc::getLine() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1924948"></a>

## llvm::DebugLoc::getCol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 94 · prototype

```
unsigned llvm::DebugLoc::getCol() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1924949"></a>

## llvm::DebugLoc::getScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 95 · prototype

```
MDNode * llvm::DebugLoc::getScope() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1924950"></a>

## llvm::DebugLoc::getInlinedAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 96 · prototype

```
DILocation * llvm::DebugLoc::getInlinedAt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1924951"></a>

## llvm::DebugLoc::getInlinedAtScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 101 · prototype

```
MDNode * llvm::DebugLoc::getInlinedAtScope() const
```

Комментарий исходника

```
\brief Get the fully inlined-at scope for a DebugLoc.

Gets the inlined-at scope for a DebugLoc.
```

<a id="sym-1924952"></a>

## llvm::DebugLoc::getFnDebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 110 · prototype

```
DebugLoc llvm::DebugLoc::getFnDebugLoc() const
```

Комментарий исходника

```
\brief Find the debug info location for the start of the function.

Walk up the scope chain of given debug loc and find line number info
for the function.

FIXME: Remove this.  Users should use DILocation/DILocalScope API to
find the subprogram, and then DILocation::get().
```

<a id="sym-1924953"></a>

## llvm::DebugLoc::getAsMDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 113 · function

```
MDNode * llvm::DebugLoc::getAsMDNode() const
```

AST · строки 113–113

```
113 Возвращает Loc
```

<a id="sym-1924954"></a>

## llvm::DebugLoc::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 115 · function

```
bool llvm::DebugLoc::operator ==(const DebugLoc & DL) const
```

Результат определяет оператор == для левого операнда Loc и правого операнда DL.Loc.

AST · строки 115–115

```
115 Возвращает Loc == DL.Loc
```

<a id="sym-1924955"></a>

## llvm::DebugLoc::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 116 · function

```
bool llvm::DebugLoc::operator !=(const DebugLoc & DL) const
```

Результат определяет оператор != для левого операнда Loc и правого операнда DL.Loc.

AST · строки 116–116

```
116 Возвращает Loc != DL.Loc
```

<a id="sym-1924956"></a>

## llvm::DebugLoc::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 118 · prototype

```
void llvm::DebugLoc::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1924957"></a>

## llvm::DebugLoc::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DebugLoc.h, строка 121 · prototype

```
void llvm::DebugLoc::print(raw_ostream & OS) const
```

Комментарий исходника

```
\brief prints source location /path/to/file.exe:line:col @[inlined at]
```

<a id="sym-1924958"></a>

## llvm::IntegerType::IntegerType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 41 · function

```
llvm::IntegerType::IntegerType(LLVMContext & C,unsigned NumBits)
```

AST · строки 41–43

```
41 Инициализирует — : Type(C, IntegerTyID)
42 Вызывает setSubclassData(NumBits)
```

<a id="sym-1924959"></a>

## llvm::IntegerType::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 58 · prototype

```
IntegerType * llvm::IntegerType::get(LLVMContext & C,unsigned NumBits)
```

Комментарий исходника

```
This static method is the primary way of constructing an IntegerType.
If an IntegerType with the same NumBits value was previously instantiated,
that instance will be returned. Otherwise a new one will be created. Only
one instance with a given NumBits value is ever created.
@brief Get or create an IntegerType instance.
```

<a id="sym-1924960"></a>

## llvm::IntegerType::getBitWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 61 · function

```
unsigned llvm::IntegerType::getBitWidth() const
```

Возвращает результат getSubclassData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает getSubclassData()
```

<a id="sym-1924961"></a>

## llvm::IntegerType::getBitMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 66 · function

```
uint64_t llvm::IntegerType::getBitMask() const
```

AST · строки 66–68

```
67 Возвращает ~uint64_t(0UL) >> (64-getBitWidth())
```

<a id="sym-1924962"></a>

## llvm::IntegerType::getSignBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 72 · function

```
uint64_t llvm::IntegerType::getSignBit() const
```

AST · строки 72–74

```
73 Возвращает 1ULL << (getBitWidth()-1)
```

<a id="sym-1924963"></a>

## llvm::IntegerType::getMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 79 · prototype

```
APInt llvm::IntegerType::getMask() const
```

Комментарий исходника

```
For example, this is 0xFF for an 8 bit integer, 0xFFFF for i16, etc.
@returns a bit mask with ones set for all the bits of this type.
@brief Get a bit mask for this type.
```

<a id="sym-1924964"></a>

## llvm::IntegerType::isPowerOf2ByteWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 85 · prototype

```
bool llvm::IntegerType::isPowerOf2ByteWidth() const
```

Комментарий исходника

```
This method determines if the width of this IntegerType is a power-of-2
in terms of 8 bit bytes.
@returns true if this is a power-of-2 byte width.
@brief Is this a power-of-2 byte-width IntegerType ?
```

<a id="sym-1924965"></a>

## llvm::IntegerType::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 88 · function

```
bool llvm::IntegerType::classof(const Type * T)
```

AST · строки 88–90

```
89 Возвращает T->getTypeID() == IntegerTyID
```

<a id="sym-1924966"></a>

## llvm::FunctionType::FunctionType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 97 · prototype

```
llvm::FunctionType::FunctionType(const FunctionType &)
```

Явное объявление · строки 97–97

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924967"></a>

## llvm::FunctionType::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 98 · prototype

```
const FunctionType & llvm::FunctionType::operator =(const FunctionType &)
```

Явное объявление · строки 98–98

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1924968"></a>

## llvm::FunctionType::FunctionType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 99 · prototype

```
llvm::FunctionType::FunctionType(Type * Result,ArrayRef<Type * > Params,bool IsVarArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924969"></a>

## llvm::FunctionType::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 105 · prototype

```
FunctionType * llvm::FunctionType::get(Type * Result,ArrayRef<Type * > Params,bool isVarArg)
```

Комментарий исходника

```
FunctionType::get - This static method is the primary way of constructing
a FunctionType.
```

<a id="sym-1924970"></a>

## llvm::FunctionType::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 110 · prototype

```
FunctionType * llvm::FunctionType::get(Type * Result,bool isVarArg)
```

Комментарий исходника

```
FunctionType::get - Create a FunctionType taking no parameters.
```

<a id="sym-1924971"></a>

## llvm::FunctionType::isValidReturnType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 114 · prototype

```
bool llvm::FunctionType::isValidReturnType(Type * RetTy)
```

Комментарий исходника

```
isValidReturnType - Return true if the specified type is valid as a return
type.
```

<a id="sym-1924972"></a>

## llvm::FunctionType::isValidArgumentType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 118 · prototype

```
bool llvm::FunctionType::isValidArgumentType(Type * ArgTy)
```

Комментарий исходника

```
isValidArgumentType - Return true if the specified type is valid as an
argument type.
```

<a id="sym-1924973"></a>

## llvm::FunctionType::isVarArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 120 · function

```
bool llvm::FunctionType::isVarArg() const
```

AST · строки 120–120

```
120 Возвращает getSubclassData()!=0
```

<a id="sym-1924974"></a>

## llvm::FunctionType::getReturnType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 121 · function

```
Type * llvm::FunctionType::getReturnType() const
```

Возвращает результат индексирования ContainedTys значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа ContainedTys.

AST · строки 121–121

```
121 Возвращает ContainedTys[0]
```

<a id="sym-1924975"></a>

## llvm::FunctionType::param_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 124 · function

```
param_iterator llvm::FunctionType::param_begin() const
```

AST · строки 124–124

```
124 Возвращает ContainedTys + 1
```

<a id="sym-1924976"></a>

## llvm::FunctionType::param_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 125 · function

```
param_iterator llvm::FunctionType::param_end() const
```

AST · строки 125–125

```
125 Возвращает &ContainedTys[NumContainedTys]
```

<a id="sym-1924977"></a>

## llvm::FunctionType::params

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 126 · function

```
ArrayRef<Type * > llvm::FunctionType::params() const
```

AST · строки 126–128

```
127 Возвращает makeArrayRef(param_begin(), param_end())
```

<a id="sym-1924978"></a>

## llvm::FunctionType::getParamType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 131 · function

```
Type * llvm::FunctionType::getParamType(unsigned i) const
```

AST · строки 131–131

```
131 Возвращает ContainedTys[i+1]
```

<a id="sym-1924979"></a>

## llvm::FunctionType::getNumParams

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 136 · function

```
unsigned llvm::FunctionType::getNumParams() const
```

AST · строки 136–136

```
136 Возвращает NumContainedTys - 1
```

<a id="sym-1924980"></a>

## llvm::FunctionType::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 139 · function

```
bool llvm::FunctionType::classof(const Type * T)
```

AST · строки 139–141

```
140 Возвращает T->getTypeID() == FunctionTyID
```

<a id="sym-1924981"></a>

## llvm::CompositeType::CompositeType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 150 · function

```
llvm::CompositeType::CompositeType(LLVMContext & C,TypeID tid)
```

AST · строки 150–150

```
150 Инициализирует — : Type(C, tid)
150 Пустое тело функции.
```

<a id="sym-1924982"></a>

## llvm::CompositeType::getTypeAtIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 156 · prototype

```
Type * llvm::CompositeType::getTypeAtIndex(const Value * V)
```

Комментарий исходника

```
getTypeAtIndex - Given an index value into the type, return the type of
the element.
```

<a id="sym-1924983"></a>

## llvm::CompositeType::getTypeAtIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 157 · prototype

```
Type * llvm::CompositeType::getTypeAtIndex(unsigned Idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924984"></a>

## llvm::CompositeType::indexValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 158 · prototype

```
bool llvm::CompositeType::indexValid(const Value * V) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1924985"></a>

## llvm::CompositeType::indexValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 159 · prototype

```
bool llvm::CompositeType::indexValid(unsigned Idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1924986"></a>

## llvm::CompositeType::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 162 · function

```
bool llvm::CompositeType::classof(const Type * T)
```

AST · строки 162–167

```
163 Возвращает T->getTypeID() == ArrayTyID || T->getTypeID() == StructTyID || T->getTypeID() == PointerTyID || T->getTypeID() == VectorTyID
```

<a id="sym-1924987"></a>

## llvm::StructType::StructType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 192 · prototype

```
llvm::StructType::StructType(const StructType &)
```

Явное объявление · строки 192–192

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1924988"></a>

## llvm::StructType::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 193 · prototype

```
const StructType & llvm::StructType::operator =(const StructType &)
```

Явное объявление · строки 193–193

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1924989"></a>

## llvm::StructType::StructType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 194 · function

```
llvm::StructType::StructType(LLVMContext & C)
```

AST · строки 194–195

```
195 Инициализирует — : CompositeType(C, StructTyID), SymbolTableEntry(nullptr)
195 Пустое тело функции.
```

<a id="sym-1924990"></a>

## llvm::StructType::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 213 · prototype

```
StructType * llvm::StructType::create(LLVMContext & Context,StringRef Name)
```

Комментарий исходника

```
StructType::create - This creates an identified struct.
```

<a id="sym-1924991"></a>

## llvm::StructType::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 214 · prototype

```
StructType * llvm::StructType::create(LLVMContext & Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924992"></a>

## llvm::StructType::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 216 · prototype

```
StructType * llvm::StructType::create(ArrayRef<Type * > Elements,StringRef Name,bool isPacked=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924993"></a>

## llvm::StructType::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 219 · prototype

```
StructType * llvm::StructType::create(ArrayRef<Type * > Elements)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924994"></a>

## llvm::StructType::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 220 · prototype

```
StructType * llvm::StructType::create(LLVMContext & Context,ArrayRef<Type * > Elements,StringRef Name,bool isPacked=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924995"></a>

## llvm::StructType::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 224 · prototype

```
StructType * llvm::StructType::create(LLVMContext & Context,ArrayRef<Type * > Elements)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924996"></a>

## llvm::StructType::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 225 · prototype

```
StructType * llvm::StructType::create(StringRef Name,Type * elt1,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1924997"></a>

## llvm::StructType::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 229 · prototype

```
StructType * llvm::StructType::get(LLVMContext & Context,ArrayRef<Type * > Elements,bool isPacked=false)
```

Комментарий исходника

```
StructType::get - This static method is the primary way to create a
literal StructType.
```

<a id="sym-1924998"></a>

## llvm::StructType::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 234 · prototype

```
StructType * llvm::StructType::get(LLVMContext & Context,bool isPacked=false)
```

Комментарий исходника

```
StructType::get - Create an empty structure type.
```

<a id="sym-1924999"></a>

## llvm::StructType::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 240 · prototype

```
StructType * llvm::StructType::get(Type * elt1,...)
```

Комментарий исходника

```
StructType::get - This static method is a convenience method for creating
structure types by specifying the elements as arguments.  Note that this
method always returns a non-packed struct, and requires at least one
element type.
```

<a id="sym-1925000"></a>

## llvm::StructType::isPacked

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 242 · function

```
bool llvm::StructType::isPacked() const
```

AST · строки 242–242

```
242 Возвращает (getSubclassData() & SCDB_Packed) != 0
```

